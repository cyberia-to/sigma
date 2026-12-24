---
title: sigma — the board
tags: sigma, spec, interface
alias: sigma interface, sigma board
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# sigma — the board

## the one screen

the worth is the centre of the sheet, on both axes. everything else stands around it and says something about it.

```
┌─ positions ──┬────────── history ───────────┬─ tokens ─────┐
│              │                              │              │
│              ├─────────┬─────────┬──────────┤              │
│              │ came in │    Σ    │ went out ├─ strategies ─┤
│              ├─────────┴─────────┴──────────┤              │
│              │           unlocks            ├─ liquidity ──┤
└──────────────┴──────────────────────────────┴──────────────┘
```

- the worth — one number, in the unit taken: USD, BTC, ETH. under it its three readings, a click apart, and the change of a day. over it, coins and cards.
- three rings around it — what the worth is made of: tokens outermost, strategies, liquidity innermost. a ring shows its largest parts by name and the rest as one.
- came in, to the left; went out, to the right — the two sums of the window of [[sigma|movements]], each with the positions that made it.
- history, above — the worth over time, a point with every repricing. a filter draws its own.
- unlocks, below — the worth by its day of unlock: now, each day ahead, never.
- positions, at the left — token, amount, neuron, unlock, strategy, where, source, valuation; largest first.
- tokens, strategies, liquidity, at the right — the sums by each, the tokens with their price and its age.

the bar above and the bar below are one height, and the columns and rows either side of the middle are equal: the number does not move when a table grows.

## one way to ask

every name on the board is a filter. a part of a ring, a row of a table at the right, a day of unlock, a token that moved, a token, an unlock or a strategy in a position: a click shows the positions it names, the same click again shows all. the worth, the history, the flows and the unlocks follow the filter; the rings and the tables at the right keep the whole, with the filter marked in them.

a filter is `field=value` — `token=eth`, `strategy=pow`, `liquidity=year`, `unlock=2027-03-25`, `unlock=never`, `kind=card`, `source=<key>` — or any text. it lives in the address, so a view is a link.

## keys

| key | does |
|---|---|
| `j` `k` `g` `G` | move the cursor |
| `1`–`4`, `Tab` | positions, tokens, liquidity, strategies |
| `z` | open the panel over the whole board, and close it |
| `/` | filter; `Esc` shows all |
| `v` | the next unit |
| `a` `u` `e` `d` | add a position, update its amount, edit it, delete it |
| `l` | move the unlock one horizon further |
| `s` | the positions by source, in place of the tokens |
| `p` `b` | reprice; read the balances |
| `c` `Enter` | copy the neuron; open it in its explorer |

## the module

the board is one module, `web/app.js` with `web/style.css`, and it computes no number.

```js
Sigma.mount(element, source, options)
```

a source is any object with

```
state(q, unit)   → the text of the state document for a filter and a unit
history(q)       → [[unix seconds, usd, eth, btc or null], …], oldest first
post(path, body) → the answer to an operation; a source without it is read only
keys             → where the page of a key lives, or nothing
```

`Sigma.http(base)` is the source of the service. options: `address` keeps the view in the address bar; `keyboard: false` takes keys only while the board has the focus; `shadow` with `css` mounts behind a shadow root, so the styles of the host and of the board do not meet.

an app that keeps its own ledger shows sigma by writing a source over it. the board asks nothing else of it.

## the state document

```
unit, worth, worth_in {usd, btc, eth}      the worth of what the filter shows
count, total, rev, updated, busy, status, errors
rows[]         i, token, kind, amount, neuron, unlock, liquidity, strategies[],
               source, val, where (osx, android, chrome, terminal),
               tracked, read_at        — the positions shown, largest first
widths         the widest text of each column over all positions
by_token[]     label, val, pct, share, count, price, age, stale
by_strategy[]  label, val, pct, share, count
by_liquidity[] label, val, pct, share, count
by_source[]    the positions grouped by key
kinds[]        label (coin | card), count, val, share
unlocks[]      day (now | a day | never), horizon, val, share, tokens[]
flows          window, since,
               in  {val, count, rows[token, source, delta, val, at, how]},
               out {…}, net, committed {in, out} or nothing
```

every worth is text, already in the unit asked for; `share` is a number of percent the board draws by. a source that has no movements leaves `flows` out, and the two panels stay empty.

## operations

`post('/api/op', {op, rev, …})`: `amount` (i, amount), `edit` (i, source, strategy, neuron, unlock, kind, osx, android, chrome, terminal), `add` (after, source, token, strategy, neuron, amount, unlock, kind), `delete` (i), `liq` (i, to), `move` (i, dir). a position is addressed by its place, `i`, which holds while `rev` does; an operation on a stale `rev` is refused. `post('/api/refresh', {what: prices | balances})`.

## checks

`scripts/check_web.py` drives the service and reads the file; `scripts/check_page.js` drives the board by its keys in a browser and measures it — that the worth is the exact middle of the sheet among the rest; `scripts/check_fit.py` opens it at seven widths and finds no number cut and no column that moves under a filter. all three run on a copy of a database, never on the owner's.
