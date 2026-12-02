// Test only: drives a headless Zen over Marionette (127.0.0.1) and prints what
// the real Vimium's link hints and Vomnibar compute, as one JSON line. Before
// each, the page (and the Vomnibar's page) gets an author `!important` style,
// as your userDefinedLinkHintCss arrives (Vimium injects it as an author sheet).
// Also counts page pixels that change outside the Vomnibar's and the HUD's box
// (screenshots against the page before), and with the Vomnibar closed.
// Usage: node vimium.js <marionette port> <url> [light|dark: the pages' preferred scheme]
const net = require("net");
const [port, url, prefers] = process.argv.slice(2);

const sock = net.connect(Number(port), "127.0.0.1");
let buf = "";
let id = 0;
const waiting = new Map();
let hello;
const helloSeen = new Promise((r) => (hello = r));
sock.setEncoding("utf8");
sock.on("data", (d) => {
    buf += d;
    for (;;) {
        const c = buf.indexOf(":");
        if (c < 0) return;
        const len = Number(buf.slice(0, c));
        if (buf.length < c + 1 + len) return;
        const msg = JSON.parse(buf.slice(c + 1, c + 1 + len));
        buf = buf.slice(c + 1 + len);
        if (!Array.isArray(msg)) {
            hello();
            continue;
        }
        const [, mid, err, res] = msg;
        const w = waiting.get(mid);
        waiting.delete(mid);
        err
            ? w.reject(new Error(`${err.error}: ${err.message}`))
            : w.resolve(res);
    }
});
const send = (name, params = {}) =>
    new Promise((resolve, reject) => {
        const mid = ++id;
        waiting.set(mid, { resolve, reject });
        const body = JSON.stringify([0, mid, name, params]);
        sock.write(`${Buffer.byteLength(body)}:${body}`);
    });
const run = (script, args = []) =>
    send("WebDriver:ExecuteScript", { script, args }).then((r) => r.value);
const keys = (...ks) =>
    send("WebDriver:PerformActions", {
        actions: [
            {
                type: "key",
                id: "kb",
                actions: ks.flatMap((k) => [
                    { type: "keyDown", value: k },
                    { type: "keyUp", value: k },
                ]),
            },
        ],
    });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (script, tries = 40) => {
    for (let i = 0; i < tries; i++) {
        const v = await run(script);
        if (v) return v;
        await sleep(250);
    }
    return null;
};
// VIMIUM_SHOTS=<dir>: also keeps each screenshot there, to look at.
const shot = async (name) => {
    await sleep(400);
    const png = (await send("WebDriver:TakeScreenshot", { full: false })).value;
    if (process.env.VIMIUM_SHOTS)
        require("fs").writeFileSync(
            `${process.env.VIMIUM_SHOTS}/${Date.now()}-${name}.png`,
            Buffer.from(png, "base64"),
        );
    return png;
};
// Pixels of `b` that differ from `a` outside `box` (CSS px, with room for its
// shadow): a Vimium frame must leave the page around its box untouched.
const changedOutside = (a, b, box) =>
    run(
        `const [a, b, box] = arguments; return (async () => {
        const px = async (src) => { const i = new Image(); i.src = "data:image/png;base64," + src; await i.decode();
            const c = document.createElement("canvas"); c.width = i.width; c.height = i.height;
            const g = c.getContext("2d"); g.drawImage(i, 0, 0); return g.getImageData(0, 0, i.width, i.height); };
        const [x, y] = [await px(a), await px(b)];
        const r = devicePixelRatio, m = 24;
        let n = 0;
        for (let j = 0; j < x.height; j++) for (let i = 0; i < x.width; i++) {
            if (box && i >= (box.left - m) * r && i < (box.right + m) * r && j >= (box.top - m) * r && j < (box.bottom + m) * r) continue;
            const k = (j * x.width + i) * 4;
            if (Math.abs(x.data[k] - y.data[k]) + Math.abs(x.data[k + 1] - y.data[k + 1]) + Math.abs(x.data[k + 2] - y.data[k + 2]) > 24) n++;
        }
        return String(n); })();`,
        [a, b, box],
    );
const rect = (el) =>
    `const r = ${el}.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom };`;
const visibleFrame = (cls) =>
    until(`for (const el of document.documentElement.children)
          if (el.shadowRoot) { const f = el.shadowRoot.querySelector("iframe.${cls}"); if (f && f.classList.contains("vimium-ui-component-visible")) return f; }
        return null;`);
const authorStyle = (css) =>
    `const s = document.createElement("style"); s.textContent = ${JSON.stringify(css)}; document.head.appendChild(s);`;

(async () => {
    await helloSeen;
    await send("WebDriver:NewSession", { capabilities: {} });
    if (prefers) {
        await send("Marionette:SetContext", { value: "chrome" });
        await run(
            `Services.prefs.setIntPref("layout.css.prefers-color-scheme.content-override", ${prefers === "dark" ? 0 : 1});`,
        );
        await send("Marionette:SetContext", { value: "content" });
    }
    const out = {};
    try {
        // History for the Vomnibar's rows.
        for (const p of ["spectra-1", "spectra-2", "spectra-3", "spectra-4"])
            await send("WebDriver:Navigate", { url: url + p });
        await send("WebDriver:Navigate", { url });
        out.prefers = await run(
            `return matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";`,
        );
        await run(
            authorStyle(
                "div.vimiumHintMarker { background: rgb(1, 1, 1) !important; } div.vimiumHintMarker span { color: rgb(2, 2, 2) !important; }",
            ),
        );
        // A coloured page, so an opaque frame shows (on white, a white one would not).
        await run(
            authorStyle(
                "html, body { background: rgb(120, 40, 160) !important; min-height: 100vh; }",
            ),
        );
        await sleep(500);
        await keys("f");
        const hint =
            await until(`const m = document.querySelector("div.vimiumHintMarker");
            if (!m) return null;
            const s = getComputedStyle(m), t = getComputedStyle(m.querySelector("span"));
            return { hintBg: s.backgroundColor, hintImage: s.backgroundImage === "none" ? "none" : "gradient", hintText: t.color };`);
        Object.assign(out, hint || { hintBg: "no hints" });
        await keys("");
        const base = await shot("page");
        await keys("o");
        const frame = await visibleFrame("vomnibar-frame");
        if (!frame) {
            out.vomnibar = "no frame";
        } else {
            await send("WebDriver:SwitchToFrame", {
                element: frame[Object.keys(frame)[0]],
            });
            // Styles are computed once the shown frame has laid out.
            await until(
                `const v = document.querySelector("#vomnibar"); return v !== null && getComputedStyle(v).backgroundColor !== "";`,
            );
            await run(
                authorStyle(
                    // Catppuccin's custom CSS also paints the list and its rows' parts.
                    "#vomnibar { background: rgb(3, 3, 3) !important; } #vomnibar ul, #vomnibar-search-area { background: rgb(4, 4, 4) !important; }" +
                        " #vomnibar li .url { color: rgb(5, 5, 5) !important; } #vomnibar li .title { color: rgb(6, 6, 6) !important; }" +
                        " #vomnibar li .source { color: rgb(7, 7, 7) !important; } #vomnibar li .match { color: rgb(8, 8, 8) !important; }" +
                        " #vomnibar li.selected { background-color: rgb(9, 9, 9) !important; }",
                ),
            );
            Object.assign(
                out,
                await run(`const v = getComputedStyle(document.querySelector("#vomnibar"));
                    return { frameUrl: location.protocol, vomnibarBg: v.backgroundColor, vomnibarText: v.color,
                        inputBg: getComputedStyle(document.querySelector("#vomnibar input")).backgroundColor,
                        scheme: getComputedStyle(document.documentElement).colorScheme };`),
            );
            const inner = await run(
                rect("document.querySelector('#vomnibar')"),
            );
            await send("WebDriver:SwitchToParentFrame");
            const outer = await run(rect("arguments[0]"), [frame]);
            out.vomnibarOutside = await changedOutside(
                base,
                await shot("vomnibar"),
                {
                    left: outer.left + inner.left,
                    top: outer.top + inner.top,
                    right: outer.left + inner.right,
                    bottom: outer.top + inner.bottom,
                },
            );
            // Rows past the selected first one: history matches for "spectra".
            await send("WebDriver:SwitchToFrame", {
                element: frame[Object.keys(frame)[0]],
            });
            await keys(..."spectra");
            Object.assign(
                out,
                (await until(`const rows = document.querySelectorAll("#vomnibar li");
                    if (rows.length < 3) return null;
                    const css = (el) => (el ? getComputedStyle(el) : null);
                    const row = rows[1], c = (sel, p) => { const s = css(row.querySelector(sel)); return s ? s[p] : "none"; };
                    const bg = (el) => { for (; el; el = el.parentElement) { const b = css(el).backgroundColor; if (b !== "rgba(0, 0, 0, 0)") return b; } return "none"; };
                    return { rows: String(rows.length), rowBg: bg(row), lastRowBg: bg(rows[rows.length - 1]),
                        rowTitle: c(".title", "color"), rowUrl: c(".url", "color"), rowSource: c(".source", "color"),
                        rowMatch: c(".match", "color") };`)) || {
                    rows: "too few",
                },
            );
            await keys("", "");
            Object.assign(
                out,
                (await until(`const s = document.querySelector("#vomnibar li.selected");
                    return s && { selectedBg: getComputedStyle(s).backgroundColor, selectedUrl: getComputedStyle(s.querySelector(".url")).color };`)) || {
                    selectedBg: "none",
                },
            );
            await send("WebDriver:SwitchToParentFrame");
            await keys("");
        }
        out.closedChanged = await changedOutside(
            base,
            await shot("closed"),
            null,
        );
        // The HUD: find mode's bar.
        await keys("/");
        const hud = await visibleFrame("vimium-hud-frame");
        if (!hud) {
            out.hud = "no frame";
        } else {
            await sleep(500);
            out.hudOutside = await changedOutside(
                base,
                await shot("hud"),
                await run(rect("arguments[0]"), [hud]),
            );
            await keys("");
        }
    } catch (e) {
        out.error = String(e.message || e);
    }
    await send("WebDriver:DeleteSession").catch(() => {});
    process.stdout.write(`${JSON.stringify(out)}\n`);
    sock.end();
    process.exit(0);
})().catch((e) => {
    process.stdout.write(`${JSON.stringify({ error: String(e) })}\n`);
    process.exit(0);
});
