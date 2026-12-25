---
title: sigma — value
tags: sigma, spec
alias: sigma value, the sum, numeraire, history, the market
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# value

balance × price. every number [sigma](sigma.md) shows beyond a measurement is read here, from the three [measurements](measurement.md) and from nothing else. this page is the read side of the app: nothing on it is ever written to the book.

## the readings

- value of a [position](position.md): `balance × price(in: k)` for any numeraire k
- the sum: `Σ value` over a [set of positions](position.md) — over all of them, the number sigma exists for
- share: `balance / supply` — how much of a token a position is
- capitalisation: `supply × price(in: k)`
- the price of a token in any other: `price(a, in: b) = price(a, in: k) / price(b, in: k)`, for any k both are priced in; a token priced only by `hand` prices everything else through that hand
- the tier of a reading: the lowest tier among the measurements it was read from

one word each: a position has a value, a set has a sum.

## the numeraire

the token the sum is told in. it defaults to cx, the [[century index]]: a fixed basket of eight world assets, measured in itself constant, so a sum in cx keeps its meaning across years and across avatars. cx is a `formula` token in every registry from birth: its price in any leg is the published fix of the basket, its supply is undefined — it is a unit — and its balance is a holding of the [[cx|cx token]] where one exists.

the avatar may take any other token, and says so by a name: `~/sigma in $btc`. changing the numeraire changes every number on the board and no fact under it.

## the market

over a period, the sum of a set changes for two causes, and sigma keeps them apart:

```
sum now − sum then = came in − went out + the market
```

came in and went out are [movements](movement.md), valued at their own moments. the market is the rest: what prices did to what was held. it is read as the remainder, so the line always holds; it is also the only part of the change the avatar did nothing for.

told in another numeraire the market's part is another number: a holding of bitcoin gains nothing in bitcoin. this is the use of a constant measure.

## history

the book only grows, so the past is a reading like the present: the sum of any set at any moment is `Σ` of the balances and prices that were last known at that moment. history is that reading taken along time. a position that has ended keeps its past, and the history of a set is the history of what was in it then.

## the proof of a sum

a reading of the book lowers to a look at committed state and carries its proof ([[inf]]). so a sum can be opened as one number, with a proof that it was read from the avatar's own statements, and with nothing else shown: not the positions, not the neurons. its tier says how much of it the book itself proves and how much was stated.

## rules

- a reading is never stated back into the book. a build may keep readings near at hand — the last sum, a series of points — as a cache it can throw away.
- a reading is shown last known first, and refreshed behind ([[cyb/parts/live|live]]).
- a number is shown with its tier in sight, or within reach of one gesture.

## clauses

### SIGMA-VAL-1 · the sum is balance × price

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-VAL-1.1 | positive | 100 atom at 4 usd, 2 eth at 3000 usd | the sum is read in usd | 6400 |
| SIGMA-VAL-1.2 | positive | the same, with eth at 0.05 btc and usd priced through eth | the sum is read in btc | 6400 / 60000 |

### SIGMA-VAL-2 · the market is the remainder

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-VAL-2.1 | positive | a sum of 6400; then +10 atom at 4, and atom moves to 5 | the period is read | sum 6550; came in 40; the market 110 |

### SIGMA-VAL-3 · the past is a reading

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-VAL-3.1 | positive | the book of VAL-2.1, and no cache | the sum at the first moment is read | 6400 |
| SIGMA-VAL-3.2 | positive | a position ended since | the history of its strategy is read | the earlier points still hold its value |

### SIGMA-VAL-4 · a reading has the lowest tier under it

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-VAL-4.1 | positive | a sum over one proved balance and one typed by hand | its tier is read | `hand`; the proved share of it is shown beside |

## open

- cx read from its published fix
- the first sum opened with its proof, and to whom
- share and capitalisation on the board where a supply is measured
