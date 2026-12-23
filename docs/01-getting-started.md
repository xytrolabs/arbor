# Arbor — Getting Started

Arbor is a **shell for structured data**: commands exchange typed values —
records, tables, lists — rather than lines of text, so `where`, `select`,
`sort-by` and `group-by` work on real fields instead of parsed strings.

Arbor is an independent project. It began as a rewrite of
[Nushell](https://github.com/nushell/nushell) 0.117.0 and keeps that project's
language and command set, because they are good and well understood. On top of
that it adds Indent scripting, `Ctrl+B` backgrounding and bash control-flow
blocks, and it owns its own versioning, crate names and error namespace.

If you already know Nushell, every command and idiom you use will work here.

## Using Arbor as your login shell

Arbor supports login shells (`-l` / `--login`). Switching with `chsh` works, but
**three things must be in place first** — and skipping the third one gives you a
shell with almost no commands.

### 1. Install it outside your dotfiles

`chsh` stores an absolute path, so the binary needs to exist permanently:

```sh
curl -fsSL https://xytro.site/arbor/install.sh | sh
command -v arbor      # expect ~/.local/bin/arbor
```

### 2. Register it

`chsh` refuses any shell not listed in `/etc/shells`:

```sh
echo "$HOME/.local/bin/arbor" | sudo tee -a /etc/shells
chsh -s "$HOME/.local/bin/arbor"
```

### 3. Nothing else — profiles are loaded for you

Arbor reads `/etc/profile` and `~/.profile` when it starts as a login shell,
just as bash and zsh do, and imports the environment they produce. You do not
need a `login.nu` for this, and you do not need to edit any dotfiles.

The profiles are POSIX shell scripts, and `/etc/profile` is a chain of
`if`/`case`/function definitions that Arbor's parser cannot run. So Arbor hands
them to the system's `sh`, imports the resulting environment, and only then
reads its own configuration — which is why `PATH`, `EDITOR`, `JAVA_HOME` and
anything else your profile exports are visible to both your commands and any
program you launch.

Three properties make this safe to rely on:

- **It cannot hang.** The profile shell gets five seconds, then it and
  everything it started are killed. A profile that blocks on a `read` or a
  network mount cannot lock you out of your account.
- **A missing or broken profile is not fatal.** Files are checked before being
  sourced; a broken `.profile` cannot stop Arbor from starting, because starting
  is the only way to fix it.
- **It only happens for login shells.** `-l`, `--login`, or being invoked as
  `-arbor` by `chsh`/`login(1)`. A normal `arbor` invocation inherits the
  environment it was given and touches nothing.

Verify it with the rehearsal command below.

If a login ever feels slow, ask Arbor where the time went:

```sh
ARBOR_LOGIN_TIMING=1 ~/.local/bin/arbor -l -c 'print "ready"'
```

It reports how long the profile shell took and how many variables it imported.
Typical values are 10–20 ms on a local disk; much more means a profile is doing
something expensive (a network mount, a version manager, a package-manager
hook), which is worth fixing in `~/.profile` rather than in Arbor.

### Trying it before committing

`chsh` only affects new login sessions, so you can rehearse safely. Simulate a
clean login, which is the situation a display manager creates:

```sh
env -i HOME="$HOME" PATH=/usr/bin:/bin TERM=xterm-256color \
    ~/.local/bin/arbor -l -c 'print ($env.PATH | str join ":")'
```

If that prints a full `PATH` (and `arbor -l -c 'which cargo'` finds your tools),
you are ready.

### What will not carry over

- Aliases and functions from `~/.bashrc` / `~/.zshrc`. Arbor reads its own
  `config.nu`; keep POSIX aliases as bash blocks or redefine them.
- POSIX shell syntax in scripts. Shebang your scripts (`#!/bin/bash`) and they
  keep working — Arbor only interprets what *you* type.
- Anything reading `$SHELL` sees the new value, which is the point, but confirm
  your terminal and editor configs cope.

### Recovery

Keep bash installed. If a login ever misbehaves, from another TTY or a live
session run:

```sh
chsh -s /bin/bash
```

or edit `/etc/passwd` directly. Nothing in your home directory is touched, so
switching back is always safe.

### Shipping Arbor as a distribution default

Nothing extra is required: install the binary, list it in `/etc/shells`, and
every user gets their profiles loaded. There is no per-user `login.nu` and no
`/etc/skel` entry to ship.

Per-family notes if you are packaging Arbor as the default shell:

| Family | Where the pieces go |
|---|---|
| **Arch / CachyOS** (`Breeze`) | `PKGBUILD` installs `/usr/bin/arbor`; list the path in the package's `shells` array so `/etc/shells` is updated. |
| **Debian** (`Core`) | `.deb` installs `/usr/bin/arbor`; append to `/etc/shells` in `postinst`. |
| **Fedora Silverblue** (`Evergreen`) | `/usr` is immutable, so Arbor belongs in the base image or an `rpm-ostree` layer — do not rely on writing `/usr/local/bin` at runtime. `/etc` is a writable overlay, so `/etc/shells` and `chsh` still work; `usermod -s` is the more scriptable route. |

Because profile handling lives in the binary, a distribution that upgrades Arbor
upgrades the login behaviour with it. Nothing has to be coordinated with user
home directories.

## What Arbor owns

Arbor is not a repackaged Nushell. It has its own identity end to end:

| | Nushell | Arbor |
|---|---|---|
| Version | `0.117.0` | `1.0.0` |
| Binary | `nu` | `arbor` |
| Crates | `nu-protocol`, `nu-engine`, … | `arbor-protocol`, `arbor-engine`, … |
| Error prefix | `Error: nu::parser::…` | `Error: arbor::parser::…` |
| Config directory | `~/.config/nushell` | `~/.config/arbor` |
| Data directory | `~/.local/share/nushell` | `~/.local/share/arbor` |
| Cache directory | `~/.cache/nushell` | `~/.cache/arbor` |
| Prompt | path only | glyph, user@host, git, load, clock |
| Extras | — | Indent scripts, `Ctrl+B`, bash blocks |

The `NOTICE` file records the exact upstream commit this work began from, and
the `LICENSE-NUSHELL` file (unchanged, MIT) preserves upstream's copyright.
Arbor's own license, in `LICENSE`, is Apache-2.0.

### What deliberately did *not* change

Some names are part of the language rather than the build, so they were left
alone — changing them would silently break scripts and plugins:

| Kept as-is | Why |
|---|---|
| `to nuon` / `from nuon` | `nuon` is a data format name, not a crate name |
| `nu-highlight`, `nu-check` | command names used in scripts |
| `@"nu-complete foo"` | argument-completer convention |
| Plugin protocol `NuPlugin` | wire protocol identifier shared with plugins |

## Installing

### Prebuilt binaries

Arbor ships ready-made binaries, so you do not need a Rust toolchain:

| Platform | Architectures | Format |
|---|---|---|
| Linux | x86_64, aarch64, armv7 | `tar.gz`, statically linked against musl |
| macOS | x86_64, Apple Silicon | `tar.gz` |
| Windows | x86_64 | `.zip` (inside WSL, use the Linux build) |

The Linux builds are **static musl** binaries — the same download runs on
Debian, Fedora, Arch, openSUSE and Alpine. No glibc version matching needed.

### From the website

```sh
curl -fsSL https://xytro.site/arbor/install.sh | bash
```

The installer detects your OS and architecture, downloads the matching archive,
**verifies its SHA-256**, and installs the binary. If no prebuilt binary matches
your platform, it falls back to building from source automatically.

### From a source checkout

Rust **1.97.1** is required (pinned by `rust-toolchain.toml`).

```sh
git clone <your-arbor-repo-url>
cd arbor
./install.sh
```

### Installer options

| Option | Effect |
|---|---|
| *(none)* | Download a prebuilt binary; build from source if none matches |
| `--pin VERSION` | Install a specific release, e.g. `--pin v1.0.0` |
| `--from-source` | Skip the download and build with cargo |
| `--binary` | Require a prebuilt binary; never build from source |
| `--no-build` | Install an existing `./target/release/arbor` |
| `--prefix DIR` | Install to `DIR/bin` instead of `~/.local` |
| `--dry-run` | Print the plan without changing anything |
| `--version` | Print the Arbor version and exit |

Environment overrides: `ARBOR_PREFIX`, `ARBOR_VERSION`, `ARBOR_BASE_URL`
(point this at a mirror to install from somewhere other than GitHub).

The installer replaces the binary atomically (copy to a temporary name, then
`mv`), so it is safe to run while Arbor is open.

### Binary size and smaller builds

A release build is stripped (`strip = true`), which brings `linux-x86_64` to
about **58 MB**. Without the strip, the same build is about **90 MB**, because
`strip = "debuginfo"` still leaves the symbol table in place. Stripping does not
change behaviour and is marginally faster to start; the only cost is that a
backtrace shows addresses rather than function names. Use
`cargo build --profile profiling`, a debug build, or the `RUST_BACKTRACE`
workflow when you need readable traces.

If you want a shell and nothing else, the `minimal` feature preset drops the
developer and AI subsystems (`lsp`, `mcp`, `dap`, `sqlite`) for about **48 MB**:

```sh
cargo build --release --no-default-features --features minimal
```

That is 7 MB smaller than the default build with **no difference in startup
time** — the trade is purely in binary size and in the commands that are
compiled out. The default build keeps every command available, which is what
the prebuilt releases ship.

### Verifying

```sh
arbor --version
# arbor 1.0.0
```

## Your first commands

Everything is data. Pipelines pass structured values, not text:

```nushell
1..5 | each {|n| $n * $n } | math sum        # 55
ls | where size > 10kb | sort-by size --reverse | first 5
open package.json | get dependencies | columns
```

Bare words are commands. To run something from `PATH`, prefix it with `^` or
let Arbor find it when no internal command matches:

```nushell
^cargo build --release
git status
```

## Where Arbor keeps things

Arbor resolves its directories in this order:

1. CLI flags (`--config-home`, `--config`, `--env-config`)
2. `XDG_CONFIG_HOME` / `XDG_DATA_HOME` / `XDG_CACHE_HOME`
3. Platform defaults (`~/.config`, `~/.local/share`, `~/.cache`)

You can always ask:

```nushell
$nu.default-config-dir
$nu.config-path
$nu.env-path
$nu.data-dir
$nu.cache-dir
```

### Migrating from Nushell or Waash automatically

If `~/.config/arbor` does **not** exist, but `~/.config/nushell` or
`~/.config/waash` does, Arbor uses the legacy directory as-is. Your existing
configuration keeps working with no action required.

Once `~/.config/arbor` exists it always takes precedence. So migrating is just:

```sh
mv ~/.config/nushell ~/.config/arbor
```

The same fallback applies to the data and cache directories and to the Indent
helper library.

## Config files

Arbor reads two files from the config directory:

| File | Purpose |
|---|---|
| `env.nu` | Environment variables, evaluated first |
| `config.nu` | `$env.config` settings and custom commands |

Create them with `arbor --config` editing helpers, or by hand.

> **Note:** `arbor -c '...'` does **not** load your config files (this matches
> upstream Nushell). Only the interactive shell, a script run, and an explicit
> `--config <path>` load them.

### The `arbor` config table

Arbor-specific settings live under `$env.config.arbor`:

```nushell
$env.config.arbor = {
  bg_shortcut: "Ctrl+B"   # key that backgrounds a running command
  indent_scripts: true    # run .ind / .arbor / .waash with the Indent runtime
  indent_binary: ""       # explicit path to `indent` ("" = search PATH)
  bash_blocks: true       # delegate bash control-flow blocks to bash
}
```

| Key | Type | Default | Purpose |
|---|---|---|---|
| `bg_shortcut` | string | `"Ctrl+B"` | Move the running foreground command to the background |
| `indent_scripts` | bool | `true` | Route `.ind`/`.arbor`/`.waash` to the Indent runtime |
| `indent_binary` | string | `""` | Path to `indent`; empty means search `PATH` |
| `bash_blocks` | bool | `true` | Collect bash `if`/`for`/`while`/`case` blocks |

An unrecognised `bg_shortcut` falls back to `Ctrl+B` rather than disabling the
feature.

## Running scripts

```sh
arbor script.nu          # Nu script
arbor build.ind          # Indent script (via the Indent runtime)
arbor setup.sh           # bash script (via bash)
```

`.ind`, `.arbor` and `.waash` files go to the Indent runtime; `.sh`/`.bash` go to
bash; everything else is parsed by Arbor itself.

## Next steps

* **02 — Usage** — interactive shell basics, jobs, `Ctrl+B`, bash blocks
* **03 — Scripting** — writing Indent scripts with the Arbor helpers
* **04 — Configuration** — the full config reference
* **05 — Prompt** — prompt customisation
* **06 — FAQ** — troubleshooting and common questions
