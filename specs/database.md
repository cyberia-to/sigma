---
title: sigma — the database
tags: sigma, spec
alias: sigma database, my-sigma
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# sigma — the database

the holdings of one owner are a directory of plain files, beside the app and apart from it. it is named when sigma starts — `--db <dir>`, else the directory of a positions file given by path, else `SIGMA_DB`, else `~/my-sigma` — and sigma writes nowhere else.

```
my-sigma/
  positions.csv        the positions: the state
  movements.csv        what came in and went out, one line per change of an amount
  flows.csv            what is promised, written by the owner; optional
  history/
    positions.csv        the worth at every repricing
    positions.parts.csv  the same moment, position by position: the history of a filter
  backup/              positions-<day>.csv, the file before the first change of a day
  price_cache.json     the last price of every token and its age
  config.json          keys of the price sources; optional
  nockblocks.key       a key of one reader; optional
```

## positions.csv

read by its headings, in any order; written in this one.

```
source,token,kind,unlock,strategy,amount,price_eth,valuation_eth,valuation_usd,pieces,supply,cap,osx,android,chrome,terminal,neuron
```

- `kind` — `coin` or `card`; empty reads as coin
- `unlock` — a day `2027-03-25`, `never`, or empty for liquid now
- `strategy` — names split at commas: `pow, escape`
- `amount` — a decimal number with a point; a reader overwrites it where the neuron can be read
- `price_eth`, `valuation_eth`, `valuation_usd` — the last price and worth, kept so the file reads alone
- `neuron` — the address; for a token whose reader needs more, what that reader asks for

a file of before opens unchanged: a first column without a heading is the source, `liq` is the unlock, and its words `month`, `quarter`, `year`, `decade` become the day that far from the day they are first read.

## movements.csv

```
time,source,token,neuron,delta,usd,eth,how
```

`delta` is signed; `usd` and `eth` are its worth at that moment; `how` is `chain` or `hand`. the file only grows.

## flows.csv

```
direction,usd,what,when
in,1200,rent of the house,monthly
out,340,servers,2027-01-05
```

a `monthly` line counts once in a window; a line with a day counts when the day falls inside it.

## history

`time,usd,eth,btc` — one line per repricing, the time in UTC to the second. the parts file is `time,source,token,neuron,usd,eth`.

## what is private

everything here. the names of the keys, the neurons, the amounts and the movements never enter the repository of the app, a log of a build, or a request to anybody but the network the neuron lives on.
