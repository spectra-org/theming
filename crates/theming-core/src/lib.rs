//! Spectra's theme targets: other apps' colour files rendered from
//! theme.json into Spectra's own directory, each with a reload. Everything
//! here is pure; the service (spectra-theming) does the writing and reloading.

pub mod config;
pub mod cursor;
pub mod dconf;
pub mod icons;
pub mod kvantum;
pub mod manifest;
pub mod palette;
pub mod paths;
pub mod render;
pub mod risk;
pub mod targets;
pub mod vaults;
pub mod web;
pub mod zen;

pub use config::Config;
