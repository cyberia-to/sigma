---
title: sigma — dialect
tags: sigma, spec, neural
alias: sigma dialect, sigma words, sigma sentences
crystal-type: spec
crystal-domain: cyber
status: draft
date: 2026-12-25
---
# dialect

how sigma is spoken. a [[neural/specs/dialect|dialect]] is a convention for linking: the avatar supplies the meaning, the dialect builds the right [[cyberlink|cyberlinks]]. this page is the whole write side of [sigma](sigma.md): its words, and its sentences.

## words

a word is a [[particle]]: the [[hemera]] hash of its name. sigma adds nine relation-words and borrows two that the graph was born with.

| word | joins | says | page |
|---|---|---|---|
| `balance` | a position → a quantity | this much lies there | [measurement](measurement.md) |
| `price` | a token → a quantity | one unit is worth this | [measurement](measurement.md) |
| `supply` | a token → a quantity | this much exists | [measurement](measurement.md) |
| `by` | a statement, or a token's measurement → a method | taken this way | [method](method.md) |
| `unlocks` | a position → a day | it can move then | [unlock](unlock.md) |
| `serves` | a position → a strategy | it is held for this | [strategy](strategy.md) |
| `promises` | a reason → a quantity, or a quantity → a reason | this is expected in, or out | [promise](promise.md) |
| `due` | a promise → a day or a cycle | then | [promise](promise.md) |
| `in` | a sum → a token | told in this | [value](value.md) |
| `causes` | a statement or a reason → a statement | this made that | [entry](entry.md) |
| `part-of` | a quantity → a statement | this share of that | [entry](entry.md) |

`causes` and `part-of` are relations of the genesis dialect. sigma gives them no second meaning: it uses them for what they say.

the open classes are plain words, coined by saying them: a method (`#chain`, `#hand`, `#coingecko`), a strategy (`#pow`), a reason (`#rent`, `#fee`, `#reward`), a day (`#2027-03-25`, `#never`), a cycle (`#monthly`). a word of an open class is a particle like any other: it can be described, ranked and linked to.

## the things spoken of

| written | is | from |
|---|---|---|
| `@n` | a neuron of the avatar, native or a foreign reference | the [[neural/specs/sigils|sigils]], [[cy/specs/soul|soul]] |
| `$t` | a token | [[tok]] |
| `$[a t]` | a quantity: an amount of a token, as one particle | the sigils |
| `@n:$t` | the position: the pair, by its [[cybergraph/specs/axon|axon]] | [position](position.md) |
| `^[…]` | a statement, pointed at | [measurement](measurement.md) |
| `~/sigma/…` | a name of the avatar, resolved by the latest link under its path | [[cyb/parts/name|name]] |

## sentences

each line is one [[neural/specs/sentence|sentence]], cast in one [[cybergraph/specs/signal|signal]] by the avatar. the signal gives it an author and a moment; nothing in the sentence repeats them.

```
measured
  @n:$t balance $[a t] by #method          a balance
  $t price $[a k] by #method               a price, in the token k
  $t supply $[a t] by #method              a supply

said, of how to measure
  $t price by #method                      the standing method of a token
  $t supply by #method
  @n:$t balance by #method

said, of a position
  @n:$t unlocks #day
  @n:$t serves #strategy

said, of a movement
  #reason causes ^[statement]              an income or an expense
  ^[statement] causes ^[statement]         a transfer or a trade: what left made what arrived
  $[a t] part-of ^[statement]              a share of a movement, to cause apart

said, of what is ahead
  #reason promises $[a k]                  expected in
  $[a k] promises #reason                  expected out
  ^[promise] due #day

said, of the sum
  ~/sigma in $k                            the numeraire
```

## how a sentence lands

a relation is a link on the axon ([[neural/specs/relation|relation]]): the base link is real, and its type is a second link from the pair to the relation-word. so `@n:$t balance $[a t]` lands as

```
@n → $t                              the position, if the book has not seen it
H(@n, $t) → $[a t]                   the statement: this position, this quantity
H(H(@n, $t), $[a t]) → balance       its type
```

and `by #method` is one more link, from the statement's pair to the method, typed `by`. a standing method has no quantity: `$t price by #method` lands as `$t → price` and, on that pair, `H($t, price) → #method`, typed `by`. a promise is `#reason → $[a k]`, typed `promises`, and its `due` hangs on that pair.

every sentence is the same two moves: a base link between the two things spoken of, and its type on the axon. nothing in sigma needs a third. the avatar never writes these links by hand. it says the sentence; the dialect expands it. the [[neural/specs/wire|wire]] is untouched.

every link of sigma carries an empty box: it stakes nothing and moves nothing. value moves only by an [act](custody.md).

## saying again, and taking back

- a sentence said again is a new record at a new moment. for a measurement that is the point: the series of a position's balances is its past.
- what is said of a position — its unlock, its method — is resolved like a name: the latest one holds.
- a strategy holds until it is taken back. taking back is the same link with the valence turned to −1; the first saying stays in the book.
- a statement that was wrong is not erased. it is negated the same way, and a right one is said.

## who may speak

a sentence of sigma is signed by a neuron the avatar controls. a [[soft3/specs/terms|prog]] installed on that neuron speaks with the same voice: the beat that measures is such a prog. what a prog may say unasked is the declaration of [[cy/specs/soul|soul]]; a sentence it may only propose waits in [[cy/specs/ward|ward]] until the avatar approves it.

## clauses

### SIGMA-DIA-1 · a sentence is one signal

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-DIA-1.1 | positive | an empty book | `@n:$atom balance $[100 atom] by #hand` | one signal; the position, the statement and its two types are in the book; no box moved |
| SIGMA-DIA-1.2 | negative | a sentence with a word in the place of the quantity | it is cast | nothing lands |

### SIGMA-DIA-2 · the latest saying holds

| case | kind | given | when | then |
|---|---|---|---|---|
| SIGMA-DIA-2.1 | positive | `@n:$atom unlocks #2027-03-25`, then `@n:$atom unlocks #2027-06-01` | the unlock is read | `2027-06-01`; both sayings are in the log |
| SIGMA-DIA-2.2 | positive | `@n:$atom serves #pow`, then the same with valence −1 | the strategies are read | none |

## open

- the grammar of `:` for a pair and of `^[…]` for a statement, with [[neural]]
- words of sigma promoted to sigils where they are spoken daily
- the dialect registered as a particle, so another avatar's book can be read by it
