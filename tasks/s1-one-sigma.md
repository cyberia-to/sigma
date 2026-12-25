---
tags: sigma, task
alias: s1 one sigma, s1
kind: task
status: in progress
owner: the owner's sessions
lane: contained
---
# s1 · one sigma

the owner, 2026-12-24: there were three sigmas — the one grown from the portfolio (the page on the owner's machine), the one grown from operations (the sigma screen of the apparatus: came in, balance, went out, fungible and not), and the one designed for the agent (`specs/sigma.md`: the registry and the three measurements). they become one app, with one specification, and the places are split: the app here, the holdings of an owner in a database of his own, the apparatus importing the app.

## what was asked, and where it stands

| asked | stands |
|---|---|
| a position is the balance of a token on a neuron, with a link to its key | `specs/position.md`, `specs/custody.md`; `src/data/position.rs` |
| liquidity is a day of unlock ahead; none means liquid now | `specs/unlock.md`; the `unlock` column; the horizon is read off the day |
| a strategy is several positions together | `specs/strategy.md` |
| what came in and what went out | `specs/movement.md`, `specs/promise.md`; `src/movement.rs`, `movements.csv` |
| coin and card | `specs/method.md`; `kind` of a position; coins and cards over the sum |
| the three descriptions become one | `specs/sigma.md` and a page for every entity, on main (c977139) |
| the app here, the database apart | `specs/files.md`; `--db`, `~/my-sigma` |
| the apparatus imports the app | `Sigma.mount(element, source)` (`specs/board.md`); held by the owner, 2026-12-24, until measurement and the double entry are settled |
| the worth in the middle, the rest around it | `specs/board.md`; `web/`; measured by `scripts/check_page.js` |

## decided on the way

- `never` stays a word of the unlock: a position that will not be sold has no day, and a far one would be a lie.
- the old words `month`, `quarter`, `year`, `decade` became the day that far from the day of the move, 2026-12-24. they are placeholders until the owner types the real day of each.
- movements are counted from the day the log began; nothing before it is reconstructed.
- the window is thirty days.

## open

- cx as the default numeraire of the board.
- an unlock that is a delay and not a day.
- entries: the double entry as a layer over measurement (`specs/entry.md`), specified and not built.
- the terminal writes no movement yet: an amount typed there is seen by the page as a file changed by another hand.
