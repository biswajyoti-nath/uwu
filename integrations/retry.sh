# Load in interactive Bash or Zsh. Keep existing aliases, functions and commands.
case $- in *i*) ;; *) return 0 ;; esac
_radio_uwu_retry() {
    local code="$1" word="$2" line
    [ "$#" -eq 2 ] || { printf 'Type the retry word by itself.\n' >&2; return 2; }
    line=$(builtin fc -ln -1) || return 2
    printf '%s' "$line" | "$HOME/.local/bin/uwu" --retry "$word" "$code"
}
if ! command -v pwease >/dev/null 2>&1; then
    function pwease { _radio_uwu_retry "$?" pwease "$@"; }
fi
if ! command -v heavens >/dev/null 2>&1; then
    function heavens { _radio_uwu_retry "$?" heavens "$@"; }
fi
if ! command -v encore >/dev/null 2>&1; then
    function encore { _radio_uwu_retry "$?" encore "$@"; }
fi
if ! command -v again >/dev/null 2>&1; then
    function again { _radio_uwu_retry "$?" again "$@"; }
fi
if ! command -v relaunch >/dev/null 2>&1; then
    function relaunch { _radio_uwu_retry "$?" relaunch "$@"; }
fi
if ! command -v refill >/dev/null 2>&1; then
    function refill { _radio_uwu_retry "$?" refill "$@"; }
fi
if ! command -v meep >/dev/null 2>&1; then
    function meep { _radio_uwu_retry "$?" meep "$@"; }
fi
