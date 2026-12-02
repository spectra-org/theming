//! The portal's loop: owns the bus name, watches theming's directory (four
//! reads a second) and sends what `appearance::plan` says. Whoever changed
//! gtk.css (`serve`, or `off`/`revert` from another process), GTK re-reads it.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zbus::Connection;
use zbus::object_server::SignalEmitter;
use zbus::{OwnedVariant, Variant};

use super::appearance::{
    ACCENT, Appearance, COLOR_SCHEME, Key, NAMESPACE, REDUCED_MOTION, Step, View, plan, view,
};
use super::iface::{NAME, PATH, Settings};

const TICK: Duration = Duration::from_millis(250);
const ASK: Duration = Duration::from_secs(1);

/// Runs the portal on its own thread; a failure (no session bus, the name
/// taken) is logged and theming goes on without it. It takes the name from
/// a running `spectra-theming portal`, which then ends.
pub fn spawn(root: PathBuf) {
    let started = std::thread::Builder::new()
        .name("settings-portal".into())
        .spawn(move || {
            if let Err(e) = spectra_rt::block_on(run(root, false)) {
                eprintln!("theming: settings portal: {e}");
            }
        });
    if let Err(e) = started {
        eprintln!("theming: settings portal: {e}");
    }
}

/// `spectra-theming portal`, started by D-Bus when xdg-desktop-portal asks
/// and `serve` is not running: the same answers from what `serve` left in
/// theming's directory (gtk.css and the manifest: the last mode and accent,
/// nothing while `off`). It ends when `serve` takes the name, when a revert
/// removed the directory, and with the bus.
pub fn standalone(root: PathBuf) -> zbus::Result<()> {
    spectra_rt::block_on(run(root, true))
}

async fn run(root: PathBuf, standalone: bool) -> zbus::Result<()> {
    // Known before the name is: D-Bus hands the activating call over at once.
    let live = Arc::new(Mutex::new(view(&root).live));
    let conn = zbus::connection::Builder::session()
        .serve_at(PATH, Settings { live: live.clone() })
        .name(NAME)
        .allow_name_replacements(standalone)
        .replace_existing_names(!standalone)
        .build()
        .await?;
    let mut prev = View::default();
    let mut seen = false;
    let mut bus = zbus::MessageStream::from(&conn);
    loop {
        tick(&conn, &root, &mut prev, &live).await;
        let there = root.exists();
        if standalone && seen && !there {
            return Ok(());
        }
        seen |= there;
        let wait = async {
            spectra_rt::time::sleep(TICK).await;
            false
        };
        let done = async {
            use spectra_rt::stream::StreamExt;
            loop {
                match bus.next().await {
                    None | Some(Err(_)) => return true,
                    Some(Ok(m)) if name_lost(&m) => return true,
                    _ => {}
                }
            }
        };
        if spectra_rt::future::or(wait, done).await {
            return Ok(());
        }
    }
}

/// The bus's `NameLost` for our name: `serve` took it over.
fn name_lost(m: &zbus::Message) -> bool {
    let h = m.header();
    h.member().is_some_and(|n| n.as_str() == "NameLost")
        && h.interface()
            .is_some_and(|i| i.as_str() == "org.freedesktop.DBus")
        && m.body().deserialize::<&str>().is_ok_and(|n| n == NAME)
}

/// One look at the directory; the signals for what changed.
pub async fn tick(
    conn: &Connection,
    root: &Path,
    prev: &mut View,
    live: &Mutex<Option<Appearance>>,
) {
    let next = view(root);
    if next == *prev {
        return;
    }
    *live.lock().unwrap_or_else(|e| e.into_inner()) = next.live;
    for step in plan(prev, &next) {
        if let Err(e) = send(conn, step).await {
            eprintln!("theming: settings portal: {e}");
        }
    }
    *prev = next;
}

async fn send(conn: &Connection, step: Step) -> zbus::Result<()> {
    let em = SignalEmitter::new(conn, PATH)?;
    let changed = |key: &'static str, v: Variant<'static>| {
        let em = em.clone();
        async move { Settings::setting_changed(&em, NAMESPACE, key, v).await }
    };
    match step {
        Step::Set(key, value) => {
            let name = match key {
                Key::ColorScheme => COLOR_SCHEME,
                Key::Accent => ACCENT,
            };
            let v = match value {
                Some(super::appearance::Value::ColorScheme(c)) => Variant::U32(c),
                Some(super::appearance::Value::Accent([r, g, b])) => Variant::from((r, g, b)),
                // Back to what the next backend says; without one: unset.
                None => match ask(conn, name).await {
                    Some(v) => Variant::from(v),
                    None if key == Key::ColorScheme => Variant::U32(0),
                    None => Variant::from((-1.0f64, -1.0f64, -1.0f64)),
                },
            };
            changed(name, v).await
        }
        // GTK binds its user stylesheet's prefers-reduced-motion to this
        // setting and re-parses on a change, re-reading every @import.
        Step::Pulse => {
            let now = ask(conn, REDUCED_MOTION)
                .await
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(0);
            changed(REDUCED_MOTION, Variant::U32(u32::from(now == 0))).await?;
            changed(REDUCED_MOTION, Variant::U32(now)).await
        }
    }
}

/// The value apps get without Spectra: xdg-desktop-portal's answer, which
/// skips us (we say "not found" for it by now).
async fn ask(conn: &Connection, key: &str) -> Option<OwnedVariant> {
    let body = (NAMESPACE, key);
    let call = conn.call_method(
        Some("org.freedesktop.portal.Desktop"),
        PATH,
        Some("org.freedesktop.portal.Settings"),
        "ReadOne",
        &body,
    );
    let reply = spectra_rt::time::timeout(ASK, call).await.ok()?.ok()?;
    reply.body().deserialize::<OwnedVariant>().ok()
}
