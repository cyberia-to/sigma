---
title: sigma — board
tags: sigma, spec, interface
alias: sigma board, sigma interface
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# board

the face of [sigma](sigma.md): the sum in the exact middle of a sheet, and every other entity standing where its time puts it.

## the one screen

```
┌─ positions ──┬────────── history ───────────┬─ tokens ─────┐
│              │            before            │              │
│              ├─────────┬─────────┬──────────┤              │
│     now      │ came in │    Σ    │ went out ├─ strategies ─┤
│              ├─────────┴─────────┴──────────┤              │
│              │       unlocks · ahead        ├─ liquidity ──┤
└──────────────┴──────────────────────────────┴──────────────┘
```

| place | entity | says |
|---|---|---|
| the middle | [value](value.md) | the sum, in the numeraire taken; its other readings; its change over a day; coins and cards |
| three rings around it | [token](token.md), [strategy](strategy.md), [unlock](unlock.md) | what the sum is made of: tokens outermost, strategies, liquidity innermost |
| left of it, right of it | [movement](movement.md), [promise](promise.md) | what came in, what went out, and what is promised |
| above | [value](value.md) | history: how the sum moved |
| below | [unlock](unlock.md) | the days ahead: when it can leave |
| the left side | [position](position.md) | every position, largest first |
| the right side | [token](token.md), [strategy](strategy.md), [unlock](unlock.md) | the sums by each |

the bar above and the bar below are one height, and the columns and rows either side of the middle are equal: the number is the centre on both axes and does not move when a table grows.

## one way to ask

every name on the board is a [set of positions](position.md), and a click on it asks the whole board about that set: a part of a ring, a row of a table, a day of unlock, a token that moved, a word in a position. the same click again shows all.

the sum, the history, the flows and the unlocks follow the set; the rings and the tables at the right keep the whole, with the set marked in them.

a set is written `field=value` — `token=eth`, `strategy=pow`, `liquidity=year`, `unlock=2027-03-25`, `unlock=never`, `kind=card`, `source=<key>` — or as any text. it lives in the address, so a view is a link.

## keys

| key | does |
|---|---|
| `j` `k` `g` `G` | move the cursor |
| `1`–`4`, `Tab` | positions, tokens, liquidity, strategies |
| `z` | open the panel over the whole board, and close it |
| `/` | filter; `Esc` shows all |
| `v` | the next numeraire |
| `a` `u` `e` `d` | add a position, type its balance, edit what is said of it, remove it |
| `l` | move the unlock one horizon further |
| `s` | the positions by key, in place of the tokens |
| `p` `b` | take the prices; take the balances |
| `c` `Enter` | copy the neuron; open it in its explorer |

## the document

the board computes no number. it draws one document, and whoever can write that document can show sigma.

```
unit, worth, worth_in {usd, btc, eth}      the sum of the set shown
count, total, rev, updated, busy, status, errors
rows[]         the positions of the set: i, token, kind, amount, neuron, unlock,
               liquidity, strategies[], source, val, where, tracked, read_at
widths         the widest text of each column over all positions
by_token[]     label, val, pct, share, count, price, age, stale
by_strategy[]  label, val, pct, share, count
by_liquidity[] label, val, pct, share, count
by_source[]    the positions grouped by key
kinds[]        label (coin | card), count, val, share
unlocks[]      day (now | a day | never), horizon, val, share, tokens[]
flows          window, since, in {val, count, rows[]}, out {…}, net,
               committed {in, out} or nothing
```

every worth is text, already in the numeraire asked for; `share` is a number of percent the board draws by. history is asked apart: `[[unix seconds, usd, eth, btc or null], …]`, oldest first.

## the module

```js
Sigma.mount(element, source, options)
```

a source is any object with `state(q, unit)` and `history(q)`; one with `post(path, body)` also takes operations, one without is read only; `keys` says where the page of a key lives. `Sigma.http(base)` is the source of the service. options: `address` keeps the view in the address bar; `keyboard: false` takes keys only while the board has the focus; `shadow` with `css` mounts behind a shadow root, so the styles of the host and of the board do not meet.

an app that keeps holdings of its own shows sigma by writing a source over them. the board asks nothing else of it.

## operations

`post('/api/op', {op, rev, …})`: `amount`, `edit`, `add`, `delete`, `liq`, `move` — the operations of a [position](position.md), addressed by its place `i`, which holds while `rev` does; an operation on a stale `rev` is refused. `post('/api/refresh', {what: prices | balances})` takes a beat of [measurement](measurement.md).

## checks

`scripts/check_web.py` drives the service and reads the files it wrote; `scripts/check_page.js` drives the board by its keys in a browser and measures it — that the sum is the exact middle of the sheet among the rest; `scripts/check_fit.py` opens it at seven widths and finds no number cut and no column that moves under a filter. all three run on a copy of a [book](book.md), never on the owner's.

## open

- the unexplained part of a window, and a movement opened to its [entries](entry.md)
- the tier of a number, in sight
- the market's part of a change beside the flow
