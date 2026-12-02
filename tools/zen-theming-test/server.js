// Test only: answers every request through the browser's proxy setting with
// one page (any host) that reports its computed colours to /report, which
// lands in `<argv[3]>.<host>`. No network: only 127.0.0.1.
const http = require("http");
const fs = require("fs");
const [port, out] = process.argv.slice(2);
const page = `<!doctype html><html><head><style>
:root { --bg: rgb(255, 255, 255); }
body { background: var(--bg); color: rgb(0, 0, 0); margin: 0; }
a { color: rgb(0, 0, 238); }
.icon { width: 40px; height: 40px; background: rgb(10, 10, 10); }
.mq { color: rgb(1, 1, 1); }
@media (prefers-color-scheme: dark) { .mq { color: rgb(2, 2, 2); } }
</style></head><body><a href="#">link</a><div class="icon"></div><div class="mq"></div><script>
// What a page with its own light/dark sees without a reload: the "change"
// event (most sites' switch) and an @media rule.
let changes = 0;
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => changes++);
setInterval(() => {
  const root = getComputedStyle(document.documentElement);
  const r = {
    host: location.host,
    dark: String(matchMedia("(prefers-color-scheme: dark)").matches),
    media: getComputedStyle(document.querySelector(".mq")).color === "rgb(2, 2, 2)" ? "dark" : "light",
    changes,
    bodyBg: getComputedStyle(document.body).backgroundColor,
    accent: root.getPropertyValue("--accent").trim(),
    link: getComputedStyle(document.querySelector("a")).color,
    filter: getComputedStyle(document.querySelector(".icon")).filter.includes("flood-color") ? "flood" : "none",
  };
  fetch("/report?" + encodeURIComponent(JSON.stringify(r))).catch(() => {});
}, 300);
</script></body></html>`;

http.createServer((req, res) => {
    const u = new URL(req.url, "http://x");
    if (u.pathname === "/" && (req.headers.host || "").startsWith("mail.")) {
        res.writeHead(200, {
            "Content-Type": "text/html"
        }).end(fs.readFileSync(__dirname + "/mail.html"));
        return;
    }
    const own = {
        "/frames": "frames",
        "/inner": "inner",
        "/proton-mail": "proton-mail"
    }[u.pathname];
    if (own) {
        res.writeHead(200, {
            "Content-Type": "text/html"
        }).end(fs.readFileSync(`${__dirname}/${own}.html`));
        return;
    }
    if (u.pathname === "/report") {
        const text = decodeURIComponent(u.search.slice(1));
        const host = JSON.parse(text).host.replace(/[^a-z.]/g, "");
        fs.writeFileSync(`${out}.${host}`, text);
        res.writeHead(204).end();
        return;
    }
    res.writeHead(200, {
        "Content-Type": "text/html"
    }).end(page);
}).listen(Number(port), "127.0.0.1");
