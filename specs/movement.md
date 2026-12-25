---
title: sigma — movement
tags: sigma, spec
alias: sigma movement, came in, went out, turnover
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# movement

a balance read against the one before it. what came in and what went out is made of movements.

## what it is

a movement is [read](sigma.md), never said. it is the step between two consecutive balances of one [position](position.md):

```
position   the pair
moment     the moment of the later balance
delta      the later balance less the earlier, signed
value      the delta at the price of that moment
tier       the lower tier of the two balances
```

a movement needs no identity of its own: every balance after the first is exactly one movement, and to point at the balance is to point at the movement. this is what an [entry](entry.md) points at.

## on the book

a movement is a pay: one box leaves a neuron and one arrives. it is a single [[cyberlink]], it is proved, and both of its sides are in it.

## outside the book

a movement is two statements side by side. nobody writes it. the avatar who moved something waits for the next beat, or states the new balance by hand.

## rules

- the movements of a position add up to the difference of its balances, exactly, over any period.
- a movement says that an amount changed and by how much. what made it change is an [entry](entry.md); until one exists, the movement stands uncaused.
- a change of price is no movement: the amount stood still, and the change is [the market's](value.md).
- the value of a movement is fixed at its moment and is not repriced.
- a first balance is a movement from nothing; a balance of nothing, a movement to nothing.
- what moved while nobody measured is one movement, at the moment it was seen.

## the window

over a window — thirty days unless another is named — the movements of each position are netted. a position that ended higher came in; lower, went out; the same, neither.

- came in and went out are read over a [set of positions](position.md).
- a transfer between two neurons of the avatar is one position out and another in. over a set that holds both, the entry that ties them takes it out of the flow; over a set that holds one, it is a flow of that set, and truly so.

## read as

- the movements of a position, a set, a window
- came in, went out and their net, in the numeraire
- the uncaused part of each

## clauses

### SIGMA-MOV-1 · the movements add up to the difference

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MOV-1.1 | positive | balances of 100, 130, 90 | the movements are read | +100, +30, −40; their sum is 90 |
| SIGMA-MOV-1.2 | positive | a balance of 90 stated twice | the movements are read | the second statement is a movement of nothing and is left out of the flow |

### SIGMA-MOV-2 · a window nets each position

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MOV-2.1 | positive | in one window: a position +2 then −1 at a price of 300; another −100 at 0.1; a third +1 then −1 | the flow is read | came in 300, went out 10; the third is on neither side |

### SIGMA-MOV-3 · a price moves nothing

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MOV-3.1 | negative | a price that doubles between two equal balances | the movements are read | none |

## open

- the past before the first statement: read back from a network's own record where its adapter can
- a movement seen late carries the moment it was seen; the moment it happened is evidence an entry may add
