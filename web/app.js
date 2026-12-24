// sigma as a module. `Sigma.mount(element, source, options)` draws the whole
// board into any element — the page of the service, or a screen of another
// app — from a source that hands it the state document (specs/interface.md).
// No number is computed here.
'use strict';

const SIGMA_TEMPLATE = `
<header id="top">
  <span class="brand">Σ SIGMA</span>
  <span id="updated" class="dim">No price data</span>
  <span id="busy" class="busy" hidden></span>
  <span class="grow"></span>
  <span id="net" class="dim"></span>
</header>

<main id="main">
  <section id="pane-positions" class="pane focused" data-tab="positions">
    <div class="pane-title">
      <span id="positions-title">1:Positions</span>
      <input id="filter" type="search" placeholder="/ filter" autocomplete="off" spellcheck="false" aria-label="Filter positions">
      <button type="button" class="zoomer" title="open over the whole board (z)">⤢</button>
    </div>
    <div class="scroll" id="positions-scroll">
      <table id="positions">
        <thead>
          <tr>
            <th>Token</th><th class="r">Amount</th><th class="neuron">Neuron</th>
            <th class="unlock">Unlock</th><th class="strategies">Strategy</th><th class="where">Where</th>
            <th class="source">Source</th><th class="r">Valuation</th>
          </tr>
        </thead>
        <tbody></tbody>
      </table>
    </div>
  </section>

  <section id="pane-history" class="pane">
    <div class="pane-title"><span id="history-name">All positions over time</span><span id="history-change"></span></div>
    <svg id="history" role="img" aria-label="What the positions were worth over time"></svg>
  </section>

  <aside id="side">
  <section id="pane-token" class="pane" data-tab="token">
    <div class="pane-title"><span class="pane-name" id="title-token" data-name="2:Tokens">2:Tokens</span><button type="button" class="zoomer" title="open over the whole board (z)">⤢</button></div>
    <div class="scroll"><table class="agg" id="agg-token"><thead><tr>
      <th>Token</th><th class="r">Price</th><th class="r">Age</th><th class="r">%</th><th class="r">Count</th><th class="r">Valuation</th>
    </tr></thead><tbody></tbody></table></div>
  </section>
  <section id="side-source" class="pane focused-source" data-tab="source" hidden>
    <div class="pane-title">5:By Source</div>
    <div class="scroll">
      <table id="by-source">
        <thead><tr><th>Source</th><th>Token</th><th>Neuron</th><th class="r">Amount</th><th class="r">Valuation</th></tr></thead>
        <tbody></tbody>
      </table>
    </div>
  </section>
  <section id="pane-strategy" class="pane" data-tab="strategy">
    <div class="pane-title"><span class="pane-name" id="title-strategy" data-name="4:Strategies">4:Strategies</span><button type="button" class="zoomer" title="open over the whole board (z)">⤢</button></div>
    <div class="scroll"><table class="agg" id="agg-strategy"><thead><tr>
      <th>Strategy</th><th class="r">%</th><th class="r">Count</th><th class="r">Valuation</th>
    </tr></thead><tbody></tbody></table></div>
  </section>
  <section id="pane-liquidity" class="pane" data-tab="liquidity">
    <div class="pane-title"><span class="pane-name" id="title-liquidity" data-name="3:Liquidity">3:Liquidity</span><button type="button" class="zoomer" title="open over the whole board (z)">⤢</button></div>
    <div class="scroll"><table class="agg" id="agg-liquidity"><thead><tr>
      <th>Horizon</th><th class="r">%</th><th class="r">Count</th><th class="r">Valuation</th>
    </tr></thead><tbody></tbody></table></div>
  </section>
  </aside>

  <section id="pane-in" class="pane flow">
    <div class="pane-title"><span class="flow-name">Came in</span></div>
    <div class="flow-sum up" id="in-sum">—</div>
    <div class="flow-arrow up">+ ───▶</div>
    <div class="flow-foot dim" id="in-window"></div>
    <div class="scroll"><table class="flow-rows" id="in-rows"><tbody></tbody></table></div>
    <div class="flow-foot dim" id="in-foot"></div>
  </section>

  <section id="core">
    <svg id="rings" viewBox="0 0 100 100" role="img" aria-label="What the worth is made of: tokens, strategies, liquidity"></svg>
    <div class="core-mid">
      <div class="core-up"><span id="kinds"></span></div>
      <div id="worth" class="worth">—</div>
      <div class="core-down">
        <span id="units" role="group" aria-label="Count the worth in"><button type="button" data-unit="usd">USD</button><button type="button" data-unit="btc">BTC</button><button type="button" data-unit="eth">ETH</button></span>
        <span id="day-change"></span>
      </div>
    </div>
  </section>

  <section id="pane-out" class="pane flow">
    <div class="pane-title"><span class="flow-name">Went out</span></div>
    <div class="flow-sum down" id="out-sum">—</div>
    <div class="flow-arrow down">───▶ −</div>
    <div class="flow-foot dim" id="out-window"></div>
    <div class="scroll"><table class="flow-rows" id="out-rows"><tbody></tbody></table></div>
    <div class="flow-foot dim" id="out-foot"></div>
  </section>

  <section id="pane-unlock" class="pane">
    <div class="pane-title"><span>Unlocks</span><span class="dim">now → never</span></div>
    <div id="unlock-bar" class="keybar"></div>
    <div class="scroll"><table id="unlock-rows"><tbody></tbody></table></div>
  </section>
</main>

<footer id="bar">
  <nav id="keys">
    <button data-key="/"><kbd>/</kbd>Filter</button>
    <button data-key="z"><kbd>z</kbd>Zoom</button>
    <button data-key="a"><kbd>a</kbd>Add</button>
    <button data-key="u"><kbd>u</kbd>Update</button>
    <button data-key="d"><kbd>d</kbd>Del</button>
    <button data-key="e"><kbd>e</kbd>Edit</button>
    <button data-key="l"><kbd>l</kbd>Unlock</button>
    <button data-key="s"><kbd>s</kbd>Source</button>
    <button data-key="p"><kbd>p</kbd>Refresh</button>
    <button data-key="b"><kbd>b</kbd>Balances</button>
    <button data-key="c"><kbd>c</kbd>Copy</button>
    <button data-key="?"><kbd>?</kbd>Help</button>
  </nav>
  <div id="status"><span id="status-text"></span><button id="errors-button" type="button" hidden></button></div>
</footer>

<dialog id="form-dialog">
  <form id="form" method="dialog" autocomplete="off">
    <h2 id="form-title"></h2>
    <div id="form-fields"></div>
    <p id="form-error" class="error" hidden></p>
    <div class="actions">
      <button type="submit" class="go"><kbd>Enter</kbd>Confirm</button>
      <button type="button" class="cancel" data-close><kbd>Esc</kbd>Cancel</button>
    </div>
  </form>
</dialog>

<dialog id="delete-dialog">
  <h2 class="danger">Delete Position</h2>
  <p id="delete-what"></p>
  <div class="actions">
    <button type="button" class="danger" id="delete-yes"><kbd>y</kbd>Delete</button>
    <button type="button" class="cancel" data-close><kbd>any</kbd>Cancel</button>
  </div>
</dialog>

<dialog id="errors-dialog">
  <h2 class="danger">Refresh errors</h2>
  <ul id="errors-list"></ul>
  <div class="actions"><button type="button" class="cancel" data-close><kbd>Esc</kbd>Close</button></div>
</dialog>

<dialog id="help-dialog">
  <h2>Help</h2>
  <h3>The board</h3>
  <p class="dim">The worth stands in the middle. Around it, three rings: tokens outermost, strategies, liquidity innermost. What came in stands to its left, what went out to its right, its history above, the days of unlock below. The corners hold the positions, the tokens, the strategies and the horizons.</p>
  <h3>Navigation</h3>
  <dl>
    <dt>j/k, Up/Down</dt><dd>Move cursor</dd>
    <dt>g/G</dt><dd>Top/Bottom</dd>
    <dt>1-4, Tab</dt><dd>Switch panel</dd>
    <dt>z</dt><dd>Open the panel over the whole board, and close it</dd>
    <dt>/</dt><dd>Filter</dd>
    <dt>Esc</dt><dd>Close the zoom; show all positions again</dd>
    <dt>Enter</dt><dd>Open the neuron in its explorer</dd>
  </dl>
  <h3>Operations</h3>
  <dl>
    <dt>a</dt><dd>Add position</dd>
    <dt>u</dt><dd>Update balance</dd>
    <dt>d</dt><dd>Delete position</dd>
    <dt>e</dt><dd>Edit position: its key, strategies, day of unlock, kind</dd>
    <dt>l</dt><dd>Move the unlock one horizon further</dd>
    <dt>c</dt><dd>Copy the neuron</dd>
  </dl>
  <h3>Other</h3>
  <dl>
    <dt>s</dt><dd>Toggle source view</dd>
    <dt>p</dt><dd>Refresh prices</dd>
    <dt>v</dt><dd>Count the worth in the next unit: USD, BTC, ETH</dd>
    <dt>b</dt><dd>Refresh the balances read from outside</dd>
    <dt>?</dt><dd>Toggle help</dd>
  </dl>
  <p class="dim">Positions stand by valuation, largest first. A click selects a row; a row of a panel, a part of a ring, a day of unlock, a token, a strategy filters by itself, and again shows all; a position carries several strategies (comma separated in its form) and stands under each; a position without a day of unlock is liquid now; the address bar holds the view, so a filtered view is a link.</p>
  <div class="actions"><button type="button" class="cancel" data-close><kbd>Esc</kbd>Close</button></div>
</dialog>
`;

// The service of sigma over HTTP: the source of its own page. Another app
// mounts the same board on a source of its own — any object with `state`
// and `history`; one without `post` is read only.
function sigmaHttp(base = '') {
  return {
    keys: `${base}/source`,
    async state(q, unit) {
      const res = await fetch(`${base}/api/state?q=${encodeURIComponent(q)}&unit=${unit}`, { cache: 'no-store' });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return res.text();
    },
    async history(q) {
      const res = await fetch(`${base}/api/history?q=${encodeURIComponent(q)}`, { cache: 'no-store' });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return (await res.json()).points || [];
    },
    async post(path, body) {
      try {
        const res = await fetch(`${base}${path}`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(body),
        });
        return await res.json().catch(() => ({ ok: false, error: `HTTP ${res.status}` }));
      } catch (e) {
        return { ok: false, error: 'sigma is not answering' };
      }
    },
  };
}

// Options: `address` keeps the view in the address bar; `keyboard: false`
// takes keys only while the board has the focus; `shadow` mounts behind a
// shadow root with the stylesheet at `css`, so the host's styles and the
// board's do not meet.
function sigmaMount(host, source = sigmaHttp(), options = {}) {
  const opts = { address: false, keyboard: true, shadow: false, css: null, keys: source.keys || null, ...options };
  let root = host;
  let scope = document;
  if (opts.shadow) {
    scope = host.attachShadow({ mode: 'open' });
    if (opts.css) {
      const sheet = document.createElement('link');
      sheet.rel = 'stylesheet';
      sheet.href = opts.css;
      scope.append(sheet);
    }
    root = document.createElement('div');
    scope.append(root);
  }
  root.classList.add('sigma');
  root.classList.toggle('readonly', !source.post);
  root.tabIndex = -1;
  root.innerHTML = SIGMA_TEMPLATE;

  const $ = (id) => root.querySelector(`#${id}`);
  const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => (
    { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]
  ));

  const TABS = ['positions', 'token', 'liquidity', 'strategy']; // keys 1-4, and Tab's round
  const PLATFORMS = ['osx', 'android', 'chrome', 'terminal'];
  const NOT_A_SITE = new Set(['osx', 'chrome', 'web', 'cyb', 'android', 'terminal']);
  const POLL_MS = 2000;

  // What is looked at; kept in the address bar, so a view is a link.
  const view = { q: '', source: false, tab: 'positions', unit: 'usd', zoom: false };
  const UNITS = ['usd', 'btc', 'eth'];
  // The cursor of the tables that have one of their own; in the right panels it is the filter.
  const sel = { positions: 0, source: 0 };

  let state = null;    // the last /api/state
  let lastText = '';   // its text: an unchanged screen is not redrawn
  let seq = 0;         // only the newest request's answer is drawn
  let offline = false;
  let note = null;     // a word of the page itself: { text, error, until }
  let follow = false;  // scroll the cursor into view on the next draw
  let hold = true;     // keep the cursor on its row when the next answer reorders them
  let gone = null;     // where the cursor goes when its row is not in the next answer

  // ------------------------------------------------------------------ view

  function readUrl() {
    const p = new URLSearchParams(opts.address ? location.search : '');
    // `tag=` and `liq=` were the names of these fields before: an old address still opens.
    view.q = (p.get('q') || '').replace(/^tag=/i, 'strategy=').replace(/^liq=/i, 'liquidity=');
    view.source = p.get('view') === 'source';
    // The unit of the address, else the one taken last on this machine.
    let kept = null;
    try { kept = localStorage.getItem('sigma-unit'); } catch (e) { /* no storage */ }
    const unit = (p.get('unit') || kept || 'usd').toLowerCase();
    view.unit = UNITS.includes(unit) ? unit : 'usd';
  }

  function writeUrl() {
    if (!opts.address) return;
    const p = new URLSearchParams();
    if (view.q) p.set('q', view.q);
    if (view.source) p.set('view', 'source');
    if (view.unit !== 'usd') p.set('unit', view.unit);
    const query = p.toString();
    history.replaceState(null, '', query ? `/?${query}` : '/');
  }

  function setFilter(q) {
    view.q = q;
    $('filter').value = q;
    gone = 0; // the cursor stays on its row while the filter keeps it, else goes to the first
    follow = true;
    writeUrl();
    if (state) draw(); // the cursor of a right panel moves at once
    load(true);
  }

  // Count everything in another unit: the table, the panels, the rings, the history.
  function setUnit(unit) {
    if (!UNITS.includes(unit) || unit === view.unit) return;
    view.unit = unit;
    try { localStorage.setItem('sigma-unit', unit); } catch (e) { /* no storage */ }
    writeUrl();
    drawUnit();
    drawHistory();
    load(true);
  }

  function drawUnit() {
    for (const b of $('units').children) {
      b.classList.toggle('on', b.dataset.unit === view.unit);
      b.setAttribute('aria-pressed', String(b.dataset.unit === view.unit));
      if (state && state.worth_in) b.textContent = state.worth_in[b.dataset.unit];
    }
  }

  $('units').addEventListener('click', (e) => {
    const b = e.target.closest('button[data-unit]');
    if (b) setUnit(b.dataset.unit);
  });

  // ------------------------------------------------------------------ data

  function selecting() {
    const s = window.getSelection();
    return s && !s.isCollapsed && $('main').contains(s.anchorNode);
  }

  async function load(mine = false) {
    const my = ++seq;
    try {
      const text = await source.state(view.q, view.unit);
      if (my !== seq) return;
      offline = false;
      if (text === lastText) { drawStatus(); return; }
      // A beat must not redraw the text someone is in the middle of copying.
      if (!mine && selecting()) return;
      lastText = text;
      // The rows are sorted by valuation, so a new price or amount moves them:
      // the cursor stays on its row, not on its line. A row is known by its
      // place in the file, which holds while the list's rev does.
      const held = hold && state ? state.rows[sel.positions] : null;
      const rev = state ? state.rev : null;
      hold = true;
      const lost = gone;
      gone = null;
      state = JSON.parse(text);
      if (held && state.rev === rev) {
        const k = state.rows.findIndex((r) => r.i === held.i);
        if (k >= 0) sel.positions = k;
        else if (lost !== null) sel.positions = lost;
      }
      draw();
    } catch (e) {
      if (my !== seq) return;
      offline = true;
      drawStatus();
    }
  }

  // A source that only shows — a ledger another machine keeps — takes no operation.
  async function post(url, body) {
    if (!source.post) return { ok: false, error: 'This sigma is read only here' };
    return source.post(url, body);
  }

  // One operation of the terminal. Resolves to the answer; draws the new state.
  async function op(body) {
    if (!state) return { ok: false, error: 'No data yet' };
    note = null; // the operation's own word replaces the page's last one
    const answer = await post('/api/op', { ...body, rev: state.rev });
    await load(true);
    if (answer.ok && answer.select != null && state) {
      const k = state.rows.findIndex((r) => r.i === answer.select);
      if (k >= 0) { sel.positions = k; follow = true; draw(); }
    }
    return answer;
  }

  function say(text, error = false) {
    note = { text, error, until: Date.now() + 5000 };
    drawStatus();
  }

  async function act(body) {
    const answer = await op(body);
    if (!answer.ok) say(answer.error || 'Refused', true);
    return answer;
  }

  async function refresh(what) {
    note = null;
    const answer = await post('/api/refresh', { what });
    if (!answer.ok) say(answer.error || 'Refused', true);
    load(true);
  }

  // ------------------------------------------------------------------ draw

  function siteUrl(v) {
    if (!/^[a-z0-9-]+(\.[a-z0-9-]+)+(\/\S*)?$/i.test(v)) return null;
    const tld = v.split('/')[0].split('.').pop().toLowerCase();
    return NOT_A_SITE.has(tld) ? null : `https://${v}`;
  }

  function link(href, text, title, cls = '') {
    return `<a${cls ? ` class="${cls}"` : ''} href="${esc(href)}" target="_blank" rel="noopener noreferrer"`
      + `${title ? ` title="${esc(title)}"` : ''}>${esc(text)}</a>`;
  }

  function neuronHtml(r) {
    if (!r.neuron_short) return '';
    return r.explorer
      ? link(r.explorer, r.neuron_short, r.neuron)
      : `<span title="${esc(r.neuron)}">${esc(r.neuron_short)}</span>`;
  }

  function whereHtml(r) {
    return PLATFORMS.filter((p) => r[p]).map((p) => {
      const url = siteUrl(r[p]);
      return url ? link(url, r[p], p, 'chip') : `<span class="chip" title="${p}">${esc(r[p])}</span>`;
    }).join(' ');
  }

  function clock(iso) {
    const t = new Date(iso);
    const time = t.toLocaleTimeString('en-GB');
    const today = new Date().toDateString() === t.toDateString();
    return today ? time : `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')} ${time}`;
  }

  function liveHtml(r) {
    if (!r.tracked) return '';
    const when = r.read_at ? `, read ${clock(r.read_at)}` : ', not read yet';
    const made = r.read_note ? `: ${r.read_note}` : '';
    return `<span class="live" title="amount read from ${esc(r.tracked)}${esc(when)}${esc(made)}">●</span>`;
  }

  // A word of a row that filters by itself when clicked — its token, its
  // liquidity, each of its strategies. The one the positions are filtered by stands out.
  function pick(field, value, cls = '') {
    const q = nameFilter(field, value);
    return `<span class="pick${cls ? ` ${cls}` : ''}${q === view.q ? ' hit' : ''}" data-q="${esc(q)}">${esc(value)}</span>`;
  }

  // The strategies of a row, each its own mark: a row shows why it is here and what
  // else it carries.
  function strategiesHtml(r) {
    return r.strategies.map((s) => pick('strategy', s, 'strategy')).join('<span class="sep">, </span>');
  }

  function positionRow(r, k) {
    return `<tr class="liq-${esc(r.liquidity)}${k === sel.positions ? ' sel' : ''}" data-k="${k}">`
      + `<td>${pick('token', r.token)}</td>`
      + `<td class="r"><span class="amount">${esc(r.amount)}${liveHtml(r)}</span></td>`
      + `<td class="neuron">${neuronHtml(r)}</td>`
      + `<td class="unlock">${pick('unlock', r.unlock || 'now')}</td>`
      + `<td class="strategies" title="${esc(r.strategies.join(', '))}">${strategiesHtml(r)}</td>`
      + `<td class="where">${whereHtml(r)}</td>`
      // The source is the door to its key: the page of what lies on which key.
      + `<td class="source">${r.source && !opts.keys ? esc(r.source) : r.source ? `<a href="${esc(keyUrl(r.source))}" title="what lies on the key ${esc(r.source)}">${esc(r.source)}</a>` : ''}</td>`
      // The valuation stands last, apart: it is where the eye lands.
      + `<td class="r">${esc(r.val)}</td>`
      + '</tr>';
  }

  // The page of the keys, open on one of them, in the unit of this page.
  const keyUrl = (name) => `${opts.keys}/${encodeURIComponent(name)}${view.unit === 'usd' ? '' : `?unit=${view.unit}`}`;

  // The filter a name of a right panel sets: `token=eth`, `liquidity=never`, `strategy=cash`.
  const nameFilter = (tab, label) => `${tab}=${label}`.toLowerCase();

  const AGGS = ['token', 'liquidity', 'strategy'];

  // In a right panel the cursor is the filter: it stands on the name the
  // positions are filtered by, and on the panel's title when they are not —
  // the title means all. There is no other place for it to be left behind.
  function aggIndex(tab) {
    if (!state) return -1;
    return state[`by_${tab}`].findIndex((r) => nameFilter(tab, r.label) === view.q);
  }

  let shownToken = null; // the token last brought into view among the tokens

  function drawAgg(id, tab, rows) {
    const at = aggIndex(tab);
    // The token of the position under the cursor is marked among the tokens.
    const mine = tab === 'token' && state.rows[sel.positions] ? state.rows[sel.positions].token.toLowerCase() : null;
    $(id).tBodies[0].innerHTML = rows.map((r, k) => (
      `<tr class="${k === at ? 'sel on' : ''}${mine !== null && r.label.toLowerCase() === mine ? ' cur' : ''}" data-k="${k}">`
      + `<td title="${esc(r.label)}">${esc(r.label)}</td>`
      // A token has a price and its age; the other panels have neither.
      + (tab === 'token' ? `<td class="r">${esc(r.price)}</td>`
        + `<td class="r${r.stale ? ' stale' : ''}"${r.stale ? ' title="no price newer than a day"' : ''}>${esc(r.age)}</td>` : '')
      + `<td class="r">${esc(r.pct)}</td><td class="r">${r.count}</td>`
      + `<td class="r">${esc(r.val)}</td></tr>`
    )).join('');
    // When the cursor comes to a position of another token, that token comes into view.
    if (tab === 'token' && mine !== shownToken) {
      shownToken = mine;
      $(id).querySelector('tr.cur')?.scrollIntoView({ block: 'nearest' });
    }
    const title = $(`title-${tab}`);
    title.textContent = at < 0 ? title.dataset.name : `${title.dataset.name} = ${rows[at].label} ✕`;
    title.classList.toggle('on', at >= 0);
    title.parentElement.classList.toggle('sel', at < 0);
    title.title = view.q ? 'show all positions' : '';
  }

  function sourceRow(r, k) {
    const cls = `${r.head ? 'head' : ''}${k === sel.source ? ' sel' : ''}`;
    if (r.head) {
      return `<tr class="${cls}" data-k="${k}"><td class="pick">${esc(r.source)}</td><td>(${r.count})</td><td></td><td></td>`
        + `<td class="r">${esc(r.val)}</td></tr>`;
    }
    return `<tr class="${cls}" data-k="${k}"><td></td><td>${esc(r.token)}</td><td class="neuron">${neuronHtml(r)}</td>`
      + `<td class="r">${esc(r.amount)}</td><td class="r">${esc(r.val)}</td></tr>`;
  }

  // The length of each heading whose column the service measures.
  const HEADINGS = {
    source: 6, token: 5, strategy: 8, amount: 6, val: 9, neuron: 6,
  };

  function clamp(name, len) {
    sel[name] = Math.max(0, Math.min(sel[name], len - 1));
  }

  function draw() {
    if (!state) return;
    clamp('positions', state.rows.length);
    clamp('source', state.by_source.length);

    // The hero number.
    // The answer in hand may still be in the unit before the click: the next one is not.
    const [, sign, digits, unit] = /^(\D?)([\d.,-]+)\s*(\D*)$/.exec(state.worth) || [null, '', state.worth, ''];
    $('worth').innerHTML = `${sign ? `<span class="u">${esc(sign)}</span>` : ''}<span class="n">${esc(digits)}</span>${unit ? `<span class="u"> ${esc(unit)}</span>` : ''}`;
    drawUnit();
    $('updated').textContent = state.updated ? `Updated: ${clock(state.updated)}` : 'No price data';
    $('busy').hidden = !state.busy;
    $('busy').textContent = state.busy ? `refreshing ${state.busy}` : '';
    drawRings();
    drawKinds();
    drawFlows();
    drawUnlocks();
    // Every repricing adds a point to the history, and every filter has its own:
    // ask for it again then.
    const stamp = `${state.updated}|${view.q}`;
    if (stamp !== historyFor) loadHistory(stamp);

    // Positions. A column is as wide as its widest text in the whole file — or
    // its heading — whatever rows the filter leaves.
    for (const [name, heading] of Object.entries(HEADINGS)) {
      const chars = Math.max(heading, (state.widths || {})[name] || 0);
      $('positions').style.setProperty(`--w-${name.replace('_', '-')}`, `${chars}ch`);
    }
    $('positions-title').textContent = view.q
      ? `1:Positions (${state.count}/${state.total}) [/${view.q}] ✕`
      : `1:Positions (${state.count})`;
    $('positions-title').classList.toggle('on', !!view.q);
    $('positions-title').title = view.q ? 'show all positions' : '';
    $('positions').tBodies[0].innerHTML = state.rows.map(positionRow).join('');

    // The right side: three aggregations, or the source view.
    $('pane-token').hidden = view.source;
    $('side-source').hidden = !view.source;
    drawAgg('agg-liquidity', 'liquidity', state.by_liquidity);
    drawAgg('agg-strategy', 'strategy', state.by_strategy);
    drawAgg('agg-token', 'token', state.by_token);
    $('by-source').tBodies[0].innerHTML = state.by_source.map(sourceRow).join('');

    for (const pane of root.querySelectorAll('.pane[data-tab]')) {
      pane.classList.toggle('focused', pane.dataset.tab === view.tab);
    }
    $('main').classList.toggle('zoom', view.zoom);

    if (follow) {
      follow = false;
      const pane = cursorPane();
      const row = root.querySelector(`.pane[data-tab="${pane}"] tr.sel`);
      if (row) row.scrollIntoView({ block: 'nearest' });
    }
    drawStatus();
  }

  function drawStatus() {
    const el = $('status');
    const errors = state ? state.errors : [];
    let text = state ? state.status : '';
    let error = false;
    if (offline) {
      text = 'sigma is not answering — retrying';
      error = true;
    } else if (note && Date.now() < note.until) {
      ({ text, error } = note);
    }
    el.className = error ? 'error' : '';
    el.title = text;
    $('status-text').textContent = text;
    $('errors-button').hidden = offline || !errors.length;
    $('errors-button').textContent = `${errors.length} error${errors.length > 1 ? 's' : ''}`;
  }

  $('errors-button').addEventListener('click', showErrors);

  function showErrors() {
    $('errors-list').innerHTML = state.errors.map((e) => `<li>${esc(e)}</li>`).join('');
    $('errors-dialog').showModal();
  }

  // ---------------------------------------------------------------- cursor

  // The table j/k moves in: the focused one, or the source view over the
  // aggregations it replaces.
  function cursorPane() {
    return view.source && view.tab !== 'positions' ? 'source' : view.tab;
  }

  function cursorLength(pane) {
    if (!state) return 0;
    return { positions: state.rows.length, source: state.by_source.length }[pane];
  }

  // `to` is a row, or a function of the row the cursor is on. In a right panel
  // the row above the first is the title, and moving the cursor filters.
  function moveCursor(to) {
    const pane = cursorPane();
    const step = (from) => (typeof to === 'function' ? to(from) : to);
    if (AGGS.includes(pane)) {
      if (!state) return;
      const rows = state[`by_${pane}`];
      const next = Math.max(-1, Math.min(step(aggIndex(pane)), rows.length - 1));
      follow = true;
      setFilter(next < 0 ? '' : nameFilter(pane, rows[next].label));
      return;
    }
    const len = cursorLength(pane);
    if (!len) return;
    sel[pane] = Math.max(0, Math.min(step(sel[pane]), len - 1));
    follow = true;
    draw();
  }

  function setTab(tab) {
    view.tab = tab;
    draw();
  }

  const current = () => (state && view.tab === 'positions' ? state.rows[sel.positions] : null);

  // ----------------------------------------------------------------- forms

  let submitForm = null;

  function openForm(title, fields, onSubmit) {
    $('form-title').textContent = title;
    $('form-error').hidden = true;
    $('form-fields').innerHTML = fields.map((f) => (
      `<label for="f-${f.name}">${esc(f.label)}</label>`
      + `<input id="f-${f.name}" name="${f.name}" value="${esc(f.value ?? '')}"${f.hint ? ` placeholder="${esc(f.hint)}"` : ''} spellcheck="false">`
    )).join('');
    submitForm = onSubmit;
    $('form-dialog').showModal();
    const first = $('form-fields').querySelector('input');
    first.focus();
    first.select();
  }

  $('form').addEventListener('submit', async (e) => {
    e.preventDefault();
    const values = Object.fromEntries(new FormData($('form')).entries());
    const answer = await submitForm(values);
    if (answer.ok) {
      $('form-dialog').close();
    } else {
      $('form-error').textContent = answer.error || 'Refused';
      $('form-error').hidden = false;
    }
  });

  function updateBalance() {
    const r = current();
    if (!r) return;
    openForm(`Update Balance — ${r.source} ${r.token}`,
      [{ name: 'amount', label: 'Amount', value: r.amount_raw }],
      (v) => op({ op: 'amount', i: r.i, amount: v.amount }));
  }

  function editPosition() {
    const r = current();
    if (!r) return;
    openForm(`Edit Position — ${r.token}`, [
      { name: 'source', label: 'Source', value: r.source },
      { name: 'strategy', label: 'Strategy', value: r.strategies.join(', '), hint: 'comma separated' },
      { name: 'neuron', label: 'Neuron', value: r.neuron },
      { name: 'unlock', label: 'Unlock', value: r.unlock, hint: 'a day, 2027-03-24 · never · empty: liquid now' },
      { name: 'kind', label: 'Kind', value: r.kind, hint: 'coin or card' },
      { name: 'osx', label: 'osx', value: r.osx },
      { name: 'android', label: 'android', value: r.android },
      { name: 'chrome', label: 'chrome', value: r.chrome },
      { name: 'terminal', label: 'terminal', value: r.terminal },
    ], (v) => op({ op: 'edit', i: r.i, ...v }));
  }

  function addPosition() {
    if (!state || view.tab !== 'positions') return;
    const r = current();
    openForm('Add Position', [
      { name: 'source', label: 'Source' },
      { name: 'token', label: 'Token' },
      { name: 'strategy', label: 'Strategy', hint: 'comma separated' },
      { name: 'neuron', label: 'Neuron' },
      { name: 'amount', label: 'Amount', hint: '0' },
      { name: 'unlock', label: 'Unlock', hint: 'a day, 2027-03-24 · never · empty: liquid now' },
      { name: 'kind', label: 'Kind', hint: 'coin or card' },
    ], (v) => op({ op: 'add', after: r ? r.i : null, ...v }));
  }

  let deleting = null;

  function confirmDelete() {
    const r = current();
    if (!r) return;
    deleting = r;
    $('delete-what').textContent = `${r.source} ${r.token} (${r.amount_raw})`;
    $('delete-dialog').showModal();
  }

  async function doDelete() {
    $('delete-dialog').close();
    const r = deleting;
    deleting = null;
    if (!r) return;
    const answer = await act({ op: 'delete', i: r.i });
    if (answer.ok && sel.positions > 0) { sel.positions -= 1; draw(); }
  }

  $('delete-yes').addEventListener('click', doDelete);

  function cycleLiquidity() {
    const r = current();
    if (r) act({ op: 'liq', i: r.i });
  }

  function openExplorer() {
    const r = current();
    if (r && r.explorer) window.open(r.explorer, '_blank', 'noopener,noreferrer');
  }

  async function copyNeuron() {
    const r = current();
    if (!r || !r.neuron) return;
    try {
      await navigator.clipboard.writeText(r.neuron);
      say(`Copied the neuron of ${r.source} ${r.token}`);
    } catch (e) {
      say('The browser refused the clipboard', true);
    }
  }

  // ------------------------------------------------------------------ keys

  function startFilter() {
    $('filter').focus();
    $('filter').select();
  }

  function press(key) {
    switch (key) {
      case '1': case '2': case '3': case '4': setTab(TABS[Number(key) - 1]); break;
      case 'Tab': setTab(TABS[(TABS.indexOf(view.tab) + 1) % TABS.length]); break;
      case 'BackTab': setTab(TABS[(TABS.indexOf(view.tab) + TABS.length - 1) % TABS.length]); break;
      case 'j': case 'ArrowDown': moveCursor((n) => n + 1); break;
      case 'k': case 'ArrowUp': moveCursor((n) => n - 1); break;
      case 'g': case 'Home': moveCursor(-Infinity); break;
      case 'G': case 'End': moveCursor(Infinity); break;
      case '/': startFilter(); break;
      case 'u': updateBalance(); break;
      case 'd': confirmDelete(); break;
      case 'l': cycleLiquidity(); break;
      case 'e': editPosition(); break;
      case 'a': addPosition(); break;
      case 'c': copyNeuron(); break;
      case 'Enter': openExplorer(); break;
      case 's': view.source = !view.source; writeUrl(); draw(); break;
      case 'p': refresh('prices'); break;
      case 'v': setUnit(UNITS[(UNITS.indexOf(view.unit) + 1) % UNITS.length]); break;
      case 'b': refresh('balances'); break;
      case 'z': view.zoom = !view.zoom; draw(); break;
      case '?': $('help-dialog').showModal(); break;
      default: return false;
    }
    return true;
  }

  (opts.keyboard ? document : root).addEventListener('keydown', (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;

    const dialog = root.querySelector('dialog[open]');
    if (dialog) {
      // Esc closes every dialog and Enter confirms a form, by the browser.
      if (dialog.id === 'delete-dialog' && e.key !== 'Shift' && e.key !== 'Escape') {
        e.preventDefault();
        if (e.key === 'y' || e.key === 'Y') doDelete(); else dialog.close();
      } else if (dialog.id === 'help-dialog' && (e.key === '?' || e.key === 'q')) {
        e.preventDefault();
        dialog.close();
      }
      return;
    }

    if (scope.activeElement === $('filter')) {
      if (e.key === 'Escape') { e.preventDefault(); setFilter(''); $('filter').blur(); }
      if (e.key === 'Enter') { e.preventDefault(); $('filter').blur(); }
      return;
    }

    // Esc leaves the zoom first, then shows all positions again.
    if (e.key === 'Escape' && view.zoom) { e.preventDefault(); view.zoom = false; draw(); return; }
    if (e.key === 'Escape' && view.q) { e.preventDefault(); setFilter(''); return; }

    const key = e.key === 'Tab' && e.shiftKey ? 'BackTab' : e.key;
    if (press(key)) e.preventDefault();
  });

  // ----------------------------------------------------------------- mouse

  $('filter').addEventListener('input', () => {
    view.q = $('filter').value;
    sel.positions = 0;
    hold = false;
    writeUrl();
    load(true);
  });

  $('keys').addEventListener('click', (e) => {
    const b = e.target.closest('button[data-key]');
    if (!b) return;
    b.blur();
    if (view.tab !== 'positions' && 'audlec'.includes(b.dataset.key)) view.tab = 'positions';
    press(b.dataset.key);
  });

  for (const b of root.querySelectorAll('[data-close]')) {
    b.addEventListener('click', () => b.closest('dialog').close());
  }

  // A click puts the cursor on the row and the focus on its table.
  $('main').addEventListener('click', (e) => {
    const pane = e.target.closest('.pane[data-tab]');
    const row = e.target.closest('tbody tr[data-k]');
    if (!pane || e.target.closest('#filter')) return;
    const tab = pane.dataset.tab;
    if (tab !== 'source') view.tab = tab;
    // The corner mark of a panel opens it over the whole board, and closes it.
    if (e.target.closest('.zoomer')) { view.zoom = !view.zoom; draw(); return; }
    // The name of a panel, and of the positions when they are filtered, shows all again.
    if (e.target.closest('.pane-name, #positions-title') && view.q) { setFilter(''); return; }
    // A token, a liquidity or a strategy of a position filters by itself; again shows all.
    const word = e.target.closest('#positions .pick');
    if (word) {
      const q = word.dataset.q;
      setFilter(view.q === q ? '' : q);
      return;
    }
    if (row && state) {
      const k = Number(row.dataset.k);
      // A row of a right panel filters the positions by its name; again clears.
      if (AGGS.includes(tab)) {
        const q = nameFilter(tab, state[`by_${tab}`][k].label);
        setFilter(view.q === q ? '' : q);
        return;
      }
      sel[tab] = k;
      // In the source view the name of a source does the same.
      const cell = e.target.closest('td');
      if (tab === 'source' && cell && cell.cellIndex === 0 && state.by_source[k].head) {
        const q = `source=${state.by_source[k].source}`.toLowerCase();
        setFilter(view.q === q ? '' : q);
        return;
      }
    }
    if (!selecting()) draw();
  });

  $('positions').addEventListener('dblclick', (e) => {
    if (e.target.closest('a') || !e.target.closest('tbody tr')) return;
    window.getSelection().removeAllRanges();
    updateBalance();
  });

  // ---------------------------------------------------------------- charts

  const money = (v) => {
    if (view.unit === 'btc') return `${v.toFixed(4)} BTC`;
    if (view.unit === 'eth') return `${v.toFixed(2)} ETH`;
    return `$${Math.round(v).toLocaleString('en-US')}`;
  };
  const signed = (pct) => `${pct >= 0 ? '+' : '−'}${Math.abs(pct).toFixed(1)}%`;

  // The worth is made of three things, drawn as three rings around it: its
  // tokens outermost, its strategies, its liquidity innermost. A ring shows the
  // largest parts by name and the rest as one. A position stands under each of
  // its strategies, so their shares pass 100%: the ring shows them to scale and
  // the panel keeps the true share of each.
  const RINGS = [
    { tab: 'token', r: 47.4, top: 9, ordered: false },
    { tab: 'strategy', r: 43.4, top: 7, ordered: false },
    { tab: 'liquidity', r: 39.4, top: 6, ordered: true },
  ];

  function ringHtml({ tab, r, top, ordered }) {
    const rows = state[`by_${tab}`] || [];
    const parts = (ordered ? rows : [...rows].sort((a, b) => b.share - a.share)).filter((p) => p.share > 0);
    const named = parts.slice(0, top);
    const rest = parts.slice(top);
    const all = parts.reduce((s, p) => s + p.share, 0) || 1;
    const items = named.map((p, k) => ({
      label: p.label, share: p.share, val: p.val, q: nameFilter(tab, p.label),
      cls: tab === 'liquidity' ? `liq-${esc(p.label)}` : `c${k % 6}`,
    }));
    if (rest.length) {
      items.push({ label: `${rest.length} more`, share: rest.reduce((s, p) => s + p.share, 0), val: '', cls: 'rest', q: '' });
    }
    let from = 0;
    const arcs = items.map((it) => {
      // A ring is 100 long: a part is a dash of its share, a hair short so the
      // parts stand apart, starting at the top and going with the clock.
      const len = 100 * it.share / all;
      const dash = Math.max(len - 0.5, 0.2);
      const arc = `<circle class="${it.cls}${it.q && it.q === view.q ? ' on' : ''}" cx="50" cy="50" r="${r}" pathLength="100" `
        + `stroke-dasharray="${dash.toFixed(2)} ${(100 - dash).toFixed(2)}" stroke-dashoffset="${(25 - from).toFixed(2)}"`
        + `${it.q ? ` data-q="${esc(it.q)}"` : ''}>`
        + `<title>${esc(tab)}: ${esc(it.label)} — ${it.share.toFixed(1)}%${it.val ? ` — ${esc(it.val)}` : ''}</title></circle>`;
      from += len;
      return arc;
    }).join('');
    return `<g id="donut-${tab}">${arcs}</g>`;
  }

  function drawRings() {
    $('rings').innerHTML = RINGS.map(ringHtml).join('');
  }

  // Coins and cards of what is shown, over the worth.
  function drawKinds() {
    $('kinds').innerHTML = (state.kinds || []).filter((k) => k.count).map((k) => {
      const q = `kind=${k.label}`;
      return `<span class="pick${q === view.q ? ' hit' : ''}" data-q="${esc(q)}" title="${k.count} position${k.count > 1 ? 's' : ''}, ${k.share.toFixed(1)}%">`
        + `${esc(k.label)}s ${esc(k.val)}</span>`;
    }).join('<span class="sep"> · </span>');
  }

  // What came in, to the left of the worth, and what went out, to its right:
  // the net change of each position's amount over the window.
  function drawFlow(side, sign) {
    const f = state.flows;
    const s = f ? f[side] : null;
    $(`pane-${side}`).classList.toggle('empty', !s || !s.count);
    if (!s) return;
    $(`${side}-window`).textContent = f.window;
    $(`${side}-sum`).textContent = s.count ? s.val : '—';
    $(`${side}-rows`).tBodies[0].innerHTML = s.rows.map((m) => (
      `<tr title="${m.how === 'chain' ? 'read from the chain' : 'typed by hand'}, ${esc(clock(m.at))}${m.source ? `, ${esc(m.source)}` : ''}">`
      + `<td>${pick('token', m.token)}</td><td class="r delta">${sign}${esc(m.delta)}</td><td class="r">${esc(m.val)}</td></tr>`
    )).join('');
    const promised = f.committed ? `promised ${f.committed[side]}` : '';
    const since = f.since
        ? `none since ${day(Date.parse(f.since) / 1000)}`
      : 'from the first change';
    $(`${side}-foot`).textContent = [promised, s.count ? '' : since].filter(Boolean).join(' · ');
  }

  function drawFlows() {
    drawFlow('in', '+');
    drawFlow('out', '−');
    const f = state.flows;
    $('net').textContent = f && (f.in.count || f.out.count) ? `net of ${f.window}: ${f.net}` : '';
  }

  // When what is shown unlocks: liquid now, each day ahead, never.
  function drawUnlocks() {
    const rows = state.unlocks || [];
    const left = (d) => {
      const n = Math.round((Date.parse(d) - Date.now()) / 864e5);
      return Number.isFinite(n) && n > 0 ? `in ${n}d` : '';
    };
    const bar = $('unlock-bar');
    bar.innerHTML = rows.filter((r) => r.share > 0).map((r) => (
      `<span class="seg bg-${esc(r.horizon)}" data-q="unlock=${esc(r.day)}" data-share="${r.share}" title="${esc(r.day)} — ${r.share.toFixed(1)}% — ${esc(r.val)}"></span>`
    )).join('');
    for (const seg of bar.children) seg.style.setProperty('flex-grow', seg.dataset.share);
    $('unlock-rows').tBodies[0].innerHTML = rows.map((r) => {
      const q = `unlock=${r.day}`;
      return `<tr class="liq-${esc(r.horizon)}${q === view.q ? ' on' : ''}" data-q="${esc(q)}">`
        + `<td>${esc(r.day)}</td><td class="dim">${left(r.day)}</td>`
        + `<td class="tokens" title="${esc(r.tokens.join(', '))}">${esc(r.tokens.join(' '))}</td>`
        + `<td class="r">${r.share.toFixed(1)}%</td><td class="r">${esc(r.val)}</td></tr>`;
    }).join('');
  }

  // A part of a ring, coins or cards, a token that moved, a day of unlock: a
  // click filters the positions by it; again shows all.
  for (const id of ['core', 'pane-in', 'pane-out', 'pane-unlock']) {
    $(id).addEventListener('click', (e) => {
      const part = e.target.closest('[data-q]');
      if (!part) return;
      setFilter(view.q === part.dataset.q ? '' : part.dataset.q);
    });
  }

  // The history, `past` (the browser has its own `history`): [[unix seconds, usd, eth, btc or null], …],
  // oldest first. `series()` is it in the unit of the page — [[seconds, worth], …] — without the
  // points that have no worth in that unit (bitcoins were not counted at first).
  let past = [];
  const series = () => {
    const col = { usd: 1, eth: 2, btc: 3 }[view.unit];
    return past.filter((p) => p[col] != null && p[col] > 0).map((p) => [p[0], p[col]]);
  };
  let shown = []; // the series the chart was last drawn from
  let historyFor = null;
  let pastOf = '';    // the filter `past` is the history of
  let probe = null; // the point under the pointer

  async function loadHistory(stamp) {
    historyFor = stamp;
    try {
      const q = view.q;
      const points = await source.history(q);
      if (stamp !== historyFor) return; // a newer filter has asked since
      past = points;
      pastOf = q;
    } catch (e) {
      if (stamp === historyFor) historyFor = null; // ask again with the next answer
      return;
    }
    drawHistory();
  }

  const day = (t) => new Date(t * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
  const hour = (t) => new Date(t * 1000).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

  // The change against the point nearest to `ago` seconds back, when there is
  // one within a quarter of that span of it.
  function changeOver(ago) {
    const past = shown;
    if (past.length < 2) return null;
    const last = past[past.length - 1];
    const want = last[0] - ago;
    const then = past.reduce((a, b) => (Math.abs(b[0] - want) < Math.abs(a[0] - want) ? b : a));
    if (then === last || Math.abs(then[0] - want) > ago / 4 || !then[1]) return null;
    return 100 * (last[1] / then[1] - 1);
  }

  function changeHtml(label, pct) {
    return pct === null ? '' : `<span class="dim">${label}</span> <span class="${pct >= 0 ? 'up' : 'down'}">${signed(pct)}</span>`;
  }

  function drawHistory() {
    const svg = $('history');
    const w = Math.max(svg.clientWidth, 60);
    const h = Math.max(svg.clientHeight, 40);
    svg.setAttribute('viewBox', `0 0 ${w} ${h}`);
    $('history-name').textContent = pastOf ? `${pastOf} over time` : 'All positions over time';
    const past = series();
    if (probe && !past.some((p) => p[0] === probe[0])) probe = null;
    if (probe) probe = past.find((p) => p[0] === probe[0]);
    shown = past;
    $('day-change').innerHTML = changeHtml('24h', changeOver(86400));

    if (past.length < 2) {
      $('history-change').textContent = '';
      svg.innerHTML = `<text x="${w / 2}" y="${h / 2}" text-anchor="middle">${pastOf ? 'no history of these positions yet' : 'the history starts now'} — a point with every hourly repricing</text>`;
      return;
    }
    const first = past[0];
    const last = past[past.length - 1];
    const values = past.map((p) => p[1]);
    const [lo, hi] = [Math.min(...values), Math.max(...values)];
    const span = hi - lo || hi || 1;
    const [top, bottom, right] = [6, h - 14, w - 5];
    const x = (t) => (last[0] === first[0] ? right : (right * (t - first[0])) / (last[0] - first[0]));
    const y = (v) => bottom - ((bottom - top) * (v - lo)) / span;
    const line = past.map((p, k) => `${k ? 'L' : 'M'}${x(p[0]).toFixed(1)} ${y(p[1]).toFixed(1)}`).join(' ');

    const whole = 100 * (last[1] / first[1] - 1);
    const days = Math.max(1, Math.round((last[0] - first[0]) / 86400));
    $('history-change').innerHTML = changeHtml(`${days}d`, whole)
      + ` <span class="dim">· ${money(lo)} – ${money(hi)}</span>`;

    let read = '';
    if (probe) {
      const px = x(probe[0]);
      const left = px > w / 2;
      read = `<line class="probe" x1="${px}" x2="${px}" y1="${top}" y2="${bottom}"/>`
        + `<circle class="dot" cx="${px}" cy="${y(probe[1])}" r="3.5"/>`
        + `<text class="read" x="${left ? px - 7 : px + 7}" y="${top + 9}" text-anchor="${left ? 'end' : 'start'}">`
        + `${money(probe[1])} · ${day(probe[0])} ${hour(probe[0])}</text>`;
    }
    svg.innerHTML = `<line class="grid" x1="0" x2="${w}" y1="${bottom}" y2="${bottom}"/>`
      + `<path class="field" d="${line} L${x(last[0]).toFixed(1)} ${bottom} L0 ${bottom} Z"/>`
      + `<path class="line" d="${line}"/>`
      + `<circle class="dot" cx="${x(last[0])}" cy="${y(last[1])}" r="3.5"/>`
      + `<text x="0" y="${h - 2}">${day(first[0])}</text>`
      + `<text x="${w}" y="${h - 2}" text-anchor="end">${day(last[0])} ${hour(last[0])}</text>`
      + read;
  }

  // The pointer over the history reads the point nearest to it.
  $('history').addEventListener('mousemove', (e) => {
    const past = shown;
    if (past.length < 2) return;
    const box = $('history').getBoundingClientRect();
    const [first, last] = [past[0], past[past.length - 1]];
    const t = first[0] + ((e.clientX - box.left) / Math.max(box.width - 5, 1)) * (last[0] - first[0]);
    const near = past.reduce((a, b) => (Math.abs(b[0] - t) < Math.abs(a[0] - t) ? b : a));
    if (!probe || near[0] !== probe[0]) { probe = near; drawHistory(); }
  });
  $('history').addEventListener('mouseleave', () => { probe = null; drawHistory(); });
  new ResizeObserver(() => drawHistory()).observe($('history'));

  // ------------------------------------------------------------------ beat

  readUrl();
  $('filter').value = view.q;
  load(true);
  setInterval(() => { if (!document.hidden) load(); }, POLL_MS);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) load(); });

  return { root, load };
}

window.Sigma = { mount: sigmaMount, http: sigmaHttp };

// A page that names where to mount gets the board at once, on the service
// that served it: <script src="/app.js" data-mount="sigma">.
{
  const me = document.currentScript;
  const at = me && me.dataset.mount ? document.getElementById(me.dataset.mount) : null;
  if (at) sigmaMount(at, sigmaHttp(), { address: true });
}
