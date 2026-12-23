//! The built-in targets: file, kind, template and reload of each.

use super::*;

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

pub fn builtin(name: &str) -> Option<Target> {
    let t = |file: &str, kind, restore, template: &str, reload, revert_reload| Target {
        name: name.into(),
        file: file.into(),
        kind,
        restore,
        template: template.into(),
        reload,
        revert_reload,
        fallback: None,
        web: None,
    };
    Some(match name {
        "kitty" => t(
            "kitty.conf",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/kitty.conf"),
            Reload::Signal {
                comm: strs(&["kitty", ".kitty-wrapped"]),
                signal: Signal::Usr1,
            },
            None,
        ),
        "btop" => t(
            "btop.theme",
            Kind::Pointer,
            Restore::Reread,
            include_str!("../templates/btop.theme"),
            Reload::Signal {
                comm: strs(&["btop", ".btop-wrapped"]),
                signal: Signal::Usr2,
            },
            None,
        ),
        "tmux" => t(
            "tmux.conf",
            Kind::Include,
            Restore::Apply,
            include_str!("../templates/tmux.conf"),
            Reload::Command(strs(&["tmux", "source-file", "-q", "{file}"])),
            None,
        ),
        "hyprland" => t(
            "hyprland.lua",
            Kind::Include,
            Restore::Apply,
            include_str!("../templates/hyprland.lua"),
            Reload::Command(strs(&["hyprctl", "eval", "dofile(\"{file}\")"])),
            Some(Reload::Command(strs(&["hyprctl", "reload", "config-only"]))),
        ),
        "vesktop" => t(
            "vesktop/spectra.theme.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/vesktop.css"),
            Reload::None,
            None,
        ),
        // The three below are read by a hook in the app (hooks),
        // which also undoes them when the file is gone: nothing to signal.
        "fish" => t(
            "fish.fish",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/fish.fish"),
            Reload::None,
            None,
        ),
        "nvim" => t(
            "nvim.lua",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/nvim.lua"),
            Reload::None,
            None,
        ),
        "starship" => t(
            "starship.toml",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/starship.toml"),
            Reload::None,
            None,
        ),
        "obsidian" => t(
            obsidian::FILE,
            Kind::Pointer,
            Restore::Reread,
            include_str!("../templates/obsidian.css"),
            Reload::None,
            None,
        ),
        "gtk" => t(
            "gtk.css",
            Kind::Pointer,
            Restore::Reread,
            include_str!("../templates/gtk.css"),
            Reload::None,
            None,
        ),
        "zen" => t(
            "zen.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/zen.css"),
            Reload::None,
            None,
        ),
        "vimium" => t(
            "vimium.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/vimium.css"),
            Reload::None,
            None,
        ),
        // Read by the Electron loader in the app (electron),
        // which follows the file and drops it when it is gone.
        "signal" => t(
            "signal.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/signal.css"),
            Reload::None,
            None,
        ),
        "element" => t(
            "element.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/element.css"),
            Reload::None,
            None,
        ),
        "teams" => t(
            "teams.css",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/teams.css"),
            Reload::None,
            None,
        ),
        "prism" => t(
            PRISM_FILE,
            Kind::Pointer,
            Restore::Reread,
            include_str!("../templates/prism.json"),
            Reload::None,
            None,
        ),
        // Read by the hook at the end of config.py (hooks), which
        // polls the file and puts your values back when it is gone.
        "qutebrowser" => t(
            "qutebrowser.py",
            Kind::Include,
            Restore::Reread,
            include_str!("../templates/qutebrowser.py"),
            Reload::None,
            None,
        ),
        // Its styles come from the config (`Config::targets`).
        crate::web::TARGET => t(
            crate::web::FILE,
            Kind::Include,
            Restore::Reread,
            "",
            Reload::None,
            None,
        ),
        _ => return None,
    })
}
