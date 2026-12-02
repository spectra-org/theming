//! The portal over a peer-to-peer connection: what it answers and signals
//! while the gtk target is live, after `off` and after `revert`.

use std::sync::{Arc, Mutex};

use spectra_theming_core::render::render;
use spectra_theming_core::targets::builtin;
use zbus::connection::Builder;
use zbus::{Connection, MessageStream, OwnedVariant};

use super::appearance::View;
use super::iface::{PATH, Settings};
use super::tick;
use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;

struct Peer {
    server: Connection,
    client: Connection,
    live: Arc<Mutex<Option<super::appearance::Appearance>>>,
}

async fn peer() -> Peer {
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    let live = Arc::new(Mutex::new(None));
    let (server, client) = spectra_rt::future::try_zip(
        Builder::unix_stream(a)
            .server(zbus::Guid::generate())
            .p2p()
            .serve_at(PATH, Settings { live: live.clone() })
            .build(),
        Builder::unix_stream(b).p2p().build(),
    )
    .await
    .unwrap();
    Peer {
        server,
        client,
        live,
    }
}

async fn call(c: &Connection, method: &str, body: &(&str, &str)) -> zbus::Result<OwnedVariant> {
    let r = c
        .call_method(
            None::<&str>,
            PATH,
            Some("org.freedesktop.impl.portal.Settings"),
            method,
            body,
        )
        .await?;
    r.body().deserialize::<OwnedVariant>()
}

/// The `SettingChanged` signals waiting on the client, as `key=value`.
async fn signals(stream: &mut MessageStream, n: usize) -> Vec<String> {
    use spectra_rt::stream::StreamExt;
    let mut got = Vec::new();
    while got.len() < n {
        let m = spectra_rt::time::timeout(std::time::Duration::from_secs(5), stream.next())
            .await
            .expect("a signal")
            .unwrap()
            .unwrap();
        let h = m.header();
        if h.member().map(|m| m.as_str()) != Some("SettingChanged") {
            continue;
        }
        let (ns, key, v): (String, String, OwnedVariant) = m.body().deserialize().unwrap();
        assert_eq!(ns, "org.freedesktop.appearance");
        got.push(format!("{key}={}", show(v)));
    }
    got
}

fn show(v: OwnedVariant) -> String {
    if let Ok(n) = u32::try_from(&v) {
        return n.to_string();
    }
    let (r, g, b) = <(f64, f64, f64)>::try_from(v).unwrap();
    format!("({r},{g},{b})")
}

#[spectra_rt::test]
async fn follows_the_gtk_target_and_lets_go_at_off_and_revert() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("theming");
    let out = Out::new(root.clone());
    let fake = Fake::new(&root);
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let gtk = builtin("gtk").unwrap();
    let fallback = d.path().join("fallback.css");
    std::fs::write(
        &fallback,
        render(&gtk.template, &spectra_theme("#8aadf4")).unwrap(),
    )
    .unwrap();
    let fb = |_: &str| Some(fallback.clone());

    let p = peer().await;
    let mut stream = MessageStream::from(&p.client);
    let mut prev = View::default();

    // Nothing rendered: not live, nothing said.
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert!(
        call(
            &p.client,
            "Read",
            &("org.freedesktop.appearance", "color-scheme")
        )
        .await
        .is_err()
    );

    // Live: the theme's mode and accent, then the re-read pulse.
    engine.apply(&spectra_theme("#ff0000"), std::slice::from_ref(&gtk), &fb);
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert_eq!(
        signals(&mut stream, 4).await,
        [
            "color-scheme=1",
            "accent-color=(1,0,0)",
            "reduced-motion=1",
            "reduced-motion=0"
        ]
    );
    let v = call(
        &p.client,
        "Read",
        &("org.freedesktop.appearance", "color-scheme"),
    )
    .await
    .unwrap();
    assert_eq!(u32::try_from(v).unwrap(), 1, "dark");
    assert!(
        call(
            &p.client,
            "Read",
            &("org.gnome.desktop.interface", "gtk-theme")
        )
        .await
        .is_err()
    );

    // Unchanged: quiet.
    tick(&p.server, &root, &mut prev, &p.live).await;
    let accent_only = spectra_theme("#00ff00");
    engine.apply(&accent_only, std::slice::from_ref(&gtk), &fb);
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert_eq!(
        signals(&mut stream, 3).await,
        [
            "accent-color=(0,1,0)",
            "reduced-motion=1",
            "reduced-motion=0"
        ]
    );

    // `off`: gtk.css holds your colours, the portal says nothing of its own
    // (no xdg-desktop-portal here: unset), GTK re-reads.
    engine.off(&fb, &[]);
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert_eq!(
        signals(&mut stream, 4).await,
        [
            "color-scheme=0",
            "accent-color=(-1,-1,-1)",
            "reduced-motion=1",
            "reduced-motion=0"
        ]
    );
    assert!(
        call(
            &p.client,
            "Read",
            &("org.freedesktop.appearance", "color-scheme")
        )
        .await
        .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(root.join("gtk.css")).unwrap(),
        std::fs::read_to_string(&fallback).unwrap()
    );

    // `revert`: the file goes; one more re-read (the import is now missing).
    engine.revert();
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert_eq!(
        signals(&mut stream, 2).await,
        ["reduced-motion=1", "reduced-motion=0"]
    );
    assert!(!root.exists());
    // Nothing else was sent.
    let late = spectra_rt::time::timeout(
        std::time::Duration::from_millis(200),
        signals(&mut stream, 1),
    );
    assert!(late.await.is_err());
}

/// `spectra-theming portal` started after `serve` ended (or before it
/// started at login): the last mode from theming's directory; after `off`
/// nothing of its own.
#[spectra_rt::test]
async fn a_portal_started_later_answers_from_what_serve_left() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("theming");
    let out = Out::new(root.clone());
    let fake = Fake::new(&root);
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let gtk = builtin("gtk").unwrap();
    let mut light = spectra_theme("#ff0000");
    light.mode = "light".into();
    engine.apply(&light, std::slice::from_ref(&gtk), &|_| None);

    let p = peer().await;
    let mut prev = View::default();
    tick(&p.server, &root, &mut prev, &p.live).await;
    let v = call(
        &p.client,
        "Read",
        &("org.freedesktop.appearance", "color-scheme"),
    )
    .await
    .unwrap();
    assert_eq!(u32::try_from(v).unwrap(), 2, "light, as serve left it");

    out.set_off(true).unwrap();
    tick(&p.server, &root, &mut prev, &p.live).await;
    assert!(
        call(
            &p.client,
            "Read",
            &("org.freedesktop.appearance", "color-scheme")
        )
        .await
        .is_err()
    );
}
