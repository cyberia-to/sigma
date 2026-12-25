---
title: sigma — position
tags: sigma, spec
alias: sigma position
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# position

one token on one [[neuron]]. the row of [sigma](sigma.md): everything the avatar sees is a sum of positions.

## what it is

a position is a pair, `@n:$t`, and the pair is a [[particle]]: the [[cybergraph/specs/axon|axon]] of the link from the neuron to the token. it needs no record of its own. it exists when the book holds that link, and everything known of it hangs on its particle:

| on the position | nature | page |
|---|---|---|
| its balances, one after another | measured | [measurement](measurement.md) |
| the day it unlocks | measured or said | [unlock](unlock.md) |
| the strategies it serves | said | [strategy](strategy.md) |
| how its balance is taken | said | [method](method.md) |

what controls the neuron is no part of the position. it is a fact about the neuron, kept by [[cy/specs/soul|soul]] and [[vault]], and read through [custody](custody.md).

## on the book

a position is the boxes of a neuron in a token. the book proves its amount.

## outside the book

a position is a neuron the avatar holds or watches on a foreign network, and a token there. its amount is the last balance stated.

## rules

- the amount of a position is its last known balance and nothing else. the avatar that knows better states a balance by `hand`, never a correction.
- a position begins with its first balance and ends with a balance of nothing. both are [movements](movement.md).
- a debt is a position whose amount is below zero. it is measured like any other and lowers the sum.
- a card held is a position of amount one. cards of one class on one neuron may be read together, as a count.
- positions have no order of their own. they are shown by value, largest first.

## sets

every name in sigma names a set of positions: a token, a neuron, a network, a custody, a [strategy](strategy.md), coin or card, a day of [unlock](unlock.md) or its horizon. every number of sigma is read over a set, and the whole is the set of all. this is why one click on any name asks the board about a part what the board answers about the whole.

## read as

- the positions of the avatar: every pair with a last known balance other than nothing
- for each: amount, moment, tier, value, unlock, horizon, strategies, custody

## clauses

### SIGMA-POS-1 · a position is its pair

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-POS-1.1 | positive | balances stated for `@a:$atom` and `@b:$atom` | the positions are read | two positions |
| SIGMA-POS-1.2 | positive | the secret of `@a` is replaced in vault | the positions are read | the same positions, with their pasts |

### SIGMA-POS-2 · the amount is the last balance

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-POS-2.1 | positive | `@a:$atom balance $[100 atom] by #chain`, later `$[80 atom] by #hand` | the position is read | 80, `hand` |
| SIGMA-POS-2.2 | positive | a last balance of `$[0 atom]` | the positions are read | the pair is absent; its past is still read by name |

### SIGMA-POS-3 · a debt lowers the sum

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-POS-3.1 | positive | positions of 100 and −30 in a token priced at 1 | the sum is read | 70 |

## open

- where the apps that open a position are said: the `osx`, `android`, `chrome`, `terminal` words of today's file are links from the neuron to an app, and belong to the neuron
