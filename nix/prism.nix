# Prism Launcher with live custom themes: the current theme is read again when its folder changes.
pkg:
pkg.override (old: {
    prismlauncher-unwrapped = old.prismlauncher-unwrapped.overrideAttrs (o: {
        patches = (o.patches or []) ++ [../prism/live-themes.patch];
    });
})
