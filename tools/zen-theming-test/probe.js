// Test only (after the loader): writes what the first browser window and an
// about:preferences tab compute to @out@, twice a second. Also plays Zen's
// workspace switch: an inline `--zen-primary-color … !important` on the root,
// as Zen's gradient code writes it.
(() => {
        const {
            classes: Cc,
            interfaces: Ci
        } = Components;
        const out = Cc["@mozilla.org/file/local;1"].createInstance(Ci.nsIFile);
        out.initWithPath("@out@");
        const write = text => {
            const tmp = out.parent.clone();
            tmp.append(`${out.leafName}.tmp`);
            const s = Cc["@mozilla.org/network/file-output-stream;1"].createInstance(Ci.nsIFileOutputStream);
            s.init(tmp, 0x02 | 0x08 | 0x20, 0o644, 0);
            const c = Cc["@mozilla.org/intl/converter-output-stream;1"].createInstance(Ci.nsIConverterOutputStream);
            c.init(s, "UTF-8");
            c.writeString(text);
            c.close();
            tmp.moveTo(null, out.leafName);
        };
        // Spectra's sheets in a document (0 or 1).
        const sheets = doc => String(doc.defaultView.InspectorUtils.getAllStyleSheets(doc, false).filter(s => s.href && s.href.startsWith("data:text/css") && s.href.includes("spectra")).length);
        // Every element matching `sel` in the document and all shadow trees below it.
        const deepAll = (root, sel) => {
            let found = Array.from(root.querySelectorAll(sel));
            for (const el of root.querySelectorAll("*")) {
                if (el.shadowRoot)
                    found = found.concat(deepAll(el.shadowRoot, sel));
            }
            return found;
        };
        // The nav items (moz-page-nav-button) and a plain button: their real
        // <button>s sit in shadow trees, where a `:root … button` rule can't reach.
        const controls = (doc, p) => {
            const w = doc.defaultView;
            // Shown ones only, transitions finished: a background tab never ticks them.
            const shown = b => {
                if (b.getClientRects().length === 0)
                    return false;
                b.getAnimations().forEach(a => a.finish());
                return true;
            };
            const navs = deepAll(doc, "moz-page-nav-button").map(h => h.shadowRoot && h.shadowRoot.querySelector("button")).filter(b => b && shown(b));
            const sel = navs.find(b => b.matches("[selected]"));
            const idle = navs.find(b => !b.matches("[selected]"));
            const button = deepAll(doc, "button").find(b => !(b.getRootNode().host && b.getRootNode().host.localName === "moz-page-nav-button") && shown(b));
            const r = {};
            r[`${p}NavBg`] = idle ? w.getComputedStyle(idle).backgroundColor : null;
            r[`${p}NavSelBg`] = sel ? w.getComputedStyle(sel).backgroundColor : null;
            r[`${p}NavSelColor`] = sel ? w.getComputedStyle(sel).color : null;
            r[`${p}ButtonBg`] = button ? w.getComputedStyle(button).backgroundColor : null;
            return r;
        };
        // WCAG ratio of a computed colour (rgb(), rgba() or color(srgb …), alpha
        // blended over the surface) against the surface.
        const rgba = c => {
            const n = c.match(/[\d.]+/g).map(Number);
            const k = c.startsWith("color(") ? 1 : 255;
            return [n[0] / k, n[1] / k, n[2] / k, n.length > 3 ? n[3] : 1];
        };
        const lum = v => {
            const l = v.map(n => (n <= 0.03928 ? n / 12.92 : Math.pow((n + 0.055) / 1.055, 2.4)));
            return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
        };
        const ratio = (fg, bg) => {
            const f = rgba(fg);
            const b = rgba(bg);
            const x = lum(f.slice(0, 3).map((n, i) => n * f[3] + b[i] * (1 - f[3])));
            const y = lum(b.slice(0, 3));
            return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
        };
        // Toolbar button icons, an essentials tab and the workspace buttons against
        // the sheet's base00: "ok" at 3:1, else the worst ratio.
        const chromeContrast = (win, doc, root) => {
            const bg = win.getComputedStyle(root).getPropertyValue("--spectra-base00").trim();
            const rgb = h => "rgb(" + [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)).join(",") + ")";
            if (!bg.startsWith("#"))
                return {};
            if (!win.spectraEss) {
                win.spectraEss = win.gBrowser.addTrustedTab("about:blank");
                win.spectraEss.setAttribute("zen-essential", "true");
            }
            const grade = (els, prop) => {
                const rs = els.filter(e => e).map(e => ratio(win.getComputedStyle(e)[prop], rgb(bg)));
                return rs.length === 0 ? "none" : Math.min(...rs) >= 3 ? "ok" : "low:" + Math.min(...rs).toFixed(1) + els.filter(e => e).map(e => win.getComputedStyle(e)[prop]).join("/");
            };
            const q = s => Array.from(doc.querySelectorAll(s));
            // Glance's side buttons, from Zen's own template: icon against the
            // button's fill, not base00 (Zen draws them inverted).
            if (!win.spectraGlance) {
                const t = doc.getElementById("zen-glance-sidebar-template");
                win.spectraGlance = t ? doc.getElementById("browser").appendChild(t.content.querySelector(".zen-glance-sidebar-container").cloneNode(true)) : null;
            }
            const glance = win.spectraGlance ? Array.from(win.spectraGlance.querySelectorAll(".zen-glance-sidebar-open, .zen-glance-sidebar-split")) : [];
            const glanceRs = glance.map(b => {
                const s = win.getComputedStyle(b.querySelector(".toolbarbutton-icon") || b);
                const fg = s.fill.startsWith("rgb") || s.fill.startsWith("color(") ? s.fill : s.color;
                return ratio(fg, win.getComputedStyle(b).backgroundColor);
            });
            return {
                ctrGlance: glanceRs.length === 0 ? "none" : Math.min(...glanceRs) >= 3 ? "ok" : "low:" + Math.min(...glanceRs).toFixed(1),
                ctrIcons: grade(q("#back-button .toolbarbutton-icon, #reload-button .toolbarbutton-icon, #PanelUI-menu-button .toolbarbutton-icon"), "fill"),
                ctrEssentials: grade([win.spectraEss], "color"),
                ctrWorkspaces: grade(q(".zen-workspace-button, #zen-workspaces-button .toolbarbutton-text, .zen-current-workspace-indicator-icon"), "color")
            };
        };
        let prefsTab = null;
        let addonsTab = null;
        const probe = win => {
            const doc = win.document;
            const root = doc.documentElement;
            root.style.setProperty("--zen-primary-color", "#123456", "important");
            const css = (el, p) => (el ? win.getComputedStyle(el).getPropertyValue(p).trim() : null);
            const r = {
                spectraBase0D: css(root, "--spectra-base0D"),
                sheets: sheets(doc),
                zenPrimary: css(root, "--zen-primary-color"),
                zenColorsPrimary: css(root, "--zen-colors-primary"),
                inlinePrimary: root.style.getPropertyValue("--zen-primary-color"),
                urlbar: css(doc.querySelector(".urlbar-input-container"), "background-color")
            };
            Object.assign(r, chromeContrast(win, doc, root));
            if (!prefsTab)
                prefsTab = win.gBrowser.addTrustedTab("about:preferences");
            const pdoc = prefsTab.linkedBrowser.contentDocument;
            if (pdoc && pdoc.readyState === "complete") {
                const proot = pdoc.documentElement;
                const pcss = p => pdoc.defaultView.getComputedStyle(proot).getPropertyValue(p).trim();
                r.prefsUrl = pdoc.documentURI;
                r.prefsSpectra = pcss("--spectra-base0D");
                r.prefsBg = pcss("background-color");
                r.prefsAccent = pcss("--color-accent-primary");
                Object.assign(r, controls(pdoc, "prefs"));
            }
            if (!addonsTab)
                addonsTab = win.gBrowser.addTrustedTab("about:addons");
            const adoc = addonsTab.linkedBrowser.contentDocument;
            if (adoc && adoc.readyState === "complete") {
                const aroot = adoc.documentElement;
                const acss = p => adoc.defaultView.getComputedStyle(aroot).getPropertyValue(p).trim();
                r.addonsBg = acss("background-color");
                r.addonsAccent = acss("--color-accent-primary");
                r.addonsZenPrimary = acss("--zen-primary-color");
                Object.assign(r, controls(adoc, "addons"));
            }
            write(JSON.stringify(r));
        };
        const seen = {
            observe(win) {
                const timer = Cc["@mozilla.org/timer;1"].createInstance(Ci.nsITimer);
                const tick = () => {
                    try {
                        probe(win);
                    } catch (e) {
                        write(JSON.stringify({
                            error: String(e)
                        }));
                    }
                };
                timer.initWithCallback({
                    notify: tick
                }, 500, Ci.nsITimer.TYPE_REPEATING_SLACK);
                globalThis.spectraProbeTimer = timer;
            }
        };
        globalThis.spectraProbeSeen = seen;
        Cc["@mozilla.org/observer-service;1"].getService(Ci.nsIObserverService).addObserver(seen, "browser-delayed-startup-finished");
    })();
