// Does the positions table fit its pane, with no sideways scroll, and do its
// columns stay where they are when a filter changes the rows?
// The body of an async function, for cyber/scripts/cdp.py --eval, at any --size:
//   python3 ~/cyber/cyber/scripts/cdp.py http://localhost:7777/ --size 1440x900 --eval "$(cat scripts/check_fit.js)"

  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  await sleep(1500);
  const box = document.getElementById('positions-scroll');
  const table = document.getElementById('positions');
  const filter = document.getElementById('filter');
  const heads = () => [...table.tHead.rows[0].cells];
  const widths = () => heads().map((c) => Math.round(c.getBoundingClientRect().width)).join(' ');
  const over = () => box.scrollWidth - box.clientWidth;

  // Every column is as wide as the cells under it need: no number is cut.
  const cut = [...table.tBodies[0].rows].flatMap((r) => [...r.cells])
    .filter((c) => c.classList.contains('r') && c.clientWidth > 0 && c.scrollWidth > c.clientWidth + 3).length; // the live mark hangs out of its cell by a hair; a cut digit is a whole character

  const all = widths();
  const moved = [];
  let worst = over();
  for (const q of ['strategy=pow', 'token=eth', 'liquidity=never', 'source=main', 'zzzz-nothing']) {
    filter.value = q; filter.dispatchEvent(new Event('input')); await sleep(700);
    if (widths() !== all) moved.push(`${q}: ${widths()}`);
    worst = Math.max(worst, over());
  }
  filter.value = ''; filter.dispatchEvent(new Event('input')); await sleep(400);

  const shown = heads().filter((c) => c.getBoundingClientRect().width > 0).length;
  const named = heads().map((c, n) => `${c.textContent}:${all.split(' ')[n]}`).join(' ');
  const bad = worst > 0 || moved.length || cut;
  return `${bad ? 'FAIL' : 'ok  '} ${innerWidth}px: pane ${box.clientWidth}, over ${worst}, columns ${shown}, `
    + `${moved.length ? `MOVED under ${moved.join(' | ')}` : 'steady under 5 filters'}, ${cut} numbers cut — ${named}`;
