// Drive the page by its keys, in the browser, and report what it shows.
// The body of an async function, for cyber/scripts/cdp.py --eval (the README has the line);
// run it against a COPY of the positions file — it adds and deletes a row.

  const out = [];
  const check = (name, ok, detail = '') => out.push(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok || !detail ? '' : ` — ${detail}`}`);
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const key = (k, opts = {}) => document.activeElement.dispatchEvent(
    new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true, ...opts }));
  const rows = () => [...document.querySelectorAll('#positions tbody tr')];
  const cursor = () => rows().findIndex((r) => r.classList.contains('sel'));
  const cell = (r, n) => r.cells[n].textContent.trim();
  const status = () => document.getElementById('status-text').textContent;
  const open = () => document.querySelector('dialog[open]')?.id ?? null;
  const fill = (name, value) => { document.getElementById(`f-${name}`).value = value; };
  const submit = async () => { document.getElementById('form').requestSubmit(); await sleep(400); };

  const total = rows().length;
  check('rows drawn', total > 10, String(total));
  check('cursor on the first row', cursor() === 0);

  key('j'); key('j'); key('k');
  check('j j k moves the cursor to row 1', cursor() === 1, String(cursor()));
  key('G');
  check('G goes to the bottom', cursor() === total - 1);
  key('g');
  check('g goes to the top', cursor() === 0);

  key('2');
  check('2 focuses By Token', document.querySelector('.pane[data-tab="token"]').classList.contains('focused'));
  // In a right panel the cursor is the filter: on the title it means all.
  const tokenTitle = document.getElementById('title-token').parentElement;
  const tokenCursor = () => document.querySelector('#agg-token tr.sel');
  check('the cursor of a right panel starts on its title', tokenTitle.classList.contains('sel') && !tokenCursor());
  key('j'); await sleep(400);
  const firstToken = cell(document.querySelector('#agg-token tbody tr'), 0);
  check('j takes it to the first name and filters by it', tokenCursor()?.sectionRowIndex === 0 && !tokenTitle.classList.contains('sel')
    && rows().length < total && rows().every((r) => cell(r, 0) === firstToken), `${rows().length} ${firstToken}`);
  key('k'); await sleep(400);
  check('k takes it back to the title: all positions', tokenTitle.classList.contains('sel') && !tokenCursor() && rows().length === total);
  key('Tab'); key('Tab'); key('Tab');
  check('Tab comes round to Positions', document.getElementById('pane-positions').classList.contains('focused'));

  key('s');
  check('s shows the source view', !document.getElementById('side-source').hidden && document.getElementById('pane-token').hidden);
  check('the view is in the address', location.search === '?view=source', location.search);
  key('s');

  const usd = (r) => Number(cell(r, 7).replace(/[$,]/g, ""));
  const values = rows().map(usd);
  check('positions stand by valuation, largest first', values.every((v, n) => n === 0 || values[n - 1] >= v), values.slice(0, 6).join(' '));
  check('the i switch is gone', !document.querySelector('[data-key="i"]') && !document.getElementById('liq-label'));
  key('i'); await sleep(300);
  check('i does nothing', rows().length === total && location.search === '', location.search);

  // One heading over the three tables of the right side, their columns in line.
  const edge = (el) => Math.round(el.getBoundingClientRect().right);
  const column = (n) => [
    document.querySelector('#agg-strategy th:nth-child(' + n + ')'),
    document.querySelector('#agg-liquidity td:nth-child(' + n + ')'),
    document.querySelector('#agg-strategy td:nth-child(' + n + ')'),
  ].map(edge);
  // The header: three rings of what the positions are made of, and their history.
  const rings = ['liquidity', 'strategy', 'token'].map((n) => document.querySelectorAll('#donut-' + n + ' circle').length);
  check('three rings, each of several parts', rings.every((n) => n >= 2), rings.join());
  const ringPart = document.querySelector('#donut-token circle[data-q]');
  ringPart.dispatchEvent(new MouseEvent('click', { bubbles: true })); await sleep(400);
  check('a part of a ring filters by it', location.search === '?q=' + encodeURIComponent(ringPart.dataset.q) && rows().length < total, location.search);
  document.querySelector('#donut-token circle[data-q]').dispatchEvent(new MouseEvent('click', { bubbles: true })); await sleep(400);
  check('the same part again shows all', location.search === '' && rows().length === total, location.search);
  const drawn = document.querySelector('#history path.line') || document.querySelector('#history text');
  check('the history is drawn, or says that it starts now', !!drawn);
  // The worth is the centre of the sheet, on both axes; what came in stands to its left, what went out to its right.
  const mid = (id) => { const b = document.getElementById(id).getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; };
  const [wx, wy] = mid('worth');
  check('the worth stands in the exact middle of the sheet', Math.abs(wx - innerWidth / 2) <= 1 && Math.abs(wy - innerHeight / 2) <= 1, [wx, wy, innerWidth / 2, innerHeight / 2].join(' '));
  check('what came in is left of it and what went out right, on its level', mid('pane-in')[0] < wx && mid('pane-out')[0] > wx
    && Math.abs(mid('pane-in')[1] - wy) <= 1 && Math.abs(mid('pane-out')[1] - wy) <= 1, mid('pane-in') + ' ' + mid('pane-out'));
  check('its history is above it and the days of unlock below', mid('pane-history')[1] < wy && mid('pane-unlock')[1] > wy
    && Math.abs(mid('pane-history')[0] - wx) <= 1 && Math.abs(mid('pane-unlock')[0] - wx) <= 1);
  const days = [...document.querySelectorAll('#unlock-rows tbody tr')];
  check('the days of unlock are listed and drawn', days.length >= 1 && document.querySelectorAll('#unlock-bar .seg').length >= 1, String(days.length));
  days[days.length - 1].click(); await sleep(400);
  check('a day of unlock filters by it', location.search.startsWith('?q=unlock%3D') && rows().length < total, location.search);
  document.querySelector('#unlock-rows tbody tr.on').click(); await sleep(400);
  check('and again shows all', location.search === '' && rows().length === total, location.search);
  const wide = () => document.getElementById('pane-positions').getBoundingClientRect().width;
  const corner = wide();
  key('z'); await sleep(200);
  check('z opens the panel over the whole board', wide() > innerWidth - 20 && wide() > corner, wide() + ' ' + corner);
  key('Escape'); await sleep(200);
  check('Esc closes it', wide() === corner, String(wide()));

  // One unit of worth at a time, taken by one click: USD, BTC, ETH.
  const unitOf = () => [cell(rows()[0], 7), document.getElementById('worth').textContent, location.search].join(' | ');
  const heads = [...document.querySelectorAll('#positions th')].map((t) => t.textContent);
  check('the positions name one price and one valuation', heads.filter((t) => /Price|Val|Age/.test(t)).join() === 'Valuation', heads.join());
  const colsAt = () => [...document.querySelectorAll('#positions th')].map((t) => Math.round(t.getBoundingClientRect().left)).join(' ');
  const colsUsd = colsAt();
  document.querySelector('#units [data-unit=btc]').click(); await sleep(500);
  check('another unit moves no column', colsAt() === colsUsd, colsAt() + ' / ' + colsUsd);
  check('a click counts everything in bitcoins', rows().every((r) => /^(₿|-)/.test(cell(r, 7))) && / BTC$/.test(document.getElementById('worth').textContent) && location.search === '?unit=btc' && rows().every((r) => !cell(r, 7).includes('$')) && !document.querySelector('#agg-token td:nth-child(2)').textContent.includes('$'), unitOf());
  check('the unit taken is marked', document.querySelector('#units .on').dataset.unit === 'btc' && document.querySelectorAll('#units .on').length === 1);
  key('v'); await sleep(500);
  check('v takes the next unit', cell(rows()[0], 7).startsWith('Ξ') && / ETH$/.test(document.getElementById('worth').textContent) && location.search === '?unit=eth', unitOf());
  document.querySelector('#units [data-unit=usd]').click(); await sleep(500);
  check('and dollars again', cell(rows()[0], 7).startsWith('$') && document.getElementById('worth').textContent.startsWith('$') && location.search === '', unitOf());

  // The order of a position: what, how much, where, what it costs; then how it is held; its key last.
  check('the columns stand in their order', heads.join() === 'Token,Amount,Neuron,Unlock,Strategy,Where,Source,Valuation', heads.join());
  const door = rows()[0].querySelector('td.source a');
  check('the source of a position is the door to its key', door?.getAttribute('href') === '/source/' + encodeURIComponent(cell(rows()[0], 6)), door?.getAttribute('href'));

  // The history is that of the positions shown: a filter has its own.
  const caption = () => document.getElementById('history-name').textContent;
  const line = () => document.querySelector('#history path.line')?.getAttribute('d') || document.querySelector('#history text')?.textContent;
  const whole = line();
  check('unfiltered, the history is of all positions', caption() === 'All positions over time', caption());
  rows()[0].cells[0].querySelector('.pick').click(); await sleep(900);
  check('a filter draws its own history', caption() === location.search.slice(3).replace('%3D', '=') + ' over time' && line() !== whole, caption());
  rows()[0].cells[0].querySelector('.pick').click(); await sleep(900);
  check('and without it the whole again', caption() === 'All positions over time' && line() === whole, caption());

  check('each table of the right side has its heading', document.querySelectorAll('#side .pane:not([hidden]) thead').length === 3 && !!document.querySelector('#agg-token thead'));
  const tokenHeads = [...document.querySelectorAll('#agg-token thead th')].map((t) => t.textContent).join();
  check('the tokens have a heading of their own, with the price and its age', tokenHeads === 'Token,Price,Age,%,Count,Valuation'
    && /^[$₿Ξ-]/.test(document.querySelector('#agg-token tbody td:nth-child(2)').textContent), tokenHeads);
  const sideHeads = [...document.querySelectorAll('#agg-strategy thead th')].map((t) => t.textContent).join();
  check('the valuation stands last in the right panels too', sideHeads === 'Strategy,%,Count,Valuation', sideHeads);
  // The token of the position under the cursor is marked among the tokens.
  const marked = () => [...document.querySelectorAll('#agg-token tr.cur')].map((r) => r.cells[0].textContent).join();
  rows()[3].cells[1].click(); await sleep(200);
  check('a click on a position marks its token', marked() === cell(rows()[3], 0), marked() + ' / ' + cell(rows()[3], 0));
  key('g'); await sleep(200);
  check('and the mark follows the cursor', marked() === cell(rows()[0], 0), marked());
  check('its columns stand in line', [2, 3, 4].every((n) => new Set(column(n)).size === 1), JSON.stringify([2, 3, 4].map(column)));

  key('/');
  const f = document.getElementById('filter');
  check('/ focuses the filter', document.activeElement === f);
  f.value = 'token=eth'; f.dispatchEvent(new Event('input')); await sleep(400);
  check('filter narrows and titles', rows().every((r) => cell(r, 0) === 'ETH')
    && document.getElementById('positions-title').textContent.includes('[/token=eth]'));
  key('Escape'); await sleep(400);
  check('Esc clears the filter', rows().length === total && f.value === '');

  key('?');
  check('? opens help', open() === 'help-dialog');
  key('?');
  check('? closes help', open() === null);

  // Add a row after the first, give it an amount, edit, cycle, move, delete.
  key('a');
  check('a opens Add Position', open() === 'form-dialog' && document.getElementById('form-title').textContent === 'Add Position');
  await submit();
  check('an empty add is refused in the form', open() === 'form-dialog' && !document.getElementById('form-error').hidden);
  fill('source', 'pagecheck'); fill('token', 'zzz'); fill('strategy', 'check'); fill('neuron', '0x' + 'ab'.repeat(20));
  await submit();
  // A row without a price is worth nothing: it stands among the last, and the cursor goes to it.
  const mine = () => rows()[cursor()];
  check('the cursor follows the added row', open() === null && rows().length === total + 1 && cursor() > 0 && cell(mine(), 6) === 'pagecheck', `${cursor()} ${cell(mine(), 6)}`);
  check('the neuron is a link to its explorer', mine().querySelector('td.neuron a')?.href.startsWith('https://etherscan.io/address/0xabab'));

  key('u');
  check('u opens Update Balance with the amount', open() === 'form-dialog' && document.getElementById('f-amount').value === '0');
  fill('amount', 'abc'); await submit();
  check('a bad amount stays in the form', open() === 'form-dialog' && document.getElementById('form-error').textContent === 'Invalid amount');
  fill('amount', '12.5'); await submit();
  check('amount written', open() === null && cell(mine(), 6) === 'pagecheck' && cell(mine(), 1).endsWith('12.5000'), cell(mine(), 1));

  key('e');
  check('the form shows the strategies', document.getElementById('f-strategy').value === 'check');
  fill('strategy', 'checked, Pagetag'); fill('chrome', 'example.org'); await submit();
  check('edit written, the site is a link', cell(mine(), 4) === 'checked, pagetag' && mine().querySelector('td.where a')?.href === 'https://example.org/', cell(mine(), 4));

  // A row stands under each of its strategies; a strategy filters by itself and shows where it hit.
  const strategyNames = () => [...document.querySelectorAll('#agg-strategy td:first-child')].map((c) => c.textContent);
  check('each strategy has its row in By Strategy', strategyNames().includes('checked') && strategyNames().includes('pagetag'));
  mine().querySelectorAll('.strategy')[1].click(); await sleep(400);
  check('a strategy of a row filters by it', location.search === '?q=strategy%3Dpagetag' && rows().length === 1 && cell(rows()[0], 6) === 'pagecheck', location.search);
  check('the strategy that hit stands out among the others', [...rows()[0].querySelectorAll('.strategy')].map((t) => t.classList.contains('hit')).join() === 'false,true');
  check('By Strategy holds the cursor on it', document.querySelector('#agg-strategy tr.sel td')?.textContent === 'pagetag');
  rows()[0].querySelectorAll('.strategy')[1].click(); await sleep(400);
  check('the same strategy again shows all', location.search === '' && rows().length === total + 1 && cell(mine(), 6) === 'pagecheck', `${location.search} ${rows().length}`);

  // The token and the liquidity of a row filter the same way.
  mine().cells[0].querySelector('.pick').click(); await sleep(400);
  check('the token of a row filters by it', location.search === '?q=token%3Dzzz' && rows().length === 1
    && rows()[0].cells[0].querySelector('.pick.hit') && document.querySelector('#agg-token tr.sel td')?.textContent === 'ZZZ', location.search);
  rows()[0].cells[0].querySelector('.pick').click(); await sleep(400);
  check('the same token again shows all', location.search === '' && rows().length === total + 1 && cell(mine(), 6) === 'pagecheck', location.search);
  const liqOfMine = cell(mine(), 3);
  mine().cells[3].querySelector('.pick').click(); await sleep(400);
  check('the liquidity of a row filters by it', location.search === `?q=unlock%3D${liqOfMine}` && rows().length < total + 1
    && rows().every((r) => cell(r, 3) === liqOfMine) && cell(mine(), 6) === 'pagecheck', location.search);
  mine().cells[3].querySelector('.pick').click(); await sleep(400);
  check('the same liquidity again shows all', location.search === '' && rows().length === total + 1 && cell(mine(), 6) === 'pagecheck', location.search);

  key('l'); await sleep(400);
  check('l cycles liquidity', cell(mine(), 3) === 'never' && mine().classList.contains('liq-never'), cell(mine(), 3));

  // The cursor stays on its row when a new amount moves the row: give the
  // largest position nothing and it falls to the rows worth nothing.
  key('g');
  const top = [cell(rows()[0], 6), cell(rows()[0], 0)].join(' ');
  key('u');
  const was = document.getElementById('f-amount').value;
  fill('amount', '0'); await submit();
  check('a row that lost its valuation falls, the cursor with it', cursor() > 0 && [cell(mine(), 6), cell(mine(), 0)].join(' ') === top, `${cursor()} ${top}`);
  key('u'); fill('amount', was); await submit();
  check('given back, it rises to the top again', cursor() === 0 && [cell(rows()[0], 6), cell(rows()[0], 0)].join(' ') === top, String(cursor()));

  const at = rows().findIndex((r) => cell(r, 6) === 'pagecheck');
  rows()[at].cells[1].click();
  key('J'); key('K'); await sleep(300);
  check('a click takes the cursor; J and K no longer move a row', cursor() === at && cell(mine(), 6) === 'pagecheck', `${cursor()} ${at}`);

  key('d');
  check('d asks first', open() === 'delete-dialog' && document.getElementById('delete-what').textContent === 'pagecheck ZZZ (12.5)');
  key('n'); await sleep(200);
  check('any key but y cancels', open() === null && rows().length === total + 1);
  key('d'); key('y'); await sleep(500);
  check('y deletes, cursor steps up', rows().length === total && cursor() === at - 1 && status().startsWith('Deleted pagecheck ZZZ'), `${rows().length} ${cursor()} ${status()}`);

  // A name in the right panels filters the positions; three ways show all again.
  const liqName = () => document.querySelector('#agg-liquidity tbody tr td');
  const liqTitle = document.getElementById('title-liquidity');
  liqName().click(); await sleep(400);
  check('a click on a liquidity filters by it', rows().every((r) => cell(r, 3) === 'never') && location.search === '?q=liquidity%3Dnever', location.search);
  check('the panel names the filter', liqTitle.textContent === '3:Liquidity = never ✕' && document.querySelector('#agg-liquidity tr.on') !== null, liqTitle.textContent);
  check('the cursor of the panel is on that name', document.querySelector('#agg-liquidity tr.sel') === liqName().parentElement && !liqTitle.parentElement.classList.contains('sel'));
  liqName().click(); await sleep(400);
  check('a second click clears', rows().length === total && liqTitle.textContent === '3:Liquidity');
  check('and the cursor goes back to the title', !document.querySelector('#agg-liquidity tr.sel') && liqTitle.parentElement.classList.contains('sel'));
  liqName().parentElement.cells[2].click(); await sleep(400);
  check('any cell of the row filters', rows().every((r) => cell(r, 3) === 'never') && rows().length < total);
  liqTitle.click(); await sleep(400);
  liqName().click(); await sleep(400);
  liqTitle.click(); await sleep(400);
  check('a click on the title of the panel clears', rows().length === total && location.search === '', location.search);
  liqName().click(); await sleep(400);
  document.getElementById('title-token').click(); await sleep(400);
  check('the title of any panel clears', rows().length === total);
  liqName().click(); await sleep(400);
  key('Escape'); await sleep(400);
  check('Esc clears', rows().length === total && location.search === '');

  return out.join('\n');

