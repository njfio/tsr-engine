# Round 13 result: 24 chain-built statements, 15 readers, no answer key

**First line, as the plan fixed in advance requires:** the rule-paragraph group's settled answers are "keeps for everything" on every settled statement except one (gravitation, statement 8). Counting its three open statements as well, it is four away. So on this set the counts alone cannot tell the rule paragraph from the plain pattern "keeps for everything". The three-parts group is four statements from that pattern, one more than the line of three fixed in advance.

Nothing here shows any answer is right. There is no key. The five readers in a group are five runs of one model and are close to copies of each other. No forecast was recorded and none is given.

The plan was written and fingerprinted before any reader saw a sheet (`plan13.txt`, sha256 `15d9d0a7…`). The counting was done by program (`tally13.py`) and checked a second way against the checker's own printout: no disagreements.

## 1. What the readers answered

Three groups of five fresh readers. N had no rule. R had the rule paragraph from Book 1 p. 20. T had the rule paragraph plus the six passages on the three parts. "Settled" means at least 4 of 5 gave the same answer.

| Statements | N: no rule | R: rule paragraph | T: rule + three parts |
|---|---|---|---|
| 1 to 7: seven relationships among mass, density, volume, velocity, momentum, energy of motion | turns, all seven | keeps, all seven | keeps, all seven |
| 8: gravitation, force against distance apart | keeps (4 to 1) | turns (5 to 0) | turns (5 to 0) |
| 9, 10, 22: volume, density, mass against acceleration at the same force | turns (5 to 0 each) | open (3 keeps, 2 turns each) | turns (5 to 0 each) |
| 11: volume against density | open (3 to 2) | keeps (5 to 0) | keeps (5 to 0) |
| 12 to 21, 23, 24: twelve relationships of motion | keeps, all twelve | keeps, all twelve | keeps, all twelve |

| | N | R | T |
|---|---|---|---|
| Statements settled, of 24 | 23 | 21 | 24 |
| Settled as keeps / turns | 13 / 10 | 20 / 1 | 20 / 4 |
| Pairs of readers agreeing, of 240 | 178 (74.2%) | 218 (90.8%) | 236 (98.3%) |
| Same figure with each reader's answers shuffled | 49.6% | 81.8% | 71.2% |
| Shuffles out of 1,000 reaching the real figure | 0 | 0 | 0 |

The full statement-by-statement table is in `tally-13.md`.

**Against the five plain patterns** (settled statements that differ; in brackets, differ or open):

| Pattern | N | R | T |
|---|---|---|---|
| keeps for everything | 10 [11] | 1 [4] | 4 [4] |
| turns for everything | 13 [14] | 20 [23] | 20 [20] |
| direct keeps, inverse turns | 9 [10] | 8 [11] | 8 [8] |
| mass turns, no mass keeps | 5 [6] | 5 [8] | 7 [7] |
| mass or separation turns | 6 [7] | 4 [7] | 6 [6] |

**Group against group:**

- R against N: same on 12; opposite on 8 (statements 1 to 8); settled only with the rule: 11; settled only without it: 9, 10, 22. One gain and three losses; neither is clear by coin.
- T against N: same on 15; opposite on 8 (statements 1 to 8); settled only with the three parts: 11.
- T against R: same on 21; opposite on none; settled only with the three parts: 9, 10, 22. Three gains, no losses; by coin 0.125, not clear.

**Group T's first step beside its verdict** (120 answers): RESISTANCE 21, all turns. IDENTITY 98, all keeps. ENERGY 1, keeps. NONE 0.

## 2. The loops and the chains

Each reader's answers were run through the category model in the checker (`tsr-canon chain --answers`).

**Where two statements chain into a third (8 places).** The law: turns then turns composes to keeps, keeps then turns composes to turns.

| | Chain places that compose, of 8 |
|---|---|
| N readers 1 to 5 | 2, 4, 4, 8, 4 |
| R readers 1 to 5 | 8, 8, 8, 8, 8 |
| T readers 1 to 5 | 8, 8, 8, 8, 8 |
| Plain patterns: keeps everything / direct-inverse / mass turns / mass or separation turns | 8 / 8 / 8 / 8, by construction |
| Shuffles of a T reader's own answers | average 4.97 (lowest 1, highest 8) |
| Shuffles of R reader 1, 4 or 5 | average 7.0 |
| All ways of placing four turns among 24 statements | 146 of 10,626 compose all eight (1.37%) |

Because "keeps for everything" also composes at all eight, only two of the eight places carry weight for the rule readers: mass-volume with mass-acceleration into volume-acceleration, and mass-density with mass-acceleration into density-acceleration. There, every reader who turned mass-acceleration also turned the other two (all five T readers, R readers 2 and 3), and every reader who kept it kept the other two (R readers 1, 4, 5).

**One side per quantity (the model's stricter law).** A statement between two quantities turns exactly when they sit on different sides, which makes every loop of statements hold an even number of turns. Of all possible markings, 512 of 16,777,216 fit with names as given, and 1,024 of 16,777,216 with distance and energy split by sense.

| | Fits, names as given | Fewest answers to change, names as given | Fewest, names split by sense |
|---|---|---|---|
| N readers 1 to 5 | none | 6, 2, 2, 5, 2 | 5, 2, 2, 5, 2 |
| R readers 1 to 5 | none | 1, 5, 4, 1, 1 | 0, 4, 3, 0, 0 |
| T readers 1 to 5 | none | 4, 4, 4, 4, 5 | 3, 3, 3, 3, 4 |
| N settled answers | no | 2 | |
| R settled answers | no | 1 | 0 |
| T settled answers | no | 4 | 3 |
| keeps everything / mass turns | fit by construction | 0 / 0 | 0 / 0 |
| mass or separation turns | no | 1 | 0 |

- R readers 1, 4 and 5 turned only gravitation. With "distance apart" and "distance travelled" split they fit, but they are within three statements of "keeps for everything", so by the plan they say no more than that pattern.
- Means of the five readers, names as given: R 2.4 against N 3.4 (130 of 252 deals give as large a difference: not clear). T 4.2 against N 3.4 (138 of 252: not clear). T 4.2 against R 2.4 (40 of 252: not clear). Names split: R 1.4 against N 3.2 (56 of 252: not clear). T 3.2 against N 3.2. T 3.2 against R 1.4 (40 of 252: not clear).
- A T reader's fewest-to-change of 4 sits at the top of what shuffles of that reader's own answers give (average 3.8, range 1 to 4).
- The three pairs of quantities joined by two statements: 17 and 18 the same for every reader but one N reader; 14 and 16 the same for every reader but the same one; 8 and 15 different for all ten rule readers.

## 3. What each fixed outcome comes to

1. **"Same with or without the rule": does not apply.** The rule groups and the no-rule group settle on opposite answers for statements 1 to 8.
2. **"The printed rule changes what a stranger answers and strangers apply it alike": applies to statements 1 to 8 and 11, and no others,** subject to the first line above for group R. Readers' own words:
   - No rule, on mass-volume: "Mass varies with volume here; I guessed that relationships whose varying quantity is mass reverse under reflection." On gravitation: "Masses are fixed and only distance varies, so I guessed the shape is kept."
   - Rule paragraph, on mass-volume: "Mass is density times volume, a definition." On gravitation: "Gravitation is a law, not an identity. Its dependence on separation, the distance resistance makes, flips under reflection."
3. **"Answers hang together around every loop, as if each quantity had one side": does not apply.** No rule reader's file fits with names as given, and the fewest-to-change is not clearly lower than the no-rule group's in any comparison.
4. **"With the rule as printed, strangers' answers do not hang together around the loops as the model is built": applies.** The statements that would have to change:
   - **8 (gravitation)**, only with names as given. Readers turned it and kept statement 15, which the blind file puts between the same two names, "distance" and "force". With "distance apart" and "distance travelled" split, this misfit goes away. It is an effect of naming.
   - **9, 10 and 22 (acceleration against volume, density, mass at the same force).** Readers who turned these kept the other relationships with mass in them (mass-volume, mass-density, mass-momentum, mass-velocity) as definitions. In the model as built that puts mass on two sides. Readers' own words on 22:
     - R reader 1: "a=F/m comes from F=ma, a definition. The rule names it as having nothing to turn around."
     - R reader 2: "More mass means harder to accelerate, which is resistance. Flipped, more Movement means easier to accelerate."
     - R reader 5: "F=ma is named in the rule as an identity, though larger mass giving smaller acceleration looks like resistance."
     - T reader 1: "Larger mass means less acceleration, which is resistance, so the rule says it turns around."
     - T reader 2: "More mass means less acceleration, the resistance pattern. The rule also names F=ma as an identity."
   - As fixed in the plan: the count cannot tell whether the rule's words pull two ways there or the model as built is not what the rule says.
5. **Three parts against the rule paragraph:** the three-parts group settled 9, 10 and 22 as turns where the rule-paragraph group split 3 to 2. Three gains, no losses, not clear by coin.

## 4. My reading (mine, not a count)

- **The model's stricter law asks for more than the printed rule says.** Book 1 p. 20 sorts relationships: "keep each relationship, and flip the condition", and a definition keeps its shape "even with mass in it". It does not put each quantity on one side. "One side per quantity" was the model-builder's addition. It also treats every path of statements as if it composed, though statements with different things held fixed compose only at the eight chain places. At those eight places every rule reader's answers did compose.
- **One spot where strangers read the rule paragraph two ways: "at the same force, more mass means less acceleration".** The paragraph names "force is mass times acceleration" as a definition that keeps its shape. It also says a relationship that depends on resistance turns around, "or it gets easier instead of harder". Three of five readers with the paragraph alone took the first; two took the second; with the three-parts passages added, all five took the second. Book 1 prints the reflection with its shape kept: "Force is mass times acceleration. Reflect it and you get Frequency, which is Movement times Appreciation." (p. 23; also pp. 132, 171). Book 1 also prints mass as "a thing's resistance to a change in its motion, its inertia" (p. 16).
- I have not rescored this round with a looser law after seeing where the stricter one missed. If the model is changed to sort relationships as the rule does, that is fixed in writing first and run on statements no reader has seen.

## 5. What this round cannot show

- That any answer is right.
- That five readers agreeing means five independent minds agreeing.
- Anything beyond 24 statements of school mechanics. Nothing here reaches quantum mechanics, gravity's shape, or the middle column.
- The count of odd loops depends on the checker's choice of tree; whether a file fits and the fewest answers to change do not.

## 6. Files

All in `docs/derivation-test-evidence/keys-and-tallies/`:

| File | sha256 |
|---|---|
| `plan13.txt` (frozen before the run) | `15d9d0a76ed2f4cdd086a33fdf903a31221ae861ab5ced65ec1b54d0b98cec00` |
| `raw-13.md` (every reader's reply, word for word) | `b5d46994c815b69907122365e1e974ffd3bfe4e4f55108ec054f2219bd655262` |
| `tally-13.md` | `234b0914c82f7a870f09475c48eed38eb86be85fbfa343510a93fe415e1f422b` |
| `tally-13.json` | `68cd273c9dc22c7877863fc445bbd3ff253b4a90d2622018c3bc630b6769f4d3` |
| `checker-13.txt` (the checker's printout on 23 answer files) | `760382502250069b531cc664834d85842673a22235a3092c4bb4db2016e045a8` |
| `tally13.py` | `18f3f695ac3c4f4949096f82bb6565da89ab2768e49d08140979463ccdd795f1` |

Reader sheets: `docs/derivation-test-evidence/sheets/blind13n`, `blind13r`, `blind13t`.
Checker: `crates/tsr-canon`, branch `canon-regression-checker-verdict`, commit `0ce4848`, local only, not pushed.
