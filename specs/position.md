---
title: sigma — position
tags: sigma, spec
alias: sigma position
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# position

one [token](token.md) on one [[neuron]] under one [key](key.md). the row of sigma: everything the owner sees is a sum of positions.

## what it is

```
token      the entry of the registry it is counted in
neuron     the address the balance lies on
key        what controls that neuron
amount     the last balance measured
unlock     said: the day it can be moved
strategy   said: the reasons it is held for
where      said: the apps that open it — osx, android, chrome, terminal
```

the first three name the position. the amount is [measured](measurement.md). the last three are [said](sigma.md) of it by the owner and change nothing in the sum.

## rules

- token, neuron and key together are the identity. the same token on another neuron, or the same neuron under another key, is another position.
- the amount is the last balance and nothing else. the owner who knows better types a balance — a measurement by `hand` — and never a correction.
- a position begins with its first balance and ends when it is removed. both are [movements](movement.md): from nothing, and to nothing.
- a debt is a position whose amount is below zero. it is measured like any other and lowers the sum.
- positions have no order of their own. they are shown by value, largest first.

## sets

every name in sigma names a set of positions: a token, a key, a [strategy](strategy.md), a kind, a day of [unlock](unlock.md) or its horizon. every number of sigma — a sum, a share, what came in, a history — is taken over a set, and the whole is the set of all. this is why one click on any name answers the same questions about a part as the board answers about the whole.

## operations

add, with a first balance; update the balance; edit what is said of it; remove. each is one act on one position, refused when the list changed under it.

## kept

a row of `positions.csv` in the [book](book.md):

```
source,token,kind,unlock,strategy,amount,price_eth,valuation_eth,valuation_usd,pieces,supply,cap,osx,android,chrome,terminal,neuron
```

`source` is the key; `price_eth` and the two valuations are the last [value](value.md), kept so the file reads alone; `pieces`, `supply` and `cap` belong to the token and wait for its registry. the file is read by its headings, in any order, and a file of before opens unchanged.

## shown

the table at the left of the [board](board.md): token, amount, neuron, unlock, strategy, where, key, value. the neuron is a link to its explorer; a token, an unlock or a strategy in a row filters by itself.

## open

- a position as a [[particle]]: the link of token, neuron and key
- what is said of a position as cyberlinks, so that another face of the avatar reads the same unlock and strategy
