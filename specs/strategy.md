---
title: sigma — strategy
tags: sigma, spec
alias: sigma strategy
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# strategy

a word the avatar hangs on the [positions](position.md) it holds for one reason. the one set of positions drawn by intent.

## what it is

a strategy is a word — `#pow`, `#escape`, `#cash` — and nothing more. it is said of a position:

```
@n:$atom serves #pow
```

a token, a neuron and a horizon also name sets of positions, and those are given by the world. a strategy is given by will. it has no balance, no method and no price: everything known of it is read from the positions that serve it.

because a strategy is a [[particle]], it can carry what any particle carries: a description, a link to the thesis behind it, a target.

## rules

- a position may serve several strategies and stands whole under each. the sums by strategy therefore add up to more than the sum; the share of a strategy is its positions over the whole.
- a strategy exists while a position serves it. there is no list of strategies apart from the sayings.
- a strategy holds until it is taken back: the same link, negated.
- the same on both grounds: a strategy is said, wherever the position stands.

## read as

for a strategy as for any [set](position.md): its sum and share, what [came in and went out](movement.md) of it, its [history](value.md), its cut by [unlock](unlock.md).

## clauses

### SIGMA-STR-1 · a position stands whole under each strategy

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-STR-1.1 | positive | a position worth 100 serving `#pow` and `#escape`, in a sum of 400 | the strategies are read | `pow` 100, 25%; `escape` 100, 25% |

### SIGMA-STR-2 · a strategy is its sayings

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-STR-2.1 | positive | the last position serving `#cash` takes it back | the strategies are read | `cash` is absent |

## open

- a target: `#pow wants $[30 %]` of the sum, and the distance from it; this is where a strategy becomes a plan and meets [promises](promise.md)
- a strategy shared: the word is the same particle in every book, so two avatars who open their sayings can be read side by side
