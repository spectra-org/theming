// Test only: what Dark Reader's "system" automation sees. It asks
// matchMedia("(prefers-color-scheme: dark)") in its background page and
// listens for "change"; this reports both (the count of change events) to
// the test server as host ext.test.
const query = matchMedia("(prefers-color-scheme: dark)");
let changes = 0;
const report = () => fetch("http://ext.test/report?" + encodeURIComponent(JSON.stringify({
        host: "ext.test",
        dark: String(query.matches),
        changes: String(changes)
    }))).catch(() => {});
query.addEventListener("change", () => {
    changes++;
    report();
});
setInterval(report, 300);
