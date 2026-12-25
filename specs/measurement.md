---
title: sigma — measurement
tags: sigma, spec
alias: sigma measurement, three measurements, inventory, statement
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# measurement

the only way a fact enters [sigma](sigma.md): a number taken at a moment by a [method](method.md). the measurements of everything held, taken together, are an inventory, and sigma takes it continuously.

## what it is

| kind | question | of |
|---|---|---|
| balance | how much of this token lies on this neuron | a [position](position.md) |
| price | what is one unit of this token worth in that token | a token, in a token |
| supply | how much of this token exists | a token |

three kinds are enough. every other number of sigma is [read](value.md) from them, and turnover is one balance against the one before: a [movement](movement.md).

a measurement has a moment, a method and a tier. the tiers are the four of [[cy/specs/state|state]]: `proof-verified`, `anchor-verified`, `unproven`, `hand`.

## on the book

the book is the measure. a balance is the boxes of the neuron in the token, a supply is mints less burns, a price is the last trade — two pays of one intent, one against the other: each is a read of committed state with its proof, and its tier is `proof-verified`. nothing is said, because nothing needs saying.

## outside the book

the avatar states what it saw. a statement is a sentence of the [dialect](dialect.md), signed, kept in the private network:

```
@n:$atom balance $[100 atom] by #chain
$atom price $[4.1 usd] by #coingecko
$atom supply $[390000000 atom] by #chain
```

its moment is the moment of its signal. its tier follows from its method and its evidence: `anchor-verified` when the statement carries what the foreign network anchored, `unproven` when an endpoint was simply believed, `hand` when the avatar typed it.

## rules

- a statement is a fact of its moment and is never edited. a later one supersedes it as the last known; the earlier one stays in the book, which is why the past of a position can be read at all.
- a method that fails says nothing. the last known stays in place with its age, and the failure is a notice of [[cy/specs/sense|sense]].
- `hand` is a measurement like any other: the avatar is the instrument.
- a balance is asked of the network the neuron lives on and of nobody else. a neuron of the avatar is never shown to a third party to learn what it holds.
- a statement found wrong is negated and a right one is said. the wrong one stays, marked.

## the beat

measuring is the work of a [[soft3/specs/terms|prog]] on the avatar's neuron: it takes the prices every hour and whenever asked, the balances with them where a method can, and the cards once a day, and says what it saw. each beat is one signal.

## read as

- the last known balance of a position, price of a token, supply of a token, each with its moment and tier
- the series of any of them over time
- the age of a number: now less its moment

## clauses

### SIGMA-MEAS-1 · a number carries its tier

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MEAS-1.1 | positive | a balance the book proves and a balance typed by hand | both are shown | the first is `proof-verified`, the second `hand` |
| SIGMA-MEAS-1.2 | negative | a statement whose method names no known tier | it is read | no number is returned |

### SIGMA-MEAS-2 · a statement is never edited

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MEAS-2.1 | positive | `@n:$atom balance $[100 atom]`, then `$[90 atom]` | the series is read | two statements, in order; the last known is 90 |
| SIGMA-MEAS-2.2 | positive | a method that fails on a beat | the position is shown | the last known, its age, and a notice; the amount did not change |

### SIGMA-MEAS-3 · a neuron is shown only to its own network

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-MEAS-3.1 | negative | a beat over neurons on three networks | the requests it made are listed | each neuron appears only in requests to its own network |

## open

- which evidence makes a foreign balance `anchor-verified`, network by network
- a statement of the same measurement by two methods that disagree: both are kept; which is the last known is the method's order of trust
