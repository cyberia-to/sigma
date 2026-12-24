---
title: sigma — token
tags: sigma, spec
alias: sigma token, token registry
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# token

what is counted. sigma keeps the owner's registry of tokens: every denomination he chose to see in his [sum](sigma.md).

## what it is

a token is any denomination the [[cybergraph]] can carry in a [[cyberlink]]'s box, fungible or not: a coin of [[tok]] (TSP-1), a card (TSP-2), a foreign asset the owner chooses to track. an entry of the registry is

```
token      the particle that names it
kind       coin | card
unit       the smallest count, and the scale it is shown in
price      a method
balance    a method
supply     a method
```

the three methods are those of [measurement](measurement.md).

## coin and card

- a coin is fungible: any unit is any other, a balance is an amount, and one price values all of it.
- a card is one of a kind, or one of a collection: a name, a plot of land, a seat. a balance is a count of pieces, and the price method says what a piece is worth — the floor of its collection, its last sale, a number typed by hand. a card with no market is carried at no value and still counted.

coins and cards are one sum; the [board](board.md) shows how much of it is each.

## rules

- the registry is born with one entry, cx, the default measure ([value](value.md)). every other entry is the owner's.
- adding a token is a cyberlink from the avatar's name to the token's particle under the sigma dialect, and so is changing a method.
- two avatars may value the same token by different rules, and each is right for its own sum.
- a token is one row of the registry however many [positions](position.md) hold it: it has one price, and every position of it is valued by that price.

## kept

until the registry lives on the [[cybergraph]], a token is what a position names: the `token` and `kind` columns of `positions.csv` in the [book](book.md), and its price method is the first market that answers for its name.

## shown

the table of tokens: each with its price, the age of that price, its share of the sum, the count of its positions and its value. the outermost ring around the sum.

## open

- the registry as a file of its own in the book, with the methods named, before it becomes cyberlinks
- a card as its own position, one piece each, where the pieces differ in worth
