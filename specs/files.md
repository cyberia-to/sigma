---
title: sigma — files
tags: sigma, spec
alias: sigma files, sigma database, my-sigma
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# files

the book before the graph. the first build of [sigma](sigma.md) keeps one owner's sentences as plain files in a directory of his own. every line of those files is a sentence of the [dialect](dialect.md), written another way; this page is the translation, and so the path by which the files become the [[cy/specs/memory|book]].

## the directory

named when sigma starts — `--db <dir>`, else the directory of a positions file given by path, else `SIGMA_DB`, else `~/my-sigma`.

```
my-sigma/
  positions.csv          the last known of every position, and what is said of it
  movements.csv          the steps between balances, kept because the balances before are not
  flows.csv              promises, written by the owner
  history/               a cache of readings: the sum at every beat, whole and by position
  backup/                positions.csv before the first change of each day
  price_cache.json       the last known prices
```

## a line as sentences

`positions.csv`, one row:

```
source,token,kind,unlock,strategy,amount,price_eth,valuation_eth,valuation_usd,pieces,supply,cap,osx,android,chrome,terminal,neuron
```

| column | says |
|---|---|
| `neuron`, `token` | the position `@n:$t` |
| `amount` | `@n:$t balance $[amount t]`, at the moment the file was last written, by `#chain` where a reader took it and `#hand` otherwise |
| `unlock` | `@n:$t unlocks #day`; empty is `#now` |
| `strategy` | one `@n:$t serves #word` for each word between commas |
| `price_eth` | `$t price $[price eth]`, by the market that last answered |
| `supply` | `$t supply $[supply t]` |
| `kind` | the token's own nature: coin or card ([[tok]]) |
| `source` | the name of the secret the neuron is under ([custody](custody.md)) |
| `osx`, `android`, `chrome`, `terminal` | links from the neuron to the apps that open it |
| `valuation_eth`, `valuation_usd`, `cap` | readings, kept so the file reads alone |

`movements.csv` — `time,source,token,neuron,delta,usd,eth,how` — holds what the book would hold as two statements: the balance before and the balance after. a line is a [movement](movement.md) written down because the file keeps only the last amount.

`flows.csv` — `direction,usd,what,when` — is `#what promises $[usd usd]` for `in` and `$[usd usd] promises #what` for `out`, each `due #when`.

## what the files lose

- the positions file is the present only. a balance before the last one survives as a movement, and before the first movement not at all.
- a statement has no author and no tier in a file: both are read off the column and the `how`.
- history is kept as points because it cannot be read back from statements that were not kept.
- nothing can be proved from a file.

## rules

- sigma writes into this directory and nowhere else.
- what is measured or read is written by sigma; what is said is written by the owner, through the board or by hand. a file changed by another hand is read again.
- the files are private: no name of a secret, neuron, amount or movement enters the repository of the app, a log of a build, or a request to anybody but the network a neuron lives on.
- every file reads alone: plain text, a heading, one line per thing. a file of before opens unchanged: it is read by its headings.

## clauses

### SIGMA-FIL-1 · the files survive the service

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-FIL-1.1 | positive | a directory written by sigma | the service is stopped and started | the same positions, sum and history |
| SIGMA-FIL-1.2 | positive | a positions file with the headings of before | it is opened | every row reads; nothing is rewritten until the first change |

### SIGMA-FIL-2 · every change of an amount is kept

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-FIL-2.1 | positive | a position added at 1.5, typed to 2.25, removed | `movements.csv` is read | three lines: +1.5, +0.75, −2.25, each `hand` |

### SIGMA-FIL-3 · the files say exactly the sentences

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-FIL-3.1 | positive | a directory, and an empty book | the files are spoken into the book, and the board is drawn from each | the same sum, positions, strategies, unlocks and flows |

## open

- the import of SIGMA-FIL-3, and from then on the book as the truth and the files as its export
