//! The cursor target's way in and out (shell 194): a render fills the slot
//! not in use, the link moves to it, then Hyprland switches (`hyprctl
//! setcursor`, through the Runner); dconf's `cursor-theme` follows in the
//! settings step (`cursor_setting`). Nothing in use is rewritten. `off`
//! and `revert` hand Hyprland the fallback first, then dconf's prior value
//! comes back, then the files go (`cursor_release`, `cursor_remove`).

use std::path::PathBuf;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::cursor::{self, other, slot_dir, slot_theme};
use spectra_theming_core::dconf::{CURSOR_THEME, quote};
use spectra_theming_core::manifest::CursorState;

use super::Engine;

/// What the config asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Want {
    pub source: PathBuf,
    pub size: u32,
    pub fallback: Option<String>,
    pub hyprctl: Vec<String>,
}

impl Want {
    /// The cursor target's wish, while it is on.
    pub fn of(
        cfg: &spectra_theming_core::Config,
        env: spectra_theming_core::paths::Env,
    ) -> Option<Want> {
        if !cfg.cursor_on() {
            return None;
        }
        let c = &cfg.cursor;
        Some(Want {
            source: spectra_theming_core::paths::in_home(env, c.source.as_ref()?)?,
            size: c.size(),
            fallback: c.fallback.clone(),
            hyprctl: c.hyprctl(),
        })
    }
}

impl Engine<'_> {
    /// Renders when the colours, size or source changed (or the files are
    /// gone) and switches to the new slot; otherwise nothing.
    pub fn cursor(&self, want: &Want, theme: &ThemeFile) {
        let mut m = self.out.manifest();
        let key = crate::cursor::key(&want.source, theme, want.size);
        let old = m.cursor.clone();
        if let Some(c) = &old
            && c.key == key
            && self
                .out
                .path(&format!("{}/manifest.hl", slot_dir(&c.slot)))
                .is_some_and(|p| p.exists())
        {
            if c.fallback != want.fallback || c.hyprctl != want.hyprctl {
                m.cursor = Some(CursorState {
                    fallback: want.fallback.clone(),
                    hyprctl: want.hyprctl.clone(),
                    ..c.clone()
                });
                self.save(&m);
            }
            return;
        }
        let slot = old.as_ref().map_or(cursor::SLOTS[0], |c| other(&c.slot));
        let built = match crate::cursor::build_from(&want.source, theme, slot, want.size) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("theming: cursor: {e}");
                return;
            }
        };
        // The slot's files from two renders ago go first; the slot in use stays.
        let prefix = format!("{}/", slot_dir(slot));
        let mut files: Vec<String> = old.as_ref().map(|c| c.files.clone()).unwrap_or_default();
        for f in files.iter().filter(|f| f.starts_with(&prefix)) {
            if let Err(e) = self.out.remove(f) {
                eprintln!("theming: cursor: {f}: {e}");
            }
        }
        files.retain(|f| !f.starts_with(&prefix));
        let mut ok = true;
        for (f, data) in &built.files {
            files.push(f.clone());
            if let Err(e) = self.out.write_bytes(f, data) {
                eprintln!("theming: cursor: {f}: {e}");
                ok = false;
            }
        }
        for (f, to) in &built.links {
            files.push(f.clone());
            if let Err(e) = self.out.link_to(f, to) {
                eprintln!("theming: cursor: {f}: {e}");
                ok = false;
            }
        }
        let link = cursor::link();
        if ok {
            files.push(link.clone());
            if let Err(e) = self.out.link_to(&link, &slot_theme(slot)) {
                eprintln!("theming: cursor: {link}: {e}");
                ok = false;
            }
        }
        files.sort();
        files.dedup();
        // A failed render keeps the slot in use (its files recorded all the same).
        let state = match (ok, old) {
            (true, _) | (false, None) => CursorState {
                slot: slot.into(),
                key: if ok { key } else { String::new() },
                size: want.size,
                files,
                fallback: want.fallback.clone(),
                hyprctl: want.hyprctl.clone(),
            },
            (false, Some(c)) => CursorState { files, ..c },
        };
        m.cursor = Some(state);
        self.save(&m);
        if ok {
            self.setcursor(&want.hyprctl, &slot_theme(slot), want.size);
        }
    }

    /// Hyprland back on the slot in use (serve's start: Hyprland may have
    /// started with another cursor).
    pub fn cursor_reapply(&self) {
        if let Some(c) = self.out.manifest().cursor
            && !c.key.is_empty()
        {
            self.setcursor(&c.hyprctl, &slot_theme(&c.slot), c.size);
        }
    }

    /// dconf's `cursor-theme` for the slot in use, for the settings step.
    pub fn cursor_setting(&self) -> Option<(String, String)> {
        let c = self.out.manifest().cursor?;
        (!c.key.is_empty()).then(|| (CURSOR_THEME.to_string(), quote(&slot_theme(&c.slot))))
    }

    /// Hyprland back on your cursor theme, before the files go.
    pub fn cursor_release(&self) {
        if let Some(c) = self.out.manifest().cursor
            && let Some(fb) = &c.fallback
        {
            self.setcursor(&c.hyprctl, fb, c.size);
        }
    }

    /// Every file and link of both slots goes (after `cursor_release` and
    /// the settings step put yours back).
    pub fn cursor_remove(&self) {
        let mut m = self.out.manifest();
        let Some(c) = m.cursor.take() else {
            return;
        };
        for f in &c.files {
            if let Err(e) = self.out.remove(f) {
                eprintln!("theming: cursor: {f}: {e}");
            }
        }
        self.save(&m);
    }

    fn setcursor(&self, hyprctl: &[String], theme: &str, size: u32) {
        let mut argv = hyprctl.to_vec();
        argv.extend(["setcursor".into(), theme.into(), size.to_string()]);
        if let Err(e) = self.run.command(&argv) {
            eprintln!("theming: cursor: {e}");
        }
    }
}

#[cfg(test)]
mod tests;
