//! The dconf keys (the dconf target's, and the cursor target's
//! `cursor-theme`): the one place theming changes a setting
//! of yours, through the Runner (`dconf read|write|reset`), never anything
//! but `dconf::KEYS`. The value before theming is kept in the manifest and
//! put back by `off` and `revert`. A key changed by someone else since
//! theming wrote it (you, a Home Manager switch) is yours: it becomes the
//! value put back later, and a restore leaves it as it is.

use spectra_theming_core::dconf::{KEYS, owner};
use spectra_theming_core::manifest::Setting;

use super::Engine;

fn argv(command: &[String], rest: &[&str]) -> Vec<String> {
    command
        .iter()
        .cloned()
        .chain(rest.iter().map(|s| s.to_string()))
        .collect()
}

impl Engine<'_> {
    /// Brings the keys in line with `want` (key, GVariant text); every key
    /// theming set that `want` leaves out gets its prior value back.
    pub fn settings(&self, want: &[(String, String)], command: &[String]) {
        let mut m = self.out.manifest();
        let before = m.settings.clone();
        for s in before
            .iter()
            .filter(|s| !want.iter().any(|(k, _)| *k == s.key))
        {
            self.put_back(s);
            m.settings.retain(|x| x.key != s.key);
        }
        for (key, value) in want {
            if !KEYS.contains(&key.as_str()) {
                eprintln!("theming: dconf: {key} is not a key theming writes");
                continue;
            }
            let now = match self.read(command, key) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("theming: dconf: {e}");
                    continue;
                }
            };
            let had = m.settings.iter().find(|s| s.key == *key);
            let prior = match had {
                Some(s) if now.as_deref() == Some(s.value.as_str()) => s.prior.clone(),
                _ => now.clone(),
            };
            if now.as_deref() != Some(value.as_str())
                && let Err(e) = self.run.command(&argv(command, &["write", key, value]))
            {
                eprintln!("theming: dconf: {e}");
                continue;
            }
            m.settings.retain(|s| s.key != *key);
            m.settings.push(Setting {
                target: owner(key).into(),
                key: key.clone(),
                prior,
                value: value.clone(),
                command: command.to_vec(),
            });
        }
        m.settings.sort_by(|a, b| a.key.cmp(&b.key));
        if m.settings != before {
            self.save(&m);
        }
    }

    /// After a Home Manager switch wrote `switched` (key, GVariant text)
    /// over keys theming holds (Stylix's `color-scheme`): theming's value
    /// back, the prior kept, since the switch's value is your declared base,
    /// not a change of yours. A key holding anything else, one the switch
    /// does not declare or one theming has not written yet, is left alone.
    pub fn after_switch(&self, want: &[(String, String)], switched: &[(String, String)]) {
        let mut m = self.out.manifest();
        let before = m.settings.clone();
        for s in m.settings.iter_mut() {
            let value = want.iter().find(|(k, _)| *k == s.key).map(|(_, v)| v);
            let declared = switched.iter().find(|(k, _)| *k == s.key).map(|(_, v)| v);
            let (Some(value), Some(declared)) = (value, declared) else {
                continue;
            };
            match self.read(&s.command, &s.key) {
                Ok(Some(now)) if now == *declared && now != *value => {
                    let w = argv(&s.command, &["write", &s.key, value]);
                    match self.run.command(&w) {
                        Ok(()) => s.value = value.clone(),
                        Err(e) => eprintln!("theming: dconf: {e}"),
                    }
                }
                Ok(_) => {}
                Err(e) => eprintln!("theming: dconf: {e}"),
            }
        }
        if m.settings != before {
            self.save(&m);
        }
    }

    /// The key's value before theming, while it still holds theming's.
    fn put_back(&self, s: &Setting) {
        match self.read(&s.command, &s.key) {
            Ok(Some(v)) if v == s.value => {
                let r = match &s.prior {
                    Some(p) => self.run.command(&argv(&s.command, &["write", &s.key, p])),
                    None => self.run.command(&argv(&s.command, &["reset", &s.key])),
                };
                if let Err(e) = r {
                    eprintln!("theming: dconf: {e}");
                }
            }
            Ok(_) => eprintln!("theming: dconf {} changed outside theming; left", s.key),
            Err(e) => eprintln!("theming: dconf: {e}"),
        }
    }

    /// `None`: the key is unset (dconf prints nothing).
    fn read(&self, command: &[String], key: &str) -> Result<Option<String>, String> {
        let out = self.run.filter(&argv(command, &["read", key]), "")?;
        let v = out.trim();
        Ok((!v.is_empty()).then(|| v.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use spectra_theming_core::dconf::{COLOR_SCHEME, ICON_THEME};

    use super::super::tests::Fake;
    use crate::engine::Engine;
    use crate::out::Out;

    fn cmd() -> Vec<String> {
        vec!["dconf".into()]
    }

    fn kv(k: &str, v: &str) -> (String, String) {
        (k.into(), v.into())
    }

    fn db(f: &Fake) -> Vec<(String, String)> {
        f.dconf.lock().unwrap().clone().into_iter().collect()
    }

    #[test]
    fn writes_keeps_the_prior_and_puts_it_back_at_off_and_revert() {
        let d = tempfile::tempdir().unwrap();
        let out = Out::new(d.path().join("theming"));
        let fake = Fake::new(out.root());
        fake.dconf
            .lock()
            .unwrap()
            .insert(COLOR_SCHEME.into(), "'prefer-dark'".into());
        let e = Engine {
            out: &out,
            run: &fake,
        };

        e.settings(
            &[
                kv(COLOR_SCHEME, "'prefer-light'"),
                kv(ICON_THEME, "'Papirus-Light'"),
            ],
            &cmd(),
        );
        assert_eq!(
            db(&fake),
            [
                kv(COLOR_SCHEME, "'prefer-light'"),
                kv(ICON_THEME, "'Papirus-Light'")
            ]
        );
        let m = out.manifest();
        assert_eq!(m.settings[0].prior.as_deref(), Some("'prefer-dark'"));
        assert_eq!(m.settings[1].prior, None, "icon-theme was unset");

        // The mode flips: the prior stays yours, not theming's last value.
        e.settings(
            &[
                kv(COLOR_SCHEME, "'prefer-dark'"),
                kv(ICON_THEME, "'Papirus-Dark'"),
            ],
            &cmd(),
        );
        assert_eq!(
            out.manifest().settings[0].prior.as_deref(),
            Some("'prefer-dark'")
        );

        // Unchanged: nothing written.
        let n = fake.calls().len();
        e.settings(
            &[
                kv(COLOR_SCHEME, "'prefer-dark'"),
                kv(ICON_THEME, "'Papirus-Dark'"),
            ],
            &cmd(),
        );
        assert!(
            fake.calls()[n..].iter().all(|c| c.starts_with("filter")),
            "reads only"
        );

        // `off` (here through the engine's off): your values back, entries gone.
        e.off(&|_| None, &[]);
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-dark'")]);
        assert!(out.manifest().settings.is_empty());

        // `on` again, then a revert: the same.
        out.set_off(false).unwrap();
        e.settings(&[kv(COLOR_SCHEME, "'prefer-light'")], &cmd());
        e.revert();
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-dark'")]);
        assert!(!out.root().exists());
    }

    #[test]
    fn a_key_changed_outside_theming_is_yours() {
        let d = tempfile::tempdir().unwrap();
        let out = Out::new(d.path().join("theming"));
        let fake = Fake::new(out.root());
        let e = Engine {
            out: &out,
            run: &fake,
        };
        e.settings(&[kv(COLOR_SCHEME, "'prefer-light'")], &cmd());
        // Something else writes the key meanwhile (gsettings, a switch
        // without the after-switch step).
        fake.dconf
            .lock()
            .unwrap()
            .insert(COLOR_SCHEME.into(), "'default'".into());
        e.settings(&[kv(COLOR_SCHEME, "'prefer-dark'")], &cmd());
        assert_eq!(
            out.manifest().settings[0].prior.as_deref(),
            Some("'default'"),
            "the newer value is the one put back"
        );
        // You change it while theming runs: a revert leaves it.
        fake.dconf
            .lock()
            .unwrap()
            .insert(COLOR_SCHEME.into(), "'prefer-light'".into());
        e.revert();
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-light'")]);
    }

    /// Stylix's gnome target writes `color-scheme` at every switch; the
    /// step after it puts theming's value back and keeps your prior.
    #[test]
    fn after_a_switch_theming_value_is_back_and_the_prior_kept() {
        let d = tempfile::tempdir().unwrap();
        let out = Out::new(d.path().join("theming"));
        let fake = Fake::new(out.root());
        let e = Engine {
            out: &out,
            run: &fake,
        };
        let switched = [kv(COLOR_SCHEME, "'default'")];
        // Before theming ever wrote the key: nothing (serve records the prior).
        e.after_switch(&[kv(COLOR_SCHEME, "'prefer-light'")], &switched);
        assert!(db(&fake).is_empty() && out.manifest().settings.is_empty());

        e.settings(&[kv(COLOR_SCHEME, "'prefer-light'")], &cmd());
        let set = |v: &str| {
            fake.dconf
                .lock()
                .unwrap()
                .insert(COLOR_SCHEME.into(), v.into());
        };
        set("'default'");
        e.after_switch(&[kv(COLOR_SCHEME, "'prefer-light'")], &switched);
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-light'")]);
        assert_eq!(out.manifest().settings[0].prior, None, "still unset before");

        // The mode changed while serve was not running: the theme's value.
        set("'default'");
        e.after_switch(&[kv(COLOR_SCHEME, "'prefer-dark'")], &switched);
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-dark'")]);
        assert_eq!(out.manifest().settings[0].value, "'prefer-dark'");

        // A value the switch does not declare is yours: left alone.
        set("'prefer-light'");
        e.after_switch(&[kv(COLOR_SCHEME, "'prefer-dark'")], &switched);
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-light'")]);
        // The target off (no want): nothing written either.
        set("'default'");
        e.after_switch(&[], &switched);
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'default'")]);

        // The revert puts back the prior from before theming, not the switch's.
        set("'prefer-dark'");
        e.revert();
        assert!(db(&fake).is_empty(), "reset: it was unset before theming");
    }

    #[test]
    fn the_target_turned_off_puts_back_and_other_keys_are_refused() {
        let d = tempfile::tempdir().unwrap();
        let out = Out::new(d.path().join("theming"));
        let fake = Fake::new(out.root());
        let e = Engine {
            out: &out,
            run: &fake,
        };
        e.settings(
            &[
                kv(COLOR_SCHEME, "'prefer-light'"),
                kv("/org/gnome/desktop/interface/gtk-theme", "'x'"),
            ],
            &cmd(),
        );
        assert_eq!(db(&fake), [kv(COLOR_SCHEME, "'prefer-light'")]);
        e.settings(&[], &cmd());
        assert!(db(&fake).is_empty(), "unset before: reset");
        assert!(
            fake.calls()
                .contains(&format!("command dconf reset {COLOR_SCHEME}"))
        );
    }
}
