import os
from pathlib import Path
import subprocess
import sys
import tempfile

import pexpect


PROMPT = "U> "
UNKNOWN_COMMAND = "(?i)(unknown command|not found|no such file)"


def check_command(shell, line, output):
    shell.sendline(line)
    shell.expect(output)
    shell.expect_exact(PROMPT)


def check_retries(shell):
    check_command(shell, "gti statos --short", UNKNOWN_COMMAND)
    check_command(shell, "pwease", "→  git status --short")
    check_command(shell, "pwease", "did not fail")
    check_command(shell, "uwu --mode gentleman", "Saved mode")
    check_command(shell, "git statos", "not a git command")
    check_command(shell, "heavens", "On branch")
    check_command(shell, "gti add foo", UNKNOWN_COMMAND)
    shell.sendline("heavens")
    shell.expect_exact("[y/N]")
    check_command(shell, "n", "Cancelled")
    check_command(shell, "uwu --mode tsundere", "Saved mode")
    check_command(shell, "gti statos", UNKNOWN_COMMAND)
    check_command(shell, "pwease", "On branch")


def check_fish_editor(shell):
    shell.send("ecoh keep  these arguments")
    shell.send("\x18u")
    shell.expect_exact(PROMPT + "echo keep  these arguments")
    shell.sendline()
    shell.expect_exact("keep these arguments\r\n")
    shell.expect_exact(PROMPT)

    check_command(shell, "gti statos --short", UNKNOWN_COMMAND)
    shell.send("\x18u")
    shell.expect_exact(PROMPT + "git status --short")


for name in ("zsh", "bash", "fish"):
    with tempfile.TemporaryDirectory() as root:
        env = dict(
            os.environ, HOME=root, SHELL=f"/bin/{name}", TERM="dumb",
            LC_ALL="C.UTF-8", HISTFILE="/dev/null", PATH="/usr/bin:/bin",
            XDG_CONFIG_HOME=f"{root}/config home", XDG_DATA_HOME=f"{root}/data home",
        )
        for key in ("ZDOTDIR", "DISPLAY", "WAYLAND_DISPLAY", "UWU_MODE", "UWU_REVIEW"):
            env.pop(key, None)
        args = ["-i"]
        install_env = env
        if name == "fish":
            conf = Path(env["XDG_CONFIG_HOME"]) / "fish" / "conf.d"
            conf.mkdir(parents=True)
            existing = conf / "00-existing.fish"
            existing.write_text("function meep\n    echo Existing meep\nend\n")
            hook = conf / "radio-uwu.fish"
            # Test installation with PATH set, then start Fish without that PATH entry.
            install_env = dict(env, PATH=f"{root}/.local/bin:{env['PATH']}")
            args += ["-C", r"set -g fish_greeting; function fish_prompt; printf 'U> '; end; bind \cxu __radio_uwu_fix_line"]
        else:
            # System startup files can reset PS1 before the user startup file runs.
            (Path(root) / f".{name}rc").write_text(f"unset PROMPT_COMMAND\nPS1='{PROMPT}'\n")
            if name == "zsh":
                args += ["-d"]  # Skip distro-specific typo correction.

        subprocess.run(["sh", "Install.sh"], env=install_env, check=True, stdout=subprocess.DEVNULL)
        if name == "fish":
            subprocess.run(["sh", "Install.sh"], env=install_env, check=True, stdout=subprocess.DEVNULL)
            assert hook.read_text().count("# radio-uwu-retry-v1") == 1
        subprocess.run(["git", "init", "-q", root], check=True)
        with pexpect.spawn(name, args, env=env, cwd=root, encoding="utf8", timeout=12) as shell:
            shell.logfile_read = sys.stdout
            shell.expect_exact(PROMPT)
            check_retries(shell)
            if name == "fish":
                check_command(shell, "meep", "Existing meep")
                check_command(shell, "pwease extra", "Type the retry word by itself")
                check_fish_editor(shell)

        if name == "fish":
            subprocess.run(["sh", "Uninstall.sh"], env=env, check=True, stdout=subprocess.DEVNULL)
            assert not hook.exists()
            assert not (Path(root) / ".local/share/uwu-radio/retry.fish").exists()
            assert existing.is_file()
