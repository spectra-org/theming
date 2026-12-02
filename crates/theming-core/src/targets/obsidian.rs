//! Obsidian: a CSS snippet. The service copies it into each vault you chose
//! (`<vault>/.obsidian/snippets/spectra.css`); you switch the `spectra`
//! snippet on once per vault (Settings → Appearance → CSS snippets).
//!
//! A real file, not a link: Obsidian's watcher sees a rewrite of a file in
//! the snippets folder and reloads it in every open window, but never a
//! change behind a link (checked with 1.15.0), so nothing has to be asked
//! of the running app.

pub const FILE: &str = "obsidian/spectra.css";
