// Test only: one step over Marionette (127.0.0.1).
//   node marionette.js <port> install <extension folder>
//     a temporary add-on, as about:debugging installs one (unsigned is fine)
//   node marionette.js <port> pref <name> <int>
//     an int pref from the chrome context (needs MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1)
const net = require("net");
const [port, cmd, ...args] = process.argv.slice(2);
const sock = net.connect(Number(port), "127.0.0.1");
let buf = "";
let id = 0;
const waiting = new Map();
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
            go();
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
const go = async () => {
    try {
        await send("WebDriver:NewSession", { capabilities: {} });
        if (cmd === "install") {
            const r = await send("Addon:Install", { path: args[0], temporary: true });
            console.log(`installed ${r.value}`);
        } else if (cmd === "pref") {
            await send("Marionette:SetContext", { value: "chrome" });
            await send("WebDriver:ExecuteScript", {
                script: "Services.prefs.setIntPref(arguments[0], arguments[1]);",
                args: [args[0], Number(args[1])],
            });
        } else {
            throw new Error(`unknown step ${cmd}`);
        }
        process.exit(0);
    } catch (e) {
        console.error(String(e));
        process.exit(1);
    }
};
