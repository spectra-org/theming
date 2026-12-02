//! The copies in folders apps watch (Obsidian vaults, Vencord's themes) and
//! re-running a reload for an app that forgot what it was told (Hyprland at
//! a config reload).

use std::path::Path;

use spectra_theming_core::manifest::{Mirror, hash};

use super::Engine;
use crate::out::plain_text;

impl Engine<'_> {
    /// Brings the copies in line with `want` (each once its file is there):
    /// writes the ones out of date, removes the ones no longer wanted, and
    /// the links an older version made. A file theming did not write, or
    /// one you changed, is left alone.
    pub fn copies(&self, want: &[Mirror]) {
        let mut m = self.out.manifest();
        let mut changed = false;
        for l in std::mem::take(&mut m.links) {
            if let Err(e) = self.out.unlink(&l) {
                eprintln!("theming: {}: {e}", l.path.display());
            }
            changed = true;
        }
        for c in m.copies.clone() {
            let wanted = want.iter().any(|w| w.path == c.path && w.file == c.file);
            if wanted && self.out.read(&c.file).is_some() {
                continue;
            }
            match self.out.remove_copy(&c) {
                Ok(false) if c.path.exists() => {
                    eprintln!(
                        "theming: {} changed outside theming; left",
                        c.path.display()
                    )
                }
                Err(e) => eprintln!("theming: {}: {e}", c.path.display()),
                _ => {}
            }
            m.copies.retain(|x| x.path != c.path);
            changed = true;
        }
        for w in want {
            let Some(text) = self.out.read(&w.file) else {
                continue;
            };
            let h = hash(&text);
            let had = m.copies.iter().position(|c| c.path == w.path);
            let there = plain_text(&w.path);
            if let Some(i) = had {
                if there.as_deref() == Some(text.as_str()) {
                    continue;
                }
                let yours = std::fs::symlink_metadata(&w.path).is_ok()
                    && there.as_ref().is_none_or(|t| hash(t) != m.copies[i].hash);
                if yours {
                    eprintln!(
                        "theming: {} changed outside theming; left alone",
                        w.path.display()
                    );
                    m.copies.remove(i);
                    changed = true;
                    continue;
                }
            } else if std::fs::symlink_metadata(&w.path).is_ok() {
                if !self.leads_here(&w.path) {
                    eprintln!(
                        "theming: {} is a file of yours; left alone",
                        w.path.display()
                    );
                }
                continue;
            }
            if !self.writable_at(&w.path) {
                continue;
            }
            match self.out.copy(&w.path, &text) {
                Ok(made) => {
                    // Copies sharing a folder theming made (Kvantum's two
                    // files) each take it along, so the last one out removes it.
                    let shared = m
                        .copies
                        .iter()
                        .any(|c| c.made_dir && c.path.parent() == w.path.parent());
                    let made_dir = made || shared || had.is_some_and(|i| m.copies[i].made_dir);
                    m.copies.retain(|c| c.path != w.path);
                    m.copies.push(Mirror {
                        hash: h,
                        made_dir: made_dir && !w.keep_dir,
                        ..w.clone()
                    });
                    changed = true;
                }
                Err(e) => eprintln!("theming: {}: {e}", w.path.display()),
            }
        }
        if changed {
            m.copies.sort_by(|a, b| a.path.cmp(&b.path));
            self.save(&m);
        }
    }

    /// `at` resolves into theming's own directory: a link (yours, or an
    /// older Home Manager config's) reads theming's file already.
    fn leads_here(&self, at: &Path) -> bool {
        let root = self.out.root().canonicalize().ok();
        at.canonicalize()
            .ok()
            .zip(root)
            .is_some_and(|(p, r)| p.starts_with(r))
    }

    /// A copy goes only where the app's own folder exists (a vault's
    /// `.obsidian`, Vesktop's config folder), and never through a folder
    /// that leads back into theming's directory.
    fn writable_at(&self, at: &Path) -> bool {
        let Some(dir) = at.parent() else {
            return false;
        };
        if !dir.parent().is_some_and(|d| d.is_dir()) {
            eprintln!(
                "theming: {}: no {} (not set up yet?)",
                at.display(),
                dir.parent().unwrap_or(dir).display()
            );
            return false;
        }
        !(dir.exists() && self.leads_here(dir))
    }

    /// Runs a live target's reload again, unless theming is off.
    pub fn reapply(&self, target: &str) {
        if self.out.is_off() {
            return;
        }
        let m = self.out.manifest();
        if let Some(e) = m.entry(target)
            && self.out.read(&e.file).is_some()
        {
            self.reload(&e.reload, &e.file);
        }
    }
}
