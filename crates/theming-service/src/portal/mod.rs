//! Spectra as an xdg-desktop-portal Settings backend, for the gtk target:
//! while it is live, `org.freedesktop.appearance` `color-scheme` and
//! `accent-color` follow it, and every change of theming's gtk.css is
//! followed by a `reduced-motion` flip and back, on which GTK 4.20+ re-parses
//! your gtk.css and so re-reads its `@import` of ours (GTK 3 reads it at
//! start only). It writes nothing; what it says comes from theming's
//! directory, so `spectra-theming portal` (D-Bus activated while `serve`
//! is not running, 132) says the same. Without either the portal answers
//! from the next backend. Apps see it only when your portals.conf names
//! `spectra` for `org.freedesktop.impl.portal.Settings`.

pub mod appearance;
pub mod iface;
mod run;

pub use run::{spawn, standalone, tick};

#[cfg(test)]
mod tests;
