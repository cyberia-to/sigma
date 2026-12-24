---
title: sigma — book
tags: sigma, spec
alias: sigma book, sigma database, my-sigma
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# book

the place where one owner's sigma is kept: a directory of plain files, beside the app and apart from it.

## what it is

every entity of [sigma](sigma.md) that must outlive a run has one file in the book, and the entity's own page says what its lines mean.

```
my-sigma/
  positions.csv          position · key · unlock · strategy · token
  movements.csv          movement
  flows.csv              promise — written by the owner, optional
  history/
    positions.csv          value: the sum at every beat
    positions.parts.csv    value: the same moment, position by position
  backup/                position: the file before the first change of a day
  price_cache.json       measurement: the last price of every token
  config.json            measurement: keys of the price sources, optional
```

| file | entity |
|---|---|
| `positions.csv` | [position](position.md), with its [key](key.md), [unlock](unlock.md), [strategies](strategy.md) and the kind of its [token](token.md) |
| `movements.csv` | [movement](movement.md) |
| `flows.csv` | [promise](promise.md) |
| `history/` | [value](value.md) |
| `price_cache.json` | [measurement](measurement.md) |
| entries, when they are built | [entry](entry.md) |

## rules

- the book is named when sigma starts — `--db <dir>`, else the directory of a positions file given by path, else `SIGMA_DB`, else `~/my-sigma` — and sigma writes nowhere else.
- what is measured or derived is written by sigma; what is said is written by the owner, through the board or by hand in the file. a file changed by another hand is read again.
- files of facts only grow: movements and history are appended, never rewritten. the positions file is the present and is rewritten; a copy of it is kept before the first change of each day.
- every file reads alone: plain text, a heading, one line per thing.
- the book is private. the names of the keys, the neurons, the amounts and the movements never enter the repository of the app, a log of a build, or a request to anybody but the network a neuron lives on.

## places

- the app — this repository: the specification, the service and the terminal, the [board](board.md), the checks. it holds no position of anybody.
- the book — a directory of the owner. it may be a repository of its own, with no remote.
- another app shows sigma by mounting the board on a source of its own; its book is whatever it keeps.

## open

- the book on the [[cybergraph]]: positions, what is said of them and entries as [[cyberlink|cyberlinks]] of the avatar, private by [[cy/specs/vault|vault]]; the files stay as its export
- a registry of tokens and a file of entries
