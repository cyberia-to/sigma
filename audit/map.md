---
title: sigma — the map of the build
tags: sigma, audit
crystal-type: report
crystal-domain: cyber
date: 2026-12-25
---
# the map of the build

what the first build meets of the contract in `specs/`, clause by clause. the build is the Rust service and board of branch `app` (pull request 1), standing on the [files](../specs/files.md) and on no book yet. read on 2026-12-25 from its tests and checks; a line changes when a check does.

words: met — a named check holds it · part — the behaviour is there, the clause is wider · none — not built.

## where the build stands

the build is the ground outside the book, kept in files. it measures, holds positions with their unlock and strategies, keeps movements from the day it began, and draws the board. it speaks no sentence into a book, knows no entry, shows no tier, and acts on nothing.

| part of the app | state |
|---|---|
| words and sentences | none: the files stand for them, line by line |
| readings | the sum, the cuts, the flow of a window, history as kept points |
| progs | the beat: prices and balances, inside the service |
| acts | none |
| faces | the page, the terminal, the module `Sigma.mount` |

## clause by clause

| clause | state | held by |
|---|---|---|
| SIGMA-DIA-1, DIA-2 | none | — |
| SIGMA-MEAS-1 a number carries its tier | none | a price shows its age; no tier is kept |
| SIGMA-MEAS-2.1 a statement is never edited | part | `movements.csv` keeps each step; the balance before is overwritten |
| SIGMA-MEAS-2.2 a failed method keeps the last known | met | the readers' tests (`a_list_cut_short_is_refused`, `an_answer_that_is_no_list_of_points_is_refused`); the board lists the error |
| SIGMA-MEAS-3 a neuron goes only to its own network | part | `a_wallet_key_never_goes_to_an_explorer`, `the_token_decides_before_the_shape_of_the_address`; no check lists the requests of a beat |
| SIGMA-METH-1 the standing method | part | the method is fixed in code per token; it is not said |
| SIGMA-METH-2 a token without a price is counted | met | `check_web.py` "state has every row" |
| SIGMA-POS-1.1 a position is its pair | part | a row is a line of the file; two lines may hold one pair |
| SIGMA-POS-1.2 replacing a secret keeps the position | met | `source` is a column of the row |
| SIGMA-POS-2.1 the amount is the last balance | met | `check_web.py` "amount" |
| SIGMA-POS-2.2 a balance of nothing ends the position | part | the row is deleted; its past stays in history and movements |
| SIGMA-POS-3 a debt lowers the sum | none | no check |
| SIGMA-UNL-1 the horizon is read off the day | met | `an_unlock_is_a_day_and_its_horizon_is_read_off_it`; `check_web.py` "a day of unlock is kept…" |
| SIGMA-UNL-2 a word that is no day is refused | met | `check_web.py` "a day that is no day is refused" |
| SIGMA-STR-1 a position stands whole under each strategy | met | `a_row_stands_under_each_of_its_strategies` |
| SIGMA-STR-2 a strategy is its sayings | met | `check_web.py` "the row stands under each of its strategies" |
| SIGMA-MOV-1 the movements add up | part | `check_web.py` "every change of an amount is a movement"; only from the first day of the file |
| SIGMA-MOV-2 a window nets each position | met | `a_window_nets_each_position_and_sorts_the_sides` |
| SIGMA-MOV-3 a price moves nothing | met | movements are written on a change of amount only |
| SIGMA-ENT-1 … ENT-4 | none | — |
| SIGMA-PRO-1 a promise enters no sum | met | `promised_flows_count_inside_the_window` |
| SIGMA-PRO-2 kept and overdue | none | — |
| SIGMA-VAL-1 the sum, in any numeraire | part | `check_web.py` unit checks for usd, eth, btc; cx is not read |
| SIGMA-VAL-2 the market is the remainder | none | — |
| SIGMA-VAL-3.1 the past is a reading | none | history is kept points, written at each beat |
| SIGMA-VAL-3.2 an ended position keeps its past | met | `the_history_of_some_positions_is_the_sum_of_their_parts`; `check_web.py` "a filter has its own history" |
| SIGMA-VAL-4 the tier of a reading | none | — |
| SIGMA-CUS-1 sigma holds no secret | part | the files hold names of secrets only; no check reads every byte |
| SIGMA-CUS-2.1 the sum by secret | met | `check_web.py` "the keys answer", "the shares of the keys make the whole" |
| SIGMA-CUS-2.2 the sum at risk | none | no join with vault |
| SIGMA-CUS-3 an act is caused at birth | none | — |
| SIGMA-BRD-1.1, 1.2 the sum is the centre | met | `check_page.js` centre and places |
| SIGMA-BRD-1.3 widths | met | `check_fit.py`, seven widths |
| SIGMA-BRD-2 every name is a set | met | `check_page.js` clicks; `check_web.py` filters and their history |
| SIGMA-BRD-3 the board never waits | part | the service answers from what it last knew; no check with a dead network |
| SIGMA-FIL-1.1 the files survive the service | met | `a_movement_survives_the_file`, `the_file_grows_by_a_line_and_reads_in_order` |
| SIGMA-FIL-1.2 the file of before opens | met | `the_old_file_is_read_by_its_headings` |
| SIGMA-FIL-2 every change of an amount is kept | met | `check_web.py` "every change of an amount is a movement: added, typed, deleted" |
| SIGMA-FIL-3 the files say exactly the sentences | none | no book to speak into |

## the order of what is not built

1. the sentences into the book of [[cy]], and the import of SIGMA-FIL-3: from then on every `part` above that says "overwritten" or "kept points" closes by itself.
2. the tier of a number.
3. entries: `causes`, by hand first.
4. the market as the remainder.
5. the join with vault: the sum at risk.
6. acts.
