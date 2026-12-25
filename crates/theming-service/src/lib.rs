//! spectra-theming: renders other apps' colour files from theme.json
//! into `$XDG_STATE_HOME/spectra/theming/` and reloads the apps. `out` is the
//! only writer; `reload` and `portal` (the gtk target's settings portal) the
//! only things that reach other processes (`hyprland` only listens).

pub mod cli;
pub mod cursor;
pub mod electron;
pub mod engine;
pub mod hyprland;
pub mod obsidian;
pub mod out;
pub mod portal;
pub mod preview;
pub mod reload;
pub mod serve;
pub mod web;

#[cfg(test)]
mod hook_tests;
#[cfg(test)]
mod kvantum_tests;
#[cfg(test)]
mod obsidian_tests;
#[cfg(test)]
mod palette_tests;
#[cfg(test)]
mod serve_tests;
#[cfg(test)]
mod tests;
