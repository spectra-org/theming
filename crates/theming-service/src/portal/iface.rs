//! `org.freedesktop.impl.portal.Settings`, the backend side xdg-desktop-portal
//! asks (it merges backends in the order portals.conf names them). Only
//! `org.freedesktop.appearance` `color-scheme` and `accent-color`, only while
//! the gtk target is live; anything else is "not found", so the next backend
//! (gtk's, from your own settings) answers.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zbus::interface;
use zbus::object_server::SignalEmitter;
use zbus::{OwnedVariant, Variant};

use super::appearance::{ACCENT, Appearance, COLOR_SCHEME, NAMESPACE, wanted};

pub const NAME: &str = "org.freedesktop.impl.portal.desktop.spectra";
pub const PATH: &str = "/org/freedesktop/portal/desktop";

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.portal.Error")]
pub enum PortalError {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotFound(String),
}

pub struct Settings {
    pub live: Arc<Mutex<Option<Appearance>>>,
}

pub fn value(a: &Appearance, key: &str) -> Option<OwnedVariant> {
    let v = match key {
        COLOR_SCHEME => Variant::U32(a.color_scheme()),
        ACCENT => Variant::from((a.accent[0], a.accent[1], a.accent[2])),
        _ => return None,
    };
    OwnedVariant::try_from(v).ok()
}

impl Settings {
    fn current(&self) -> Option<Appearance> {
        *self.live.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[interface(name = "org.freedesktop.impl.portal.Settings")]
impl Settings {
    async fn read_all(
        &self,
        namespaces: Vec<String>,
    ) -> HashMap<String, HashMap<String, OwnedVariant>> {
        let mut all = HashMap::new();
        if let Some(a) = self.current()
            && wanted(&namespaces, NAMESPACE)
        {
            let keys = [COLOR_SCHEME, ACCENT]
                .into_iter()
                .filter_map(|k| Some((k.to_string(), value(&a, k)?)))
                .collect();
            all.insert(NAMESPACE.to_string(), keys);
        }
        all
    }

    async fn read(&self, namespace: &str, key: &str) -> Result<OwnedVariant, PortalError> {
        self.current()
            .filter(|_| namespace == NAMESPACE)
            .and_then(|a| value(&a, key))
            .ok_or_else(|| PortalError::NotFound(format!("{namespace} {key}")))
    }

    #[zbus(signal)]
    pub async fn setting_changed(
        emitter: &SignalEmitter<'_>,
        namespace: &str,
        key: &str,
        value: Variant<'_>,
    ) -> zbus::Result<()>;

    #[zbus(property)]
    async fn version(&self) -> u32 {
        2
    }
}
