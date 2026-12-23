# Arbor — FAQ

## What is Arbor?

Arbor is a fork of [Nushell](https://github.com/nushell/nushell), a shell where
pipelines carry structured data instead of text. It keeps Nushell's language and
commands, and adds features inherited from Waash (its predecessor): Indent
scripting, `Ctrl+B` backgrounding and bash control-flow blocks.

## How do I install it without Rust?

Use the website installer — it downloads a prebuilt binary and needs no
toolchain:

```sh
curl -fsSL https://xytro.site/arbor/install.sh | bash
```

Prebuilt binaries exist for Linux (x86_64, aarch64, armv7), macOS (Intel and
Apple Silicon) and Windows (x86_64). The Linux builds are static musl binaries,
so one download works across distributions. If no binary matches your platform,
the installer builds from source instead. See
[Getting Started](01-getting-started.md#installing).

## How do I change the startup banner or prompt?

The banner is a normal Nushell value — hide it in your config:

```nu
$env.config.show_banner = false
```

The tree glyph in the default prompt comes from `default_env.nu`. Set your own
prompt in `config.nu`:

```nu
$env.PROMPT_COMMAND = {|| $"($env.PWD)> " }
```

The glyph is omitted automatically when `use_ansi_coloring` is off, so piped
and plain-terminal output stay clean. See [The Prompt](05-prompt.md).

## Does `echo a; echo b` print both?

At the prompt and with `-c`, yes:

```nushell
echo a; echo b     # a
                   # b
1 + 1; 2 + 2       # 2
                   # 4
```

Every statement's output is shown as it runs, which is what makes a line of
setup or diagnostic commands readable. Upstream Nushell shows only the last
value; Arbor differs here on purpose.

Two places keep Nushell's model, because there a block's value *is* its last
expression:

- **Scripts.** `arbor script.nu` prints only the script's result, so
  `arbor script.nu | lines | length` still means what it looks like.
- **Nested blocks.** `if true { echo a; echo b }` shows only `b`.

A failing command still ends the current statement silently, as in Nushell.
`^false; print end` prints nothing. Put the risky part in a chain with `||`,
wrap it in `try`, or pipe it through `ignore`/`complete` to keep going.

## Why is `$ans` empty?

`$ans` holds the last result, but nothing is stored until you allow it, because
keeping every command's output in memory is not free. Set a budget:

```nushell
$env.config.max_last_result_size = 10mb   # or add it to config.nu
```

Then, after any line:

```nushell
7 + 7            # 14
$ans.last        # 14
$ans.command     # the line that produced it
```

The default is `0`, which stores nothing and makes `$ans` an empty record — that
is why `$ans.last` reports a missing column out of the box.

## Can I use `&&` and `||`?

Yes. Shell chaining works, driven by `$env.LAST_EXIT_CODE`:

```nushell
git pull && cargo test
^false || print "recovered"
```

Upstream Nushell rejects both operators with a parse error, so this is an Arbor
addition. See [Chaining with `&&` and `||`](02-usage.md#chaining-with--and-) for
the details, including the one place where a `&&`-only chain differs from bash.

## Is Arbor the same as Nushell?

The language is identical — every Nushell command and idiom works. Arbor differs
in packaging, naming and presentation:

| | Nushell | Arbor |
|---|---|---|
| Binary | `nu` | `arbor` |
| Config | `~/.config/nushell` | `~/.config/arbor` |
| Data | `~/.local/share/nushell` | `~/.local/share/arbor` |
| Cache | `~/.cache/nushell` | `~/.cache/arbor` |
| Prompt | path only | tree glyph + path |

See the `NOTICE` file in the repository for the full change list, the exact
upstream version and commit, and instructions for merging upstream.

## Does my existing config still work?

Yes. If `~/.config/arbor` does not exist, Arbor automatically uses
`~/.config/nushell` or `~/.config/waash` instead. Nothing breaks.

To take ownership explicitly:

```sh
mv ~/.config/waash ~/.config/arbor
# or
mv ~/.config/nushell ~/.config/arbor
```

Ask which one is in use:

```nushell
$nu.default-config-dir
```

## Where does Arbor store things?

| Item | Location |
|---|---|
| Config | `~/.config/arbor/config.nu`, `env.nu` |
| History | `~/.config/arbor/` (see `$env.config.history`) |
| Data | `~/.local/share/arbor/` |
| Cache | `~/.cache/arbor/` |
| Indent helpers | `~/.local/share/arbor/lib/arbor.ind` |
| Binary | `~/.local/bin/arbor` |

## `arbor: command not found`

The install directory is not on your `PATH`:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

Add that line to your shell's startup file to make it permanent.

## How do I find out why startup is slow?

```nushell
doctor
ARBOR_TIMING=1 arbor -l -c ''
```

`doctor` checks the environment — the binary `PATH` would start, whether the
login profiles are readable, whether `PATH` points at missing directories, and
where the config files are. `ARBOR_TIMING=1` prints one line per startup phase
with the time each took, so you can tell a slow profile from a slow config from
a cold page cache.

On a warm cache a login shell should take well under 100 ms. If
`wait for login profiles` dominates, the cost is in `/etc/profile.d` or your
`~/.profile` and every login shell on the machine pays it, bash included.

## `chsh` says arbor is not a valid shell

`chsh` checks `/etc/shells`. Add the binary to that file as root:

```sh
command -v arbor | sudo tee -a /etc/shells
chsh -s "$(command -v arbor)"
```

Arbor warns about this under `doctor` (`shell-registered`), so you can check
before running the command.

## My config changes have no effect

`arbor -c '...'` does **not** load config files — that matches upstream. Config
loads in the interactive shell, when running a script, and with an explicit
`--config <path>`.

Check for startup config errors: invalid options are reported rather than
silently ignored.

## `Ctrl+B` does nothing

Requirements:

1. You must be in the **interactive shell** on a real terminal (not `-c`, not
   piped input).
2. The command must have been running for **more than ~300 ms** — the shortcut
   is deliberately deferred so fast commands never touch terminal settings.
3. Your terminal must deliver control characters normally. Some terminal
   multiplexers intercept them; try a plain terminal to confirm.

Check the configured key:

```nushell
$env.config.arbor.bg_shortcut
```

If you set an unrecognised value, Arbor falls back to `Ctrl+B`.

Note that `Ctrl+Z` no longer suspends a foreground command while `Ctrl+B` is
active, because the terminal's suspend character is remapped.

## Which output ends up where after `Ctrl+B`?

The process keeps running and keeps its own output destination. If it was
writing to the terminal, it continues to do so. Arbor returns the prompt
immediately without waiting for it to finish.

## Indent script says "could not find the `indent` runtime"

Arbor needs the `indent` binary. Install Indent, or point Arbor at it:

```nushell
$env.config.arbor.indent_binary = "/path/to/indent"
```

or set `ARBOR_INDENT_BINARY` in the environment.

Check what Arbor will use:

```sh
arbor --no-config-file -c 'print $env.config.arbor.indent_binary'
```

## Why does my Indent script fail on `#` comments?

Indent comments must start with `#!`. A bare `#` is parsed as the start of a hex
colour and fails:

```
runtime_error
  Line 1: Invalid hex color ''. Hex colors need 3, 4, 6, or 8 hex digits.
```

Fix:

```
#! this is a comment
#! and so is this one, even inside a block
```

## Why does `say string (len s)` fail?

Indent cannot parse a bare function call inside another call's parentheses. Store
the result first:

```
var n = len s
say "len: " + (string n)
```

The same applies to `+` concatenation used directly as an argument — build the
string in a variable first.

## Why does `[1 2 3]` fail?

Indent list literals require commas:

```
var nums = [1, 2, 3]
```

## Can I use `else` in Indent?

No. Indent uses `or` for "else if" and `otherwise` for "else":

```
if x == 1
  say "one"
or x == 2
  say "two"
otherwise
  say "other"
```

A bare `else` is a syntax error.

## Bash blocks only work in the interactive shell

Bash block delegation is a REPL feature. For scripts use a `.sh` file:

```sh
arbor script.sh
```

`.sh` and `.bash` files are run by `bash`.

## Can I disable a feature I don't want?

```nushell
$env.config.arbor.bash_blocks = false
$env.config.arbor.indent_scripts = false
```

## How do I update Arbor?

Pull and rebuild:

```sh
cd arbor
git pull
./install.sh
```

If you forked from upstream, merge Nushell changes with:

```sh
git remote add upstream https://github.com/nushell/nushell
git fetch upstream --tags
git merge upstream/main
```

Conflicts are normally limited to `Cargo.toml`,
`crates/arbor-config/src/paths.rs`, `crates/arbor-config/src/resolve.rs`,
`src/command.rs`, the docs and the README.

## Where are the docs for the language itself?

Indent scripting and Arbor-specific behaviour are documented here. For the
shell language, use the upstream Nushell documentation — the language is
unchanged:

* [The Nushell Book](https://www.nushell.sh/book/)
* [Command reference](https://www.nushell.sh/commands/)

## Is Arbor an official Nushell project?

No. Arbor is an independent fork and is not endorsed by the Nushell Project.
Arbor is licensed under Apache-2.0 and preserves the original Nushell copyright
notice in full — see `LICENSE`, `LICENSE-NUSHELL` and `NOTICE`.
