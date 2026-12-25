---
title: sigma — unlock
tags: sigma, spec
alias: sigma unlock, liquidity, horizon
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# unlock

liquidity is a day. the unlock of a [position](position.md) is the day it can move.

## what it is

one of three:

- a day — the end of a vesting, of an unbonding, of a lease
- nothing — the position can move now
- `never` — the position will not be sold: a name, a seat, a share in a thing with no market

## on the book

an unlock is a lock: [[tok]]'s `lock` with the release it was installed with. the day is read from the token's own state and proved. nothing is said.

## outside the book

the avatar says the day:

```
@n:$atom unlocks #2027-03-25
@n:$land unlocks #never
```

the latest saying holds. to clear a day is to say `#now`.

## the horizon

the horizon is read off the day and is never said.

| days left | horizon |
|---|---|
| none, or the day has come | now |
| up to 31 | month |
| up to 92 | quarter |
| up to 366 | year |
| up to 3660 | decade |
| more, or `never` | never |

a horizon moves by itself as its day comes closer.

## rules

- a said day is the avatar's and is not doubted. a day the book proves overrules a day said of the same position.
- a day that has passed reads as now.
- the unlock says when a position can move, and nothing of whether it will. what is expected to move is a [promise](promise.md).

## read as

- the sum by day and by horizon, over any [set](position.md): how much can leave, and when
- what is liquid now: the answer to "what can be spent"

## clauses

### SIGMA-UNL-1 · the horizon is read off the day

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-UNL-1.1 | positive | `unlocks #2027-03-25`, read on 2026-12-25 | the horizon is read | `quarter` |
| SIGMA-UNL-1.2 | positive | the same position, read on 2027-04-01 | the horizon is read | `now`, with nothing said in between |
| SIGMA-UNL-1.3 | positive | no unlock said | the horizon is read | `now` |

### SIGMA-UNL-2 · a word that is no day is refused

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-UNL-2.1 | negative | `@n:$atom unlocks #soon` | it is cast | nothing lands; the earlier day holds |

## open

- an unlock that is a delay: an unbonding of twenty-one days has no day until the avatar asks for it; said as a span, `#21d`, it reads as a horizon with no date
- an unlock in parts: a vesting that frees a share each month
- a foreign lock read by its network's adapter, so the day is measured and not said
