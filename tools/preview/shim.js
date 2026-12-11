// Preview of ULB-BETTER-ERP: the real client, served from recorded server answers.
// Every Inertia request is answered from window.__ULB_PREVIEW (recorded per account);
// nothing is saved. Loaded before the app.
(function () {
    'use strict';
    var data = window.__ULB_PREVIEW;
    var emails = Object.keys(data.users);
    var home = location.href.split('#')[0];
    var wanted = decodeURIComponent((location.hash.match(/als=([^&]+)/) || [])[1] || '');
    var state = { user: data.users[wanted] ? wanted : emails[0], loggedIn: true };
    // The first page, written into the element Inertia boots from (called right after it).
    window.__ulbPreviewBoot = function () {
        var el = document.querySelector('script[data-page]');
        var first = prepare(data.users[state.user].pages['/'], '/');
        window.__ULB_CURRENT = first;
        el.textContent = JSON.stringify(first);
    };

    // A sandboxed frame may refuse web storage; the app reads it for the theme and history.
    ['localStorage', 'sessionStorage'].forEach(function (name) {
        try {
            window[name].getItem('x');
        } catch {
            var mem = {};
            var store = {
                getItem: function (k) {
                    return Object.prototype.hasOwnProperty.call(mem, k) ? mem[k] : null;
                },
                setItem: function (k, v) {
                    mem[k] = String(v);
                },
                removeItem: function (k) {
                    delete mem[k];
                },
                clear: function () {
                    mem = {};
                },
                key: function (i) {
                    return Object.keys(mem)[i] || null;
                },
                get length() {
                    return Object.keys(mem).length;
                },
            };
            try {
                Object.defineProperty(window, name, { value: store, configurable: true });
            } catch {
                /* keep */
            }
        }
    });

    // The viewer's frame keeps its own address: the app's paths stay in history state only.
    var realReplace = history.replaceState.bind(history);
    ['pushState', 'replaceState'].forEach(function (name) {
        var original = history[name].bind(history);
        history[name] = function (st, title) {
            return original(st, title, location.href);
        };
    });

    function clone(o) {
        return JSON.parse(JSON.stringify(o));
    }
    function prepare(page, url) {
        page = clone(page);
        page.url = url;
        page.encryptHistory = false;
        return page;
    }
    function errorPage(status, url) {
        var any = data.users[state.user].pages['/'];
        return {
            component: 'Error',
            props: { errors: {}, error: { status: status, message: '' } },
            url: url,
            version: any.version,
            encryptHistory: false,
        };
    }
    function answer(method, rawUrl) {
        var u = new URL(rawUrl, location.href);
        var key = u.pathname + u.search;
        if (!state.loggedIn || key === '/login') {
            if (method === 'POST' && u.pathname === '/login') {
                state.loggedIn = true;
                return prepare(data.users[state.user].pages['/'], '/');
            }
            return prepare(data.anonymous['/login'], '/login');
        }
        if (method === 'POST' && u.pathname === '/logout') {
            state.loggedIn = false;
            return prepare(data.anonymous['/login'], '/login');
        }
        if (method !== 'GET') {
            notice('Vorschau: hier wird nichts gespeichert.');
            return null;
        }
        var pages = data.users[state.user].pages;
        if (pages[key]) return prepare(pages[key], key);
        // A search or filter not recorded: the same page with the new query.
        for (var k in pages) {
            if (k.split('?')[0] === u.pathname) {
                var p = prepare(pages[k], key);
                if ('query' in p.props) p.props.query = u.searchParams.get('q') || '';
                return p;
            }
        }
        return errorPage(404, key);
    }

    function FakeXHR() {
        this.readyState = 0;
        this.status = 0;
        this.responseText = '';
        this._headers = '';
        this.upload = {};
    }
    FakeXHR.prototype.open = function (method, url) {
        this._method = String(method).toUpperCase();
        this._url = url;
        this.readyState = 1;
    };
    FakeXHR.prototype.setRequestHeader = function () {};
    FakeXHR.prototype.getAllResponseHeaders = function () {
        return this._headers;
    };
    FakeXHR.prototype.getResponseHeader = function (n) {
        var m = this._headers.match(new RegExp('^' + n + ':\\s*(.*)$', 'im'));
        return m ? m[1] : null;
    };
    FakeXHR.prototype.abort = function () {
        this._aborted = true;
        if (this.onabort) this.onabort();
    };
    FakeXHR.prototype.send = function () {
        var self = this;
        setTimeout(function () {
            if (self._aborted) return;
            var page = answer(self._method, self._url);
            if (!page) {
                // Back to where the user was, like a refused form.
                page = prepare(
                    window.__ULB_CURRENT || data.users[state.user].pages['/'],
                    (window.__ULB_CURRENT || {}).url || '/',
                );
            }
            window.__ULB_CURRENT = page;
            self.status = 200;
            self.readyState = 4;
            self.responseText = JSON.stringify(page);
            self._headers = 'content-type: application/json\r\nx-inertia: true\r\nvary: X-Inertia\r\n';
            if (self.onload) self.onload();
            if (self.onreadystatechange) self.onreadystatechange();
        }, 60);
    };
    window.XMLHttpRequest = FakeXHR;

    var realFetch = window.fetch;
    window.fetch = function (input) {
        var url = new URL(typeof input === 'string' ? input : input.url, location.href);
        var api = data.users[state.user].api || {};
        var hit = api[url.pathname + url.search];
        if (hit)
            return Promise.resolve(
                new Response(hit.body, { status: hit.status, headers: { 'content-type': hit.type } }),
            );
        if (url.origin === location.origin && !/\/assets\//.test(url.pathname)) {
            return Promise.resolve(
                new Response('{"data":[]}', { status: 200, headers: { 'content-type': 'application/json' } }),
            );
        }
        return realFetch.apply(this, arguments);
    };

    // Banner: what this is, and who you are looking as.
    var toastTimer;
    function notice(text) {
        var t = document.getElementById('ulb-preview-toast');
        if (!t) return;
        t.textContent = text;
        t.style.opacity = '1';
        clearTimeout(toastTimer);
        toastTimer = setTimeout(function () {
            t.style.opacity = '0';
        }, 2500);
    }
    function banner() {
        var bar = document.createElement('div');
        bar.id = 'ulb-preview-bar';
        bar.setAttribute(
            'style',
            'position:fixed;right:12px;bottom:12px;z-index:2147483646;font:13px/1.4 system-ui,sans-serif;' +
                'background:#0c4a6e;color:#fff;border-radius:8px;padding:8px 10px;box-shadow:0 4px 16px rgba(0,0,0,.25);display:flex;gap:8px;align-items:center;max-width:min(560px,calc(100vw - 24px));flex-wrap:wrap',
        );
        var label = document.createElement('span');
        label.textContent = 'Vorschau ' + data.meta.commit.slice(0, 7) + ' · ' + data.meta.date + ' · Ansicht als';
        var select = document.createElement('select');
        select.setAttribute('aria-label', 'Ansicht als');
        select.setAttribute(
            'style',
            'font:inherit;border-radius:4px;border:0;padding:2px 6px;color:#0c4a6e;background:#fff;appearance:auto',
        );
        emails.forEach(function (e) {
            var o = document.createElement('option');
            o.value = e;
            o.textContent = data.users[e].label;
            select.appendChild(o);
        });
        select.value = state.user;
        select.addEventListener('change', function () {
            // A fresh start as the other account, on the page the preview was opened with.
            realReplace(null, '', home + '#als=' + encodeURIComponent(select.value));
            location.reload();
        });
        var toast = document.createElement('span');
        toast.id = 'ulb-preview-toast';
        toast.setAttribute('style', 'opacity:0;transition:opacity .3s;font-weight:600');
        bar.append(label, select, toast);
        document.body.appendChild(bar);
    }
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', banner);
    else banner();
})();
