#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# Keep rustup connected to the real toolchain while testing a disposable HOME.
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME="$tmp/test home" SHELL=/bin/zsh
unset UWU_NO_MEMORY DISPLAY WAYLAND_DISPLAY ZDOTDIR XDG_CONFIG_HOME UWU_MODE UWU_THEME
mkdir "$HOME"
echo '# original' > "$HOME/.zshrc"
cp "$HOME/.zshrc" "$tmp/orig"
sh Install.sh
sh Install.sh
test "$(grep -c radio-uwu-path "$HOME/.zshrc")" = 1
zsh -f -c '. ~/.zshrc; uwu --version'
export PATH="$HOME/.local/bin:$PATH"
for shell in zsh bash dash sh; do "$shell" -c 'uwu --version' | grep 1.3; done
for mode in catgirl tsundere gentleman espresso cosmos metal tiny alastor; do
    uwu --mode "$mode"
    uwu --demo 2>&1 | grep "$mode"
done
test "$(uwu --word)" = encore
uwu --mode uwu
test "$(uwu --word)" = pwease
uwu --mode british
test "$(uwu --word)" = heavens
uwu --mode alastor
uwu --theme rose
uwu --radio
uwu --pet play
uwu --pet feed
uwu --pet pet | grep 'Kernel kitten'
uwu --say 'hello world' | grep 'hewwo wowwd'
uwu --roll 6
uwu --quest
uwu --oracle
uwu --doctor
test "$(uwu --fix gti statsu)" = "git status"
code=0
uwu --cheer gti statsu private-value 2>"$tmp/hint" || code=$?
test "$code" = 127
grep 'Did you mean: git status' "$tmp/hint"
test "$(uwu --fix)" = "git status"
test "$(cat "$HOME/.config/uwu-radio/suggestion")" = "git status"
zsh -f -c 'source integrations/uwu.zsh; zle(){ :; }; BUFFER="gti statsu --short"; _radio_uwu_fix_line; [[ "$BUFFER" == "git status --short" ]]'
uwu --card | grep '7 to rank up'
uwu --react 0 2>&1 | grep 'exit 0'
uwu --react 2 2>&1 | grep 'exit 2'
code=0
uwu --cheer sh -c 'printf "%s" "$1"; exit 37' test 'a b' > "$tmp/out" 2>"$tmp/err" || code=$?
test "$code" -eq 37
test "$(cat "$tmp/out")" = 'a b'
grep 'exit 37' "$tmp/err"
UWU_QUIET=1 uwu --cheer true 2>"$tmp/quiet"
test ! -s "$tmp/quiet"
for bad in '--mode wrong' '--theme null' '--roll 0' '--focus 0' '--oops'; do
    if uwu $bad; then exit 1; fi
done
sh Uninstall.sh
cmp "$tmp/orig" "$HOME/.zshrc"
test ! -e "$HOME/.local/bin/uwu"
echo unrelated > "$HOME/.local/bin/uwu"
if sh Install.sh; then exit 1; fi
grep unrelated "$HOME/.local/bin/uwu"
if command -v rustc >/dev/null; then
    cp src/fix.rs src/retry.rs "$tmp/"
    rustc --edition 2021 --test src/main.rs -o "$tmp/unit"
    "$tmp/unit"
    # Substitute the system path in a temporary test build only.
    sed 's@"/usr/bin/sudo", "/bin/sudo"@"./mock-sudo"@' src/main.rs > "$tmp/test.rs"
    rustc --edition 2021 "$tmp/test.rs" -o "$tmp/check"
    cd "$tmp"
    cat > mock-sudo <<'MOCK'
#!/bin/sh
[ "$#" = 7 ] && [ "$1" = -p ] && [ "$3" = -- ] && [ "$4" = printf ] && [ "$5" = 'a b' ] && [ "$6" = '$(false)' ] && [ "$7" = '' ] || exit 1
exit 42
MOCK
    chmod +x mock-sudo
    code=0
    ./check printf 'a b' '$(false)' '' || code=$?
    test "$code" = 42
    echo 'Mock sudo argument and exit status tests passed'
fi
echo PASS
