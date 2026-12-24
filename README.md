---
title: sigma
tags: sigma, cy, core
alias: sigma, Σ, the sum
icon: "Σ"
crystal-type: entity
crystal-domain: cyber
---
# sigma

one thing, done well: the sum of what a [[neuron]] holds, measured in [[century index|cx]] by default and in any token you choose.

sigma is a registry of tokens, fungible and not, and three measurements of every token on a neuron: **price**, **balance**, **supply**. each token carries one method per measurement, chosen by the owner. turnover is optional. price may follow any rule the owner likes: a market, an oracle, a formula over the graph, a number typed by hand. from the three measurements sigma derives the whole economy of a neuron and the value of any token in any other.

the contract is [specs/sigma.md](specs/sigma.md): the position, the day of its unlock, the strategies, what came in and what went out, the three measurements. the board is [specs/interface.md](specs/interface.md); the files of an owner are [specs/database.md](specs/database.md). sigma is an organ of [[cy]], the agent; the world that shows it in [[cyb]] is a projection of this registry, and the terminal shows the same sum.

[[cy]] · [[cyb]] · [[tok]] · [[cybergraph]]

## run

```
cargo install --path .
sigma serve --db ~/my-sigma        # the board at http://localhost:7777
sigma --db ~/my-sigma              # the same table in a terminal
```

the database is a directory of the owner and is no part of this repository; a new one is a `positions.csv` with the heading of [specs/database.md](specs/database.md). `SIGMA_WEB_DIR=web` serves the board from the working tree while it is being changed.

another app shows the same board on its own data:

```html
<script src="app.js"></script>
<script>Sigma.mount(element, source, { shadow: true, css: 'style.css' })</script>
```

## checks

on a copy of a database, never on the owner's:

```
cargo test
sigma serve --port 7778 /tmp/sigma-test/positions.csv
python3 scripts/check_web.py http://localhost:7778 /tmp/sigma-test/positions.csv
python3 ../cyber/scripts/cdp.py http://localhost:7778/ --size 1728x1000 --eval "$(cat scripts/check_page.js)"
python3 scripts/check_fit.py http://localhost:7778/
```
