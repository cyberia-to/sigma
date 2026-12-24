---
title: sigma — strategy
tags: sigma, spec
alias: sigma strategy
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# strategy

a set of [positions](position.md) held for one reason. the one set the owner draws himself.

## what it is

a name — `pow`, `escape`, `cash` — and the positions that carry it. a token, a [key](key.md) and a horizon also name sets of positions, and those are given by the world; a strategy is given by intent.

## rules

- a position may carry several strategies and stands whole under each. the sums by strategy therefore add up to more than the sum; the share of a strategy is its positions over the whole.
- a strategy has no balance, no method and no price of its own. it is a name, and everything known about it is derived from its positions.
- a strategy exists while a position carries it. there is no list of strategies to keep apart from the positions.
- names are lowercase and are kept as written; renaming one is renaming it on every position that carries it.

## derived

for a strategy as for any set: its sum and share, what [came in and went out](movement.md) of it, its [history](value.md), its cut by [unlock](unlock.md). a strategy is judged by these: how much is in it, how it moved against the whole, how much of it can leave.

## kept

the `strategy` column of `positions.csv`, names split at commas: `pow, escape`.

## shown

the table of strategies at the right of the [board](board.md) and the middle ring around the sum. each strategy of a position is a word of its own in the row, and filters by itself.

## open

- a target for a strategy — a share of the sum it should hold — and the distance from it; this is where a strategy becomes a plan and meets [promises](promise.md)
