---
title: sigma
tags: sigma, cy, core
alias: sigma, Σ, the sum
icon: "Σ"
crystal-type: entity
crystal-domain: cyber
---
# sigma

one thing, done well: the sum of what an [[cyb/avatar|avatar]] holds — one name, many [[neuron|neurons]], on every network — measured in [[century index|cx]] by default and in any token you choose.

sigma is built on measurement. it counts what is held — a price, a balance and a supply of every token, each by a method the avatar chose — and reads the rest: the value of a position, the sum, what came in and what went out, how the sum moved and when it can leave. what the avatar says of its holdings — the day they unlock, the strategy they serve, the cause of a movement, what is expected — is kept beside what was measured and never in its place.

sigma is an app on [[soft3]]: a dialect, readings and a face. it keeps no store, no key and no ledger. it speaks into the book of the avatar, in the avatar's private network; [[vault]] holds what can sign, [[tok]] moves what is held.

the contract is [specs/sigma.md](specs/sigma.md); how the pages are written, and how any app on soft3 is specified, is [specs/README.md](specs/README.md).

| | |
|---|---|
| spoken | [dialect](specs/dialect.md) |
| measured | [measurement](specs/measurement.md) · [method](specs/method.md) · [position](specs/position.md) |
| said | [unlock](specs/unlock.md) · [strategy](specs/strategy.md) · [entry](specs/entry.md) · [promise](specs/promise.md) |
| read | [movement](specs/movement.md) · [value](specs/value.md) |
| joined | [custody](specs/custody.md) |
| the face | [board](specs/board.md) |
| before the graph | [files](specs/files.md) |

what a build meets of it today: [audit/map.md](audit/map.md).

sigma is an organ of [[cy]], the agent; the world that shows it in [[cyb]] draws the same board, and the terminal prints the same sum.

[[cy]] · [[cyb]] · [[tok]] · [[cybergraph]]

## run

```
cargo install --path .
sigma serve --db ~/my-sigma        # the board at http://localhost:7777
sigma --db ~/my-sigma              # the same table in a terminal
```

the database is a directory of the owner and is no part of this repository; a new one is a `positions.csv` with the heading of [specs/position.md](specs/position.md). `SIGMA_WEB_DIR=web` serves the board from the working tree while it is being changed.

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
