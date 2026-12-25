---
title: sigma — board
tags: sigma, spec, interface
alias: sigma board, sigma interface, sigma view
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# board

the face of [sigma](sigma.md): the sum in the exact middle of a sheet, and every other entity standing where its time puts it. the board says nothing into the book except what the avatar types, and computes no number: it draws [readings](value.md).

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
| three rings around it | [method](method.md), [strategy](strategy.md), [unlock](unlock.md) | what the sum is made of: tokens outermost, strategies, liquidity innermost |
| left of it, right of it | [movement](movement.md), [promise](promise.md) | what came in, what went out, what is promised |
| above | [value](value.md) | history |
| below | [unlock](unlock.md) | the days ahead |
| the left side | [position](position.md) | every position, largest first |
| the right side | tokens, [strategies](strategy.md), horizons | the sums by each |

the bar above and the bar below are one height, and the columns and rows either side of the middle are equal: the number is the centre on both axes and does not move when a table grows.

## one way to ask

every name on the board is a [set of positions](position.md), and a click on it asks the whole board about that set: a part of a ring, a row of a table, a day of unlock, a token that moved, a word in a position. the same click again shows all.

the sum, the history, the flows and the unlocks follow the set; the rings and the tables at the right keep the whole, with the set marked in them.

a set is written `field=value` — `token=eth`, `strategy=pow`, `liquidity=year`, `unlock=2027-03-25`, `kind=card` — or as any text. it lives in the address, so a view is a link.

## speaking from the board

what the avatar types on the board is a sentence of the [dialect](dialect.md):

| gesture | says |
|---|---|
| type a balance | `@n:$t balance $[a t] by #hand` |
| set a day | `@n:$t unlocks #day` |
| add or take back a strategy | `@n:$t serves #strategy` |
| take another unit | `~/sigma in $k` |
| ask for a beat | nothing: the prog measures and says what it saw |

an [act](custody.md) leaves the board through [[cy/specs/ward|ward]].

## the faces

- a typed view of [[cyb]]: the sigma world.
- the page of a service on the owner's machine.
- `cy`: `sum`, `balance`, `token`, and the acts — the commands of [[cy/specs/sigma|cy]]. the same readings, as lines.
- another app: the board is one module, `Sigma.mount(element, source)`, drawn from one document. a source is whatever can answer the readings.

every face obeys [[cyb/parts/live|live]]: it opens on what it last knew and never waits on a network to paint.

## the document

the readings a face draws, as one answer.

```
unit, worth, worth_in {…}        the sum of the set shown, and its other readings
rows[]                           the positions of the set
by_token[] by_strategy[] by_liquidity[] by_source[]
kinds[]                          coins and cards
unlocks[]                        the sum by day
flows                            came in, went out, net, promised
```

every value is text, already in the numeraire asked for. history is asked apart, as points. the field names are those of the first build; `worth` is the sum and `source` is the custody.

## keys

| key | does |
|---|---|
| `j` `k` `g` `G` | move the cursor |
| `1`–`4`, `Tab` | positions, tokens, liquidity, strategies |
| `z` | open the panel over the whole board, and close it |
| `/` | a set, by text; `Esc` shows all |
| `v` | the next numeraire |
| `a` `u` `e` `d` | a first balance, a new balance, what is said of a position, a balance of nothing |
| `l` | the unlock, one horizon further |
| `s` | the positions by custody, in place of the tokens |
| `p` `b` | ask for the prices; for the balances |
| `c` `Enter` | copy the neuron; open it in its explorer |

## clauses

### SIGMA-BRD-1 · the sum is the centre

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-BRD-1.1 | positive | a sheet of 1728 × 1000 | the board is drawn | the centre of the sum is the centre of the sheet, within a pixel, on both axes |
| SIGMA-BRD-1.2 | positive | the same | the places are measured | came in is left of it and went out right, on its level; history above and unlocks below, on its axis |
| SIGMA-BRD-1.3 | positive | widths from 1120 to 2560 | the positions are drawn | no number cut, and no column that moves when a set is taken |

### SIGMA-BRD-2 · every name is a set

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-BRD-2.1 | positive | the whole | a part of a ring is clicked, then clicked again | the positions of that part; then all; the address holds the set in between |
| SIGMA-BRD-2.2 | positive | a set | the history is read | the history of that set |

### SIGMA-BRD-3 · the board never waits

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-BRD-3.1 | positive | a network that does not answer | the board opens | the last known sum, its age, and a notice under it |

## open

- the uncaused part of a window, and a movement opened to its [entries](entry.md)
- the tier of a number in sight
- the market's part beside the flow
- the preview of an act
