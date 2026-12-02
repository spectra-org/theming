// Spectra theming: Zen follows Spectra's colours live.
// Registers each of Spectra's files (zen.css: the browser; zen-web.css: web
// pages, Catppuccin userstyles; vimium.css: Vimium's hints, Vomnibar, HUD)
// as a user sheet (chrome, about: pages, web pages in every content process)
// and re-registers it when it changes; a missing file unregisters it, so
// your own CSS (Stylix) is all that is left.
// A `spectra-mode: light|dark` comment in a file sets web pages'
// prefers-color-scheme (Outlook web and every site with its own light/dark
// switch) through the content-override pref's DEFAULT branch: it is never
// written to prefs.js, a value of your own (user.js, about:config) wins, and
// without the files the default is put back.
// Reads these files, nothing else: no network, nothing saved.
(() => {
        const paths = ["@file@", "@web@", "@vimium@"];
        const maxBytes = 8 * 1024 * 1024;
        try {
            const {
                classes: Cc,
                interfaces: Ci
            } = Components;
            const sss = Cc["@mozilla.org/content/style-sheet-service;1"].getService(Ci.nsIStyleSheetService);
            const io = Cc["@mozilla.org/network/io-service;1"].getService(Ci.nsIIOService);

            // 0 dark, 1 light: Firefox's own values; its default, 2, follows the
            // system (dconf, the portal), which Spectra's mode doesn't reach.
            const prefName = "layout.css.prefers-color-scheme.content-override";
            const modes = {};
            let original = null;
            const scheme = () => {
                const branch = Services.prefs.getDefaultBranch("");
                const mode = Object.values(modes).find(m => m);
                if (original === null) {
                    if (!mode)
                        return;
                    original = branch.getIntPref(prefName, 2);
                }
                const want = mode ? (mode === "light" ? 1 : 0) : original;
                if (branch.getIntPref(prefName, 2) !== want)
                    branch.setIntPref(prefName, want);
                if (!mode)
                    original = null;
            };

            const watch = path => {
                const file = Cc["@mozilla.org/file/local;1"].createInstance(Ci.nsIFile);
                file.initWithPath(path);
                let sheet = null;
                let stamp = "";
                const read = () => {
                    const stream = Cc["@mozilla.org/network/file-input-stream;1"].createInstance(Ci.nsIFileInputStream);
                    stream.init(file, 0x01, 0, 0);
                    const text = Cc["@mozilla.org/intl/converter-input-stream;1"].createInstance(Ci.nsIConverterInputStream);
                    text.init(stream, "UTF-8", 0, 0);
                    let css = "";
                    const chunk = {};
                    while (text.readString(65536, chunk) > 0)
                        css += chunk.value;
                    text.close();
                    return css;
                };
                const now = () => {
                    try {
                        if (!file.exists() || !file.isFile() || file.fileSize > maxBytes)
                            return "";
                        return `${file.lastModifiedTime}:${file.fileSize}`;
                    } catch (e) {
                        return "";
                    }
                };
                return () => {
                    const next = now();
                    if (next === stamp)
                        return;
                    stamp = next;
                    let css = "";
                    try {
                        if (next)
                            css = read();
                    } catch (e) {
                        css = "";
                    }
                    const m = /spectra-mode:\s*(light|dark)/.exec(css.slice(0, 200));
                    modes[path] = m ? m[1] : null;
                    scheme();
                    if (sheet) {
                        sss.unregisterSheet(sheet, sss.USER_SHEET);
                        sheet = null;
                    }
                    if (css) {
                        // A data: URI, so no sheet cache ever hands back an old copy
                        // and content processes need no access to the file.
                        sheet = io.newURI(`data:text/css;charset=utf-8,${encodeURIComponent(css)}`);
                        sss.loadAndRegisterSheet(sheet, sss.USER_SHEET);
                    }
                };
            };
            const applies = paths.filter(p => !p.startsWith("@")).map(watch);
            const apply = () => applies.forEach(a => a());
            apply();
            const timer = Cc["@mozilla.org/timer;1"].createInstance(Ci.nsITimer);
            timer.initWithCallback({
                notify: apply
            }, 1000, Ci.nsITimer.TYPE_REPEATING_SLACK);
            globalThis.spectraThemingTimer = timer;
        } catch (e) {
            Components.utils.reportError(`spectra theming: ${e}`);
        }
    })();
