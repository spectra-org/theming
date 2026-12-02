//! The `zen` target's settings: sites whose frames stay light.

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Zen {
    /// Sites (domains, with their subdomains) whose embedded frames keep a
    /// light `prefers-color-scheme` while the page itself follows Spectra's
    /// mode: a webmail's message frame, so a newsletter looks as designed
    /// and only the page around it goes dark. Every other frame follows the
    /// page. Default: none (Proton Mail has `web.mail = "theme"`).
    pub light_frames: Vec<String>,
}

impl Zen {
    pub fn validate(&self) -> Result<(), String> {
        for d in &self.light_frames {
            let ok = d.contains('.')
                && d.split('.').all(|l| {
                    !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                });
            if !ok {
                return Err(format!(
                    "zen.light_frames: {d:?} is not a domain (like mail.proton.me)"
                ));
            }
        }
        Ok(())
    }

    /// The block zen.css gets: every `iframe` on these domains is a light
    /// scheme, which is what its document's `prefers-color-scheme` follows.
    /// Empty without sites.
    pub fn light_frames_css(&self) -> String {
        if self.light_frames.is_empty() {
            return String::new();
        }
        let sites: Vec<String> = self
            .light_frames
            .iter()
            .map(|d| format!("domain(\"{d}\")"))
            .collect();
        format!(
            "\n/* Frames that stay light (zen.light_frames): a frame's prefers-color-scheme\n * follows its iframe element's color-scheme, not the page's. */\n@-moz-document {} {{\n  iframe:not(#spectra) {{\n    color-scheme: light !important;\n  }}\n}}\n",
            sites.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_one_block_for_the_sites() {
        let z = Zen {
            light_frames: vec!["mail.proton.me".into(), "outlook.live.com".into()],
        };
        let css = z.light_frames_css();
        assert!(
            css.contains(
                "@-moz-document domain(\"mail.proton.me\"), domain(\"outlook.live.com\") {"
            )
        );
        assert!(css.contains("iframe:not(#spectra) {\n    color-scheme: light !important;"));
        assert_eq!(css.matches("@-moz-document").count(), 1);
    }

    #[test]
    fn no_sites_no_block() {
        let z = Zen {
            light_frames: vec![],
        };
        assert_eq!(z.light_frames_css(), "");
    }

    #[test]
    fn default_is_none_and_domains_are_checked() {
        assert!(Zen::default().light_frames.is_empty());
        assert!(Zen::default().validate().is_ok());
        for bad in ["", "proton", "a.b\") {} x{", "a..b", "x y.com"] {
            let z = Zen {
                light_frames: vec![bad.into()],
            };
            assert!(z.validate().is_err(), "{bad}");
        }
    }
}
