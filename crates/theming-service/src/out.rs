//! The only code that writes to the disk (116 rule 1): everything goes into
//! theming's own directory, under names `targets::valid_file` accepts, by
//! temp file and rename so an app never reads half a file. One exception:
//! copies in the folders apps watch (your Obsidian vaults, Vencord's and
//! Prism's themes; `copy`), recorded in the manifest with what was written
//! and removed only while that is still what is there. And at build time
//! only, `write_new` (the Electron archive, in a Nix build).

use std::io::Write;
use std::path::{Path, PathBuf};

use spectra_theming_core::manifest::{self, Link, Manifest, Mirror};
use spectra_theming_core::targets::valid_file;
use spectra_theming_core::vaults;

/// The text of a plain file at `p` (never through a link).
pub fn plain_text(p: &Path) -> Option<String> {
    let m = std::fs::symlink_metadata(p).ok()?;
    if !m.file_type().is_file() {
        return None;
    }
    std::fs::read_to_string(p).ok()
}

/// Build time only (`spectra-theming electron`, in a Nix build): writes a new
/// file at a path the caller names. Never at runtime, never over a file.
pub fn write_new(path: &Path, data: &[u8]) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(data)
}

/// Removes every empty folder under `dir` (not `dir` itself), deepest first;
/// links are never followed, files never removed.
fn prune_empty(dir: &Path) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            prune_empty(&e.path());
            // Fails, and so keeps it, unless empty.
            let _ = std::fs::remove_dir(e.path());
        }
    }
}

/// `off`: present while theming is paused by `spectra-theming off`.
pub const OFF: &str = "off";

pub struct Out {
    root: PathBuf,
}

fn invalid(file: &str) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!("{file:?} is not a name inside theming's directory"),
    )
}

impl Out {
    pub fn new(root: PathBuf) -> Out {
        Out { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where `file` lives; `None` for a name that would leave the directory.
    pub fn path(&self, file: &str) -> Option<PathBuf> {
        valid_file(file).then(|| self.root.join(file))
    }

    pub fn read(&self, file: &str) -> Option<String> {
        std::fs::read_to_string(self.path(file)?).ok()
    }

    pub fn write(&self, file: &str, data: &str) -> std::io::Result<()> {
        self.write_bytes(file, data.as_bytes())
    }

    pub fn write_bytes(&self, file: &str, data: &[u8]) -> std::io::Result<()> {
        let path = self.path(file).ok_or_else(|| invalid(file))?;
        let dir = path.parent().expect("inside the root");
        std::fs::create_dir_all(dir)?;
        let name = path.file_name().expect("a file name").to_string_lossy();
        let tmp = dir.join(format!(".{name}.tmp"));
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, &path)
    }

    /// A link at `file` to `to`, a name in the same folder (the cursor
    /// theme's other names, the link to its slot in use), made beside it and
    /// renamed over: a reader sees the old link or the new one.
    pub fn link_to(&self, file: &str, to: &str) -> std::io::Result<()> {
        let path = self.path(file).ok_or_else(|| invalid(file))?;
        let dir = path.parent().expect("inside the root");
        if to.is_empty() || to.contains('/') || to.starts_with('.') {
            return Err(invalid(to));
        }
        std::fs::create_dir_all(dir)?;
        let name = path.file_name().expect("a file name").to_string_lossy();
        let tmp = dir.join(format!(".{name}.tmp"));
        let _ = std::fs::remove_file(&tmp);
        std::os::unix::fs::symlink(to, &tmp)?;
        std::fs::rename(&tmp, &path)
    }

    /// Removes `file` (missing is fine); its subdirectory stays (an app may
    /// watch it through a link until your config drops the link).
    pub fn remove(&self, file: &str) -> std::io::Result<()> {
        let path = self.path(file).ok_or_else(|| invalid(file))?;
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    pub fn manifest(&self) -> Manifest {
        self.read(manifest::FILE)
            .and_then(|t| Manifest::parse(&t))
            .unwrap_or(Manifest {
                version: manifest::VERSION,
                ..Default::default()
            })
    }

    pub fn save_manifest(&self, m: &Manifest) -> std::io::Result<()> {
        self.write(manifest::FILE, &m.to_json())
    }

    pub fn is_off(&self) -> bool {
        self.root.join(OFF).exists()
    }

    pub fn set_off(&self, off: bool) -> std::io::Result<()> {
        if off {
            self.write(
                OFF,
                "spectra-theming off: `spectra-theming on` follows the theme again\n",
            )
        } else {
            self.remove(OFF)
        }
    }

    /// The end of a revert: the manifest and the pause mark go, then every
    /// empty subdirectory, deepest first (the icon theme's folders), the
    /// root last. Anything theming did not write stays, with its directory.
    pub fn remove_own_tree(&self) -> std::io::Result<()> {
        self.remove(manifest::FILE)?;
        self.remove(OFF)?;
        self.remove(vaults::FILE)?;
        prune_empty(&self.root);
        match std::fs::remove_dir(&self.root) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::DirectoryNotEmpty => {
                eprintln!(
                    "theming: {} keeps files theming did not write",
                    self.root.display()
                );
                Ok(())
            }
            r => r,
        }
    }

    /// Writes `data` to `at`, outside theming's directory, by a hidden temp
    /// file in the same folder and a rename (the apps skip dot files). The
    /// folder is made when missing, one level only (the app's own folder
    /// must exist). True when the folder was made. The caller checked that
    /// `at` is theming's copy or free.
    pub fn copy(&self, at: &Path, data: &str) -> std::io::Result<bool> {
        let dir = at.parent().ok_or_else(|| invalid(&at.to_string_lossy()))?;
        let name = at
            .file_name()
            .ok_or_else(|| invalid(&at.to_string_lossy()))?;
        let made = !dir.exists();
        if made {
            std::fs::create_dir(dir)?;
        }
        let tmp = dir.join(format!(".{}.spectra-tmp", name.to_string_lossy()));
        let written = (|| {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(data.as_bytes())?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&tmp, at)
        })();
        if let Err(e) = written {
            let _ = std::fs::remove_file(&tmp);
            if made {
                let _ = std::fs::remove_dir(dir);
            }
            return Err(e);
        }
        Ok(made)
    }

    /// Removes a copy, only while it holds what theming wrote last (a plain
    /// file, not a link): anything you changed or put there stays. Its
    /// folder goes too when it was made for it, is not the app's own, and is
    /// empty. True when the copy was there and is gone.
    pub fn remove_copy(&self, c: &Mirror) -> std::io::Result<bool> {
        let ours = plain_text(&c.path).is_some_and(|t| manifest::hash(&t) == c.hash);
        if ours {
            std::fs::remove_file(&c.path)?;
        }
        if c.made_dir
            && !c.keep_dir
            && let Some(dir) = c.path.parent()
        {
            // Empty folders the app made in ours go too (Prism's `resources`).
            if let Ok(entries) = std::fs::read_dir(dir) {
                for e in entries.flatten() {
                    if e.file_type().is_ok_and(|t| t.is_dir()) {
                        let _ = std::fs::remove_dir(e.path());
                    }
                }
            }
            // Fails, and so keeps it, unless empty.
            let _ = std::fs::remove_dir(dir);
        }
        Ok(ours)
    }

    /// Removes a link an older version made, only while it still points at
    /// its file: anything you put there instead stays. Its folder goes too
    /// when it was made for it and is empty.
    pub fn unlink(&self, l: &Link) -> std::io::Result<()> {
        let to = self.path(&l.file).ok_or_else(|| invalid(&l.file))?;
        if std::fs::read_link(&l.path).is_ok_and(|p| p == to) {
            std::fs::remove_file(&l.path)?;
        }
        if l.made_dir
            && let Some(dir) = l.path.parent()
        {
            // Fails, and so keeps it, unless empty.
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }
}
