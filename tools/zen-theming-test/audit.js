// Test only (after the loader and contrast.js): a contrast audit on request.
// run.sh writes @dir@/audit-req.json ({ "label": …, "scheme": 0|1|2 }: Zen's
// own scheme, zen.view.window.scheme); this sets the scheme, then audits
// (contrast.js) several about:preferences panes, about:addons (lists and a
// detail page), the app menu, the extensions panel (when shown), a tab and a
// page context menu, the urlbar with its results, Zen's library (spaces,
// history, boosts) over a dark space, and the window; writes
// @dir@/audit-<label>.json ({ ok, checked, missing, notes, fails }) and
// screenshots into @dir@/shots/ (about:keyboard too: a content process, so
// only its screenshot).
(() => {
        const {
            classes: Cc,
            interfaces: Ci
        } = Components;
        const dir = "@dir@";
        const prefBranch = Cc["@mozilla.org/preferences-service;1"].getService(Ci.nsIPrefBranch);
        const obs = Cc["@mozilla.org/observer-service;1"].getService(Ci.nsIObserverService);

        const savePng = async (win, canvas, name) => {
            const bin = win.atob(canvas.toDataURL("image/png").split(",")[1]);
            await win.IOUtils.write(`${dir}/shots/${name}.png`, Uint8Array.from(bin, ch => ch.charCodeAt(0)));
        };
        // A page (its browser) or the whole window. Popups are their own
        // widgets, which no snapshot draws: see swatch.
        const shots = async (win, name, browser) => {
            try {
                const wg = (browser ? browser.browsingContext : win.browsingContext).currentWindowGlobal;
                const bmp = await wg.drawSnapshot(null, 1, "rgb(255,0,255)");
                const canvas = win.document.createElementNS("http://www.w3.org/1999/xhtml", "canvas");
                canvas.width = bmp.width;
                canvas.height = bmp.height;
                canvas.getContext("2d").drawImage(bmp, 0, 0);
                await savePng(win, canvas, name);
            } catch (e) {
                await win.IOUtils.writeUTF8(`${dir}/shots/${name}.err`, String(e));
            }
        };
        // A popup's measured texts, each in its colour on its background, in
        // the popup's order: what the popup shows, without its layout.
        const swatch = async (win, name, items) => {
            const doc = win.document;
            const canvas = doc.createElementNS("http://www.w3.org/1999/xhtml", "canvas");
            const row = 26;
            canvas.width = 420;
            canvas.height = Math.max(1, items.length) * row;
            const ctx = canvas.getContext("2d");
            ctx.font = "14px sans-serif";
            items.forEach((it, i) => {
                ctx.fillStyle = it.bg;
                ctx.fillRect(0, i * row, canvas.width, row);
                ctx.fillStyle = it.fg;
                ctx.fillText(`${it.text.slice(0, 40)}  ${it.ratio}`, 8, i * row + 18);
            });
            await savePng(win, canvas, name);
        };

        // A right click on an element (events made by chrome code are trusted).
        const rightClick = el => {
            const w = el.ownerDocument.defaultView;
            const r = el.getBoundingClientRect();
            const x = r.left + Math.min(10, r.width / 2);
            const y = r.top + r.height / 2;
            for (const type of ["mousedown", "contextmenu"])
                el.dispatchEvent(new w.MouseEvent(type, {
                    bubbles: true,
                    cancelable: true,
                    composed: true,
                    button: 2,
                    buttons: 2,
                    clientX: x,
                    clientY: y,
                    screenX: w.mozInnerScreenX + x,
                    screenY: w.mozInnerScreenY + y
                }));
        };

        const run = async (win, req) => {
            const label = req.label;
            const {
                auditTree
            } = globalThis.spectraContrast;
            globalThis.spectraContrast.init(win.document);
            const sleep = ms => new Promise(r => win.setTimeout(r, ms));
            const until = async (f, ms = 10000) => {
                for (let i = 0; i < ms / 100; i++) {
                    try {
                        if (f())
                            return true;
                    } catch (e) {}
                    await sleep(100);
                }
                return false;
            };
            const fails = [];
            const seen = new Set();
            const notes = [];
            const missing = [];
            let checked = 0;
            if (req.scheme !== undefined)
                prefBranch.setIntPref("zen.view.window.scheme", req.scheme);
            await sleep(1500);
            const gb = win.gBrowser;
            const settle = async doc => {
                await sleep(800);
                doc.getAnimations({
                    subtree: true
                }).forEach(a => {
                    try {
                        a.finish();
                    } catch (e) {}
                });
                await sleep(200);
            };
            const page = async (shot, tab, check) => {
                const doc = tab.linkedBrowser.contentDocument;
                await settle(doc);
                if (check)
                    checked += auditTree(shot, doc, doc, fails, seen);
                await shots(win, `${label}-${shot}`, tab.linkedBrowser);
            };

            // about:preferences, pane by pane.
            const prefs = gb.addTrustedTab("about:preferences");
            gb.selectedTab = prefs;
            await until(() => prefs.linkedBrowser.contentDocument.readyState === "complete" && prefs.linkedBrowser.contentDocument.getElementById("category-general"));
            const panes = ["zen-looks", "zen-tabs-management", "zen-marketplace", "sync", "search", "privacy", "appearance", "tabs-browsing", "home"];
            for (const p of panes) {
                const pdoc = prefs.linkedBrowser.contentDocument;
                const nav = pdoc.getElementById(`category-${p}`);
                if (!nav || nav.hidden) {
                    notes.push(`no pane ${p}`);
                    continue;
                }
                await prefs.linkedBrowser.contentWindow.wrappedJSObject.gotoPref(nav.getAttribute("view"));
                await sleep(700);
                if (!(nav.shadowRoot && nav.shadowRoot.querySelector("button[selected]")))
                    missing.push(`pane ${p}`);
                await page(`prefs-${p}`, prefs, true);
            }

            // Chrome popups: audited, a swatch of their texts saved (no snapshot
            // draws a popup), the window shot too. `optional`: may not exist.
            const popup = async (shot, open, el, close, optional) => {
                try {
                    await open();
                } catch (e) {
                    notes.push(`${shot}: ${e}`);
                }
                const p = el();
                if (!p || !(await until(() => p.state === "open", 4000))) {
                    if (optional)
                        notes.push(`${shot} did not open`);
                    else
                        missing.push(shot);
                    return;
                }
                await sleep(500);
                win.document.getAnimations({
                    subtree: true
                }).forEach(a => {
                    try {
                        a.finish();
                    } catch (e) {}
                });
                const all = [];
                checked += auditTree(shot, win.document, p.el || p, fails, seen, all);
                const file = `${label}-${shot.replace(/ /g, "-")}`;
                await swatch(win, `${file}-swatch`, all);
                await shots(win, file);
                close(p);
                await sleep(400);
            };

            // A page context menu, over about:preferences.
            await popup("page context menu", () => {
                const pdoc = prefs.linkedBrowser.contentDocument;
                rightClick(pdoc.querySelector("h1") || pdoc.body);
            }, () => win.document.getElementById("contentAreaContextMenu"), p => p.hidePopup());

            // about:addons: the extension and theme lists, a theme's detail page.
            const addons = gb.addTrustedTab("about:addons");
            gb.selectedTab = addons;
            await until(() => addons.linkedBrowser.contentDocument.readyState === "complete" && addons.linkedBrowser.contentWindow.gViewController);
            for (const [shot, view] of [
                    ["addons-extensions", "addons://list/extension"],
                    ["addons-themes", "addons://list/theme"],
                    ["addons-detail", "addons://detail/default-theme@mozilla.org"]
                ]) {
                await addons.linkedBrowser.contentWindow.gViewController.loadView(view);
                await sleep(700);
                await page(shot, addons, true);
            }
            gb.removeTab(addons);

            // Zen's keyboard shortcuts (the settings' "Keyboard Shortcuts" item).
            const keys = gb.addTrustedTab("about:keyboard");
            gb.selectedTab = keys;
            await until(() => keys.linkedBrowser.currentURI.spec === "about:keyboard" && (keys.linkedBrowser.isRemoteBrowser || keys.linkedBrowser.contentDocument.readyState === "complete"));
            notes.push(`about:keyboard: ${keys.linkedBrowser.currentURI.spec} remote=${keys.linkedBrowser.isRemoteBrowser}`);
            if (keys.linkedBrowser.contentDocument && keys.linkedBrowser.contentDocument.readyState === "complete")
                await page("keyboard", keys, true);
            else {
                await sleep(1500);
                await shots(win, `${label}-keyboard`, keys.linkedBrowser);
            }
            gb.removeTab(keys);
            gb.removeTab(prefs);
            await sleep(300);

            await popup("app menu", () => win.PanelUI.show(), () => win.document.getElementById("appMenu-popup"), p => p.hidePopup());
            // Hidden while no extension is installed.
            await popup("extensions panel", () => win.gUnifiedExtensions.togglePanel(), () => win.document.getElementById("unified-extensions-panel"), p => p.hidePopup(), true);
            await popup("tab context menu", () => rightClick(gb.selectedTab), () => win.document.getElementById("tabContextMenu"), p => p.hidePopup());
            await popup("urlbar popup", () => {
                win.gURLBar.focus();
                win.gURLBar.search("spectra");
            }, () => ({
                get state() {
                    return win.gURLBar.view.isOpen ? "open" : "closed";
                },
                // The whole field: its input and the results below.
                el: win.gURLBar.textbox || win.document.getElementById("urlbar")
            }), () => win.gURLBar.view.close());
            win.gURLBar.blur();

            // Zen's library (Spaces, History, Boosts) over a dark space, as
            // Zen writes it: the space's scheme, text colour and gradient
            // inline on the window and on each space card. It follows
            // Spectra's mode, not the space's.
            const lib = win.document.querySelector("zen-library");
            if (!lib)
                missing.push("library");
            else {
                const mode = win.getComputedStyle(win.document.documentElement).getPropertyValue("--spectra-mode").trim();
                const ws = win.gZenWorkspaces.getActiveWorkspace();
                const oldTheme = ws.theme;
                ws.theme = {
                    type: "gradient",
                    gradientColors: [{
                        c: [24, 20, 40],
                        isCustom: false,
                        isPrimary: true,
                        algorithm: "floating",
                        type: "explicit-lightness",
                        lightness: 15,
                        position: {
                            x: 0,
                            y: 0
                        }
                    }],
                    opacity: 0.8,
                    texture: 0
                };
                win.gZenThemePicker.onWorkspaceChange(ws);
                await sleep(800);
                notes.push(`library: space scheme inline ${win.document.documentElement.style.getPropertyValue("--toolbar-color-scheme") || "none"}`);
                for (const section of ["spaces", "history", "boosts"]) {
                    lib.constructor.toggle(section);
                    if (!(await until(() => lib.hasAttribute("open") && lib.activeTab === section, 5000))) {
                        missing.push(`library ${section}`);
                        continue;
                    }
                    await settle(win.document);
                    const scheme = win.getComputedStyle(lib).colorScheme;
                    if (mode && scheme !== mode)
                        fails.push({
                            where: `library ${section}`,
                            el: "zen-library",
                            colorScheme: scheme,
                            need: mode
                        });
                    for (const card of lib.querySelectorAll(".zen-library-space")) {
                        const after = win.getComputedStyle(card.querySelector(".zen-library-space-background"), "::after");
                        if (win.getComputedStyle(card).colorScheme !== mode || after.backgroundImage !== "none")
                            fails.push({
                                where: "library space card",
                                colorScheme: win.getComputedStyle(card).colorScheme,
                                background: after.backgroundImage,
                                need: `${mode}, a plain colour`
                            });
                    }
                    checked += auditTree(`library ${section}`, win.document, lib, fails, seen);
                    await shots(win, `${label}-library-${section}`);
                }
                lib.constructor.close();
                await until(() => !lib.hasAttribute("open"), 3000);
                ws.theme = oldTheme;
                win.gZenThemePicker.onWorkspaceChange(ws);
                await sleep(500);
            }

            // The browser window itself.
            checked += auditTree("browser window", win.document, win.document.getElementById("navigator-toolbox") || win.document.documentElement, fails, seen);
            await shots(win, `${label}-window`);

            return {
                label,
                ok: fails.length === 0 && missing.length === 0 && checked > 0,
                checked,
                missing,
                notes,
                fails
            };
        };

        let busy = false;
        const poll = win => async () => {
            if (busy)
                return;
            const reqPath = `${dir}/audit-req.json`;
            if (!(await win.IOUtils.exists(reqPath)))
                return;
            busy = true;
            let req = {};
            try {
                req = JSON.parse(await win.IOUtils.readUTF8(reqPath));
                await win.IOUtils.remove(reqPath);
                await win.IOUtils.makeDirectory(`${dir}/shots`, {
                    ignoreExisting: true
                });
                const res = await run(win, req);
                await win.IOUtils.writeUTF8(`${dir}/audit-${req.label}.json`, JSON.stringify(res, null, 1));
            } catch (e) {
                await win.IOUtils.writeUTF8(`${dir}/audit-${req.label || "x"}.json`, JSON.stringify({
                    ok: false,
                    error: `${e}\n${e.stack}`
                }));
            }
            busy = false;
        };
        const seen = {
            observe(win) {
                const timer = Cc["@mozilla.org/timer;1"].createInstance(Ci.nsITimer);
                const tick = poll(win);
                timer.initWithCallback({
                    notify: () => tick()
                }, 500, Ci.nsITimer.TYPE_REPEATING_SLACK);
                globalThis.spectraAuditTimer = timer;
            }
        };
        globalThis.spectraAuditSeen = seen;
        obs.addObserver(seen, "browser-delayed-startup-finished");
    })();
