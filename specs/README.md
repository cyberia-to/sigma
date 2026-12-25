---
title: sigma specifications
tags: sigma, spec
alias: sigma specs, how an app on soft3 is specified
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# sigma specifications

the contract of sigma, and with it a way to specify any app on [[soft3]]. sigma is the first app written down this way; the method is stated here until it is settled, and then belongs to `soft3/specs`.

## an app on soft3

[[soft3/specs/terms|terms]] say it in one line: applications are dialects, and the graph is the state. an app therefore owns no store, no key and no ledger. it owns a way of speaking into the [[cy/specs/memory|book]] of an [[cyb/avatar|avatar]], a way of reading the book back, and a face.

an app is specified by ten things, in this order:

| | part | says | rides |
|---|---|---|---|
| 1 | the one thing | the question the app answers | — |
| 2 | subject and ground | whose book, in which [[cybergraph/specs/network|network]] | [[cy/specs/soul|soul]], the private network by default |
| 3 | words | the vocabulary the app adds, each a [[particle]] | [[neural/specs/word|word]] |
| 4 | sentences | what can be said, and the [[cyberlink|cyberlinks]] each lands as | [[neural/specs/sentence|sentence]], [[neural/specs/relation|relation]] |
| 5 | readings | what is derived from the book, and never kept | [[inf]], [[cybergraph/specs/expose|expose]] |
| 6 | progs | what speaks unasked | [[soft3/specs/terms|prog]], [[rune]] |
| 7 | acts | what moves value or needs authority | [[tok]] plumb, [[cy/specs/ward|ward]], [[vault]] |
| 8 | faces | the commands and the view | [[cy]], [[cyb]], [[cyb/parts/live|live]] |
| 9 | clauses | the cases a build has to meet | the page of each entity |
| 10 | owners | what the app reuses and never defines again | the pages it links |

parts 3 to 5 are the app. a build that speaks the sentences and answers the readings is the app, whatever it is written in and wherever its face is drawn.

## rules of the pages

- one page per entity, and one name per concept. a name that [[soft3/specs/terms|terms]] already holds is linked, never redefined.
- every entity page has the same sections: what it is · on the book · outside the book · said as · read as · rules · clauses · open. a section that has nothing to say is left out.
- a clause has an id and cases — `kind`, `given`, `when`, `then` — as the pages of [[cy]] write them. a case is concrete enough to be a test.
- a page is the contract. what a build meets today is a report and lives in `audit/` — for sigma, `audit/map.md`.
- nothing is restated. where another component owns a rule, the page links it and says only how sigma joins it.

## the pages of sigma

| page | holds |
|---|---|
| [sigma](sigma.md) | the root: the one thing, the two grounds, the three natures, the laws, the owners |
| [dialect](dialect.md) | parts 3 and 4: the words and the sentences |
| [measurement](measurement.md) · [method](method.md) | how a fact enters |
| [position](position.md) · [unlock](unlock.md) · [strategy](strategy.md) | what is held, and what is said of it |
| [movement](movement.md) · [entry](entry.md) · [promise](promise.md) | how it changed, why, and what is expected |
| [value](value.md) | part 5: the sum and every reading around it |
| [custody](custody.md) | part 7: the join with vault, soul and ward |
| [board](board.md) | part 8: the face |
| [files](files.md) | the book before the graph: plain files, line by line as sentences |
