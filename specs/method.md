---
title: sigma — method
tags: sigma, spec
alias: sigma method, token registry, how a token is measured
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# method

how the avatar has chosen to measure a token. the token itself — coin or card, its unit, its conservation — is [[tok]]'s; what sigma adds to a token is three choices.

## what it is

a method is a word, and behind the word a rule that produces a number. each token has one standing method per kind of [measurement](measurement.md), said by the avatar:

```
$atom price by #coingecko
$atom supply by #chain
@n:$atom balance by #chain
```

the tokens an avatar has said a method for are its registry. two avatars may value the same token by different rules, and each is right for its own sum.

## the standard methods

price
- `book` — the price the avatar's own book records: its last trade in the token, two pays of one intent
- `market` — a quote from a named market or oracle; each source is its own word
- `formula` — a rule over other measurements: a share of a supply, a basket, a curve, a fixed ratio
- `hand` — a number the avatar typed; the honest method for a token nobody quotes

balance
- `book` — the boxes of the neuron, read and proved
- `chain` — the answer of the network the neuron lives on, through its adapter
- `hand` — for what is held off any book

supply
- `conservation` — mints less burns, by [[tok]]'s law
- `chain` — what a network reports
- `fixed` — a declared number
- `hand`

a method the standard set lacks is written as a [[rune]] program and named by a word of its own.

## on the book

a token of [[tok]] needs no saying: its balance is by `book`, its supply by `conservation`, and both are proved. only its price is a choice.

## outside the book

every method is a choice, and the choice is what gives a number its tier.

## coin and card

a coin has one price for all of it. a card is one of a kind or one of a class, and its price method says what a piece is worth: the floor of its class, its last sale, a number by hand. a card nobody quotes is held at no value and still counted.

## rules

- every registry is born with cx, the default measure ([value](value.md)), by `formula`.
- a token with no method said is measured by `hand`, and reads as unknown until a number is typed.
- changing a method is saying it again. the numbers taken by the old method keep the method they were taken by.
- a token has one price, however many positions hold it.

## clauses

### SIGMA-METH-1 · the standing method is the latest said

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-METH-1.1 | positive | `$atom price by #coingecko`, then `$atom price by #hand` | the next beat | no quote is asked for atom; its earlier prices still read `by #coingecko` |

### SIGMA-METH-2 · a token without a price is counted

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-METH-2.1 | positive | a position in a card with no price | the sum is read | the position is in the count and adds nothing to the sum |

## open

- an order of trust among several methods of one token
- methods shared between avatars: a method is a particle and can be ranked; whether a price method of another avatar may be adopted by a link
