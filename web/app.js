// The page draws what /api/state hands it and sends back the terminal's
// operations. No number is computed here.
'use strict';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => (
  { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]
));

const TABS = ['positions', 'token', 'liquidity', 'strategy']; // keys 1-4, and Tab's round
const PLATFORMS = ['osx', 'android', 'chrome', 'terminal'];
const NOT_A_SITE = new Set(['osx', 'chrome', 'web', 'cyb', 'android', 'terminal']);
const POLL_MS = 2000;

// What is looked at; kept in the address bar, so a view is a link.
const view = { q: '', source: false, tab: 'positions', unit: 'usd' };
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
  const p = new URLSearchParams(location.search);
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
    const url = `/api/state?q=${encodeURIComponent(view.q)}&unit=${view.unit}`;
    const res = await fetch(url, { cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const text = await res.text();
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

async function post(url, body) {
  try {
    const res = await fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    return await res.json().catch(() => ({ ok: false, error: `HTTP ${res.status}` }));
  } catch (e) {
    return { ok: false, error: 'sigma is not answering' };
  }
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
    + `<td>${pick('liquidity', r.liquidity)}</td>`
    + `<td class="strategies" title="${esc(r.strategies.join(', '))}">${strategiesHtml(r)}</td>`
    + `<td class="where">${whereHtml(r)}</td>`
    // The source is the door to its key: the page of what lies on which key.
    + `<td class="source">${r.source ? `<a href="${esc(keyUrl(r.source))}" title="what lies on the key ${esc(r.source)}">${esc(r.source)}</a>` : ''}</td>`
    // The valuation stands last, apart: it is where the eye lands.
    + `<td class="r">${esc(r.val)}</td>`
    + '</tr>';
}

// The page of the keys, open on one of them, in the unit of this page.
const keyUrl = (source) => `/source/${encodeURIComponent(source)}${view.unit === 'usd' ? '' : `?unit=${view.unit}`}`;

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
  $('worth').textContent = state.worth;
  drawUnit();
  $('updated').textContent = state.updated ? `Updated: ${clock(state.updated)}` : 'No price data';
  $('busy').hidden = !state.busy;
  $('busy').textContent = state.busy ? `refreshing ${state.busy}` : '';
  drawDonuts();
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
  $('side-aggs').hidden = view.source;
  $('side-source').hidden = !view.source;
  drawAgg('agg-liquidity', 'liquidity', state.by_liquidity);
  drawAgg('agg-strategy', 'strategy', state.by_strategy);
  drawAgg('agg-token', 'token', state.by_token);
  $('by-source').tBodies[0].innerHTML = state.by_source.map(sourceRow).join('');

  for (const pane of document.querySelectorAll('.pane[data-tab]')) {
    pane.classList.toggle('focused', pane.dataset.tab === view.tab);
  }

  if (follow) {
    follow = false;
    const pane = cursorPane();
    const row = document.querySelector(`.pane[data-tab="${pane}"] tr.sel`);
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
    case '?': $('help-dialog').showModal(); break;
    default: return false;
  }
  return true;
}

document.addEventListener('keydown', (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;

  const dialog = document.querySelector('dialog[open]');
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

  if (document.activeElement === $('filter')) {
    if (e.key === 'Escape') { e.preventDefault(); setFilter(''); $('filter').blur(); }
    if (e.key === 'Enter') { e.preventDefault(); $('filter').blur(); }
    return;
  }

  // Esc shows all positions again, wherever the filter came from.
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

for (const b of document.querySelectorAll('[data-close]')) {
  b.addEventListener('click', () => b.closest('dialog').close());
}

// A click puts the cursor on the row and the focus on its table.
$('main').addEventListener('click', (e) => {
  const pane = e.target.closest('.pane[data-tab]');
  const row = e.target.closest('tbody tr[data-k]');
  if (!pane || e.target.closest('#filter')) return;
  const tab = pane.dataset.tab;
  if (tab !== 'source') view.tab = tab;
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

// A ring of what the positions are made of: the largest parts by name and
// the rest as one. `keep` names stay in the order given (liquidity has its
// own); without it the parts stand by size. A position stands under each of
// its strategies, so their shares pass 100%: the ring shows them to scale
// and the list keeps the true share of each.
function donutHtml(tab, title, rows, top, ordered) {
  const parts = (ordered ? rows : [...rows].sort((a, b) => b.share - a.share)).filter((r) => r.share > 0);
  const named = parts.slice(0, top);
  const rest = parts.slice(top);
  const all = parts.reduce((s, r) => s + r.share, 0) || 1;
  const cls = (r, k) => (tab === 'liquidity' ? `liq-${esc(r.label)}` : `c${k}`);
  const items = named.map((r, k) => ({ label: r.label, share: r.share, usd: r.val, cls: cls(r, k), q: nameFilter(tab, r.label) }));
  if (rest.length) {
    items.push({ label: `${rest.length} more`, share: rest.reduce((s, r) => s + r.share, 0), usd: '', cls: 'rest', q: '' });
  }
  let from = 0;
  const arcs = items.map((it) => {
    // The ring is 100 long (r = 100 / 2π): a part is a dash of its share,
    // a hair short so the parts stand apart, in a pattern of the whole ring.
    const len = 100 * it.share / all;
    const dash = Math.max(len - 0.9, 0.3);
    const arc = `<circle class="${it.cls}" cx="21" cy="21" r="15.9155" stroke-dasharray="${dash.toFixed(2)} ${(100 - dash).toFixed(2)}" `
      + `stroke-dashoffset="${(25 - from).toFixed(2)}"${it.q ? ` data-q="${esc(it.q)}"` : ''}>`
      + `<title>${esc(it.label)} — ${it.share.toFixed(1)}%${it.usd ? ` — ${esc(it.usd)}` : ''}</title></circle>`;
    from += len;
    return arc;
  }).join('');
  const list = items.map((it) => (
    `<li class="${it.cls}${it.q && it.q === view.q ? ' on' : ''}"${it.q ? ` data-q="${esc(it.q)}"` : ''} title="${esc(it.label)}${it.usd ? ` — ${esc(it.usd)}` : ''}">`
    + `<span class="key"></span><span class="name">${esc(it.label)}</span><span class="pct">${it.share.toFixed(0)}%</span></li>`
  )).join('');
  return `<svg viewBox="0 0 42 42" role="img" aria-label="By ${esc(title)}">${arcs}<text x="21" y="22.6">${esc(title)}</text></svg><ul>${list}</ul>`;
}

function drawDonuts() {
  $('donut-liquidity').innerHTML = donutHtml('liquidity', 'liquidity', state.by_liquidity, 6, true);
  $('donut-strategy').innerHTML = donutHtml('strategy', 'strategy', state.by_strategy, 4, false);
  $('donut-token').innerHTML = donutHtml('token', 'token', state.by_token, 4, false);
}

// A part of a ring, or its name in the list, filters the positions by it.
$('hero-donuts').addEventListener('click', (e) => {
  const part = e.target.closest('[data-q]');
  if (!part) return;
  setFilter(view.q === part.dataset.q ? '' : part.dataset.q);
});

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
    const res = await fetch(`/api/history?q=${encodeURIComponent(q)}`, { cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const points = (await res.json()).points || [];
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
