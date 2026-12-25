//! A config checked and its targets resolved against the built-in ones.

use super::*;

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
                || name == cursor::TARGET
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
        self.cursor.validate().map_err(|e| anyhow!(e))?;
        if self.targets.get(cursor::TARGET).is_some_and(|t| t.enable)
            && self.cursor.source.is_none()
        {
            bail!("targets.cursor: needs cursor.source (a cursor theme with cursors_scalable)");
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
            if name == dconf::TARGET || name == cursor::TARGET {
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
