---
title: sigma — key
tags: sigma, spec
alias: sigma key, source
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# key

what controls a [[neuron]], by the name the owner calls it. the sum by key is what is lost when a key is.

## what it is

```
name       the owner's own word for the key
neurons    the addresses it controls, on any network
```

a key is a seed in a device, a device itself, a custodian, a contract: whatever must be held or asked for a [position](position.md) to move. one key controls many neurons; a neuron has one key.

## rules

- sigma keeps the name of a key and never the key. it reads no seed, no file of a wallet and no password, and asks for none.
- the name is the owner's and means nothing to anybody else. it is the most private word in the [book](book.md): it says where to look.
- a neuron stands under exactly one key. the same address written under two names is two positions and a mistake to correct.

## derived

- the sum by key, and the share of each key in the whole
- the cut of a key by the day of [unlock](unlock.md): how much of it can leave, and when
- concentration: how many keys hold half of the sum

## kept

the `source` column of `positions.csv` — the name from the time when it meant where a number came from.

## shown

the source of a position is a door to the page of its key: every key with its value, its share, its positions and neurons. the positions grouped by key take the place of the tokens on the [board](board.md) at one key press.

## open

- a key as an entry of [[cy/specs/vault|vault]], so that the name is a link and the page of a key can say whether it is at hand
- a neuron that needs several keys to move
