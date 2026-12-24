---
title: sigma — unlock
tags: sigma, spec
alias: sigma unlock, liquidity, horizon
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# unlock

liquidity is a day. the unlock of a [position](position.md) is the day it can be moved.

## what it is

one of three:

- a day — the end of a vesting, of an unbonding, of a lease: `2027-03-25`
- nothing — the position is liquid now
- `never` — the position will not be sold: a name, a seat, a share in a thing with no market

## the horizon

the horizon is read off the day and is never typed.

| days left | horizon |
|---|---|
| none, or the day has come | now |
| up to 31 | month |
| up to 92 | quarter |
| up to 366 | year |
| up to 3660 | decade |
| more, or `never` | never |

a horizon moves by itself as its day comes closer: a position said to unlock in March is `quarter` in January and `now` in April, with no hand on it.

## rules

- the unlock is said by the owner. sigma does not measure it, and does not doubt it.
- a day that has passed reads as now, and stays written until the owner clears it.
- the unlock says when a position can move, and nothing about whether it will. what is expected to move is a [promise](promise.md).

## derived

the sum by day and by horizon: how much of the worth can leave, and when. it is the answer to "what can I spend this month" and to "what is mine only on paper".

## kept

the `unlock` column of `positions.csv`: a day, `never`, or empty.

## shown

under the sum on the [board](board.md): one bar of the whole cut by horizon, and a line for each day ahead with the tokens it frees. the innermost ring around the sum. the colour of a position is its horizon.

## open

- an unlock that is a delay: an unbonding of twenty-one days has no day until the owner asks for it. it could be said as `+21d` and read as a horizon without a date
- an unlock in parts: a vesting that frees a share each month is today several positions or one day
- an unlock read from the network where the network knows it
