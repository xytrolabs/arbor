# Changelog

## 1.1.0 — 2026-12-23

### Added

- **`doctor`** — one command that checks what a shell silently depends on: the
  binary you are running against the one on `PATH`, whether `/etc/shells` will
  let `chsh` switch to it, readability of `/etc/profile` and `~/.profile`, where
  the config and env files live, and `PATH` entries that no longer exist. It
  only reads; every `warn` row carries the command that fixes it.
- **`ARBOR_TIMING=1`** — prints one line per startup phase, with timings, to
  stderr, ending with a `startup total` line. No logger configuration required,
  so it works when startup is too slow to configure one. `--log-level perf`
  still reports the same phases.

### Changed

- **Startup**: the standard library is now built while the login-profile shell is
  running, instead of after it. The two costs overlap rather than adding up.
  Median of 20 runs, x86_64 Linux:

  | | login shell | `arbor -c ''` |
  |---|---|---|
  | 1.0.2 | 48.5 ms | 11.2 ms |
  | 1.1.0 | 43.2 ms | 11.9 ms |

  `-c` runs do not read config files, so the plain path is unchanged; the
  0.7 ms difference is noise (best case 10.0 ms for both). The remaining login
  cost is the bundled default config's `use std *` (~19 ms), which every
  `use std <one module>` also pays because `std/mod.nu` imports all of them.

- **License**: Arbor as a whole is now Apache-2.0. Code inherited from Nushell
  keeps its MIT terms, reproduced verbatim in `LICENSE-NUSHELL`, which must
  travel with the binary. Releases up to and including 1.0.2 remain available
  under MIT; that grant cannot be withdrawn.
- Release archives and `make-dist` output now carry `LICENSE`,
  `LICENSE-NUSHELL` and `NOTICE`, and `install.sh` copies them next to the
  helper library.

## 1.0.2

- Every statement's output is shown at the prompt and with `-c`
  (`echo a; echo b` prints both lines). Scripts and nested blocks still evaluate
  to their last value.
- Documentation rewritten for the release flow, `$ans` opt-in and the FAQ.

## 1.0.1

- `&&` and `||` chaining with bash precedence and left-associativity, including
  recovery from a failing external command via `||`.
- Login shells source `/etc/profile` and `~/.profile` through the system `sh`,
  with a five-second cap and a process-group kill.
- Immutable, versioned release assets; `latest.txt` for version resolution.

## 1.0.0

- First Arbor release: Nushell 0.117.0 rebranded as `arbor`, with `arbor-*`
  crates, `arbor::` diagnostics, Arbor config/data/cache directories, a new
  banner and prompt, `Ctrl+B` backgrounding, multi-line bash blocks and Indent
  scripting.
