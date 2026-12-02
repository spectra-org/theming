//! The Obsidian vaults you chose at runtime (`spectra-theming obsidian add`),
//! kept in theming's own directory so no vault path has to be in your Nix.
//! Each gets a copy of the target's file at `<vault>/.obsidian/snippets/spectra.css`
//! (Obsidian sees changes in its own folder only, never through a link);
//! Obsidian's vault list (`obsidian.json`) and `appearance.json` are only read.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths::Env;

/// In theming's directory; `off` keeps it, `revert` removes it.
pub const FILE: &str = "obsidian-vaults.json";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vaults {
    pub version: u32,
    /// Absolute vault folders, sorted.
    pub vaults: Vec<PathBuf>,
}

impl Vaults {
    pub fn parse(text: &str) -> Option<Vaults> {
        serde_json::from_str(text).ok()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("vaults serialise")
    }

    /// True when it was not there yet.
    pub fn add(&mut self, vault: PathBuf) -> bool {
        if self.vaults.contains(&vault) {
            return false;
        }
        self.vaults.push(vault);
        self.vaults.sort();
        self.version = VERSION;
        true
    }

    /// True when it was there.
    pub fn remove(&mut self, vault: &Path) -> bool {
        let n = self.vaults.len();
        self.vaults.retain(|v| v != vault);
        n != self.vaults.len()
    }
}

/// The snippet's file inside a vault.
pub fn snippet(vault: &Path) -> PathBuf {
    vault.join(".obsidian/snippets/spectra.css")
}

/// The snippet's name as Obsidian lists it (its file name without `.css`).
pub const SNIPPET: &str = "spectra";

/// Whether the `spectra` snippet is switched on in the vault holding
/// `snippet` (its `appearance.json`, Obsidian's own: only read). `None`
/// when that can't be read.
pub fn snippet_on(snippet: &Path) -> Option<bool> {
    let appearance = snippet.parent()?.parent()?.join("appearance.json");
    match std::fs::read_to_string(appearance) {
        Ok(text) => Some(enabled_in(&text)),
        // No appearance.json yet: nothing switched on.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
    }
}

/// `enabledCssSnippets` in an `appearance.json` names the snippet.
pub fn enabled_in(appearance_json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(appearance_json)
        .ok()
        .and_then(|v| {
            v.get("enabledCssSnippets")?
                .as_array()
                .map(|a| a.iter().any(|s| s.as_str() == Some(SNIPPET)))
        })
        .unwrap_or(false)
}

/// Obsidian's list of the vaults it knows: `$XDG_CONFIG_HOME/obsidian/obsidian.json`.
pub fn obsidian_json(env: Env) -> Option<PathBuf> {
    Some(crate::paths::config_home(env)?.join("obsidian/obsidian.json"))
}

/// The vault folders in Obsidian's `obsidian.json` (`vaults.<id>.path`), sorted.
pub fn registered(obsidian_json: &str) -> Vec<PathBuf> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(obsidian_json) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = v
        .get("vaults")
        .and_then(|v| v.as_object())
        .into_iter()
        .flat_map(|m| m.values())
        .filter_map(|v| v.get("path")?.as_str().map(PathBuf::from))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// What `add <vault>` / `remove <vault>` mean: a folder (absolute or from
/// `cwd`), else the name of one known vault (its folder name).
pub fn resolve(arg: &str, cwd: &Path, known: &[PathBuf]) -> Result<PathBuf, String> {
    let named: Vec<&PathBuf> = known
        .iter()
        .filter(|v| v.file_name().is_some_and(|n| n == arg))
        .collect();
    let as_path = cwd.join(arg);
    if !arg.contains('/') {
        match named.as_slice() {
            [one] => return Ok((*one).clone()),
            [] => {}
            many => {
                let list: Vec<String> = many.iter().map(|p| p.display().to_string()).collect();
                return Err(format!(
                    "{arg:?} names {} vaults; give the folder: {}",
                    many.len(),
                    list.join(", ")
                ));
            }
        }
    }
    Ok(normalise(&as_path))
}

/// `a/./b/../c` → `a/c`, without touching the disk.
fn normalise(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_obsidians_vault_list() {
        let text = r#"{"vaults":{"a1":{"path":"/h/Obsidian/work","ts":1},
            "b2":{"path":"/h/Obsidian/main","ts":2,"open":true}},"cli":true}"#;
        assert_eq!(
            registered(text),
            vec![
                PathBuf::from("/h/Obsidian/main"),
                PathBuf::from("/h/Obsidian/work")
            ]
        );
        assert!(registered("not json").is_empty());
        assert!(registered("{}").is_empty());
    }

    #[test]
    fn reads_whether_the_snippet_is_on() {
        assert!(enabled_in(
            r#"{"cssTheme":"","enabledCssSnippets":["mine","spectra"]}"#
        ));
        assert!(!enabled_in(r#"{"enabledCssSnippets":["spectra.css"]}"#));
        assert!(!enabled_in(r#"{"cssTheme":""}"#));
        assert!(!enabled_in("not json"));
        let d = tempfile::tempdir().unwrap();
        let s = snippet(d.path());
        assert_eq!(snippet_on(&s), Some(false), "no appearance.json yet");
        std::fs::create_dir_all(s.parent().unwrap()).unwrap();
        std::fs::write(
            d.path().join(".obsidian/appearance.json"),
            r#"{"enabledCssSnippets":["spectra"]}"#,
        )
        .unwrap();
        assert_eq!(snippet_on(&s), Some(true));
    }

    #[test]
    fn a_vault_by_name_or_folder() {
        let known = [
            PathBuf::from("/h/Obsidian/main"),
            PathBuf::from("/h/Notes/work"),
            PathBuf::from("/h/Old/work"),
        ];
        let cwd = Path::new("/h");
        assert_eq!(resolve("main", cwd, &known).unwrap(), known[0]);
        assert!(
            resolve("work", cwd, &known)
                .unwrap_err()
                .contains("2 vaults")
        );
        assert_eq!(
            resolve("Notes/work", cwd, &known).unwrap(),
            PathBuf::from("/h/Notes/work")
        );
        assert_eq!(
            resolve("/x/./y/../v", cwd, &known).unwrap(),
            PathBuf::from("/x/v")
        );
        assert_eq!(
            resolve("unknown", cwd, &known).unwrap(),
            PathBuf::from("/h/unknown")
        );
    }

    #[test]
    fn add_and_remove_keep_one_sorted_list() {
        let mut v = Vaults::default();
        assert!(v.add("/b".into()));
        assert!(v.add("/a".into()));
        assert!(!v.add("/b".into()));
        assert_eq!(v.vaults, vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        assert_eq!(Vaults::parse(&v.to_json()), Some(v.clone()));
        assert!(v.remove(Path::new("/a")));
        assert!(!v.remove(Path::new("/a")));
        assert_eq!(
            snippet(Path::new("/v")),
            PathBuf::from("/v/.obsidian/snippets/spectra.css")
        );
    }
}
