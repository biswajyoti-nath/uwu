# Radio UwU

A tiny radio host for your terminal. Catch typos, celebrate passing tests and let a kitten guard your sudo prompt.

![Radio UwU reacting to failed and successful commands, switching to metal mode and showing Chibi's card](assets/demo.gif)

**Rust · Linux · Zero external crates · Offline**

## Try it in 20 seconds

On x86-64 Linux, extract the ZIP and open a terminal in the project folder. These examples run as your normal user.

```sh
./bin/uwu --cheer false
./bin/uwu --cheer true
UWU_MODE=metal ./bin/uwu --cheer true
```

The first example deliberately returns exit code 1. Prefer to build it yourself? Run `cargo run --offline -- --cheer true` with Rust 1.85 or newer.

## Ask nicely

After installing v1.3, open a fresh Fish, Zsh or Bash terminal. Try this in a Git repository.

```console
$ gti statos
fish: Unknown command: gti
$ pwease
  pwease  →  git status
On branch main
```

No prefix needed. Change hosts with `uwu --mode british` and use `heavens` after the next typo. Run `uwu --word` to see your current word.

| Host | Retry word |
| --- | --- |
| Catgirl (uwu) or tsundere | `pwease` |
| Gentleman (british) | `heavens` |
| Alastor | `encore` |
| Espresso | `refill` |
| Cosmos | `relaunch` |
| Metal | `again` |
| Tiny | `meep` |

Type the word alone immediately after a failure. It checks the previous exit status and reads one line from interactive shell history. Disabled, filtered or shared history can omit the failed line or supply an older one. Only use this with reliable history. The helper does not save a copy. Existing aliases and commands keep their names.

Simple queries such as `git status --short` run immediately. Other recognized corrections, including `git add` and `cargo build`, ask for confirmation. Run `set -gx UWU_REVIEW 1` in Fish or `export UWU_REVIEW=1` in Zsh or Bash to confirm every retry. Commands run as your user with their normal program behavior. The helper never adds sudo or evaluates shell code. Quoting, pipes, redirects, substitutions and ambiguous typos fall outside this shortcut. Use the optional editor shortcuts below for manual review.

## Suggest a fix without running it

```console
$ uwu --fix gti statsu
git status
$ uwu --fix cargo biuld
cargo build
```

A failed `uwu --cheer` command with a recognizable typo also prints a suggestion. Run `uwu --fix` alone to recall the latest hint. It saves only the corrected command prefix in `~/.config/uwu-radio/suggestion`. Set `UWU_NO_MEMORY=1` to disable new saves. The CLI uses a small offline vocabulary and skips ambiguous matches. It never executes corrections.

**Optional Zsh shortcut** • After installing, run `source ./integrations/uwu.zsh` from this directory. Press **Ctrl+X**, then **u**, on an empty prompt to edit your previous command, or use it on the line you're typing. For example, `gti statsu --short` becomes `git status --short`. Review the result and press Enter yourself. This handles simple command prefixes, without parsing aliases or complex shell syntax. For a permanent binding, source the file by its full path at the end of your .zshrc.

**Optional Fish shortcut** • After installing, run `bind \cxu __radio_uwu_fix_line` (or `bind -M insert \cxu __radio_uwu_fix_line` for Vi insert mode). Add it to `config.fish` to keep the binding. **Ctrl+X**, then **u**, edits a simple command prefix on the current line or, at an empty prompt, on the previous command. Press Enter yourself after reviewing it.

## Give your build a voice

```sh
uwu --mode espresso
uwu --cheer cargo test
```

The host checks the exit status and can suggest a corrected command prefix on failure. Your command keeps its stdin, stdout and stderr. The host writes its reaction to stderr, so you can still pipe stdout into other tools. Set `UWU_QUIET=1` to mute it. If a child ends on a signal, the returned code is 128 plus its signal number.

| Host | Your tests passed | Your tests failed |
| --- | --- | --- |
| catgirl | Paws up. You did it! | A bug! I shall sit on it. |
| espresso | Freshly brewed. No grounds for concern. | That shot ran bitter. Adjust the grind. |
| metal | THE CROWD GOES WILD. | Guitar string snapped. Tune up and go again. |
| cosmos | Payload safely in orbit. | Houston, we missed the orbit. |

Try `uwu --react 1` to preview a failure without running another command. Use `uwu --card` to show Chibi's rank, your palette and your focus minutes.

> [!WARNING]
> **A bare command like `uwu whoami` uses real sudo.** Use `uwu --cheer whoami` for a normal run with commentary. The menu, previews and toys never request elevation.

## First broadcast

1. Extract the whole ZIP. Keep the bin folder beside Install.sh.
2. Run Install.sh as your normal user. If your file manager opens a text editor, right-click the file and select Run as a Program, or open a terminal in the extracted folder and run `sh Install.sh`.
3. Open a new terminal and run `uwu --menu`. Press 1 to audition the voices. Press 2 and type alastor. Press 4 to see the password prompt without requesting any privileges. Press q to leave.

Skip installation entirely with `./bin/uwu --menu`. If extraction lost executable permissions, use `chmod +x bin/uwu` first. Setup restores executable permissions on the installed copy automatically.

## Two sides of the throne

**The lounge** runs as you. All toys start with two hyphens.

| Try | Result |
| --- | --- |
| `uwu --radio` | Hear from all eight hosts in text |
| `uwu --mode metal` | A little Guns N' Roses energy for the next boot |
| `uwu --theme caramel` | Warm accent for banners and greetings |
| `uwu --demo` | Preview the current voice |
| `uwu --pet play` | Earn a purr. Try pet, feed and nap too |
| `uwu --focus 25` | Start a foreground timer. Ctrl+C cancels it. Only finished sessions count |
| `uwu --say "Hello, world"` | Translate to kitten |
| `uwu --roll 20` | Roll a die with 2 to 10,000 sides |
| `uwu --quest` | Draw a tiny creative, science or coding challenge |
| `uwu --oracle` | Consult a deeply unqualified cosmic cat |
| `uwu --doctor` | Check paths, parent process and system sudo |
| `uwu --help` | See the full command list |

Voices include catgirl, alastor, tsundere, gentleman, espresso, cosmos, metal and tiny. Colors include caramel, rose, nebula, mint, ember and mono. Start with catgirl and caramel. Chibi earns new titles at 3, 10 and 25 purrs. Settings and counts live in ~/.config/uwu-radio. Set UWU_MODE or UWU_THEME for temporary overrides, NO_COLOR to disable color or UWU_QUIET to silence the sudo greeting. The die and random lines use clock-based picks for entertainment.

**Power mode** runs real system commands with sudo. Only use it for commands you trust and need to elevate. Example: `uwu whoami` normally prints root. A bare command such as `uwu play` requests elevation for an executable called play. Use `uwu --pet play` for Chibi.

The binary replaces its process with /usr/bin/sudo or /bin/sudo, passing a custom prompt, an option separator and the original arguments. It never reads your password. Sudo handles authentication, caching and policy. Your system may override the prompt. Use ordinary sudo for sudo-specific flags. The shell still handles quoting, pipelines and redirections. There is no automatic retry, network client, background service or command history reader.

## Shell setup and removal

The command is a standalone executable at ~/.local/bin/uwu. Any Linux shell that launches native programs can use that path. No plugin manager needed. Setup checks the parent process and SHELL and adds a marked retry helper line to detected Fish, Zsh and Bash startup files even when ~/.local/bin is already on PATH. Fish uses `conf.d/radio-uwu.fish` in its config directory and sets PATH when it loads. Other recognized shells get a marked PATH line when needed: Zsh uses .zshrc, Bash uses .bashrc, Nu uses config.nu, csh/tcsh use their rc files and basic login shells use .profile. A new login may be needed. File managers may expose only your login shell. Custom config paths, linked dotfiles or unfamiliar shells may need manual PATH setup. An old alias or function named uwu can shadow the binary. Remove that definition or call the full path.

Run `sh Uninstall.sh` from this folder to remove the installed binary and marked PATH and retry entries. Settings are retained, and backups in ~/.local/share/uwu-radio are retained. Setup never needs sudo. Keep the extracted folder for removal. The checksum detects accidental binary damage.

## Source and checks

The bundled binary targets x86_64-unknown-linux-musl. For a local Linux build with Rust 1.85+ use `cargo build --release --offline` and run `./target/release/uwu --demo`. No external crates. On other architectures use the native Cargo build directly. The bundled installer targets x86-64 only.

Run `python3 tests/interactive.py` with pexpect to test Fish, Zsh and Bash. Run `sh tests/check.sh` as a normal user with Bash, Zsh, Dash and GNU coreutils. It uses a temporary home. With rustc available it also builds a temporary test version pointing at a fake sudo to check quoting and exit codes without elevation.

## Pitch a guest host

What would a sleepy librarian say when your build fails? Send a voice, three greetings and two reactions. [Contribution guide](CONTRIBUTING.md)
