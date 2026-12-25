---
title: sigma — promise
tags: sigma, spec
alias: sigma promise, committed flow, expectation
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# promise

a [movement](movement.md) that is expected: a rent, a salary, a bill. the promise lies ahead of the sum, beside the [unlock](unlock.md): the unlock says when holdings can leave, the promise says what is expected to come and go.

## what it is

a reason, a quantity, and a day or a cycle. a promise out is what the avatar means to pay; a promise in, what it expects to receive.

## on the book

a promise out is an [[cybergraph/specs/intent|intent]]: declared, signed, not yet sealed. it is kept and fired by [[cy/specs/plan|plan]] — a deferred intent for a day, a standing order for a cycle — and when it fires it is a pay, admitted by [[cy/specs/ward|ward]]. an intent never sealed stays on record as abandoned: a promise broken is in the book.

a promise in, from another avatar, is that avatar's intent toward this one.

## outside the book

the avatar says what it expects:

```
#rent promises $[1200 usd]
^[#rent promises $[1200 usd]] due #monthly
$[340 usd] promises #servers
^[$[340 usd] promises #servers] due #2027-01-05
```

the direction of the link is the direction of the value: a reason promises a quantity to the avatar, the avatar promises a quantity to a reason.

## rules

- a promise changes no balance and enters no sum. it is counted apart, as promised.
- a promise is kept by a movement whose [entry](entry.md) names the promise's reason. on the book that happens by itself: the intent seals into the pay.
- a promise with its day past and no such movement is overdue, and shown so.
- a cycle counts once in a window; a day counts when it falls inside it.
- a promise names a quantity and no position: which neuron pays or receives is known when it happens.

## read as

- promised in and promised out over the window ahead, beside what moved over the window behind
- overdue promises
- the reach: what is liquid [now](unlock.md) over what is promised out in a cycle — how long the sum lasts as it stands

## clauses

### SIGMA-PRO-1 · a promise enters no sum

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-PRO-1.1 | negative | `#rent promises $[1200 usd]`, monthly | the sum is read | unchanged |
| SIGMA-PRO-1.2 | positive | the same; one promise out of 340 due in six days, one of 900 due in six months | the window ahead is read | promised in 1200, promised out 340 |

### SIGMA-PRO-2 · a promise is kept by a caused movement

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-PRO-2.1 | positive | the promise of rent; a movement in, and `#rent causes` it | the promise is read | kept for this cycle |
| SIGMA-PRO-2.2 | positive | a promise out whose day passed with no such movement | the promise is read | overdue |

## open

- a promise in a token other than the numeraire's leg, and what it is worth before it moves
- a promise broken by another avatar, as a fact both books hold
