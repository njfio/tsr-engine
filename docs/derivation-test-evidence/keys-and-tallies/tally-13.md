# Blind round 13: counts

Written by tally13.py from the 15 replies and the checker's printout. Plan: plan13.txt, sha256 15d9d0a76ed2f4cdd086a33fdf903a31221ae861ab5ced65ec1b54d0b98cec00.

## A. Statement by statement

| n | quantities, kind | N keeps:turns | R keeps:turns | T keeps:turns |
|---|---|---|---|---|
| 1 | mass and volume, direct | 1:4 | 5:0 | 5:0 |
| 2 | mass and density, direct | 1:4 | 5:0 | 5:0 |
| 3 | volume and velocity, inverse | 0:5 | 5:0 | 5:0 |
| 4 | density and energy of motion, inverse | 0:5 | 4:1 | 4:1 |
| 5 | density and momentum, direct | 1:4 | 5:0 | 5:0 |
| 6 | mass and momentum, direct | 1:4 | 5:0 | 5:0 |
| 7 | mass and velocity, inverse | 0:5 | 5:0 | 5:0 |
| 8 | distance apart and force, inverse | 4:1 | 0:5 | 0:5 |
| 9 | volume and acceleration, inverse | 0:5 | 3:2 open | 0:5 |
| 10 | density and acceleration, inverse | 0:5 | 3:2 open | 0:5 |
| 11 | volume and density, inverse | 3:2 open | 5:0 | 5:0 |
| 12 | momentum and energy of motion, direct | 4:1 | 5:0 | 5:0 |
| 13 | acceleration and force, direct | 4:1 | 5:0 | 5:0 |
| 14 | time and velocity, inverse | 4:1 | 5:0 | 5:0 |
| 15 | distance travelled and force, direct | 4:1 | 5:0 | 5:0 |
| 16 | time and velocity, direct | 5:0 | 5:0 | 5:0 |
| 17 | distance travelled and acceleration, direct | 5:0 | 5:0 | 5:0 |
| 18 | distance travelled and acceleration, inverse | 4:1 | 5:0 | 5:0 |
| 19 | acceleration and time, inverse | 4:1 | 5:0 | 5:0 |
| 20 | distance travelled and time, direct | 5:0 | 5:0 | 5:0 |
| 21 | time and force, inverse | 4:1 | 5:0 | 5:0 |
| 22 | mass and acceleration, inverse | 0:5 | 3:2 open | 0:5 |
| 23 | time and momentum, direct | 4:1 | 5:0 | 5:0 |
| 24 | time and energy of motion, direct | 4:1 | 5:0 | 5:0 |

| group | settled | keeps | turns | open | pairs agreeing | shuffled | shuffles at or above |
|---|---|---|---|---|---|---|---|
| N (no rule) | 23 | 13 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | [11] | 178 of 240 (74.2%) | 49.6% | 0 of 1000 |
| R (rule paragraph) | 21 | 20 | [8] | [9, 10, 22] | 218 of 240 (90.8%) | 81.8% | 0 of 1000 |
| T (three parts) | 24 | 20 | [8, 9, 10, 22] | [] | 236 of 240 (98.3%) | 71.2% | 0 of 1000 |

Settled answers against the plain patterns (settled statements that differ; in brackets, differ or open, out of 24):

| group | P1 keeps for everything | P2 turns for everything | P3 direct keeps, inverse turns | P4 mass turns, no mass keeps | P5 mass or separation turns |
|---|---|---|---|---|---|
| N (no rule) | 10 [11] | 13 [14] | 9 [10] | 5 [6] | 6 [7] |
| R (rule paragraph) | 1 [4] | 20 [23] | 8 [11] | 5 [8] | 4 [7] |
| T (three parts) | 4 [4] | 20 [20] | 8 [8] | 7 [7] | 6 [6] |

Group against group:

- R (rule paragraph) against N (no rule): same 12; opposite [1, 2, 3, 4, 5, 6, 7, 8]; settled only in the first [11]; settled only in the second [9, 10, 22]; open in both []; coin chance of the gains 0.9375, of the losses 0.3125.
- T (three parts) against N (no rule): same 15; opposite [1, 2, 3, 4, 5, 6, 7, 8]; settled only in the first [11]; settled only in the second []; open in both []; coin chance of the gains 0.5, of the losses 1.0.
- T (three parts) against R (rule paragraph): same 21; opposite []; settled only in the first [9, 10, 22]; settled only in the second []; open in both []; coin chance of the gains 0.125, of the losses 1.0.

Group T, first step beside verdict (all five readers, 120 answers):

| first step | keeps | turns |
|---|---|---|
| RESISTANCE | 0 | 21 |
| IDENTITY | 98 | 0 |
| ENERGY | 1 | 0 |
| NONE | 0 | 0 |

## B. The loops

Exact share of all markings that fit one sign per term: 512 of 16,777,216 with names as given, 1,024 of 16,777,216 with names split.
Cross-check: fit, fewest-to-change and chain triples were worked out again in tally13.py from the answer files; disagreements with the checker: none.

### Names as given

| file | turned | fits | fewest to change | shuffles: average, lowest to highest | below : equal : above shuffles | cheapest fixes | must change in every cheapest fix | chain triples of 8 | shuffles average | within 3 of |
|---|---|---|---|---|---|---|---|---|---|---|
| N-reader1 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 15, 22, 23, 24] | no | 6 | 5.103, 2 to 8 | 62 : 316 : 622 | 4 | [1, 10] | 2 of 8 | 4.016 | none |
| N-reader2 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 5.177, 2 to 8 | 992 : 8 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| N-reader3 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 5.177, 2 to 8 | 992 : 8 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| N-reader4 | [3, 4, 7, 8, 9, 10, 11, 14, 18, 19, 21, 22] | no | 5 | 5.213, 1 to 8 | 407 : 359 : 234 | 1 | [4, 11, 15, 16, 17] | 8 of 8 | 4.063 | P3 |
| N-reader5 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 5.177, 2 to 8 | 992 : 8 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| R-reader1 | [8] | no | 1 | 1.0, 1 to 1 | 0 : 1000 : 0 | 1 | [8] | 8 of 8 | 7.003 | P1 |
| R-reader2 | [4, 8, 9, 10, 22] | no | 5 | 4.407, 1 to 5 | 0 : 548 : 452 | 7 | [] | 8 of 8 | 4.588 | none |
| R-reader3 | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| R-reader4 | [8] | no | 1 | 1.0, 1 to 1 | 0 : 1000 : 0 | 1 | [8] | 8 of 8 | 7.003 | P1 |
| R-reader5 | [8] | no | 1 | 1.0, 1 to 1 | 0 : 1000 : 0 | 1 | [8] | 8 of 8 | 7.003 | P1 |
| T-reader1 | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| T-reader2 | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| T-reader3 | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| T-reader4 | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| T-reader5 | [4, 8, 9, 10, 22] | no | 5 | 4.407, 1 to 5 | 0 : 548 : 452 | 7 | [] | 8 of 8 | 4.588 | none |
| N-settled | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 4.808, 0 to 7 | 987 : 10 : 3 | 1 | [1, 2] | 4 of 8 | 3.968 | none |
| R-settled | [8] | no | 1 | 1.0, 1 to 1 | 0 : 1000 : 0 | 1 | [8] | 6 of 6 | 5.144 | none |
| T-settled | [8, 9, 10, 22] | no | 4 | 3.785, 1 to 4 | 0 : 813 : 187 | 3 | [] | 8 of 8 | 4.974 | none |
| P1 | [] | yes | 0 | 0.0, 0 to 0 | 0 : 1000 : 0 | 1 | [] | 8 of 8 | 8.0 | P1 |
| P2 | [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24] | no | 6 | 6.0, 6 to 6 | 0 : 1000 : 0 | 3 | [13, 20] | 0 of 8 | 0.0 | P2 |
| P3 | [3, 4, 7, 8, 9, 10, 11, 14, 18, 19, 21, 22] | no | 5 | 5.213, 1 to 8 | 407 : 359 : 234 | 1 | [4, 11, 15, 16, 17] | 8 of 8 | 4.063 | P3 |
| P4 | [1, 2, 6, 7, 22] | yes | 0 | 4.427, 2 to 5 | 1000 : 0 : 0 | 1 | [] | 8 of 8 | 4.537 | P4, P5 |
| P5 | [1, 2, 6, 7, 8, 22] | no | 1 | 4.772, 1 to 6 | 999 : 1 : 0 | 1 | [8] | 8 of 8 | 4.288 | P4, P5 |

Files that fit, and the two sides:

- P1: (nothing) on one side, the other 10 quantities on the other.
- P4: ['mass'] on one side, the other 9 quantities on the other.

Fewest-to-change, group against group (all 252 ways of dealing the ten readers into two fives):

- R vs N: [1, 5, 4, 1, 1] mean 2.4 against [6, 2, 2, 5, 2] mean 3.4; 130 of 252 deals give a difference at least as large; not clear.
- T vs N: [4, 4, 4, 4, 5] mean 4.2 against [6, 2, 2, 5, 2] mean 3.4; 138 of 252 deals give a difference at least as large; not clear.
- T vs R: [4, 4, 4, 4, 5] mean 4.2 against [1, 5, 4, 1, 1] mean 2.4; 40 of 252 deals give a difference at least as large; not clear.

### Names split by sense

| file | turned | fits | fewest to change | shuffles: average, lowest to highest | below : equal : above shuffles | cheapest fixes | must change in every cheapest fix | chain triples of 8 | shuffles average | within 3 of |
|---|---|---|---|---|---|---|---|---|---|---|
| N-reader1 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 15, 22, 23, 24] | no | 5 | 4.751, 2 to 7 | 222 : 402 : 376 | 2 | [1, 10, 21] | 2 of 8 | 4.016 | none |
| N-reader2 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 4.8, 2 to 7 | 984 : 16 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| N-reader3 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 4.8, 2 to 7 | 984 : 16 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| N-reader4 | [3, 4, 7, 8, 9, 10, 11, 14, 18, 19, 21, 22] | no | 5 | 4.808, 1 to 7 | 259 : 371 : 370 | 2 | [4, 11, 16] | 8 of 8 | 4.063 | P3 |
| N-reader5 | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 4.8, 2 to 7 | 984 : 16 : 0 | 1 | [1, 2] | 4 of 8 | 3.957 | none |
| R-reader1 | [8] | yes | 0 | 0.956, 0 to 1 | 956 : 44 : 0 | 1 | [] | 8 of 8 | 7.003 | P1 |
| R-reader2 | [4, 8, 9, 10, 22] | no | 4 | 4.129, 1 to 5 | 348 : 460 : 192 | 6 | [] | 8 of 8 | 4.588 | none |
| R-reader3 | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| R-reader4 | [8] | yes | 0 | 0.956, 0 to 1 | 956 : 44 : 0 | 1 | [] | 8 of 8 | 7.003 | P1 |
| R-reader5 | [8] | yes | 0 | 0.956, 0 to 1 | 956 : 44 : 0 | 1 | [] | 8 of 8 | 7.003 | P1 |
| T-reader1 | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| T-reader2 | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| T-reader3 | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| T-reader4 | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| T-reader5 | [4, 8, 9, 10, 22] | no | 4 | 4.129, 1 to 5 | 348 : 460 : 192 | 6 | [] | 8 of 8 | 4.588 | none |
| N-settled | [1, 2, 3, 4, 5, 6, 7, 9, 10, 22] | no | 2 | 4.415, 0 to 7 | 971 : 25 : 4 | 1 | [1, 2] | 4 of 8 | 3.968 | none |
| R-settled | [8] | yes | 0 | 0.955, 0 to 1 | 955 : 45 : 0 | 1 | [] | 6 of 6 | 5.144 | none |
| T-settled | [8, 9, 10, 22] | no | 3 | 3.569, 1 to 4 | 617 : 340 : 43 | 2 | [] | 8 of 8 | 4.974 | none |
| P1 | [] | yes | 0 | 0.0, 0 to 0 | 0 : 1000 : 0 | 1 | [] | 8 of 8 | 8.0 | P1 |
| P2 | [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24] | no | 6 | 6.0, 6 to 6 | 0 : 1000 : 0 | 3 | [13, 20] | 0 of 8 | 0.0 | P2 |
| P3 | [3, 4, 7, 8, 9, 10, 11, 14, 18, 19, 21, 22] | no | 5 | 4.808, 1 to 7 | 259 : 371 : 370 | 2 | [4, 11, 16] | 8 of 8 | 4.063 | P3 |
| P4 | [1, 2, 6, 7, 22] | yes | 0 | 4.161, 1 to 5 | 1000 : 0 : 0 | 1 | [] | 8 of 8 | 4.537 | P4, P5 |
| P5 | [1, 2, 6, 7, 8, 22] | yes | 0 | 4.457, 1 to 6 | 1000 : 0 : 0 | 1 | [] | 8 of 8 | 4.288 | P4, P5 |

Files that fit, and the two sides:

- R-reader1: ['distance:separation'] on one side, the other 10 quantities on the other.
- R-reader4: ['distance:separation'] on one side, the other 10 quantities on the other.
- R-reader5: ['distance:separation'] on one side, the other 10 quantities on the other.
- R-settled: ['distance:separation'] on one side, the other 10 quantities on the other.
- P1: (nothing) on one side, the other 11 quantities on the other.
- P4: ['mass'] on one side, the other 10 quantities on the other.
- P5: ['distance:separation', 'mass'] on one side, the other 9 quantities on the other.

Fewest-to-change, group against group (all 252 ways of dealing the ten readers into two fives):

- R vs N: [0, 4, 3, 0, 0] mean 1.4 against [5, 2, 2, 5, 2] mean 3.2; 56 of 252 deals give a difference at least as large; not clear.
- T vs N: [3, 3, 3, 3, 4] mean 3.2 against [5, 2, 2, 5, 2] mean 3.2; 252 of 252 deals give a difference at least as large; not clear.
- T vs R: [3, 3, 3, 3, 4] mean 3.2 against [0, 4, 3, 0, 0] mean 1.4; 40 of 252 deals give a difference at least as large; not clear.

### Pairs of statements joining the same two quantities

| file | 17 and 18 | 8 and 15 | 14 and 16 |
|---|---|---|---|
| N-reader1 | same | different | same |
| N-reader2 | same | same | same |
| N-reader3 | same | same | same |
| N-reader4 | different | different | different |
| N-reader5 | same | same | same |
| R-reader1 | same | different | same |
| R-reader2 | same | different | same |
| R-reader3 | same | different | same |
| R-reader4 | same | different | same |
| R-reader5 | same | different | same |
| T-reader1 | same | different | same |
| T-reader2 | same | different | same |
| T-reader3 | same | different | same |
| T-reader4 | same | different | same |
| T-reader5 | same | different | same |
| N-settled | same | same | same |
| R-settled | same | different | same |
| T-settled | same | different | same |
| P1 | same | same | same |
| P2 | same | same | same |
| P3 | different | different | different |
| P4 | same | same | same |
| P5 | same | different | same |

### Chain triples that do not compose as built

- N-reader1: 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns); 23 + 12 -> 24 (turns, turns, turns); 19 + 13 -> 21 (keeps, turns, keeps)
- N-reader2: 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns)
- N-reader3: 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns)
- N-reader5: 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns)
- N-settled: 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns)
- P2: 18 + 19 -> 20 (turns, turns, turns); 1 + 7 -> 3 (turns, turns, turns); 1 + 22 -> 9 (turns, turns, turns); 2 + 22 -> 10 (turns, turns, turns); 2 + 6 -> 5 (turns, turns, turns); 23 + 12 -> 24 (turns, turns, turns); 17 + 13 -> 15 (turns, turns, turns); 19 + 13 -> 21 (turns, turns, turns)
