# Make the binary available in both interactive shells and Fish scripts.
fish_add_path --path --append "$HOME/.local/bin"
status is-interactive; or return 0

function __radio_uwu_retry --argument-names code word
    if test (count $argv) -ne 2
        printf 'Type the retry word by itself.\n' >&2
        return 2
    end

    # Fish excludes the currently running command line from $history.
    printf '%s' "$history[1]" | command "$HOME/.local/bin/uwu" --retry "$word" "$code"
end

set -l word
for word in pwease heavens encore again relaunch refill meep
    if not type -q -- "$word"
        function $word --inherit-variable word
            __radio_uwu_retry $status "$word" $argv
        end
    end
end

# Bind this function to review a correction in the editor before running it.
function __radio_uwu_fix_line
    set -l line (commandline | string collect)
    if test -z "$line"
        set line "$history[1]"
    end

    set -l indent
    set -l first
    set -l gap
    set -l second
    set -l rest
    string match -qr -- '\A(?<indent>[ \t]*)(?<first>[a-zA-Z0-9-]+)(?:(?<gap>[ \t]+)(?<second>[a-zA-Z0-9-]+))?(?<rest>[ \t].*)?\z' "$line"
    or return 1

    set -l corrected (command "$HOME/.local/bin/uwu" --fix $first $second 2>/dev/null)
    or return 1
    if not string match -q '* *' -- "$corrected"
        set rest "$gap$second$rest"
    end

    set -l edited "$indent$corrected$rest"
    commandline --replace -- "$edited"
    commandline --cursor (string length -- "$edited")
    commandline -f repaint
end
