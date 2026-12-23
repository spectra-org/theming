//! The theming config: theming.toml at the top level, or the `[theming]`
//! table of Spectra's config.toml (`spectra_servicekit::config`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{anyhow, bail};
use serde::Deserialize;

use crate::palette;
use crate::paths::{APP, Env};
use crate::targets::{self, Kind, Reload, Restore, Target};
use crate::web;
use crate::{dconf, icons, kvantum};

pub use spectra_servicekit::config::Source;

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Recolour other apps with Spectra's theme (the targets below).
    /// Default: on in theming.toml (its own file), off as `[theming]` in config.toml.
    pub enable: bool,
    #[serde(skip)]
    #[schemars(skip)]
    pub enable_set: bool,
    /// The data dirs the `icons` target finds the apps' templates in
    /// (`load_in`; empty: only the built-in browser icon).
    #[serde(skip)]
    #[schemars(skip)]
    pub icon_dirs: Vec<PathBuf>,
    /// The theme.json to follow. Default: Spectra's
    /// (`$XDG_STATE_HOME/spectra/theme.json`).
    pub theme: Option<PathBuf>,
    /// A directory with each target's file rendered with your own (Stylix)
    /// colours, written back by `off` and on a revert. The home-manager module
    /// builds it from Stylix's colours.
    pub fallback: Option<PathBuf>,
    /// Targets by name. Built-in: `kitty`, `btop`, `tmux`, `hyprland`,
    /// `vesktop`, `fish`, `nvim`, `starship`, `obsidian`, `gtk`, `zen`,
    /// `zen-web`, `vimium`, `icons`, `palette` (palette.yaml and palette.json, the
    /// base16 colours for other tools), `kvantum` (a Kvantum theme `Spectra`,
    /// for Qt apps at their start), `dconf` (only the ones listed and enabled run; `starship` needs
    /// `template`, your starship.toml with `palette = "spectra"`; `zen-web`
    /// needs `web`); any other name is your own and needs `template` and `file`.
    pub targets: BTreeMap<String, TargetConfig>,
    /// Web pages (the `zen-web` target): Catppuccin userstyles for the sites
    /// you pick, in Spectra's colours, live in Zen (instead of Stylus).
    pub web: crate::web::Web,
    /// The zen target's settings.
    pub zen: crate::zen::Zen,
    /// The obsidian target's vaults.
    pub obsidian: Obsidian,
    /// The vesktop target's folder.
    pub vesktop: Vesktop,
    /// The prism target's folder.
    pub prism: Prism,
    /// The kvantum target's folder (experimental).
    pub kvantum: crate::kvantum::Kvantum,
    /// The icons target: Spectra's app icons in the theme's colours.
    pub icons: crate::icons::Icons,
    /// The dconf target (experimental, off unless listed): light/dark and
    /// `icons.variants` in dconf, the prior values put back by `off`/`revert`.
    pub dconf: crate::dconf::Dconf,
    /// While the wallpaper picker previews a picture: `all` (default) recolours
    /// every app once the selection rests `preview_delay_ms` (GTK and Zen's
    /// web pages a little later), `fast` only the quick ones (GTK and web pages
    /// follow the pick), `none` no app (they all follow the pick).
    pub preview: Preview,
    /// How long the picker's selection rests before apps follow its preview,
    /// in ms. Default 300.
    #[schemars(range(min = 0, max = 5000))]
    pub preview_delay_ms: Option<u32>,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Preview {
    #[default]
    All,
    Fast,
    None,
}

/// `preview_delay_ms` when not set.
pub const PREVIEW_DELAY_MS: u32 = 300;

impl Config {
    pub fn preview_delay(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.preview_delay_ms.unwrap_or(PREVIEW_DELAY_MS).into())
    }

    /// The dconf keys and values for a theme mode while the dconf target is
    /// on; `None` while it is off (theming then puts back what it set).
    pub fn dconf_want(&self, mode: &str) -> Option<Vec<(String, String)>> {
        let on = self.enable && self.targets.get(dconf::TARGET).is_some_and(|t| t.enable);
        on.then(|| dconf::want(mode, self.icons.variants.as_ref()))
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Obsidian {
    /// Vault folders (absolute, or relative to your home) that get the
    /// snippet, a copy at `<vault>/.obsidian/snippets/spectra.css`, besides
    /// the ones `spectra-theming obsidian add` chose. Switch the `spectra`
    /// snippet on once per vault (Settings → Appearance → CSS snippets).
    pub vaults: Vec<PathBuf>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Vesktop {
    /// Vencord's themes folder, where the target's `spectra.theme.css` is
    /// copied (Vencord watches it). Default: `$XDG_CONFIG_HOME/vesktop/themes`;
    /// Discord with Vencord: `~/.config/Vencord/themes`.
    pub themes: Option<PathBuf>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Prism {
    /// Prism Launcher's themes folder, where the target's theme is copied as
    /// `Spectra/theme.json` (only while the folder exists). Default:
    /// `$XDG_DATA_HOME/PrismLauncher/themes`.
    pub themes: Option<PathBuf>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct TargetConfig {
    /// Render and reload this target.
    pub enable: bool,
    /// A template file (base16 and role tags, see the README); default: the
    /// built-in one.
    pub template: Option<PathBuf>,
    /// The file name inside `$XDG_STATE_HOME/spectra/theming/` (one
    /// directory deep at most). Default: the built-in one.
    pub file: Option<String>,
    /// A command run after each render (`{file}`: the rendered file).
    /// Default: the built-in reload; for your own targets none.
    pub reload: Option<Vec<String>>,
    /// `include` (the app reads it as an extra; missing means your colours)
    /// or `pointer` (the app's theme setting names it). Your own targets only.
    pub kind: Option<Kind>,
    /// This target's fallback file instead of `<fallback>/<file>`.
    pub fallback: Option<PathBuf>,
    /// `ansi` (terminal palette indices: what is already printed recolours
    /// with the terminal's live palette) or `truecolor` (hex). Default: `ansi`
    /// for the terminal targets that have it (`fish`, `tmux`, `starship`).
    pub colours: Option<Colours>,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Colours {
    Ansi,
    Truecolor,
}

impl Default for TargetConfig {
    fn default() -> Self {
        TargetConfig {
            enable: true,
            template: None,
            file: None,
            reload: None,
            kind: None,
            fallback: None,
            colours: None,
        }
    }
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        for (name, t) in &self.targets {
            if !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                || name.is_empty()
            {
                bail!("targets.{name}: a name is letters, digits, - and _");
            }
            if name == icons::TARGET
                || name == palette::TARGET
                || name == dconf::TARGET
                || name == kvantum::TARGET
            {
                if t.template.is_some()
                    || t.file.is_some()
                    || t.reload.is_some()
                    || t.kind.is_some()
                    || t.fallback.is_some()
                    || t.colours.is_some()
                {
                    if name == palette::TARGET || name == kvantum::TARGET {
                        bail!("targets.{name}: only enable; its files are fixed");
                    }
                    bail!("targets.{name}: only enable (its settings are the {name} table)");
                }
                continue;
            }
            let builtin = targets::builtin(name);
            if builtin.is_none() && (t.template.is_none() || t.file.is_none()) {
                bail!("targets.{name}: not built in, so it needs template and file");
            }
            if name == "starship" && t.template.is_none() {
                bail!(
                    "targets.starship: needs template (your starship.toml with palette = \"spectra\"; the built-in is only the palette)"
                );
            }
            if t.colours == Some(Colours::Ansi) && targets::ansi_template(name).is_none() {
                bail!("targets.{name}.colours: only fish, tmux and starship have an ansi version");
            }
            if builtin.is_some() && t.kind.is_some() {
                bail!("targets.{name}: kind is fixed for a built-in target");
            }
            if let Some(f) = &t.file
                && !targets::valid_file(f)
            {
                bail!(
                    "targets.{name}.file: {f:?} must be a plain name inside the theming directory"
                );
            }
            if t.reload.as_ref().is_some_and(|r| r.is_empty()) {
                bail!("targets.{name}.reload: an empty command");
            }
            if name == web::TARGET && t.enable {
                if t.template.is_some() {
                    bail!("targets.{name}: compiled from web.styles, it takes no template");
                }
                if self.web.userstyles.is_none() {
                    bail!(
                        "targets.{name}: needs web.userstyles (a catppuccin/userstyles checkout)"
                    );
                }
            }
        }
        if let Some(v) = &self.icons.variants {
            v.validate().map_err(|e| anyhow!(e))?;
            if !self.targets.get(dconf::TARGET).is_some_and(|t| t.enable) {
                bail!("icons.variants: needs the dconf target (apps = [ \"dconf\" ])");
            }
        }
        if self.preview_delay_ms.is_some_and(|d| d > 5000) {
            bail!("preview_delay_ms: 0 to 5000");
        }
        self.web.validate().map_err(|e| anyhow!(e))?;
        self.zen.validate().map_err(|e| anyhow!(e))?;
        Ok(())
    }

    /// The enabled targets, resolved (templates read from disk).
    pub fn targets(&self) -> anyhow::Result<Vec<Target>> {
        let mut out = Vec::new();
        for (name, c) in self.targets.iter().filter(|(_, c)| c.enable) {
            if name == icons::TARGET {
                out.extend(icons::targets(
                    self.icons.style,
                    &icons::discover(&self.icon_dirs),
                ));
                continue;
            }
            if name == palette::TARGET {
                out.extend(palette::targets());
                continue;
            }
            if name == dconf::TARGET {
                continue;
            }
            if name == kvantum::TARGET {
                out.extend(kvantum::targets().into_iter().map(|mut t| {
                    t.fallback = self.fallback.as_ref().map(|d| d.join(&t.file));
                    t
                }));
                continue;
            }
            let mut t = match targets::builtin(name) {
                Some(b) => b,
                None => Target {
                    name: name.clone(),
                    file: String::new(),
                    kind: c.kind.unwrap_or_default(),
                    restore: Restore::Reread,
                    template: String::new(),
                    reload: Reload::None,
                    revert_reload: None,
                    fallback: None,
                    web: None,
                },
            };
            if name == web::TARGET {
                t.web = self.web.spec();
            }
            if name == "zen" {
                t.template.push_str(&self.zen.light_frames_css());
            }
            if c.colours != Some(Colours::Truecolor)
                && let Some(a) = targets::ansi_template(name)
            {
                t.template = a.into();
            }
            if let Some(p) = &c.template {
                t.template = std::fs::read_to_string(p)
                    .map_err(|e| anyhow!("targets.{name}.template {}: {e}", p.display()))?;
            }
            if let Some(f) = &c.file {
                t.file = f.clone();
            }
            if let Some(r) = &c.reload {
                t.reload = Reload::Command(r.clone());
            }
            t.fallback = c
                .fallback
                .clone()
                .or_else(|| self.fallback.as_ref().map(|d| d.join(&t.file)));
            out.push(t);
        }
        Ok(out)
    }
}

impl spectra_servicekit::config::AppConfig for Config {
    fn set_enable_set(&mut self, set: bool) {
        self.enable_set = set;
    }

    fn validate(&self) -> anyhow::Result<()> {
        Config::validate(self)
    }
}

pub fn source(env: Env) -> Source {
    APP.config_source(env)
}

pub fn load(src: &Source) -> anyhow::Result<Config> {
    APP.load(src)
}

/// `load` with the XDG data dirs of `env`, where the `icons` target looks for
/// the installed apps' templates (at each pass, so a new app's icon follows).
pub fn load_in(env: Env, src: &Source) -> anyhow::Result<Config> {
    let mut c = load(src)?;
    c.icon_dirs = icons::data_dirs(env);
    Ok(c)
}

pub fn parse(text: &str) -> anyhow::Result<Config> {
    APP.parse_own(text)
}

#[cfg(test)]
mod tests;
