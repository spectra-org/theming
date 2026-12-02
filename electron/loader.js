// Spectra theming for an Electron app: its colours from Spectra's file,
// live. `spectra-theming electron` adds this to the app's app.asar (with a
// small main that calls it, then the app's own main). In the main process it
// inserts `$XDG_STATE_HOME/spectra/theming/<name>.css` into every page of
// the app and replaces it when the file changes (inotify on the folder; a
// poll every 2 s while the folder is missing). Without the file nothing is
// inserted: the app's own look. Nothing is saved, nothing else is read.
// An author sheet (Electron removes only those) placed before the page's
// own: the templates win by `!important` and specificity, not by order.
// A `spectra-mode: light|dark` comment in the file sets Electron's
// nativeTheme.themeSource, so an app following the system (Signal's
// "System" theme, prefers-color-scheme) follows Spectra's mode; back to
// "system" without the file. Only while nobody else set it: an app's own
// explicit choice (Signal's Light or Dark) is left alone.
"use strict";

const { app, nativeTheme } = require("electron");
const fs = require("fs");
const os = require("os");
const path = require("path");

const MAX_BYTES = 4 << 20;
const SETTLE_MS = 60;
const RETRY_MS = 2000;

module.exports = function spectraTheming(name) {
    const state =
        process.env.XDG_STATE_HOME ||
        path.join(os.homedir(), ".local", "state");
    const dir =
        process.env.SPECTRA_THEMING_DIR ||
        path.join(state, "spectra", "theming");
    const base = `${name}.css`;
    const file = path.join(dir, base);

    function read() {
        try {
            const st = fs.statSync(file);
            return st.isFile() && st.size <= MAX_BYTES
                ? fs.readFileSync(file, "utf8")
                : null;
        } catch {
            return null;
        }
    }

    let css = read();
    let ours = "system";

    function followMode() {
        const m = css && /spectra-mode:\s*(light|dark)/.exec(css);
        const want = m ? m[1] : "system";
        try {
            const now = nativeTheme.themeSource;
            if (want !== now && (now === ours || now === "system")) {
                nativeTheme.themeSource = want;
            }
            ours = want;
        } catch {}
    }
    followMode();
    // Per page: the inserted sheet's key, and a queue so changes apply in order.
    const pages = new Map();

    function put(wc) {
        const p = pages.get(wc);
        if (!p) return;
        const want = css;
        p.queue = p.queue
            .then(async () => {
                if (wc.isDestroyed() || p.css === want) return;
                const old = p.key;
                p.key = want === null ? null : await wc.insertCSS(want);
                p.css = want;
                if (old !== null) await wc.removeInsertedCSS(old);
            })
            .catch(() => {});
    }

    app.on("web-contents-created", (_event, wc) => {
        pages.set(wc, { key: null, css: null, queue: Promise.resolve() });
        // A navigation drops inserted sheets: insert again on every new page.
        wc.on("dom-ready", () => {
            const p = pages.get(wc);
            if (!p || wc.getURL().startsWith("devtools:")) return;
            p.key = null;
            p.css = null;
            put(wc);
        });
        wc.once("destroyed", () => pages.delete(wc));
    });

    let watcher = null;
    let watchedIno = null;
    let settle = null;

    function stop() {
        if (watcher) watcher.close();
        watcher = null;
        watchedIno = null;
    }

    function arm() {
        if (watcher) return;
        try {
            watchedIno = fs.statSync(dir).ino;
            watcher = fs.watch(dir, { persistent: false }, (_kind, f) => {
                if (!f || f === base || f === path.basename(dir)) changed();
            });
            watcher.on("error", () => {
                stop();
                changed();
            });
        } catch {
            stop();
            setTimeout(() => {
                arm();
                if (watcher) changed();
            }, RETRY_MS).unref();
        }
    }

    function changed() {
        clearTimeout(settle);
        settle = setTimeout(() => {
            // The folder removed (and perhaps made again): watch the new one.
            let ino = null;
            try {
                ino = fs.statSync(dir).ino;
            } catch {}
            if (ino !== watchedIno) {
                stop();
                arm();
            }
            const next = read();
            if (next === css) return;
            css = next;
            followMode();
            for (const wc of pages.keys()) put(wc);
        }, SETTLE_MS);
        settle.unref();
    }

    arm();
};
