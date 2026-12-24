---
title: sigma — measurement
tags: sigma, spec
alias: sigma measurement, three measurements, inventory
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# measurement

the only way a fact enters [sigma](sigma.md). a measurement is a number read from the world by a method, at a moment. the measurements of everything held, taken together, are an inventory.

## what it is

```
kind      price | balance | supply
token     what is measured
neuron    for a balance: where
in        for a price: the token it is quoted in
at        the moment it was taken
method    the rule that produced it
tier      how far it can be trusted
amount    the number
```

| kind | question | signature |
|---|---|---|
| price | what is one unit of this token worth in that token | `price(token, in: token, at: moment) → amount` |
| balance | how much of this token lies on this neuron | `balance(token, neuron, at: moment) → amount` |
| supply | how much of this token exists | `supply(token, at: moment) → amount` |

three kinds are enough: every other quantity of sigma is [derived](value.md) from them, and turnover is the difference of two balances — a [movement](movement.md).

## methods

each [token](token.md) names one method per kind. the standard set ships with sigma; the owner may write others as [[rune]] cells.

price
- `book` — the price the avatar's own book records for the token: the last box it moved, or a price link it wrote
- `market` — a quote from a named market or oracle, with the quote's identity and age
- `formula` — a rule over other measurements: a share of a supply, a basket, a bonding curve, a fixed ratio to another token
- `hand` — a number the owner typed; the honest default for a token nobody quotes

balance
- `book` — the sum of the neuron's boxes in the token, read from the [[cybergraph]]; the only balance that is provable
- `chain` — a balance answered by the network the token lives on, through [[cy/specs/state|state]]
- `hand` — for what is held off any book

supply
- `conservation` — mints minus burns per [[tok]]'s conservation law; provable for tok coins
- `chain` — the supply a network reports
- `fixed` — a cap or a declared number
- `hand`

## rules

- provenance travels with the number: sigma reports the amount with its method, its moment and its tier — proof-verified, anchor-verified, unproven, typed by hand — the tiers of [[cy/specs/state|state]].
- a measurement is a fact of its moment and is never edited. a newer one becomes the last known; the older one stays what it was.
- a method that fails leaves the last known in place and says so. the age of a number is always in sight, and a price older than a day is marked.
- `hand` is a measurement like any other: the owner is the instrument, and the number carries that tier.
- a balance is asked of the network the neuron lives on and of nobody else. an address is never sent to a third party to learn what it holds.

## the beat

prices are taken on a beat — every hour, and whenever asked; balances with them where a reader exists; collections of cards once a day. each beat is one moment of the [history](value.md).

## kept

the last price of every token, with its moment, in `price_cache.json` of the [book](book.md). the last balance is the amount of its [position](position.md). earlier balances live on as [movements](movement.md), earlier sums as [history](value.md).

## shown

a mark beside an amount that a reader took, with the moment on hover; the age of each price in the table of tokens; the failures of the last beat behind one button.

## open

- the tier of each number on the board
- a measurement as a [[particle]], so that an [entry](entry.md) can point at the two balances it stands between
