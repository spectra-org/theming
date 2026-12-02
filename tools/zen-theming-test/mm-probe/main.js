// Test only: logs every matchMedia query a page makes and every listener on it.
(() => {
        const log = (window.__mm = {
                queries: {},
                listeners: {},
                fired: {}
            });
        const orig = window.matchMedia;
        window.matchMedia = function (q) {
            const mql = orig.call(this, q);
            log.queries[q] = (log.queries[q] || 0) + 1;
            return mql;
        };
        const P = MediaQueryList.prototype;
        const wrapAdd = name => {
            const o = P[name];
            P[name] = function (...a) {
                const q = this.media;
                log.listeners[q] = (log.listeners[q] || 0) + 1;
                const i = name === "addListener" ? 0 : 1;
                const fn = a[i];
                if (typeof fn === "function") {
                    a[i] = function (...b) {
                        log.fired[q] = (log.fired[q] || 0) + 1;
                        return fn.apply(this, b);
                    };
                }
                return o.apply(this, a);
            };
        };
        wrapAdd("addListener");
        wrapAdd("addEventListener");
        const d = Object.getOwnPropertyDescriptor(P, "onchange");
        Object.defineProperty(P, "onchange", {
            configurable: true,
            get: d.get,
            set(fn) {
                log.listeners[this.media + " (onchange)"] = 1;
                d.set.call(this, fn);
            }
        });
    })();
