---
title: sigma — movement
tags: sigma, spec
alias: sigma movement, came in, went out, turnover
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# movement

the difference of two balances of one [position](position.md). what came in and what went out is made of movements.

## what it is

```
at         the moment of the later balance
position   token, neuron, key
delta      the later balance less the earlier, signed
value      the delta at the price of that moment
how        the method of the later balance: chain | hand
```

a movement is [derived](sigma.md): it is what two [measurements](measurement.md) say when put side by side. nobody writes a movement. the owner who moved something waits for the next reading, or types the new balance.

## rules

- the movements of a position add up to the difference of its balances, exactly, over any period.
- a movement says that an amount changed and how much. why it changed is said by an [entry](entry.md); until one is written, the movement stands unexplained.
- a change of price is no movement. the amount stood still, and the change belongs to [the market](value.md).
- the value of a movement is fixed at its moment and is not repriced: it is what came or went, at what it was then worth.
- a position that appears is a movement from nothing; one that is removed, a movement to nothing.
- a first reading after a silence is compared with the last amount kept, so what moved while nobody looked is one movement, and nothing is lost.

## the window

over a window — thirty days unless another is named — the movements of each position are netted. a position that ended higher came in; lower, went out; the same, neither. the two sums and their difference are the flow of the window.

- came in and went out are taken over a [set of positions](position.md), like every number of sigma.
- a transfer between two of the owner's neurons is one position out and another in. within a set that holds both it nets to nothing once an [entry](entry.md) ties them; within a set that holds one, it is a flow of that set, and truly so.

## kept

`movements.csv` of the [book](book.md), one line each, and the file only grows:

```
time,source,token,neuron,delta,usd,eth,how
```

## shown

either side of the sum on the [board](board.md): came in at its left, went out at its right, each one number over the positions that made it. the net of the window stands in the top bar.

## open

- the two balances a movement stands between, by their identity, so that an entry can point at them
- movements from the time before the log began: read back from the record of the network where the network keeps one
- the terminal writes no movement yet; an amount typed there reaches the page as a file changed by another hand
