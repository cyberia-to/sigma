---
title: sigma — custody
tags: sigma, spec, vault
alias: sigma custody, sigma and vault, key, source
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# custody

what controls each [[neuron]], and how [sigma](sigma.md) acts. this page is a join: [[vault]] holds what can sign, sigma knows what is held. vault is the can, sigma is the have, and a wallet is the two with a [board](board.md).

## who holds what

| thing | owner | sigma |
|---|---|---|
| a secret: a seed, a key, a credential of a custodian | [[vault]] | sees its `SecretRef` and the name the avatar gave it, never its bytes |
| an attachment: a neuron on a network, `control` or `watch` | [[cy/specs/soul\|soul]] | sums over all of them |
| the admission of an act | [[cy/specs/ward\|ward]] | asks |
| what is held and what it is worth | sigma | — |

sigma defines no key of its own. a neuron is under a secret because soul's attachment says so; a neuron the avatar only watches is under none.

## read as

- the sum by secret: what is lost if that secret is
- its share of the whole, and its cut by [unlock](unlock.md)
- concentration: how many secrets hold half of the sum
- the sum at risk: under secrets whose last revision vault has not yet protected and restore-checked. vault reports those revisions; sigma weighs them
- the watched sum: positions the avatar sees and cannot move

## acts

a sentence of sigma moves nothing. what moves value is an act: an intent of [[tok]]'s five operations.

| act | is | 
|---|---|
| send | `pay` |
| lock, with its release | `lock` |
| pay on a day, or every cycle | `pay` on a schedule of [[cy/specs/plan\|plan]] |

an act runs inside ward: admitted once, signed inside vault, the output never leaving it. its contract is the [[cyber/specs/money-loop|money loop]] and the clauses of [[cy/specs/sigma|cy]]; this page adds nothing to them. what sigma adds is the before and the after: before, the board shows what the act will do to the sum and to what is liquid; after, the act is a movement already caused ([entry](entry.md)).

on a foreign network an act is signed through the same door and carried by that network's adapter. what comes back is a statement, at the adapter's tier.

## rules

- sigma reads no secret, asks for none, and is given none. its whole view of custody is a reference and a name.
- the name of a secret says where to look. it stays in the private network with the rest.
- replacing a secret changes no position: positions are pairs of neuron and token.
- an act the declaration of soul does not cover reaches the avatar through ward, never around it.

## clauses

### SIGMA-CUS-1 · sigma holds no secret

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-CUS-1.1 | negative | a book with positions under three secrets | every byte sigma wrote is read | no secret's bytes; only references and names |

### SIGMA-CUS-2 · the sum by secret

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-CUS-2.1 | positive | neurons `@a`, `@b` under one secret holding 300 and 100, `@c` watched holding 600 | custody is read | that secret 400, 40%; watched 600 |
| SIGMA-CUS-2.2 | positive | the secret's last revision is saved and not yet protected | the sum at risk is read | 400 |

### SIGMA-CUS-3 · an act is caused at birth

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-CUS-3.1 | positive | `send` of 5 between two neurons of the avatar, on the book | the window is read | one transfer, caused, with no sentence said |

## open

- a neuron that needs several secrets to move
- the board's preview of an act
- foreign acts: which networks, by which adapter
