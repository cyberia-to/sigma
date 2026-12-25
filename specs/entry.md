---
title: sigma — entry
tags: sigma, spec
alias: sigma entry, double entry, cause, reason, uncaused
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# entry

what caused a [movement](movement.md): another movement, or a reason. the entry is where [sigma](sigma.md) meets the double entry of accounting. it adds the cause to what was measured, and nothing else.

## what it is

an entry is one `causes` link into a movement.

| the cause is | it was |
|---|---|
| a movement of the same token on another neuron of the avatar | a transfer |
| a movement of another token | a trade |
| a reason, into a movement in | an income: a reward, a salary, a gift |
| a reason, into a movement out | an expense: a fee, a bill, a loss |

the shape says what happened; there is no kind to choose. a reason is a word. it stands for the side that lies outside the avatar, where there is nothing to measure: the reasons are what accounting calls the accounts of income and expense. a [promise](promise.md) is a reason that was expected.

`causes` is a relation the graph was born with. sigma uses it for what it says: what left made what arrived.

## on the book

a pay has one source and one destination: [[tok]]'s conservation. the movement out and the movement in are one [[cyberlink]], so the entry exists the moment the pay does, and it is proved. the intent that asked for the pay — its scope, as [[cybergraph/specs/intent|intent]] keeps it — is the reason. an act of the avatar is caused at birth.

when the other side is another avatar, the same link is its movement too: one entry, seen from both ends.

## outside the book

the entry is said:

```
#reward causes ^[@n:$atom balance $[103 atom]]
^[@a:$eth balance $[1 eth]] causes ^[@b:$eth balance $[3 eth]]
^[@a:$usdt balance $[0 usdt]] causes ^[@a:$eth balance $[2 eth]]
```

a movement with several causes is first told in parts — `$[2 atom] part-of ^[…]` — and each part is caused apart.

behind one said entry stand four measurements — a balance before and after, on each side — and one thing that is said: that the two changes were one event.

## rules

- an entry balances. the values of its two sides, each at its own moment, are equal and opposite. what is left over is itself a movement to cause — a fee, the spread of a trade — and is shown until it is.
- an entry changes no amount.
- every movement is caused in full, in part, or stands uncaused: `caused + uncaused = moved`. the uncaused part is a number on the board, never an error.
- a said entry may be wrong. one that does not balance, or whose cause is no movement of the book, is marked and kept.
- a prog that read what a network recorded may propose an entry. the proposal waits in [[cy/specs/ward|ward]]; approved, it is the avatar's sentence, with the network's record as its evidence.

## read as

- how much of a window is caused, for any [set](position.md)
- the flow by reason: what was earned by what, and spent on what
- the cost of what is held: what went out, by trade, for what came in — and so the gain of a position apart from [the market's](value.md)
- transfers left out of what came in and went out of the whole

## clauses

### SIGMA-ENT-1 · caused and uncaused add up

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-ENT-1.1 | positive | a movement of +3 atom; `#reward causes` it | the window is read | caused 3, uncaused 0 |
| SIGMA-ENT-1.2 | positive | the same movement; `$[2 atom] part-of` it, and `#reward causes` the part | the window is read | caused 2, uncaused 1 |

### SIGMA-ENT-2 · an entry that does not balance is shown

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-ENT-2.1 | positive | −1 eth on `@a` at 3000 and +0.99 eth on `@b` at 3000, tied by `causes` | the entry is read | a transfer; 30 left over, uncaused, until `#fee causes` it |
| SIGMA-ENT-2.2 | negative | `causes` into a statement that is no balance of the book | the entry is read | marked; it causes nothing |

### SIGMA-ENT-3 · a transfer leaves the flow of the whole

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-ENT-3.1 | positive | the transfer of 2.1, with its fee caused | came in and went out of the whole are read | went out 30, the fee; came in nothing |
| SIGMA-ENT-3.2 | positive | the same, read over the set of `@a` alone | went out is read | 3000 |

### SIGMA-ENT-4 · a pay is its own entry

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-ENT-4.1 | positive | a pay between two neurons of the avatar on the book | the window is read | both movements caused, with no sentence said |

## open

- who proposes first: a prog on one or two networks whose record is easy to read
- how far to go: reasons are enough to know where the sum went; cost by lot and tax are the same entries read by stricter rules, asked for when needed
