#!/bin/sh
# Radio UwU • per-user Linux setup. No network, package manager or sudo.
set -eu
umask 077
cd -P "$(dirname "$0")"
notify(){
    printf '%s\n' "$1"
    if ! test -t 1 && [ -n "$DISPLAY$WAYLAND_DISPLAY" ]; then
        if command -v zenity >/dev/null; then zenity --info --no-markup --title='Radio UwU' --text="$1" || :
        elif command -v kdialog >/dev/null; then kdialog --msgbox "$1" || :
        elif command -v notify-send >/dev/null; then notify-send "Radio UwU" "$1" || :
        fi
    fi
}
: "${DISPLAY:=}" "${WAYLAND_DISPLAY:=}"
[ "$(id -u)" != 0 ] || { notify 'Run this as your regular user, without sudo.'; exit 1; }
dir="$HOME/.local/bin"
exe="$dir/uwu"
state="$HOME/.local/share/uwu-radio"
tag='# radio-uwu-path-v1'
trap 'notify "Setup interrupted. Run sh Install.sh in a terminal for details."' EXIT
fail(){ trap - EXIT; notify "$1"; exit 1; }
owned(){
    [ -f "$state/hash" ] && [ -f "$exe" ] && [ ! -L "$exe" ] && [ "$(sha256sum < "$exe" | cut -d' ' -f1)" = "$(cat "$state/hash")" ]
}
if [ "$#" -gt 0 ]; then
    [ "$1" = '--remove' ] || fail 'Usage: sh Install.sh [--remove]'
    if [ -e "$exe" ] || [ -L "$exe" ]; then
        owned || fail "Refusing to delete an unrecognized $exe"
        rm "$exe"
    fi
    for entry in "$state"/rc-????????????????; do
        [ -f "$entry" ] || continue
        rc=$(cat "$entry")
        if [ -f "$rc" ] && [ ! -L "$rc" ] && grep -Eq "radio-uwu-(path|retry)-v1" "$rc"; then
            sed -i '/# radio-uwu-path-v1$/d; /# radio-uwu-retry-v1$/d' "$rc"
            if [ ! -s "$rc" ] && [ -e "$entry.new" ]; then rm "$rc"; fi
        fi
    done
    rm -f "$state/hash" "$state/retry.sh" "$state/retry.fish"
    trap - EXIT
    notify 'Radio UwU removed. Your settings, Chibi and shell backups were kept.'
    exit
fi
[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || fail 'Bundled binary needs x86-64 Linux. See README.md to build from Rust.'
sha256sum -c SHA256SUMS || fail 'Checksum failed. Extract the complete ZIP first.'
if [ -e "$exe" ] || [ -L "$exe" ]; then owned || fail "An unrelated $exe exists. Nothing overwritten."; fi
mkdir -p "$state" "$dir"
tmp=$(mktemp "$dir/.uwu.XXXXXX")
cp bin/uwu "$tmp"
chmod 755 "$tmp"
"$tmp" --version
mv -f "$tmp" "$exe"
sha256sum < "$exe" | cut -d' ' -f1 > "$state/hash"
parent=$(cat "/proc/$PPID/comm" 2>/dev/null || :)
login=$(basename "${SHELL:-unknown}")
detected="$parent / $login"
case "$parent:$login" in sh:unknown|dash:unknown) : ;; sh:*|dash:*) parent=launcher ;; esac
note="Open a new terminal and try uwu --menu"
add_path(){
    rc=$1
    line=$2
    if [ -L "$rc" ] || { [ -e "$rc" ] && [ ! -f "$rc" ]; }; then
        note="Skipped linked or special config. Launch with $exe --demo"; return
    fi
    if [ -f "$rc" ] && grep -Fq "$tag" "$rc"; then return; fi
    mkdir -p "$(dirname "$rc")"
    entry="$state/rc-$(printf %s "$rc" | sha256sum | cut -c1-16)"
    printf '%s\n' "$rc" > "$entry"
    if [ -f "$rc" ]; then
        cp -p "$rc" "$state/backup-$(date +%s%N)-$(basename "$rc")"
        if [ -s "$rc" ] && [ -n "$(tail -c1 "$rc")" ]; then printf '\n' >> "$rc"; fi
    else touch "$entry.new"; fi
    printf '%s %s\n' "$line" "$tag" >> "$rc"
    printf 'Updated to %s\n' "$rc"
}
case ":$PATH:" in
    *":$dir:"*) : ;;
    *)
    posix='case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) export PATH="$PATH:$HOME/.local/bin" ;; esac'
    known=no
    for shell in "$parent" "$login"; do
        case "$shell" in
        zsh) add_path "${ZDOTDIR:-$HOME}/.zshrc" "$posix";;
        bash) add_path "$HOME/.bashrc" "$posix";;
        fish) : ;; # The Fish hook below also sets PATH.
        nu) add_path "${XDG_CONFIG_HOME:-$HOME/.config}/nushell/config.nu" 'if ($env.HOME | path join ".local" "bin") not-in $env.PATH { $env.PATH = ($env.PATH | append ($env.HOME | path join ".local" "bin")) }';;
        tcsh|csh) add_path "$HOME/.$shell"rc 'set path = ( $path "$HOME/.local/bin" )';;
        sh|dash|ksh|ksh93|ash) add_path "$HOME/.profile" "$posix"; note="Log out and back in or use $exe --demo";;
        *) continue;;
        esac
        known=yes
    done
    if [ "$known" = no ]; then note="Add $dir to PATH or use $exe --demo"; fi;;
esac
install -m 600 integrations/retry.sh "$state/retry.sh"
install -m 600 integrations/retry.fish "$state/retry.fish"
tag='# radio-uwu-retry-v1'
hook='[ ! -r "$HOME/.local/share/uwu-radio/retry.sh" ] || . "$HOME/.local/share/uwu-radio/retry.sh"'
for shell in "$parent" "$login"; do
    case "$shell" in
        zsh) add_path "${ZDOTDIR:-$HOME}/.zshrc" "$hook";;
        bash) add_path "$HOME/.bashrc" "$hook";;
        fish) add_path "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/radio-uwu.fish" 'test ! -r "$HOME/.local/share/uwu-radio/retry.fish"; or source "$HOME/.local/share/uwu-radio/retry.fish"';;
    esac
done
trap - EXIT
notify "Radio UwU installed • $detected
$note
Direct launch: $exe --demo"
