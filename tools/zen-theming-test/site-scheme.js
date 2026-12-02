// Test only: how a real site reacts to a live light/dark switch (135).
//   node site-scheme.js <marionette port> <mm-probe dir> <url>...
// Per URL: load in dark, flip the content scheme as the Spectra loader does
// (layout.css.prefers-color-scheme.content-override on the default branch)
// to light and back, reload in light, flip to dark. Each step prints what the
// page shows: matchMedia, <html> attributes, the computed backgrounds, the
// matchMedia queries/listeners/fired events the probe logged, and `doc`
// (performance.timeOrigin: it changes only when the page reloaded).
const net = require("net");
const [port, ext, ...urls] = process.argv.slice(2);
const sock = net.connect(Number(port), "127.0.0.1");
let buf = "";
let id = 0;
const waiting = new Map();
let ready;
const hello = new Promise((r) => (ready = r));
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
            ready();
            continue;
        }
        const [, mid, err, res] = msg;
        const w = waiting.get(mid);
        waiting.delete(mid);
        err ? w.reject(new Error(`${err.error}: ${err.message}`)) : w.resolve(res);
    }
});
const send = (name, params = {}) =>
    new Promise((resolve, reject) => {
        const mid = ++id;
        waiting.set(mid, { resolve, reject });
        const body = JSON.stringify([0, mid, name, params]);
        sock.write(`${Buffer.byteLength(body)}:${body}`);
    });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ctx = (value) => send("Marionette:SetContext", { value });
const js = async (script, args = []) => (await send("WebDriver:ExecuteScript", { script, args })).value;
const mode = async (v) => {
    await ctx("chrome");
    await js(
        "Services.prefs.getDefaultBranch('').setIntPref('layout.css.prefers-color-scheme.content-override', arguments[0]);",
        [v],
    );
    await ctx("content");
};
const probe = () =>
    js(`
    const w = window.wrappedJSObject || window;
    const de = document.documentElement;
    const attrs = {};
    for (const a of de.attributes) if (a.name !== "style") attrs[a.name] = a.value.slice(0, 80);
    const pick = (o) => Object.fromEntries(Object.entries(o || {}).filter(([q]) => /color-scheme/.test(q)));
    let mm = {};
    try { mm = JSON.parse(JSON.stringify(w.__mm)); } catch (e) {}
    return {
        doc: Math.round(performance.timeOrigin),
        dark: matchMedia("(prefers-color-scheme: dark)").matches,
        attrs,
        bodyBg: document.body ? getComputedStyle(document.body).backgroundColor : null,
        htmlBg: getComputedStyle(de).backgroundColor,
        cookies: document.cookie.split("; ").filter(c => /^(PREF|preferred_color_mode|theme)/i.test(c)),
        queries: pick(mm.queries),
        listeners: pick(mm.listeners),
        fired: pick(mm.fired),
    };`);
const show = async (label) => console.log(label.padEnd(16), JSON.stringify(await probe()));

(async () => {
    try {
        await hello;
        await send("WebDriver:NewSession", { capabilities: {} });
        await send("Addon:Install", { path: ext, temporary: true });
        for (const url of urls) {
            console.log("==", url);
            await mode(0);
            await send("WebDriver:Navigate", { url });
            await sleep(9000);
            await show("load dark");
            await mode(1);
            await sleep(3000);
            await show("live -> light");
            await mode(0);
            await sleep(3000);
            await show("live -> dark");
            await mode(1);
            await sleep(1500);
            await send("WebDriver:Refresh");
            await sleep(7000);
            await show("reload in light");
            await mode(0);
            await sleep(3000);
            await show("live -> dark");
        }
        process.exit(0);
    } catch (e) {
        console.error(String(e));
        process.exit(1);
    }
})();
