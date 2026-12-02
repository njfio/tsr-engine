# Round 14 result: 34 fresh statements, the model sorting relationships, 15 readers, no answer key

## The result in short

1. **The rule paragraph did work on this set.** With it, strangers settled 32 of the 34 statements, and 34 of 34 with the three-parts passages added. Without it they settled 13. Pairs of readers agreed 94.1% and 98.8% of the time with the rule, 62.9% without it, and about 51% when each reader's own answers were shuffled.
2. **Rule readers sorted by kind of relationship.** They kept all fifteen readings of the five definitions and turned all twelve readings of the four gravitation laws. They kept "more mass, more rest energy" 5 to 0 in both rule groups, which is what Book 1 prints. Without the rule that statement split 2 keeps to 3 turns.
3. **At the one place where the corrected model and the rule read one statement at a time could differ, every rule reader went the other way from the model.** On the four statements that set a mass against a separation the model says keeps. All ten rule readers said turns, on all four. That clause of the model is mine, Book 1 does not print it, and no reader's answers support it.
4. **What the rule readers gave on gravitation cannot all hold together.** Every rule reader turned all three readings of each of the four gravitation relations. On the statements that follow from two turned readings, they turned the conclusion in 9 of 15 cases with the rule paragraph and 14 of 15 with the three parts. The count cannot tell whether the readers misapplied the paragraph or the paragraph is silent there.
5. **The three-parts passages added nothing clear to the rule paragraph on this set.** The two rule groups settled the same way on 32 statements and opposite on none.

Nothing here shows that any answer is right. There is no answer key. The five readers in a group are five runs of one model and are close to copies of each other. No forecast was recorded and none is given.

The plan was written and fingerprinted before any reader saw a sheet (`plan14.txt`, sha256 `de084f8a…`). The model's law was frozen before any statement existed (`law14.txt`, sha256 `b182f4e2…`). The plan's second fixed outcome does not apply, so no first line is forced. The counting was done by program (`tally14.py`) and worked out a second way against the checker's own printout: no disagreements. Nothing was rescored after the readers ran.

## 1. What the readers answered

Three groups of five fresh readers. N had no rule. R had the rule paragraph from Book 1 p. 20. T had the rule paragraph plus the six passages on the three parts. "Settled" means at least 4 of 5 gave the same answer.

| Statements | N: no rule | R: rule paragraph | T: rule + three parts |
|---|---|---|---|
| 1 to 15: fifteen readings of five definitions (force, energy of motion, density, steady speed, work) | keeps 6, turns 2 (statements 2 and 6), open 7 | keeps, all fifteen (statement 2 at 4 to 1, the rest 5 to 0) | keeps, all fifteen (5 to 0 each) |
| 16 to 27: twelve readings of four gravitation laws | 19 keeps, 20 turns, ten open | turns, all twelve (5 to 0 each) | turns, all twelve (5 to 0 each) |
| 28: more mass, more rest energy | open (2 keeps, 3 turns) | keeps (5 to 0) | keeps (5 to 0) |
| 29, 30, 31: three statements that follow from two gravitation readings | 29 open, 30 keeps, 31 open | 29 open (2 keeps, 3 turns), 30 open (3 keeps, 2 turns), 31 turns (4 to 1) | turns, all three (5 to 0, 4 to 1, 5 to 0) |
| 32, 33, 34: three statements that follow from two definition readings | 32 keeps, 33 open, 34 keeps | keeps, all three (5 to 0 each) | keeps, all three (5 to 0 each) |

| | N | R | T |
|---|---|---|---|
| Statements settled, of 34 | 13 | 32 | 34 |
| Settled as keeps / turns | 10 / 3 | 19 / 13 | 19 / 15 |
| Pairs of readers agreeing, of 340 | 214 (62.9%) | 320 (94.1%) | 336 (98.8%) |
| Same figure with each reader's answers shuffled | 51.4% | 51.5% | 50.9% |
| Shuffles out of 1,000 reaching the real figure | 0 | 0 | 0 |
| Answers the reader marked SURE, of 170 | 0 | 146 | 138 |

The full statement-by-statement table is in `tally-14.md`.

**Against the five fixed patterns** (settled statements that differ from the pattern):

| Pattern | N (13 settled, 21 open) | R (32 settled, 2 open) | T (34 settled) |
|---|---|---|---|
| keeps for everything | 3 | 13 | 15 |
| turns for everything | 10 | 19 | 19 |
| direct keeps and inverse turns | 0 | 13 | 14 |
| the rule read on each statement alone | 3 | 2 (statements 28, 31) | 4 (28, 29, 30, 31) |
| the model's own sort | 3 | 5 (18, 21, 24, 27, 31) | 7 (18, 21, 24, 27, 29, 30, 31) |

- The no-rule group's 13 settled answers are exactly the plain guess "direct keeps and inverse turns".
- Both rule groups sit closer to "the rule read on each statement alone" than to the model's own sort. The four statements where those two differ are the pull statements, and the rule groups went against the model on all four.
- The rule groups differ from "the rule read on each statement alone" at 28 because the blind marker called rest energy and mass a law of nature, and the readers called it an identity.

**Group against group:**

- R against N: same on 9; opposite on 3 (statements 2, 6, 19); settled only with the rule: 20; settled only without it: 1 (statement 30); open in both: 1 (statement 29). Twenty gains against one loss: by coin about 1 in 95,325, clear.
- T against N: same on 9; opposite on 4 (statements 2, 6, 19, 30); settled only with the three parts: 21; settled only without: none. By coin 1 in 2,097,152, clear.
- T against R: same on 32; opposite on none; the three-parts group settled 29 and 30 as turns where the rule-paragraph group was open. Two gains, no losses: by coin 0.25, not clear.

**Group T's first step beside its verdict** (170 answers): RESISTANCE 74, all turns. IDENTITY 94, all keeps. ENERGY 2, both keeps, both on statement 28. NONE 0.

**Statement 28, more mass, more rest energy.** Book 1 prints that E = mc² keeps its shape (pp. 117, 169). The model claims no sort on it, as the plan fixed before the run.

| | keeps | turns |
|---|---|---|
| N | 2 | 3 |
| R | 5 | 0 |
| T | 5 | 0 |

- R reader 4: "E=mc² is an identity, two names for one thing, so it keeps its shape."
- R reader 5: "E = mc² reads as two names for one thing, but more mass also means more energy."
- T reader 4: "E = mc² is a definition-level relation, and the table pairs it with C² × M = E."
- T reader 5, first step ENERGY: "E=mc² is the one-energy equivalence, though more mass giving more energy could read as resistance."
- N reader 1: "Mass is the varying quantity, so I guessed the relationship turns around."

## 2. The three laws, through the checker

Each reader's answers were run through the checker (`tsr-canon chain --answers`), one file per reader and one per group's settled answers, 18 files in one run.

Of all the ways to answer 34 statements, 1 in 64 satisfy Law 1, 1 in 512 satisfy Law 2, and 1 in 32,768 satisfy both.

**Law 3, the model's sort** (33 statements; 28 has none).

| | Matches, of 33 | Same figure, that reader's answers shuffled (average) | Pull statements kept, of 4 |
|---|---|---|---|
| N readers 1 to 5 | 18, 22, 18, 22, 18 | 17.0, 19.5, 17.0, 19.5, 17.0 | 0, 4, 0, 4, 0 |
| R readers 1 to 5 | 27, 27, 26, 26, 29 | 18.0, 18.0, 17.5, 17.5, 19.0 | 0, 0, 0, 0, 0 |
| T readers 1 to 5 | 26, 26, 26, 26, 27 | 17.5, 17.5, 17.5, 17.5, 18.0 | 0, 0, 0, 0, 0 |
| Fixed patterns: keeps everything / turns everything / direct-inverse / rule read alone / model | 25 / 8 / 22 / 29 / 33 | | 4 / 0 / 4 / 0 / 4 |

- For every rule reader, none of 1,000 shuffles of that reader's own answers reached the real figure.
- Group means: R 27.0 against N 19.6 (2 of 252 deals give a difference as large: clear). T 26.2 against N 19.6 (2 of 252: clear). T 26.2 against R 27.0 (102 of 252: not clear).
- A reader who kept everything would score 25, and the pattern "the rule read on each statement alone" scores 29. So the rule readers' 26 to 29 shows the paragraph moving them toward the model's sort, and no further than reading the paragraph one statement at a time already goes.
- The rule readers' misses are the four pull statements and the chain conclusions they turned, plus statement 2 for one reader.
- Pull statements kept: R and T, none. The two no-rule readers who kept all four did so by the guess that direct relations keep. Group means on this figure are not clear (112 of 252 deals).

**Law 2, triangles** (none or two sides of a triangle turned).

| | Triangles that pass, of 9 | Shuffles average | Law triangles with exactly two sides turned, of 4 |
|---|---|---|---|
| N readers 1 to 5 | 9, 0, 9, 0, 9 | 4.5 to 4.6 | 4, 0, 4, 0, 4 |
| R readers 1 to 5 | 5, 4, 5, 5, 5 | 4.4 to 4.5 | 0, 0, 0, 0, 0 |
| T readers 1 to 5 | 5, 5, 5, 5, 5 | 4.4 | 0, 0, 0, 0, 0 |
| Fixed patterns: keeps everything / turns everything / direct-inverse / rule read alone / model | 9 / 0 / 0 / 5 / 9 | | |

- For the rule readers, the triangles that pass are the definition triangles kept on all three sides. The plan, before the run: "A triangle a reader keeps on all three sides passes Law 2 and says nothing."
- All four law triangles had three sides turned for every rule reader. None passes.
- Three no-rule readers passed 9 of 9 by one guess, turning every statement where a mass is the thing varied. The other two passed 0 of 9 by another guess, turning the one inverse statement in each triangle. So passing Law 2 is not by itself a sign of the rule.
- No reader in any group gave the model's pattern on a law triangle, the pull kept and the other two sides turned: 0 of 20 in N, in R and in T.
- Group means: triangles passing R 4.8, T 5.0, N 5.4; no difference is clear (252 of 252 deals). Law triangles with exactly two sides turned: R 0.0 and T 0.0 against N 2.4 (42 of 252: not clear).

**Law 1, chains** (the statement that follows from two others turns exactly when one of the two turns).

| | Chains that hold, of 6 | Shuffles average | Chains with both premises turned | Conclusion kept : turned |
|---|---|---|---|---|
| N readers 1 to 5 | 5, 6, 5, 6, 5 | about 3 | 2, 0, 2, 0, 2 | 3 : 3 in all |
| R readers 1 to 5 | 4, 5, 3, 3, 6 | about 3 | 3 each | 6 : 9 in all |
| T readers 1 to 5 | 3, 3, 3, 3, 4 | about 3 | 3 each | 1 : 14 in all |
| Fixed patterns: keeps everything / turns everything / direct-inverse / rule read alone / model | 6 / 0 / 6 / 6 / 6 | | | |

- The three chains built from definitions held for every rule reader: both premises kept, conclusion kept.
- Every rule reader turned both premises of the three gravitation chains. Reader by reader, conclusions kept of three: R 1, 2, 0, 0, 3; T 0, 0, 0, 0, 1.
- Two of the five rule-paragraph readers and four of the five three-parts readers held 3 of 6, which is what a shuffle of their own answers gives on average.

**One side for each quantity** is not a law of this model and enters no outcome. For the record, as the plan requires: no reader's file fits it; only the no-rule group's 13 settled answers do.

## 3. What each fixed outcome comes to

1. **Same with or without the rule: does not apply.** The rule-paragraph group and the no-rule group settled the same way on 9 of 34 statements. The line needed 31 or more.
2. **Cannot tell the rule from a plain pattern: does not apply.** The rule-paragraph group differs from keeps for everything on 13 settled statements, from turns for everything on 19, and from direct keeps and inverse turns on 13. The three-parts group differs on 15, 19 and 14.
3. **The pull statements.**
   - Rule paragraph, outcome b in 4 of 4 law triangles. Three parts, outcome b in 4 of 4. The sentence fixed in advance: "Read one statement at a time, the rule paragraph leads strangers to three turned readings of one relation, which cannot all hold together. The count cannot tell whether the readers misapplied the paragraph or the paragraph is silent on a statement that sets mass against separation."
   - Beside it, the no-rule group: outcome c in 4 of 4. "The pull statements did not settle either way". Each pull statement split 2 keeps to 3 turns.
   - Outcome a, the model's pattern, in 0 of 4 for every group.
   - Rule readers' own words on the pull statements:
     - R reader 4 on 18: "Separation grows with the mass through gravity, so it depends on the distance resistance makes and turns around."
     - R reader 2 on 18: "Fixed force with more mass needs more separation; this is gravity's resistance dependence."
     - R reader 3 on 21: "Kepler/gravity law, not a definition; more mass means larger radius, so it turns."
     - T reader 4 on 18: "At fixed force, more mass gives a larger separation, which is the distance resistance makes."
     - T reader 5 on 24: "Orbit radius GM/v² grows with central mass, which is resistance, so the flip reverses it."
     - T reader 3 on 27: "Gravity from mass and separation; more mass or distance gives more, so flipping turns it around."
   - No-rule readers on 18: reader 1, "One body's mass is the varying quantity, so I guessed it turns around."; reader 2, "Larger mass gives larger separation at fixed force; direct."
4. **Chains whose two premises a reader turned.**
   - "Two turns cancelled for these readers, as Law 1 says": applies to no group. It holds for one reader, R reader 5, who kept all three conclusions. The plan's note from before the run covers that reader too: "A reader who keeps them shows only that a turn did not stick through the chain."
   - "at that chain the reader's reflected side contradicts itself": applies at 9 of 15 such chains in the rule-paragraph group, 14 of 15 in the three-parts group, and 3 of 6 in the no-rule group.
   - Readers who turned the conclusion:
     - R reader 4 on 29: "Period and speed here are tied through gravitational orbit dynamics, so it turns around."
     - R reader 2 on 31: "Weaker gravity gives a longer period; this rests on gravity's separation dependence."
     - R reader 3 on 30: "Orbit condition v²=gr is gravitational; arguably an identity from a=v²/r."
     - T reader 5 on 29: "At fixed central mass, a longer period means a larger radius, so the link runs through separation."
     - T reader 3 on 30: "Orbital speed follows from the gravitational field at a distance; the rule is ambiguous here."
   - Readers who kept the conclusion:
     - R reader 2 on 29: "Speed equals 2 pi r over T; kinematic definition, no resistance involved."
     - R reader 5 on 31: "The centripetal identity relates force and period, though the force itself comes from gravity."
     - T reader 5 on 30: "v²=gr is a centripetal definition. It could instead count as gravity, which depends on resistance."
5. **Strangers turn one reading of a definition and keep the other two: does not apply.** It needed four of a group's five readers on one definition triangle. Rule paragraph: one reader of five, on force, mass and acceleration. Three parts: none. No rule: two of five on each definition triangle, the two who turn every inverse statement.
   - Statement 2, same force, more mass, less acceleration. No rule: turns 5 to 0. Rule paragraph: keeps 4 to 1. Three parts: keeps 5 to 0.
     - R reader 2, the one who turned it: "Mass is resistance to acceleration; flipped, more Movement makes acceleration easier."
     - R reader 3: "a=F/m is a definition even with mass in it; shape kept."
     - T reader 3: "F=ma is the rule's own named identity, though mass here is resistance to acceleration."
     - T reader 5: "a=F/m is F=ma rearranged, though it also reads as resistance to a change in motion."
   - In round 13 the same relationship in other words went the other way: the rule-paragraph group split 3 keeps to 2 turns and the three-parts group turned it 5 to 0.
6. **Three parts against the rule paragraph, read the same way.** Same on 32 statements, opposite on none. The three-parts group settled 29 and 30 as turns where the rule-paragraph group was open: two gains, no losses, not clear by coin. On the four figures fixed in the plan no difference between the two rule groups is clear.

## 4. My reading (mine, not a count)

- **What the count carries plainly.** The paragraph steers strangers, and steers them alike. They sort by kind of relationship, which is what the paragraph tells them to do: a definition keeps its shape, a law that depends on mass or separation turns around. Given only that paragraph they also keep E = mc², the one call Book 1 names.
- **Where it runs out.** The paragraph's test is applied to one statement at a time. One gravitation law read three ways makes three statements, and the test says turns for each: Book 1 p. 20 has "more mass or more separation means more of something", and each of the three fits those words. I think the readers applied the paragraph as written. But three turns of one relation do not fit together. Take gravitation. If more Movement means less of the reflected force, and more reflected separation means more of it, then to hold that force the same, more Movement has to go with more separation. That is the same direction as the physical statement, so the third reading keeps its shape. Turning it as well undoes one of the first two.
- **The step from there to "keeps" is mine.** The arithmetic only says none or two of the three can turn. I picked the mass-against-separation reading as the one that keeps because that leaves standing the two cases the paragraph prints, more mass and more separation. Book 1 does not print that step, and no reader took it. By the plan, "A reader who keeps a pull statement has not been shown to be right." The same goes for a reader who turns one.
- **The gap is narrow.** The paragraph has no instruction for two cases: a statement whose two things are both a mass or a separation, and a statement that follows from two turned ones. On the second case the rule-paragraph readers split, 6 kept to 9 turned. Those who kept called the statement kinematics or a definition. Those who turned called it a gravity relationship. Both are fair readings of the same words.
- **A possible deepening, his call.** One sentence would close the first case, something like: when both things are made by resistance, both flip and the relationship between them keeps its shape. That sentence is mine. It is not in Books 1 or 2, which are frozen, and I have put it nowhere. This round did not look at any printed sentence in the books and found no fault in one.
- **Wording matters at one spot.** The same relationship, same force, more mass, less acceleration, got opposite settled answers from the three-parts group in rounds 13 and 14. This round it sat beside its two sister readings of force, mass and acceleration, and every three-parts reader called it the rule's own named identity.
- **The middle was not tested.** Nothing in this set needs the middle, so the round says nothing about the three parts beyond the first-step word.
- I have not rescored this round. The model's law stays as it was frozen, with its clause on mass against separation unsupported by readers.

## 5. What this round cannot show

- That any answer is right. There is no key.
- Five readers in a group are five runs of one model and are close to copies of each other.
- Anything beyond 34 statements of school mechanics and Newtonian gravitation. Nothing here reaches quantum mechanics, gravity as curved space-time, or the middle column beyond the first-step word.
- Whether the reflected side is one relation among three reflected quantities, which Law 2 takes for granted.

## 6. Files

All in `docs/derivation-test-evidence/keys-and-tallies/`:

| File | sha256 |
|---|---|
| `plan14.txt` (frozen before the run) | `de084f8a32d8faea5bb4fe2f18c7fc1e6daee158f3fa0f1952c96109f4eb570f` |
| `law14.txt` (the model's three laws, frozen before any statement existed) | `b182f4e281f3e173a514ee0448f27748037b9d60f2600a60971fbb49d1d957ed` |
| `raw-14.md` (every reader's reply, word for word) | `cc88ad885be241be7f04fd12ddfa9f131ec086c97cb29a891a3e5755413b63bf` |
| `tally-14.md` | `c9de64dbbccd3052696c8c52940c058a0dc75200f6d9d9cdcbd206155b3e462d` |
| `tally-14.json` | `e2bb474be5538ad7c3e68215b514adff62f8a148b5f6f3686a26a2deeb5f8842` |
| `checker-14.txt` (the checker's printout on 18 answer files) | `3f9b88f7dbd6d233dbedc2ab0739bc957f8c93dff843c1b224478c811c35819c` |
| `tally14.py` | `f6d8ef0d3628e95a4c087a046a2266e87a73085386f86c82fbbf65a63d50288e` |

Reader sheets: `docs/derivation-test-evidence/sheets/blind14n`, `blind14r`, `blind14t`.
Checker: `crates/tsr-canon`, branch `canon-regression-checker-verdict`, commit `09ea05a`, local only, not pushed.
