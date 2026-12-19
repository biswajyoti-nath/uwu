# Opt in by sourcing this file from .zshrc. Ctrl-X U edits, never accepts.
_radio_uwu_fix_line() {
  emulate -L zsh
  setopt extendedglob
  local line="$BUFFER" prefix corrected
  [[ -n $line ]] || line=$(builtin fc -ln -1) || return 1
  line="${line##[[:space:]]#}"
  local pattern='^([a-zA-Z0-9-]+)([[:blank:]]+([a-zA-Z0-9-]+))?([[:space:]].*|$)'
  [[ "$line" =~ $pattern ]] || { zle -M 'No simple command prefix'; return 1; }
  local first="$match[1]" second="$match[3]" rest="$match[4]" space="$match[2]"
  if [[ -n $second ]]; then
    corrected=$(command uwu --fix "$first" "$second" 2>/dev/null) || { zle -M 'No clear correction'; return 1; }
    [[ "$corrected" == *' '* ]] || rest="$space$rest"
  else
    corrected=$(command uwu --fix "$first" 2>/dev/null) || { zle -M 'No clear correction'; return 1; }
  fi
  BUFFER="$corrected$rest"
  CURSOR=${#BUFFER}
  zle -M 'Review the suggested line before pressing Enter'
}
zle -N _radio_uwu_fix_line
bindkey '^Xu' _radio_uwu_fix_line
