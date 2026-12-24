---
title: sigma — promise
tags: sigma, spec
alias: sigma promise, committed flow
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# promise

a [movement](movement.md) that is expected and has not happened: a rent, a salary, a bill.

## what it is

```
direction  in | out
value      how much, in a named token
what       the reason it will carry
when       a day, or a cycle: monthly
```

a promise is [said](sigma.md) by the owner and lies ahead of the sum, beside the [unlock](unlock.md): the unlock says when holdings can leave, the promise says what is expected to come and go.

## rules

- a promise changes no balance and enters no sum. it is counted apart, as promised.
- a promise is kept by a movement: an [entry](entry.md) whose reason is the promise's `what`. a promise with a day past and no such entry is overdue, and is shown so.
- a cycle counts once in a window; a day counts when it falls inside it.
- a promise names a value and not a position: which neuron pays or receives is known when it happens.

## derived

- promised in and promised out over the window ahead, beside what moved over the window behind
- the reach: what is liquid [now](unlock.md) over what is promised out in a cycle — how long the sum lasts as it stands

## kept

`flows.csv` of the [book](book.md), written by the owner:

```
direction,usd,what,when
in,1200,rent of the house,monthly
out,340,servers,2027-01-05
```

## shown

under what came in and what went out on the [board](board.md), as promised.

## open

- promises tied to the movements that keep them: it waits for [entries](entry.md)
- the reach on the board
- a promise in a token other than dollars
