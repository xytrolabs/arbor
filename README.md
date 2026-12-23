# Arbor

**A shell for structured data, built for daily use.** Arbor is a fork of
[Nushell](https://github.com/nushell/nushell) that keeps the structured-data
pipeline and language, and adds the things a shell you live in every day needs.

```sh
curl -fsSL https://xytro.site/arbor/install.sh | sh
```

Prebuilt for Linux (x86_64, aarch64, armv7 — static musl or glibc), macOS
(Apple Silicon and Intel) and Windows x86_64. No Rust toolchain needed; the
installer verifies a SHA-256 before installing.

```nushell
ls | where size > 10kb | sort-by size --reverse | first 5
```

## What Arbor adds

These are the differences you notice in the first ten minutes. Everything else
is Nushell 0.117.0, so the [Nushell Book](https://www.nushell.sh/book/) describes
the language.

- **`&&` and `||`** work, with bash's precedence and left-associativity:
  `git pull && cargo test`, `^false || print recovered`. Upstream rejects both
  with a parse error. See [docs/02-usage.md](docs/02-usage.md).
- **Every statement's output is shown** at the prompt and with `-c`, so
  `echo a; echo b` prints both. Scripts and nested blocks still evaluate to
  their last value, so `arbor script.nu | lines` keeps working.
- **Login shells load your environment.** `chsh -s …/arbor` gives you the
  `PATH` and exports from `/etc/profile` and `~/.profile`, exactly like bash or
  zsh. There is no `login.nu` to write, and a hanging profile cannot lock you
  out — the profile shell is killed after five seconds.
- **A prompt that tells you something**: user@host, directory, git branch and
  dirty state, exit code, command duration, battery, load and clock.
- **A standard library that is already loaded**, so `sysinfo`, `up`, `mkcd`,
  `mark`/`jump`, `timer`, `docs` and `tips` answer out of the box.
- **Sensible errors**: a close-enough suggestion for a misspelt command
  (`lst` → `ls`), "did you mean `$my_var`?" for undefined variables, and a
  help line on division by zero.
- **Ctrl+B moves a long-running command to the background** and hands the
  prompt back.
- **Indent scripting** and bash control-flow blocks, inherited and extended
  from the shell Arbor grew out of.

## Documentation

- [Getting started](docs/01-getting-started.md) — install, first session, login shell
- [Usage](docs/02-usage.md) — pipelines, chaining, job control, redirections
- [Scripting](docs/03-scripting.md)
- [Configuration](docs/04-configuration.md) — including what startup costs
- [Prompt](docs/05-prompt.md)
- [FAQ](docs/06-faq.md)

## Building

Rust **1.97.1** is required (pinned by `rust-toolchain.toml`).

```sh
cargo build --release
./target/release/arbor --version
```

The release profile optimises for size (`opt-level = "s"`, thin LTO,
`strip = true`), so a release build takes a few minutes even incrementally.

## Installing

From a checkout:

```sh
./install.sh                 # build + install to ~/.local/bin
./install.sh --no-build      # install an existing target/release/arbor
./install.sh --prefix /usr   # custom prefix (needs write access)
```

To build every distributable this machine can cross-compile, and to publish:

```sh
./scripts/make-dist.sh       # host + every arch with a toolchain, into dist/
./scripts/publish-dist.sh    # copy versioned files to the website, write latest.txt
```

Release binaries for all targets are built by
`.github/workflows/arbor-release.yml` (dispatch it, or push a `v*` tag).

## Using it as your login shell

```sh
echo "$HOME/.local/bin/arbor" | sudo tee -a /etc/shells
chsh -s "$HOME/.local/bin/arbor"
```

Arbor reads `/etc/profile` and `~/.profile` through the system `sh` and imports
the result, so your `PATH` and exports are there. Keep bash installed, and keep
`chsh -s /bin/bash` in mind as the way back. Details and packaging notes for
Arch, Debian and Fedora Silverblue are in
[docs/01-getting-started.md](docs/01-getting-started.md).

## Fork lineage and license

| | |
|---|---|
| Upstream | [nushell/nushell](https://github.com/nushell/nushell) |
| Forked from | `0.117.0` (commit `a481925`) |
| Arbor version | `1.0.2` |
| License | Apache-2.0 — see [LICENSE](LICENSE); upstream MIT in [LICENSE-NUSHELL](LICENSE-NUSHELL) |

Arbor is **not** an official Nushell release and is not endorsed by the Nushell
Project. The original copyright notice is preserved verbatim in
`LICENSE-NUSHELL` and applies to all inherited code. See [NOTICE](NOTICE) for
what Arbor owns and what is deliberately unchanged. The upstream README is kept
as [README.upstream.md](README.upstream.md).

## What changed under the name

1. **Binary** — `arbor` instead of `nu`.
2. **Crates** — every workspace crate is `arbor-*`, and errors are raised in the
   `arbor::` namespace.
3. **Configuration directories** — `arbor` instead of `nushell`:
   `~/.config/arbor/`, `~/.local/share/arbor/`, `~/.cache/arbor/`.
4. **Automatic migration** — if `~/.config/arbor` does not exist but a legacy
   `~/.config/nushell` (or `~/.config/waash`) directory does, Arbor uses the
   legacy directory so an existing setup keeps working. To migrate explicitly:

   ```sh
   mv ~/.config/nushell ~/.config/arbor
   ```

   Once `~/.config/arbor` exists it always takes precedence.

## Keeping up with upstream

```sh
git remote add upstream https://github.com/nushell/nushell
git fetch upstream --tags
git merge upstream/main
```

`&&`/`||` and statement output touch the lexer, the lite parser and the IR
codegen, so conflicts are likely there in addition to the path and
command-line modules. `NOTICE` lists the touch points.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

Arbor began as a fork of Nushell at 0.117.0. Code inherited from Nushell
remains under the MIT License, reproduced verbatim in
[LICENSE-NUSHELL](LICENSE-NUSHELL); MIT permits sublicensing, which is how the
combined work is distributed under Apache-2.0 while the inherited files keep
their original terms. Releases up to and including 1.0.2 were published under
MIT and remain available on those terms.
