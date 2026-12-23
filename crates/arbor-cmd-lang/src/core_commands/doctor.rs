//! `doctor` — report on the parts of the environment a shell depends on.
//!
//! Every check here answers a question that turns into a bug report when it is
//! wrong: is the binary I am running the one on `PATH`, will `chsh` accept it,
//! are the login profiles readable, is my `PATH` full of dead directories.
//! Nothing is changed; the command only reads state and prints a table.

use arbor_engine::command_prelude::*;

/// The state a single check can be in.
///
/// Kept as words rather than a nested type so that the output renders the same
/// way in a terminal, a pipe and a notebook.
const OK: &str = "ok";
const WARN: &str = "warn";
const INFO: &str = "info";

#[derive(Clone)]
pub struct Doctor;

impl Command for Doctor {
    fn name(&self) -> &str {
        "doctor"
    }

    fn description(&self) -> &str {
        "Check the environment a shell needs: PATH, profiles, config, shell registration."
    }

    fn extra_description(&self) -> &str {
        "Reads only. Each row is a check, a status (`ok`, `warn`, `info`) and the \
         value that was found. `warn` rows come with the command that fixes them."
    }

    fn signature(&self) -> Signature {
        Signature::build("doctor")
            .category(Category::Core)
            .input_output_types(vec![(Type::Nothing, Type::Any)])
            .allow_variants_without_examples(true)
    }

    fn search_terms(&self) -> Vec<&str> {
        vec!["diagnose", "troubleshoot", "health", "environment"]
    }

    fn run(
        &self,
        engine_state: &EngineState,
        _stack: &mut Stack,
        call: &Call,
        _input: PipelineData,
    ) -> Result<PipelineData, ShellError> {
        let span = call.head;
        let mut rows = Vec::new();

        // The binary itself, and whether the one on PATH is that same file.
        let exe = std::env::current_exe().ok();
        rows.push(row(
            "version",
            INFO,
            format!(
                "{} ({}-{})",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::ARCH,
                std::env::consts::OS
            ),
            span,
        ));

        if let Some(exe) = &exe {
            let on_path = which_first("arbor");
            match on_path {
                Some(found) if same_file(&found, exe) => rows.push(row(
                    "binary",
                    OK,
                    exe.display().to_string(),
                    span,
                )),
                Some(found) => rows.push(row(
                    "binary",
                    WARN,
                    format!(
                        "running {}, but `arbor` on PATH is {}",
                        exe.display(),
                        found.display()
                    ),
                    span,
                )),
                None => rows.push(row(
                    "binary",
                    WARN,
                    format!(
                        "{} is not on PATH; add {} to PATH",
                        exe.display(),
                        exe.parent().unwrap_or(exe.as_path()).display()
                    ),
                    span,
                )),
            }
        }

        rows.push(row(
            "login-shell",
            INFO,
            if engine_state.is_login {
                "yes (profiles were imported)".to_string()
            } else {
                "no (started without -l)".to_string()
            },
            span,
        ));

        #[cfg(unix)]
        if let Some(exe) = &exe {
            rows.push(shells_check(exe, span));
        }

        #[cfg(unix)]
        {
            let home = &engine_state.config_dirs.home_dir;
            for profile in ["/etc/profile".to_string(), format!("{}/.profile", home.display())] {
                let path = std::path::Path::new(&profile);
                if path.exists() {
                    rows.push(row("profile", OK, profile, span));
                } else {
                    rows.push(row(
                        "profile",
                        INFO,
                        format!("{profile} (not present)"),
                        span,
                    ));
                }
            }
        }

        // Config and env files: the two files a startup failure usually hides in.
        for (label, path) in [
            ("config", engine_state.config_dirs.config_file.as_path()),
            ("env", engine_state.config_dirs.env_file.as_path()),
        ] {
            if path.exists() {
                rows.push(row(label, OK, path.display().to_string(), span));
            } else if engine_state.config_dirs.config_home.exists() {
                rows.push(row(
                    label,
                    WARN,
                    format!(
                        "{} is missing; `{}` writes it",
                        path.display(),
                        if label == "env" {
                            "config env"
                        } else {
                            "config nu"
                        }
                    ),
                    span,
                ));
            } else {
                rows.push(row(
                    label,
                    INFO,
                    format!("no config directory yet ({})", path.display()),
                    span,
                ));
            }
        }

        // PATH: report the shape, and the first few directories that do not exist.
        if let Some(paths) = path_entries(engine_state) {
            let missing: Vec<&String> = paths.iter().filter(|p| !p.is_empty() && !std::path::Path::new(p).is_dir()).collect();
            if missing.is_empty() {
                rows.push(row(
                    "path",
                    OK,
                    format!("{} entries, all present", paths.len()),
                    span,
                ));
            } else {
                let sample = missing
                    .iter()
                    .take(3)
                    .map(|p| p.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                rows.push(row(
                    "path",
                    WARN,
                    format!(
                        "{} of {} entries do not exist: {}{}",
                        missing.len(),
                        paths.len(),
                        sample,
                        if missing.len() > 3 { ", ..." } else { "" }
                    ),
                    span,
                ));
            }
        }

        let term = std::env::var("TERM").unwrap_or_else(|_| "unset".to_string());
        rows.push(row(
            "terminal",
            INFO,
            format!(
                "TERM={term}, {}",
                if engine_state.is_interactive {
                    "interactive"
                } else {
                    "not interactive"
                }
            ),
            span,
        ));

        rows.push(row(
            "startup",
            INFO,
            "ARBOR_TIMING=1 arbor -c '' prints per-phase startup timings".to_string(),
            span,
        ));

        Ok(Value::list(rows, span).into_pipeline_data())
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                description: "Show only the checks that need attention.",
                example: "doctor | where status == 'warn'",
                result: None,
            },
            Example {
                description: "Check whether the running binary is the one PATH would start.",
                example: "doctor | where check == 'binary' | get detail",
                result: None,
            },
        ]
    }
}

fn row(check: &str, status: &str, detail: String, span: Span) -> Value {
    Value::record(
        record! {
            "check" => Value::string(check, span),
            "status" => Value::string(status, span),
            "detail" => Value::string(detail, span),
        },
        span,
    )
}

/// `$env.PATH` as a plain list of strings, whichever shape it is in.
fn path_entries(engine_state: &EngineState) -> Option<Vec<String>> {
    let value = engine_state.get_env_var("PATH")?;
    Some(match value {
        Value::List { vals, .. } => vals
            .iter()
            .filter_map(|v| v.as_str().ok().map(str::to_string))
            .collect(),
        Value::String { val, .. } => {
            let separator = if cfg!(windows) { ';' } else { ':' };
            val.split(separator).map(str::to_string).collect()
        }
        _ => return None,
    })
}

/// The first `name` on `PATH`, the same lookup a shell does before it forks.
fn which_first(name: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

/// Compare two paths by identity, so a symlinked `~/.local/bin/arbor` and the
/// real binary are not reported as different.
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Is this binary an entry in `/etc/shells`, and so acceptable to `chsh`?
#[cfg(unix)]
fn shells_check(exe: &std::path::Path, span: Span) -> Value {
    let shells = std::fs::read_to_string("/etc/shells").unwrap_or_default();
    let listed = shells
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .any(|line| same_file(std::path::Path::new(line), exe));

    if listed {
        row("shell-registered", OK, "/etc/shells lists this binary".to_string(), span)
    } else {
        row(
            "shell-registered",
            WARN,
            format!(
                "not in /etc/shells; run `chsh -s {}` (and add the path to /etc/shells as root)",
                exe.display()
            ),
            span,
        )
    }
}
