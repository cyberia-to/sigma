---
title: sigma — the sum
tags: sigma, cy, spec, core
alias: sigma spec, the sum
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# sigma — the sum

## the one thing

sigma shows the sum of what an [[cyb/avatar|avatar]] holds — one name, many [[neuron|neurons]], on every [[cybergraph/specs/network|network]] — valued in a token. everything else here exists to make that number true, to say how it became what it is, and to say when it can leave.

[[tok]] names the thing itself: a sigma is a configuration of coins held by cards. this specification is how an avatar sees its own.

## subject and ground

the subject is the avatar: the attachments of one home, as [[cy/specs/soul|soul]] records them — a neuron on a network, held by `control` or only by `watch`. sigma sums over all of them.

sigma keeps no store. it speaks into the [[cy/specs/memory|book]] of the avatar and reads the book back. every sentence of sigma is a [[cybergraph/specs/signal|signal]] delivered to the avatar's private network, which is where a signal lands unless its author says otherwise. nothing of sigma is public until the avatar opens it.

## two grounds

everything sigma counts stands on one of two grounds, and each entity is told on both.

- on the book — tokens of [[tok]] held in [[cybergraph/specs/box|boxes]]. here the book is the measure: a balance is read and proved, a movement is a pay, and its two sides are one [[cyberlink]].
- outside the book — a foreign network, a custodian, a drawer. here the avatar states what it saw, and every statement carries how far it can be trusted.

| | on the book | outside the book |
|---|---|---|
| balance | read from the boxes, proved | stated by a method, with a tier |
| price | the last trade: two pays of one intent | a quote, stated with its age |
| supply | mints less burns | stated |
| movement | a pay: one box leaves, one arrives | the step between two stated balances |
| entry | the pay itself, with the intent that asked for it | a `causes` link, said and checkable |
| unlock | a lock and its release | a day, said |
| promise | an intent, or a pay on a schedule | an expectation, said |

the outside shrinks as networks become readable by proof; no entity changes when it does. the tier of its numbers rises.

## three natures

| nature | what | in the book |
|---|---|---|
| measured | a number taken at a moment by a [method](method.md), carrying a tier from proved to typed by hand | a statement of fact, or a read of the book itself |
| said | what the avatar wills or knows of its holdings: a day, a strategy, a reason, an expectation | a statement of will |
| read | everything computed from the two above | a query; never written |

sigma never lets one nature pass for another: a said thing changes no number, and a read thing is never kept as a fact.

## the entities

| entity | nature | in one line |
|---|---|---|
| [measurement](measurement.md) | measured | a balance, a price or a supply, taken at a moment |
| [method](method.md) | said | how the avatar has chosen to measure a token |
| [position](position.md) | measured | one token on one neuron: the pair, as a particle |
| [unlock](unlock.md) | measured on the book, said outside | the day a position can move |
| [strategy](strategy.md) | said | a word the avatar hangs on positions it holds for one reason |
| [movement](movement.md) | read | a balance against the one before it |
| [entry](entry.md) | proved on the book, said outside | what caused a movement: another movement, or a reason |
| [promise](promise.md) | said | a movement that is expected |
| [value](value.md) | read | balance × price; the sum; the market; history |
| [custody](custody.md) | a join | what controls each neuron, by [[vault]] and soul |
| [board](board.md) | a face | the sum in the middle of a sheet |

the words and sentences that carry them are the [dialect](dialect.md).

## how they hold together

```
        @neuron ──────▶ $token             the pair is a particle: the position
              └─ position ─┘
                    │
     measured:      ├─ balance ▶ $[amount token]  by #method     ── a statement
     said:          ├─ unlocks ▶ #day
                    └─ serves  ▶ #strategy

     $token ─ price ▶ $[amount token]  by #method
     $token ─ supply ▶ $[amount token] by #method

     statement ◀─ causes ─ another statement, or a #reason
     #reason ─ promises ▶ $[amount token]         ahead: expected in; the link turned, expected out

     read:  movement = a balance against the one before it
            value    = balance × price          sum = Σ value over a set
```

every arrow is a [[cyberlink]] of the avatar. there is nothing else in sigma.

## three times

- now — measurements, positions, the sum.
- before — movements, entries, the market, history.
- ahead — unlocks and promises.

the [board](board.md) is this arrangement drawn: the sum in the middle, what came in at its left and what went out at its right, history above, the days ahead below.

## laws

1. the sum is `Σ balance × price` over positions, and nothing else enters it.
2. a balance is a measurement. no entry, movement or promise changes an amount; they say what happened to it.
3. a number carries its moment, its method and its tier. one without a tier is not shown as a number.
4. the book only grows. a statement is never edited; a later one supersedes it, and the earlier stays a fact of its moment.
5. a movement is its balance read against the one before: the movements of a position add up to the difference of its balances, exactly.
6. every movement is caused or stands uncaused, in the open: `caused + uncaused = moved`.
7. an entry balances: its two sides are equal and opposite in value, and what is left over is itself a movement to cause.
8. over any period and any set of positions, `sum now − sum then = came in − went out + the market`.
9. on the book, laws 5 to 7 are the conservation of [[tok]]: every pay has one source and one destination. outside it, they are checks on what was said.
10. sigma's sentences stay in the avatar's private network. opening any of them is an act of the avatar.

## measurement and the double entry

sigma is built on measurement: the inventory is the truth and needs no bookkeeper. the double entry of accounting is the same world told from the movements up, and sigma holds it as a layer that may be empty.

| in accounting | in sigma |
|---|---|
| the count of the warehouse | [measurement](measurement.md) |
| an account of an asset | [position](position.md) |
| an account of income or expense | a reason: a word |
| a posting | [movement](movement.md) |
| a journal entry | [entry](entry.md) |
| the books balance | nothing stands uncaused |
| the balance sheet | the sum |
| a budget | [promises](promise.md) |

accounting derives the balance from the entries and counts the warehouse to find its mistakes. sigma counts first and asks an entry only for the cause. on the book the two coincide: a pay is the posting and the entry at once, proved, and there is nothing to reconcile.

## acts

sigma's sentences cost nothing but the link. what moves value is an act: an intent of [[tok]]'s five operations, admitted once by [[cy/specs/ward|ward]] and signed inside [[vault]]. sending, locking and paying on a schedule are sigma's acts; their contract is the [[cyber/specs/money-loop|money loop]] and the clauses of [[cy/specs/sigma|cy]]. an act of the avatar is caused at birth: the intent that asked for it is its entry.

## owners

what sigma joins and does not define.

| thing | owner |
|---|---|
| coin, card, the five operations, conservation | [[tok]] |
| cyberlink, signal, box, intent, axon, network | [[cybergraph]] |
| word, sentence, relation, dialect, sigils | [[neural]] |
| the book, and its file | [[cy/specs/memory\|memory]] |
| attachments: which neurons are the avatar | [[cy/specs/soul\|soul]] |
| secrets, their use, their copies | [[vault]] |
| the admission of an act | [[cy/specs/ward\|ward]] |
| tiers of an outside answer | [[cy/specs/state\|state]] |
| schedules and deferred intents | [[cy/specs/plan\|plan]] |
| notices of what the book just did | [[cy/specs/sense\|sense]] |
| queries | [[inf]] |
| reading a foreign network | its adapter ([[soft3/docs/chains-as-plugins\|chains as plugins]]) |
| the numeraire cx | [[century index]] |

## what the ground gives

- a sum that can be proved without being shown: a read over private state, opened as one number.
- an entry seen from both ends: when the other side of a movement is an avatar too, one link is its out and the other's in.
- acts caused at birth, so only what others did stands uncaused.
- one book and many faces: the terminal, [[cyb]], an agent and another app read the same links.
- sums that add upward: a city's is the sum of proofs of its avatars, as open as each chose.

## open

- the exact grammar of the sentences in [dialect](dialect.md), settled with [[neural]]
- the first proof of a sum
- a foreign balance by anchor: which networks, by which adapter, in what order
