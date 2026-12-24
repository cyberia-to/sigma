// The keys: what lies under each source of the positions. Drawn from
// /api/sources; no number is computed here but the sums of shares.
'use strict';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => (
  { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]
));
const UNITS = ['usd', 'btc', 'eth'];
const POLL_MS = 5000;

// The key that stands open is the last part of the path: /source/main.
let open = decodeURIComponent(location.pathname.replace(/^\/source\/?/, ''));
let unit = 'usd';
let data = null;
let lastText = '';
let shownFirst = false;

function readUnit() {
  let kept = null;
  try { kept = localStorage.getItem('sigma-unit'); } catch (e) { /* no storage */ }
  const asked = (new URLSearchParams(location.search).get('unit') || kept || 'usd').toLowerCase();
  unit = UNITS.includes(asked) ? asked : 'usd';
}

function writeUrl() {
  const path = open ? `/source/${encodeURIComponent(open)}` : '/source';
  history.replaceState(null, '', unit === 'usd' ? path : `${path}?unit=${unit}`);
  $('back').href = unit === 'usd' ? '/' : `/?unit=${unit}`;
}

const pct = (v) => `${v.toFixed(1)}%`;

function barHtml(s, widest) {
  // As long as the key's share of the whole against the largest key; cut by liquidity.
  const parts = s.liquidity.map((l) => (
    `<span class="seg bg-${esc(l.label)}" title="${esc(l.label)} — ${pct(l.share)} of this key"></span>`
  )).join('');
  return `<span class="keybar" data-w="${(100 * s.share / widest).toFixed(2)}" data-parts="${esc(s.liquidity.map((l) => l.share).join(' '))}">${parts}</span>`;
}

function neuronHtml(p) {
  if (!p.neuron_short) return '';
  return p.explorer
    ? `<a href="${esc(p.explorer)}" target="_blank" rel="noopener noreferrer" title="${esc(p.neuron)}">${esc(p.neuron_short)}</a>`
    : `<span title="${esc(p.neuron)}">${esc(p.neuron_short)}</span>`;
}

function positionsHtml(s) {
  const q = (field, value) => `/?q=${encodeURIComponent(`${field}=${value}`.toLowerCase())}${unit === 'usd' ? '' : `&unit=${unit}`}`;
  const rows = s.positions.map((p) => (
    '<tr>'
    + `<td><a href="${esc(q('token', p.token))}">${esc(p.token)}</a></td>`
    + `<td class="r">${esc(p.amount)}</td>`
    + `<td>${neuronHtml(p)}</td>`
    + `<td class="r">${esc(p.val)}</td>`
    + `<td class="r">${pct(p.share)}</td>`
    + `<td class="liq-${esc(p.liquidity)}">${esc(p.liquidity)}</td>`
    + `<td>${esc(p.strategies.join(', '))}</td>`
    + '</tr>'
  )).join('');
  return '<tr class="inside"><td colspan="7"><table class="held">'
    + `<thead><tr><th>Token</th><th class="r">Amount</th><th>Neuron</th><th class="r">Valuation</th><th class="r">% of key</th><th>Liquidity</th><th>Strategy</th></tr></thead>`
    + `<tbody>${rows}</tbody></table>`
    + `<a class="all" href="${esc(q('source', s.source))}">these positions in the list →</a></td></tr>`;
}

function draw() {
  if (!data) return;
  $('worth').textContent = data.worth;
  for (const b of $('units').children) {
    b.classList.toggle('on', b.dataset.unit === unit);
    b.textContent = data.worth_in[b.dataset.unit];
  }

  const list = data.sources;
  const widest = Math.max(...list.map((s) => s.share), 0.001);
  $('sources').tBodies[0].innerHTML = list.map((s) => {
    const holds = s.positions.filter((p) => p.share >= 1).slice(0, 5).map((p) => `${esc(p.token)} ${p.share.toFixed(0)}%`).join(' · ');
    return `<tr class="key${s.source === open ? ' open' : ''}" data-source="${esc(s.source)}">`
      + `<td class="name">${esc(s.source || '(no source)')}</td>`
      + `<td class="r">${esc(s.val)}</td>`
      + `<td class="r">${pct(s.share)}</td>`
      + `<td class="bar">${barHtml(s, widest)}</td>`
      + `<td class="r">${s.count}</td>`
      + `<td class="r">${s.neurons}</td>`
      + `<td class="holds dim">${holds}</td>`
      + '</tr>'
      + (s.source === open ? positionsHtml(s) : '');
  }).join('');
  // Widths go on by the object model: the page allows no inline style.
  for (const bar of document.querySelectorAll('.keybar')) {
    bar.style.width = `${bar.dataset.w}%`;
    const shares = bar.dataset.parts.split(' ');
    [...bar.children].forEach((seg, k) => { seg.style.width = `${shares[k]}%`; });
  }

  // How concentrated the worth is.
  const top = (n) => list.slice(0, n).reduce((sum, s) => sum + s.share, 0);
  const half = list.findIndex((_, k) => top(k + 1) >= 50) + 1;
  $('keys-sum').innerHTML = list.length
    ? `<b>${list.length}</b> keys hold <b>${data.positions}</b> positions<br>`
      + `the largest, <b>${esc(list[0].source)}</b>, holds <b>${pct(list[0].share)}</b><br>`
      + `the top three hold <b>${pct(top(3))}</b><br>`
      + `half of the worth lies on <b>${half}</b> ${half === 1 ? 'key' : 'keys'}`
    : '';
  $('keys-note').textContent = 'A key is the source of a position. The bar is the key\'s share of the whole, cut by how soon its parts can be sold. A click on a key shows what it holds.';

  if (open && !shownFirst) {
    shownFirst = true;
    document.querySelector('tr.key.open')?.scrollIntoView({ block: 'nearest' });
  }
}

async function load() {
  try {
    const res = await fetch(`/api/sources?unit=${unit}`, { cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const text = await res.text();
    if (text === lastText) return;
    // A beat must not redraw the text someone is in the middle of copying.
    const s = window.getSelection();
    if (data && s && !s.isCollapsed) return;
    lastText = text;
    data = JSON.parse(text);
    draw();
  } catch (e) { /* the next beat asks again */ }
}

$('sources').addEventListener('click', (e) => {
  if (e.target.closest('a')) return;
  const row = e.target.closest('tr.key');
  if (!row) return;
  open = open === row.dataset.source ? '' : row.dataset.source;
  writeUrl();
  draw();
});

$('units').addEventListener('click', (e) => {
  const b = e.target.closest('button[data-unit]');
  if (!b || b.dataset.unit === unit) return;
  unit = b.dataset.unit;
  try { localStorage.setItem('sigma-unit', unit); } catch (err) { /* no storage */ }
  writeUrl();
  load();
});

document.addEventListener('keydown', (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.key === 'Escape' || e.key === 'q') location.href = $('back').href;
  if (e.key === 'v') $('units').children[(UNITS.indexOf(unit) + 1) % UNITS.length].click();
});

readUnit();
writeUrl();
load();
setInterval(() => { if (!document.hidden) load(); }, POLL_MS);
