//! `manifest.json` in theming's directory: every file theming wrote, so `off`
//! and `revert` remove exactly those (and nothing else) and `status` shows them.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::targets::{Kind, Reload, Restore};

pub const FILE: &str = "manifest.json";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub files: Vec<Entry>,
    /// Symlinks an older version made (Obsidian vaults); the next pass
    /// removes them, copies replace them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// Copies of a target's file outside theming's directory, where the app
    /// watches (your Obsidian vaults, Vencord's themes folder); `off` and
    /// `revert` remove them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<Mirror>,
    /// dconf keys theming set (the `dconf` target, 132): `off` and `revert`
    /// put `prior` back while the key still holds `value`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<Setting>,
    /// The cursor theme theming wrote (the `cursor` target).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<CursorState>,
}

/// The cursor target's slots: what `off` and `revert` need without a config.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorState {
    /// The slot in use (`a` or `b`, `cursor::SLOTS`).
    pub slot: String,
    /// What it was rendered from (source, colours, size): the same key, no render.
    pub key: String,
    pub size: u32,
    /// Every file and link written for it, both slots, relative to theming's directory.
    pub files: Vec<String>,
    /// The theme `off` and `revert` hand Hyprland back.
    #[serde(default)]
    pub fallback: Option<String>,
    pub hyprctl: Vec<String>,
}

/// A dconf key theming wrote; values are GVariant text (`'prefer-dark'`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    pub target: String,
    pub key: String,
    /// Before theming wrote it; `None`: unset (a revert resets it).
    pub prior: Option<String>,
    /// What theming wrote last: another value there is yours and stays.
    pub value: String,
    /// The dconf command, so a revert without a config still restores.
    pub command: Vec<String>,
}

/// A real file, not a link: Obsidian's and Vencord's watchers see only
/// changes in their own folder, never through a link.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mirror {
    pub target: String,
    pub path: PathBuf,
    /// Its source, relative to theming's directory.
    pub file: String,
    /// What theming wrote last: a file with other content there is yours
    /// and is left alone.
    #[serde(default)]
    pub hash: String,
    /// Its folder was made for it, so the folder goes with it when empty.
    #[serde(default)]
    pub made_dir: bool,
    /// The folder is the app's own (Vencord's themes, watched while it
    /// runs): never removed, even when theming made it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_dir: bool,
    /// A pointer's copy (your config names it as the app's theme, Prism):
    /// `off` leaves your fallback in it; only a revert removes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pointer: bool,
}

/// A symlink an older version made at `path`, pointing at `file` in its directory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub target: String,
    pub path: PathBuf,
    /// Relative to theming's directory.
    pub file: String,
    /// Its folder was made for it, so the folder goes with it when empty.
    #[serde(default)]
    pub made_dir: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub target: String,
    /// Relative to theming's directory.
    pub file: String,
    pub kind: Kind,
    /// `apply`: the app keeps colours in memory (see `targets::Restore`).
    pub apply: bool,
    /// The reload used after a write; `revert` repeats it.
    pub reload: Reload,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revert_reload: Option<Reload>,
    /// FNV-1a 64 of the content, hex.
    pub hash: String,
}

impl Entry {
    pub fn restore(&self) -> Restore {
        if self.apply {
            Restore::Apply
        } else {
            Restore::Reread
        }
    }
}

pub fn hash(data: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

impl Manifest {
    pub fn parse(text: &str) -> Option<Manifest> {
        serde_json::from_str(text).ok()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("manifest serialises")
    }

    pub fn entry(&self, target: &str) -> Option<&Entry> {
        self.files.iter().find(|e| e.target == target)
    }

    /// Adds or replaces the target's entry.
    pub fn put(&mut self, e: Entry) {
        self.files.retain(|x| x.target != e.target);
        self.files.push(e);
        self.files.sort_by(|a, b| a.target.cmp(&b.target));
    }

    pub fn remove(&mut self, target: &str) {
        self.files.retain(|x| x.target != target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_replaces_and_round_trips() {
        let e = |t: &str, h: &str| Entry {
            target: t.into(),
            file: format!("{t}.conf"),
            kind: Kind::Include,
            apply: false,
            reload: Reload::None,
            revert_reload: None,
            hash: h.into(),
        };
        let mut m = Manifest {
            version: VERSION,
            files: vec![],
            links: vec![],
            copies: vec![],
            settings: vec![],
            cursor: None,
        };
        m.put(e("b", "1"));
        m.put(e("a", "1"));
        m.put(e("b", "2"));
        assert_eq!(m.files.len(), 2);
        assert_eq!(m.entry("b").unwrap().hash, "2");
        assert_eq!(Manifest::parse(&m.to_json()), Some(m.clone()));
        m.remove("a");
        assert!(m.entry("a").is_none());
        assert_ne!(hash("x"), hash("y"));
    }

    #[test]
    fn a_manifest_without_links_still_reads() {
        let m = Manifest::parse(r#"{"version":1,"files":[]}"#).unwrap();
        assert!(m.links.is_empty());
        assert!(m.copies.is_empty() && m.settings.is_empty());
        let j = m.to_json();
        assert!(!j.contains("links") && !j.contains("copies") && !j.contains("settings"));
    }
}
