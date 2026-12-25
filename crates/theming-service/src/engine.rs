//! Render, write, reload; and the way back (116 rules 3-5). `apply` keeps
//! the manifest in step with what is on disk; `off` hands every app its
//! fallback; `revert` removes everything theming ever wrote (and puts back
//! the dconf keys it set, `dconf`).

use std::path::PathBuf;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::manifest::{self, Entry, Mirror, hash};
use spectra_theming_core::render::render;
use spectra_theming_core::targets::{Kind, Reload, Restore, Target};

use crate::out::{OFF, Out};
use crate::reload::{self, Runner};

pub struct Engine<'a> {
    pub out: &'a Out,
    pub run: &'a dyn Runner,
}

fn reserved(file: &str) -> bool {
    file == manifest::FILE || file == OFF || file == spectra_theming_core::vaults::FILE
}

impl Engine<'_> {
    fn reload(&self, r: &Reload, file: &str) {
        let Some(path) = self.out.path(file) else {
            return;
        };
        if let Err(e) = reload::run(self.run, r, &path) {
            eprintln!("theming: reload for {file}: {e}");
        }
    }

    /// Renders every target; writes and reloads only what changed. Targets
    /// no longer configured get their fallback back (`fallback_of`).
    pub fn apply(
        &self,
        theme: &ThemeFile,
        targets: &[Target],
        fallback_of: &dyn Fn(&str) -> Option<PathBuf>,
    ) {
        self.apply_only(theme, targets, &|_| true, fallback_of);
    }

    /// `apply` for the targets `only` takes (the picker's preview passes);
    /// the others stay as they are. The reloads run side by side, so one
    /// slow app (a command that hangs up to its timeout) holds up no other.
    pub fn apply_only(
        &self,
        theme: &ThemeFile,
        targets: &[Target],
        only: &dyn Fn(&str) -> bool,
        fallback_of: &dyn Fn(&str) -> Option<PathBuf>,
    ) {
        let mut m = self.out.manifest();
        let mut reloads = Vec::new();
        for t in targets.iter().filter(|t| only(&t.name)) {
            if reserved(&t.file) {
                eprintln!(
                    "theming: {}: the file name {} is theming's own",
                    t.name, t.file
                );
                continue;
            }
            let text = match &t.web {
                Some(spec) => crate::web::render(spec, theme, self.run),
                None => render(&t.template, theme).map_err(|e| e.to_string()),
            };
            let text = match text {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("theming: {}: {e}", t.name);
                    continue;
                }
            };
            let h = hash(&text);
            let same = m
                .entry(&t.name)
                .is_some_and(|e| e.hash == h && e.file == t.file)
                && self.out.read(&t.file).as_deref() == Some(text.as_str());
            if same {
                continue;
            }
            if let Some(old) = m.entry(&t.name).filter(|e| e.file != t.file).cloned() {
                self.restore(&old, fallback_of(&old.target));
                m.remove(&old.target);
            }
            if let Err(e) = self.out.write(&t.file, &text) {
                eprintln!("theming: {}: {e}", t.name);
                continue;
            }
            m.put(Entry {
                target: t.name.clone(),
                file: t.file.clone(),
                kind: t.kind,
                apply: t.restore == Restore::Apply,
                reload: t.reload.clone(),
                revert_reload: t.revert_reload.clone(),
                hash: h,
            });
            reloads.push((t.reload.clone(), t.file.clone()));
        }
        if !reloads.is_empty() {
            self.save(&m);
            std::thread::scope(|s| {
                for (r, file) in &reloads {
                    s.spawn(move || self.reload(r, file));
                }
            });
        }
        let gone: Vec<Entry> = m
            .files
            .iter()
            .filter(|e| !targets.iter().any(|t| t.name == e.target))
            .cloned()
            .collect();
        for e in gone {
            if self.restore(&e, fallback_of(&e.target)) {
                m.remove(&e.target);
            }
        }
        self.save(&m);
    }

    /// Hands one app its fallback. True when the file is gone (a pointer
    /// target keeps its fallback in the file until your config drops it).
    fn restore(&self, e: &Entry, fallback: Option<PathBuf>) -> bool {
        let fb = fallback.and_then(|p| std::fs::read_to_string(p).ok());
        match (e.kind, e.restore(), fb) {
            (Kind::Pointer, _, Some(fb)) => {
                if let Err(err) = self.out.write(&e.file, &fb) {
                    eprintln!("theming: {}: {err}", e.target);
                }
                self.reload(&e.reload, &e.file);
                false
            }
            (Kind::Include, Restore::Apply, Some(fb)) => {
                if self.out.write(&e.file, &fb).is_ok() {
                    self.reload(&e.reload, &e.file);
                }
                self.remove(e);
                true
            }
            (_, restore, _) => {
                self.remove(e);
                let r = match (restore, &e.revert_reload) {
                    (Restore::Apply, Some(r)) => r,
                    (Restore::Apply, None) => &Reload::None,
                    _ => &e.reload,
                };
                self.reload(r, &e.file);
                true
            }
        }
    }

    fn remove(&self, e: &Entry) {
        if let Err(err) = self.out.remove(&e.file) {
            eprintln!("theming: {}: {err}", e.target);
        }
    }

    fn save(&self, m: &manifest::Manifest) {
        if let Err(e) = self.out.save_manifest(m) {
            eprintln!("theming: manifest: {e}");
        }
    }

    /// `spectra-theming off`: every app back on its fallback, then paused;
    /// the copies go (`on` makes them again), but a pointer's copy in
    /// `copies` keeps the fallback, as its file does.
    pub fn off(&self, fallback_of: &dyn Fn(&str) -> Option<PathBuf>, copies: &[Mirror]) {
        let keep: Vec<Mirror> = copies.iter().filter(|c| c.pointer).cloned().collect();
        self.copies(&keep);
        self.cursor_release();
        self.settings(&[], &[]);
        self.cursor_remove();
        let mut m = self.out.manifest();
        for e in m.files.clone() {
            if self.restore(&e, fallback_of(&e.target)) {
                m.remove(&e.target);
            }
        }
        self.save(&m);
        self.copies(&keep);
        if let Err(e) = self.out.set_off(true) {
            eprintln!("theming: {e}");
        }
    }

    /// Everything theming wrote goes, the directory too: what a disabled
    /// theming leaves behind (your config no longer names any of it).
    pub fn revert(&self) {
        self.copies(&[]);
        self.cursor_release();
        self.settings(&[], &[]);
        self.cursor_remove();
        for e in &self.out.manifest().files {
            self.restore(e, None);
        }
        if let Err(e) = self.out.remove_own_tree() {
            eprintln!("theming: {e}");
        }
    }
}

mod copies;
pub mod cursor;
mod dconf;
#[cfg(test)]
pub(crate) mod tests;
