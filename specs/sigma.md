---
title: sigma — the sum
tags: sigma, cy, spec, core
alias: sigma spec, the sum
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# sigma — the sum

## the one thing

sigma shows the sum of what an [[cyb/avatar|avatar]] holds — one name, many [[neuron|neurons]], on every network — valued in a token. everything else in this specification exists to make that number true, to say how it became what it is, and to say when it can leave.

## three natures

every statement in sigma is of one of three natures, and sigma never lets one pass for another.

- measured — read from the world by a method, at a moment, with its provenance. taking the measurements of everything held is an inventory, and sigma takes it continuously.
- said — given by the owner or by an agent on his behalf: a name, a day, a reason. a said thing is never checked against the world, only against what was measured around it.
- derived — computed from the two above and from nothing else. a derived number is recomputed, never stored as a fact.

| entity | nature | in one line |
|---|---|---|
| [token](token.md) | said | what is counted: an entry of the registry, a coin or a card, with its three methods |
| [key](key.md) | said | what controls a neuron, by the name the owner calls it |
| [measurement](measurement.md) | measured | a price, a balance or a supply, taken by a method at a moment |
| [position](position.md) | measured, carrying what is said of it | one token on one neuron under one key |
| [unlock](unlock.md) | said | the day a position can be moved |
| [strategy](strategy.md) | said | a set of positions held for one reason |
| [movement](movement.md) | derived | the difference of two balances of one position |
| [entry](entry.md) | said, and checkable | a link from a movement to its other side: another movement, or a reason |
| [promise](promise.md) | said | a movement that is expected and has not happened |
| [value](value.md) | derived | balance × price; the sum; its change by the market |
| [board](board.md) | a face | the sum in the middle of a sheet, the rest around it |
| [book](book.md) | a place | the files of one owner, apart from the app |

## how they hold together

```
                 token ──────────── method ───────────┐
                   │                                   ▼
   key ─ controls ─ neuron                      measurement
                   │                         price · balance · supply
                   └──── position ◀── amount: the last balance ─┘
                          │   │   │
              said of it: │   │   └─ strategy   (a set of positions)
                unlock ───┘   │
                              ▼
        two balances ──▶ movement ──▶ entry ──▶ another movement
                              │                 or a reason ◀── promise
                              ▼
          balance × price ──▶ value ──▶ the sum ──▶ history
```

read from the top: a token says how it is measured; a measurement of balance on a neuron makes a position; the owner says of a position when it unlocks and why it is held; two balances of one position make a movement; an entry says what the movement was; balance times price is value, and the values of a set of positions are its sum.

## three times

the sum stands in the present, and the rest of sigma is arranged around it in time.

- now — measurements, positions, the sum. what is held and what it is worth.
- before — movements, entries, the change of value by the market, history. how the sum became what it is.
- ahead — unlocks and promises. when the sum can leave, and what is expected to come and go.

the [board](board.md) is this arrangement drawn: the sum in the middle, what came in at its left and what went out at its right, history above, the days ahead below.

## laws

1. the sum is `Σ balance × price` over positions, and nothing else enters it.
2. a balance comes from a measurement. no entry, movement or promise changes an amount; they explain it.
3. every number carries its method, its moment and its tier. a number without them is shown as unknown.
4. the movements of a position add up to the difference of its balances, exactly: they are that difference.
5. every movement is explained by entries or stands unexplained, in the open: `explained + unexplained = moved`.
6. an entry balances: the values of its two sides are equal and opposite, and what is left over is itself a movement to explain.
7. over any period and any set of positions, `sum now − sum then = came in − went out + the market`.
8. what is said never overwrites what is measured, and what is derived is never kept as a fact.
9. the book of an owner is his alone: no name of a key, neuron or amount leaves it.

## measurement and the double entry

sigma is built on measurement: the inventory is the truth, and it needs no bookkeeper. the double entry of accounting is the same world told the other way — from the movements up — and sigma holds it as a layer that may be empty.

| in accounting | in sigma |
|---|---|
| the count of the warehouse | [measurement](measurement.md) |
| an account of an asset | [position](position.md) |
| an account of income or expense | a reason of an [entry](entry.md) |
| a posting | [movement](movement.md) |
| a journal entry | [entry](entry.md) |
| the books balance | nothing stands unexplained |
| the balance sheet | the sum |
| a budget | [promises](promise.md) |

the difference is the direction of trust. accounting derives the balance from the entries and counts the warehouse to find its mistakes. sigma counts first and asks the entries only for the reason. with no entry written, sigma is whole and every movement is unexplained; with every entry written, it is a set of books that cannot drift from what is held.

## boundaries

- [[cy/specs/vault|vault]] holds and signs; sigma reads, and spends only by asking it.
- markets and oracles quote; sigma reads a quote with its identity and its age.
- the [[cy/specs/log|log]] keeps what the avatar did; sigma keeps what its holdings became, and an entry may point into the log as its evidence.

## surfaces

one registry, one board, one document behind it. the page of the service on the owner's machine, a screen of another app and the sigma world in [[cyb]] draw the same [board](board.md) from the same document; `sigma` in a terminal prints the same table; a cell may ask any measurement by name. the number on the page is last known and the method runs behind it ([[cyb/parts/live|live]]).

## implemented

the code arrives beside this specification by its own pull request.

| entity | state |
|---|---|
| measurement | balance by `chain` (sixteen networks) and `hand`; price by `market` and `hand`; tiers are not carried yet |
| token | the registry is implicit: a token is whatever a position names; kind is kept on the position |
| key | a name on the position; sums and concentration by key |
| position, unlock, strategy | whole |
| movement | whole for the page; the terminal writes none |
| entry | specified, not built: every movement stands unexplained |
| promise | read and summed over the window; not yet tied to the movements that keep it |
| value | the sum, history, units USD · BTC · ETH; the market's part is not shown apart; cx is not counted; supply, share and capitalisation are kept and not shown |
| board | whole |
| book | whole, as plain files; the registry as [[cyberlink|cyberlinks]] waits for the [[cybergraph]] |

## open

- the sigma dialect of [[neural]]: the sentences for "register token", "set method", "price in", "this movement was that"
- which methods are provable: `book` and `conservation` today; `market` never; `formula` when its inputs are
- who writes entries: the owner by hand, an agent from the record of the network, or both with the owner confirming
- cx as the default numeraire of the board: the fix is published and is not read yet
