# Spectra theming: before each prompt, follow spectra-theming's fish
# colours and starship config; when they are gone, your own come back.
# Globals only (no universal variables), so nothing outlives the shell.
set -g __spectra_theming_starship_was $STARSHIP_CONFIG

# Used by fish.fish: sets a colour, keeping your value the first time.
function __spectra_theming_set
    set -l v $argv[1]
    if not contains -- $v $__spectra_theming_saved
        set -g __spectra_theming_saved $__spectra_theming_saved $v
        if set -q -g $v
            set -g __spectra_theming_was_$v $$v
        end
    end
    set -g $v $argv[2..]
end

function __spectra_theming_undo
    for v in $__spectra_theming_saved
        set -l was __spectra_theming_was_$v
        if set -q $was
            set -g $v $$was
            set -e -g $was
        else
            set -e -g $v
        end
    end
    set -e -g __spectra_theming_saved
end

function __spectra_theming --on-event fish_prompt
    set -l dir $HOME/.local/state
    set -q XDG_STATE_HOME[1]; and set dir $XDG_STATE_HOME
    set dir $dir/spectra/theming

    set -l text
    test -f $dir/fish.fish; and read -z text <$dir/fish.fish
    if test "$text" != "$__spectra_theming_fish"
        set -g __spectra_theming_fish $text
        if test -n "$text"
            source $dir/fish.fish
        else
            __spectra_theming_undo
        end
    end

    if test -f $dir/starship.toml
        set -gx STARSHIP_CONFIG $dir/starship.toml
    else if test "$STARSHIP_CONFIG" = $dir/starship.toml
        # Inherited from a themed shell (tmux keeps it): starship's default path.
        if test -n "$__spectra_theming_starship_was" -a "$__spectra_theming_starship_was" != $dir/starship.toml
            set -gx STARSHIP_CONFIG $__spectra_theming_starship_was
        else
            set -e STARSHIP_CONFIG
        end
    end
end
