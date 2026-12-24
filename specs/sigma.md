---
title: sigma — the sum
tags: sigma, cy, spec, core
alias: sigma spec, token registry, three measurements
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-24
---
# sigma — the sum

## the one thing

sigma shows the total balance of a neuron, valued in a token. everything else on this page exists to make that number true and to let the owner decide what "true" means.

## the registry

sigma keeps the owner's registry of tokens. a token is any denomination the [[cybergraph]] can carry in a [[cyberlink]]'s box, fungible or not: a coin of [[tok]] (TSP-1), a card (TSP-2), a foreign asset the owner chooses to track. an entry is

```
token      the particle that names it
kind       coin | card
unit       the smallest count, and the scale it is shown in
price      a method
balance    a method
supply     a method
```

the registry is born with one entry, cx, the default measure; every other entry is the owner's, kept in the book of the neuron: adding a token is a cyberlink from the neuron's name to the token's particle under the sigma dialect, and so is changing a method. two neurons may value the same token by different rules and both are right for their own sum.

## the position

a position is the balance of one token on one [[neuron]], with the key that controls that neuron. it is the row of sigma: everything the owner sees is a sum of positions.

```
token      the entry of the registry it is counted in
neuron     the address the balance lies on
source     the name of the key that controls the neuron, as the owner calls it
amount     the balance, by the token's balance method
unlock     the day the position can be moved, or nothing, or never
strategy   the strategies it belongs to
where      the apps that open it: osx, android, chrome, terminal
```

token, neuron and source together name a position: the same token on another neuron, or the same neuron under another key, is another position. the source is a name of the owner's own choosing and carries a link to the key itself; sigma never reads the key.

## the unlock

liquidity is a day. `unlock` holds the day a position can be moved — the end of a vesting, of an unbonding, of a lease. a position with no day is liquid now. a position that will not be sold — a name, a seat, a share in a thing that has no market — says `never`.

the horizon is read off the day and is never typed: `now` when the day has come or none is set, then `month`, `quarter`, `year`, `decade` by the days left (31, 92, 366, 3660), and `never`. the horizon of a position moves by itself as its day comes closer; the sum by horizon is how much of the worth can leave and when.

## the strategy

a strategy is a set of positions the owner holds for one reason: `pow`, `escape`, `cash`. a position may belong to several and stands whole under each, so the sums by strategy add up to more than the worth; the share of a strategy is its positions over the worth. a strategy is a name and nothing else: it has no method and no balance of its own.

## what came in and what went out

a movement is a change of the amount of one position: the reader of its chain saw another balance, or the owner typed another number, or the position was added or deleted. each movement keeps the moment, the position, the change, its worth at that moment, and how it was seen (`chain` or `hand`).

over a window — thirty days by default — the movements of each position are netted: a position whose amount ended higher came in, lower went out, the same did neither. the two sums stand either side of the worth. what is promised and has not moved yet — a rent, a salary, a bill — is a line the owner writes, with its direction, its worth and its day or `monthly`; it is shown as promised beside what moved.

a movement says that an amount changed and never why: a purchase, a reward and a transfer between two of the owner's own neurons look alike, the last as one position going out and another coming in. cost basis and yield stay the [[cy/specs/log|log]]'s business.

## the three measurements

every measurement is taken **of a token, on a neuron, at a moment**, and each token answers through its own method.

| measurement | question | signature |
|---|---|---|
| price | what is one unit of this token worth in that token | `price(token, in: token, at: moment) → amount` |
| balance | how much of this token does this neuron hold | `balance(token, neuron, at: moment) → amount` |
| supply | how much of this token exists | `supply(token, at: moment) → amount` |

a method is a rule that produces the number, and its provenance travels with the number: sigma reports the value and the tier it came from (proof-verified, anchor-verified, unproven, typed by hand), never the value alone. the tiers are those of [[cy/specs/state|state]].

## methods

a token may use any method for any measurement. the standard set ships with sigma; the owner may write others as [[rune]] cells.

price
- `book` — the price the neuron's own book records for the token (the last box it moved, or a price link the neuron wrote)
- `market` — a quote from a named market or oracle, with the quote's identity and age
- `formula` — a rule over other measurements: a share of a supply, a basket, a bonding curve, a fixed ratio to another token
- `hand` — a number the owner typed; the honest default for a token nobody quotes

balance
- `book` — the sum of the neuron's boxes in the token, read from the [[cybergraph]] (the only balance that is provable)
- `chain` — a balance answered by a network the token lives on, through [[cy/specs/state|state]]
- `hand` — for what is held off any book

supply
- `conservation` — mints minus burns per [[tok]]'s conservation law; provable for tok coins
- `chain` — the supply a network reports
- `fixed` — a cap or a declared number
- `hand`

turnover is not a measurement: it is the difference of two balances, kept as a movement.

## the derived quantities

with three measurements every token yields the rest without a fourth method:

- **value** of a holding: `balance(t, n) × price(t, in: k)` for any numeraire k
- **the sum**: `Σ_t balance(t, n) × price(t, in: k)` over the registry — the number sigma exists for
- **share**: `balance(t, n) / supply(t)` — how much of a token this neuron is
- **capitalisation**: `supply(t) × price(t, in: k)`
- **the price of a token in any other**: `price(a, in: b) = price(a, in: k) / price(b, in: k)` for any k both are priced in; a token priced only by `hand` prices everything else through that hand

the numeraire k defaults to **cx**, the [[century index]]: a fixed basket of eight world assets (BTC, ETH, gold, CNY, USD, copper, oil, uranium), measured in itself constant, so a sum in cx keeps its meaning across years and across neurons. cx is a `formula` token in every registry from birth: its price in any leg is the published fix of the basket, its supply is undefined (it is a unit, not a coin), its balance is a holding of the [[cx|cx token]] where one exists. the owner may set any other token as numeraire; the sum in a coin of the neuron's own book is the same computation with a different k.

## what sigma is not

- not a wallet: it holds nothing and signs nothing; [[cy/specs/vault|vault]] holds and signs, sigma spends by asking it
- not a market: it never quotes, it reads quotes
- not an accountant: it keeps that an amount changed, and leaves yield and cost basis to whoever derives them from the log

## surfaces

one registry, one board. the board is specified in [interface](interface.md): the worth in the middle of the sheet, what came in to its left, what went out to its right, its history above, the days of unlock below, the tables at the sides. it is one module drawn from one document, so every face is the same face: the page of the service on the owner's machine, the sigma screen of the apparatus, the sigma world in [[cyb]]. `sigma` in a terminal prints the same table; a cell may ask any measurement by name. the number on the page is last known and the method runs behind it ([[cyb/parts/live|live]]).

## places

the app and the holdings of one owner live apart.

- `sigma` — this repository: the specification, the service and the terminal in Rust, the board in `web/`, the checks in `scripts/`. it holds no position of anybody.
- the database — a directory of the owner, `~/my-sigma` by default: the positions, the movements, the history, the keys of the readers. its files are in [database](database.md). it is private and is never a part of this repository.
- another app shows sigma by mounting the board on its own document: it imports `web/app.js` and `web/style.css` and hands `Sigma.mount` a source. the apparatus does this for the treasury of the company.

## implemented

| of the specification | in the code |
|---|---|
| position, unlock, horizon, strategy, kind | `src/data/position.rs`, `src/data/portfolio.rs` |
| balance `chain` | sixteen readers in `src/price/`, one per network; `●` beside the amount |
| balance `hand` | the amount typed in the form |
| price `market` | CoinGecko, CoinMarketCap, Osmosis, SafeTrade, OpenSea and others, cached with their age |
| price `hand` | `price_eth` of the position, kept when no market answers |
| movements, the window | `src/movement.rs` |
| the board | `web/`, [interface](interface.md) |
| the numeraire | USD, BTC and ETH, one click apart; cx is not counted yet |
| supply, share, capitalisation | the columns are kept in the file and are not shown |
| `book`, `conservation`, the registry as cyberlinks | not yet: they need the [[cybergraph]] |

## open

- the sigma dialect of [[neural]]: the exact sentences for "register token", "set method", "price in"
- which methods are provable: `book` and `conservation` today; `market` never; `formula` when the inputs are
- cx as the default numeraire of the board: the fix is published at cx.cyberia.my and is not read yet
- a unlock that is a delay and not a day: an unbonding of 21 days counted from the moment the owner asks has no day until then
- a transfer between two of the owner's own neurons: today it is one position out and one in
