---
title: sigma — value
tags: sigma, spec
alias: sigma value, the sum, numeraire, history, the market
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# value

balance × price. everything sigma shows as worth is [derived](sigma.md) here, from the three [measurements](measurement.md) and nothing else.

## the derived quantities

with three measurements every [token](token.md) yields the rest without a fourth method.

- value of a [position](position.md): `balance(t, n) × price(t, in: k)` for any numeraire k
- the sum: `Σ balance × price(in: k)` over a [set of positions](position.md) — over all of them, the number sigma exists for
- share: `balance(t, n) / supply(t)` — how much of a token this neuron is
- capitalisation: `supply(t) × price(t, in: k)`
- the price of a token in any other: `price(a, in: b) = price(a, in: k) / price(b, in: k)` for any k both are priced in; a token priced only by `hand` prices everything else through that hand

## the numeraire

the token the sum is told in. it defaults to cx, the [[century index]]: a fixed basket of eight world assets (BTC, ETH, gold, CNY, USD, copper, oil, uranium), measured in itself constant, so a sum in cx keeps its meaning across years and across avatars. cx is a `formula` token in every registry from birth: its price in any leg is the published fix of the basket, its supply is undefined (it is a unit, not a coin), its balance is a holding of the [[cx|cx token]] where one exists.

the owner may take any other token as numeraire, one click apart: the sum in a coin of his own book is the same computation with a different k. changing the numeraire changes every number on the board and no fact under it.

## the market

over a period, the sum of a set changes for two causes, and sigma keeps them apart:

```
sum now − sum then = came in − went out + the market
```

what came in and went out are [movements](movement.md), valued at their own moments. the market is the rest: what the prices did to what was held. it is defined as the remainder, so the line always holds; it is also the only part of the change the owner did nothing for.

told in another numeraire, the market's part is another number: a holding of bitcoin gains nothing in bitcoin. this is the use of a constant measure.

## history

the sum at every beat of [measurement](measurement.md): one point per repricing, whole and position by position. from the points by position comes the history of any set — a strategy, a key, a horizon — as the sum over the positions that are in the set now.

## kept

in the [book](book.md): `history/positions.csv`, one line per beat — `time,usd,eth,btc`; `history/positions.parts.csv`, the same moment position by position — `time,source,token,neuron,usd,eth`. values in the positions file are the last known, for the file to read alone.

## shown

the sum in the exact middle of the [board](board.md), in the numeraire taken, with its readings in the others a click apart and its change over a day; the history above it, redrawn for every filter.

## open

- cx on the board: its fix is published and is not read yet; the units today are USD, BTC and ETH
- the market's part shown apart from the flow, per window and per set
- share and capitalisation shown where a supply is measured
- history is a sum over the positions that are in a set now; a position removed takes its past out of the history of its set
