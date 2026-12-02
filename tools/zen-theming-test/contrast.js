// Test only: the contrast walk audit.js uses (globalThis.spectraContrast).
// auditTree(where, doc, top, fails, seen, all) measures every shown text, XUL
// label value, filled input and context-fill icon under `top` (shadow trees
// included) against what is painted under it, and adds each one below WCAG
// (4.5:1 body text; 3:1 large text, 24px or 18.66px bold, and icons) to
// `fails`. Disabled controls and closed popups are skipped (WCAG exempts them).
(() => {
        // Colours: [r, g, b, a] with r, g, b in 0..1. rgb() directly; any other
        // syntax (oklch(), color-mix() results, color(srgb …)) through a canvas.
        let pixel = null;
        const cache = new Map();
        const rgba = c => {
            if (/^rgba?\(/.test(c)) {
                const n = c.match(/[\d.]+/g).map(Number);
                return [n[0] / 255, n[1] / 255, n[2] / 255, n.length > 3 ? n[3] : 1];
            }
            if (!cache.has(c)) {
                pixel.clearRect(0, 0, 1, 1);
                pixel.fillStyle = "rgba(0,0,0,0)";
                pixel.fillStyle = c;
                pixel.fillRect(0, 0, 1, 1);
                const d = pixel.getImageData(0, 0, 1, 1).data;
                cache.set(c, [d[0] / 255, d[1] / 255, d[2] / 255, d[3] / 255]);
            }
            return cache.get(c).slice();
        };
        // A 1x1 canvas in a chrome document, to read any colour syntax back.
        const init = doc => {
            const px = doc.createElementNS("http://www.w3.org/1999/xhtml", "canvas");
            px.width = px.height = 1;
            pixel = px.getContext("2d", {
                willReadFrequently: true
            });
        };
        const over = (f, b) => [0, 1, 2].map(i => f[i] * f[3] + b[i] * (1 - f[3])).concat([1]);
        const lum = v => {
            const l = v.slice(0, 3).map(n => (n <= 0.03928 ? n / 12.92 : Math.pow((n + 0.055) / 1.055, 2.4)));
            return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
        };
        const ratio = (a, b) => {
            const x = lum(a);
            const y = lum(b);
            return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
        };
        const hex = v => "#" + v.slice(0, 3).map(n => Math.round(Math.min(1, Math.max(0, n)) * 255).toString(16).padStart(2, "0")).join("");

        // The parent in the flattened tree: the slot a node is shown in, or the shadow host.
        const flatParent = el => {
            if (el.assignedSlot)
                return el.assignedSlot;
            const p = el.parentNode;
            if (!p)
                return null;
            if (p.nodeType === 11)
                return p.host || null;
            return p.nodeType === 1 ? p : null;
        };
        const ancestors = el => {
            const all = [];
            for (let e = el; e; e = flatParent(e))
                all.push(e);
            return all;
        };
        const name = el => {
            let s = el.localName;
            if (el.id)
                s += "#" + el.id;
            const cls = typeof el.className === "string" ? el.className.trim().split(/\s+/).filter(c => c).slice(0, 2) : [];
            if (cls.length)
                s += "." + cls.join(".");
            return s;
        };
        const path = el => ancestors(el).slice(0, 4).map(name).reverse().join(" > ");
        // moz-* widgets mark it as a custom state.
        const stateDisabled = e => {
            try {
                return e.matches(":state(disabled)");
            } catch (x) {
                return false;
            }
        };

        const auditTree = (where, doc, top, fails, seen, all) => {
            const w = doc.defaultView;
            const cs = el => w.getComputedStyle(el);
            // What paints under everything: in a browser window Zen's own
            // background (drawn by a sibling layer), else the scheme's Canvas.
            const probe = doc.createElementNS("http://www.w3.org/1999/xhtml", "div");
            probe.style.cssText = "position:fixed;width:0;height:0;background-color:var(--zen-main-browser-background, Canvas)";
            (doc.body || doc.documentElement).appendChild(probe);
            let canvas = rgba(cs(probe).backgroundColor);
            if (canvas[3] < 1) {
                probe.style.backgroundColor = "Canvas";
                canvas = rgba(cs(probe).backgroundColor);
            }
            probe.remove();
            // The boxes bgOf found, for the report.
            let bgFrom = [];
            const bgOf = el => {
                const layers = [];
                bgFrom = [];
                for (const e of ancestors(el)) {
                    // A box's own colour, else a background layer it holds
                    // (an absolute `*-background` child, as the urlbar's).
                    let c = rgba(cs(e).backgroundColor);
                    if (c[3] === 0) {
                        const layer = Array.from(e.children).find(k => /-background$/.test(k.className) && cs(k).position === "absolute");
                        // Plain colour layers only: Zen's window gradient is its own.
                        if (layer && cs(layer).display !== "none" && cs(layer).visibility === "visible" && cs(layer).backgroundImage === "none") {
                            c = rgba(cs(layer).backgroundColor);
                            // Zen's generic backgrounds paint in ::after.
                            const after = w.getComputedStyle(layer, "::after");
                            if (c[3] === 0 && after.backgroundImage === "none") {
                                c = rgba(after.backgroundColor);
                                c[3] *= parseFloat(after.opacity);
                            }
                            c[3] *= parseFloat(cs(layer).opacity);
                            if (c[3] > 0)
                                bgFrom.push(name(layer));
                        }
                    } else
                        bgFrom.push(name(e));
                    if (c[3] > 0) {
                        layers.push(c);
                        if (c[3] >= 0.999)
                            break;
                    }
                }
                let b = canvas[3] > 0 ? canvas : [1, 1, 1, 1];
                for (let i = layers.length - 1; i >= 0; i--)
                    b = over(layers[i], b);
                return b;
            };
            // Not shown (a closed popup's items too), or disabled: WCAG exempts
            // inactive controls, and their labels (a <label> of a disabled input).
            const hidden = el => ancestors(el).some(e => {
                    const s = cs(e);
                    return s.display === "none" || parseFloat(s.opacity) < 0.05 || ((e.localName === "menupopup" || e.localName === "panel") && e.state !== "open") || e.matches(":disabled") || (e.hasAttribute("disabled") && e.getAttribute("disabled") !== "false") || (e.localName === "label" && e.control && e.control.disabled) || stateDisabled(e);
                });
            const opacity = el => ancestors(el).reduce((o, e) => o * parseFloat(cs(e).opacity), 1);
            const shown = el => {
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0 && cs(el).visibility === "visible" && !hidden(el);
            };
            let checked = 0;
            const check = (el, text, prop, icon) => {
                if (!shown(el))
                    return;
                const s = cs(el);
                const fg = rgba(s[prop]);
                // Gradient-filled text (background-clip: text) is not measurable here.
                if (fg[3] === 0 || s.backgroundClip === "text" || s.webkitBackgroundClip === "text")
                    return;
                fg[3] *= opacity(el);
                const bg = bgOf(el);
                const r = ratio(over(fg, bg), bg);
                const size = parseFloat(s.fontSize);
                const large = icon || size >= 24 || (size >= 18.66 && parseInt(s.fontWeight) >= 700);
                const need = large ? 3 : 4.5;
                checked++;
                if (all)
                    all.push({
                        text,
                        fg: hex(over(fg, bg)),
                        bg: hex(bg),
                        ratio: Math.round(r * 100) / 100
                    });
                if (r + 0.005 >= need)
                    return;
                const key = `${where}|${path(el)}|${text}`;
                if (seen.has(key))
                    return;
                seen.add(key);
                fails.push({
                    where,
                    text: text.slice(0, 50),
                    el: path(el),
                    fg: hex(over(fg, bg)),
                    bg: hex(bg),
                    bgFrom: bgFrom.join(" < ") || "canvas",
                    ratio: Math.round(r * 100) / 100,
                    need
                });
            };
            const visit = root => {
                const walker = doc.createTreeWalker(root, 0x1 | 0x4);
                for (let n = walker.currentNode; n; n = walker.nextNode()) {
                    if (n.nodeType === 3) {
                        const t = n.data.trim();
                        const el = n.parentNode;
                        if (t && el && el.nodeType === 1 && !["style", "script", "title"].includes(el.localName)) {
                            // Unslotted light-DOM children of a shadow host are not shown.
                            if (el.shadowRoot && !n.assignedSlot)
                                continue;
                            check(el, t, "color");
                        }
                        continue;
                    }
                    if (n.nodeType !== 1)
                        continue;
                    const el = n;
                    if ((el.localName === "label" || el.localName === "description") && el.getAttribute("value") && !el.textContent.trim())
                        check(el, el.getAttribute("value"), "color");
                    else if (el.localName === "input" && el.value && !["checkbox", "radio", "range", "color", "hidden"].includes(el.type))
                        check(el, el.value, "color");
                    const s = cs(el);
                    // Icons drawn in their fill (context-fill SVGs).
                    if (s.MozContextProperties.includes("fill") && (s.listStyleImage !== "none" || s.backgroundImage.includes("url(") || el.localName === "img") && s.fill !== "none" && !s.fill.startsWith("url"))
                        check(el, `icon:${el.localName}`, "fill", true);
                    // Line icons drawn in their stroke (the library's nav sprites).
                    if (s.MozContextProperties.includes("stroke") && s.backgroundImage.includes("url(") && s.stroke !== "none" && !s.stroke.startsWith("url"))
                        check(el, `icon-stroke:${el.localName}`, "stroke", true);
                    if (el.shadowRoot)
                        visit(el.shadowRoot);
                }
            };
            visit(top);
            return checked;
        };

        globalThis.spectraContrast = {
            init,
            auditTree
        };
    })();
