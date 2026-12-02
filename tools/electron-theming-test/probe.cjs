// Test only (run.sh adds it with `--also`): every 300 ms, each page's
// computed colours as JSON lines into $SPECTRA_PROBE, its console beside it.
"use strict";
const { app, webContents } = require("electron");
const fs = require("fs");

const out = process.env.SPECTRA_PROBE;
const extra = process.env.SPECTRA_PROBE_JS || "({})";
const js = `(() => {
  const s = (el) => (el ? getComputedStyle(el) : null);
  const root = s(document.documentElement);
  return JSON.stringify(Object.assign({
    url: location.href,
    body: s(document.body) ? s(document.body).backgroundColor : null,
    probe: root ? root.getPropertyValue("--spectra-probe").trim() : null,
    dark: matchMedia("(prefers-color-scheme: dark)").matches,
  }, ${extra}));
})()`;

if (out) {
    app.on("web-contents-created", (_e, wc) => {
        wc.on("console-message", (e) =>
            fs.appendFileSync(`${out}.console`, `${e.message}\n`),
        );
    });
    app.whenReady().then(() => {
        setInterval(async () => {
            const lines = [];
            for (const wc of webContents.getAllWebContents()) {
                if (wc.isDestroyed()) continue;
                const late = new Promise((_, no) =>
                    setTimeout(() => no(new Error("no answer")), 1000),
                );
                try {
                    lines.push(
                        await Promise.race([wc.executeJavaScript(js), late]),
                    );
                } catch (e) {
                    lines.push(
                        JSON.stringify({ url: wc.getURL(), error: String(e) }),
                    );
                }
            }
            fs.writeFileSync(`${out}.tmp`, lines.join("\n") + "\n");
            fs.renameSync(`${out}.tmp`, out);
        }, 300);
    });
}
