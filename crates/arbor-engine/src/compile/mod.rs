use arbor_protocol::{
    CompileError, IntoSpanned, RegId, Span,
    ast::{
        Block, ChainCondition, Comparison, Expr, Operator, Pipeline, PipelineRedirection,
        RedirectionSource, RedirectionTarget,
    },
    engine::StateWorkingSet,
    ir::{Instruction, IrBlock, Literal, RedirectMode, ScopeRegion},
};

mod builder;
mod call;
mod expression;
mod keyword;
mod operator;
mod redirect;

use builder::BlockBuilder;
use call::*;
use expression::compile_expression;
use operator::*;
use redirect::*;

const BLOCK_INPUT: RegId = RegId::new(0);

/// Compile Nushell pipeline abstract syntax tree (AST) to internal representation (IR) instructions
/// for evaluation.
pub fn compile(working_set: &StateWorkingSet, block: &Block) -> Result<IrBlock, CompileError> {
    let mut builder = BlockBuilder::new(block.span);

    let span = block.span.unwrap_or(Span::unknown());

    // Top-level: no scope region — `eval_ir_block` pushes this block's `scope_bindings`.
    compile_block(
        working_set,
        &mut builder,
        block,
        false,
        RedirectModes::caller(span),
        Some(BLOCK_INPUT),
        BLOCK_INPUT,
    )?;

    // A complete block has to end with a `return`
    builder.push(Instruction::Return { src: BLOCK_INPUT }.into_spanned(span))?;

    builder.finish()
}

/// Compiles a [`Block`] in-place into an IR block. This can be used in a nested manner, for example
/// by [`compile_if()`][keyword::compile_if], where the instructions for the blocks for the if/else
/// are inlined into the top-level IR block.
///
/// When `record_scope_region` is true and the block has parse-time `scope_bindings`, records a
/// [`ScopeRegion`] covering the inlined instructions so `scope` can see those locals by program
/// counter (keyword bodies never enter `eval_ir_block`). Pass `false` for the outer block from
/// [`compile`] (bindings activated at eval entry instead).
fn compile_block(
    working_set: &StateWorkingSet,
    builder: &mut BlockBuilder,
    block: &Block,
    record_scope_region: bool,
    redirect_modes: RedirectModes,
    in_reg: Option<RegId>,
    out_reg: RegId,
) -> Result<(), CompileError> {
    let span = block.span.unwrap_or(Span::unknown());
    let region_start = builder.instructions.len();

    let mut redirect_modes = Some(redirect_modes);
    if !block.pipelines.is_empty() {
        let last_index = block.pipelines.len() - 1;

        // `&&` / `||` chains. A pipeline with a non-`Always` condition continues
        // the chain that started at the previous statement.
        //
        // A failing command normally aborts the block silently (that is Nushell's
        // behaviour for `;` too), which would make `||` unreachable. So in a chain
        // that contains `||`, every pipeline except the last runs under an error
        // handler that records a non-zero `$env.LAST_EXIT_CODE` and continues — the
        // failure becomes a status instead of ending the block. `&&`-only chains are
        // left alone so a failed command still stops the block and keeps its status.
        let count = block.pipelines.len();
        let mut chain_end = vec![0_usize; count];
        let mut chain_from = 0_usize;
        for index in 0..count {
            if index > 0 && block.pipelines[index].condition == ChainCondition::Always {
                for earlier in chain_from..index {
                    chain_end[earlier] = index - 1;
                }
                chain_from = index;
            }
        }
        for earlier in chain_from..count {
            chain_end[earlier] = count - 1;
        }
        let chain_has_or: Vec<bool> = (0..count)
            .map(|index| {
                (index..=chain_end[index])
                    .any(|i| block.pipelines[i].condition == ChainCondition::OnFailure)
            })
            .collect();

        for (index, pipeline) in block.pipelines.iter().enumerate() {
            // `a && b` / `a || b`: skip this pipeline unless the previous one left a
            // suitable `$env.LAST_EXIT_CODE`. `&&` and `||` are equal-precedence and
            // left-associative, so testing the exit code that is current at this point
            // reproduces bash's grouping for `a && b || c`.
            let skip_label = if pipeline.condition == ChainCondition::Always {
                None
            } else {
                let exit_reg = builder.next_register()?;
                let last_exit_code = builder.data(b"LAST_EXIT_CODE")?;
                // A missing `LAST_EXIT_CODE` (nothing has run yet) counts as success.
                let zero = builder.literal(Literal::Int(0).into_spanned(span))?;
                builder.push(
                    Instruction::LoadLiteral {
                        dst: exit_reg,
                        lit: Literal::Int(0),
                    }
                    .into_spanned(span),
                )?;
                let loaded = builder.next_register()?;
                builder.push(
                    Instruction::LoadEnvOpt {
                        dst: loaded,
                        key: last_exit_code,
                    }
                    .into_spanned(span),
                )?;
                let have_value = builder.label(None);
                builder.branch_if_empty(loaded, have_value, span)?;
                builder.push(
                    Instruction::Move {
                        dst: exit_reg,
                        src: loaded,
                    }
                    .into_spanned(span),
                )?;
                builder.set_label(have_value, builder.here())?;

                // Skip when the opposite of what this operator requires is true:
                // `&&` skips on non-zero, `||` skips on zero.
                let op = match pipeline.condition {
                    ChainCondition::OnSuccess => Operator::Comparison(Comparison::NotEqual),
                    _ => Operator::Comparison(Comparison::Equal),
                };
                builder.push(
                    Instruction::BinaryOp {
                        lhs_dst: exit_reg,
                        op,
                        rhs: zero,
                    }
                    .into_spanned(span),
                )?;
                let label = builder.label(None);
                builder.branch_if(exit_reg, label, span)?;
                Some(label)
            };

            // Turn a failure into an exit status instead of ending the block, so a
            // following `||` can see it.
            let guarded = chain_has_or[index] && index < chain_end[index];
            let error_label = if guarded {
                let label = builder.label(None);
                builder.push(Instruction::OnError { index: label.0 }.into_spanned(span))?;
                builder.begin_try(1);
                builder.add_comment("chain");
                Some(label)
            } else {
                None
            };

            compile_pipeline(
                working_set,
                builder,
                pipeline,
                span,
                // the redirect mode only applies to the last pipeline.
                if index == last_index {
                    redirect_modes
                        .take()
                        .expect("should only take redirect_modes once")
                } else {
                    RedirectModes::default()
                },
                // input is only passed to the first pipeline.
                if index == 0 { in_reg } else { None },
                out_reg,
            )?;

            if index != last_index {
                // Explicitly drain the out reg after each non-final pipeline, because that's how
                // the semicolon functions.
                if builder.is_allocated(out_reg) {
                    builder.push(Instruction::Drain { src: out_reg }.into_spanned(span))?;
                }
                builder.load_empty(out_reg)?;
            }

            // The guard closes after the drain: an external's non-zero status only
            // surfaces when its stream is drained, which is after the pipeline itself.
            if let Some(label) = error_label {
                let end = builder.label(None);
                builder.push(Instruction::PopErrorHandler.into_spanned(span))?;
                builder.end_try()?;
                builder.jump(end, span)?;
                builder.set_label(label, builder.here())?;
                let failed = builder.literal(Literal::Int(1).into_spanned(span))?;
                let key = builder.data(b"LAST_EXIT_CODE")?;
                builder.push(Instruction::StoreEnv { key, src: failed }.into_spanned(span))?;
                builder.set_label(end, builder.here())?;
            }

            if let Some(label) = skip_label {
                builder.set_label(label, builder.here())?;
            }
        }
    } else if in_reg.is_none() {
        builder.load_empty(out_reg)?;
    }

    if record_scope_region && let Some(bindings) = &block.scope_bindings {
        let region_end = builder.instructions.len();
        // Empty inlined bodies produce no instructions; still record a zero-width region
        // is useless for PC matching, so only store non-empty ranges.
        if region_start < region_end {
            builder.scope_regions.push(ScopeRegion {
                start: region_start,
                end: region_end,
                bindings: bindings.clone(),
            });
        }
    }

    Ok(())
}

fn compile_pipeline(
    working_set: &StateWorkingSet,
    builder: &mut BlockBuilder,
    pipeline: &Pipeline,
    fallback_span: Span,
    redirect_modes: RedirectModes,
    in_reg: Option<RegId>,
    out_reg: RegId,
) -> Result<(), CompileError> {
    let mut iter = pipeline.elements.iter().peekable();
    let mut in_reg = in_reg;
    let mut redirect_modes = Some(redirect_modes);
    while let Some(element) = iter.next() {
        let span = element.pipe.unwrap_or(fallback_span);

        // We have to get the redirection mode from either the explicit redirection in the pipeline
        // element, or from the next expression if it's specified there. If this is the last
        // element, then it's from whatever is passed in as the mode to use.

        let next_redirect_modes = if let Some(next_element) = iter.peek() {
            let mut modes = redirect_modes_of_expression(working_set, &next_element.expr, span)?;

            // If there's a next element with no inherent redirection we always pipe out *unless*
            // this is a single redirection of stderr to pipe (e>|). `PipeRaw` is a plain pipe
            // too, so `e>|` leaves stdout alone for it as well.
            if matches!(
                element.redirection,
                Some(PipelineRedirection::Single {
                    source: RedirectionSource::Stderr,
                    target: RedirectionTarget::Pipe { .. }
                })
            ) {
                modes.out = modes
                    .out
                    .filter(|mode| !matches!(mode.item, RedirectMode::PipeRaw));
            } else if modes.out.is_none() {
                let pipe_span = next_element.pipe.unwrap_or(next_element.expr.span);
                modes.out = Some(RedirectMode::Pipe.into_spanned(pipe_span));
            }

            modes
        } else {
            redirect_modes
                .take()
                .expect("should only take redirect_modes once")
        };

        let spec_redirect_modes = match &element.redirection {
            Some(PipelineRedirection::Single { source, target }) => {
                let mode = redirection_target_to_mode(working_set, builder, target)?;
                match source {
                    RedirectionSource::Stdout => RedirectModes {
                        out: Some(mode),
                        err: None,
                    },
                    RedirectionSource::Stderr => RedirectModes {
                        out: None,
                        err: Some(mode),
                    },
                    RedirectionSource::StdoutAndStderr => RedirectModes {
                        out: Some(mode),
                        err: Some(mode),
                    },
                }
            }
            Some(PipelineRedirection::Separate { out, err }) => {
                // In this case, out and err must not both be Pipe
                assert!(
                    !matches!(
                        (out, err),
                        (
                            RedirectionTarget::Pipe { .. },
                            RedirectionTarget::Pipe { .. }
                        )
                    ),
                    "for Separate redirection, out and err targets must not both be Pipe"
                );
                let out = redirection_target_to_mode(working_set, builder, out)?;
                let err = redirection_target_to_mode(working_set, builder, err)?;
                RedirectModes {
                    out: Some(out),
                    err: Some(err),
                }
            }
            None => RedirectModes {
                out: None,
                err: None,
            },
        };

        let redirect_modes = RedirectModes {
            out: spec_redirect_modes.out.or(next_redirect_modes.out),
            err: spec_redirect_modes.err.or(next_redirect_modes.err),
        };

        compile_expression(
            working_set,
            builder,
            &element.expr,
            redirect_modes.clone(),
            in_reg,
            out_reg,
        )?;

        // Only clean up the redirection if current element is NOT
        // a nested eval expression, since this already cleans it.
        if !has_nested_eval_expr(&element.expr.expr) {
            // Clean up the redirection
            finish_redirection(builder, redirect_modes, out_reg)?;
        }

        // The next pipeline element takes input from this output
        in_reg = Some(out_reg);
    }
    Ok(())
}

fn has_nested_eval_expr(expr: &Expr) -> bool {
    is_subexpression(expr) || is_block_call(expr)
}

fn is_block_call(expr: &Expr) -> bool {
    match expr {
        Expr::Call(inner) => inner
            .arguments
            .iter()
            .any(|arg| matches!(arg.expr().map(|e| &e.expr), Some(Expr::Block(..)))),
        _ => false,
    }
}

fn is_subexpression(expr: &Expr) -> bool {
    match expr {
        Expr::FullCellPath(inner) => {
            matches!(&inner.head.expr, &Expr::Subexpression(..))
        }
        Expr::Subexpression(..) => true,
        _ => false,
    }
}
