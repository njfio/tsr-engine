# Chain check: the plan

Written and committed before any link is compared with any answer. The report is
`docs/chain-check.md`; the code is `tsr-canon chain`.

## What is tested

One law, over a small set of links. Book 1 (v58) prints that every relationship reflected across
the mirror either keeps its shape or turns around (p. 20). If those answers are a grading, they
must compose: keep then keep keeps, turn then turn keeps, one of each turns. Book 1 argues this
way on p. 117: "So if seven keeps its shape, gravity does too." A link where the law fails is a
**fork**. A fork is not called an error. For each fork the report says whether a book prints a
reason, and never decides or changes an answer.

## The answers

A new field, `mirror`, on every row of `data/canon.json`. It is `"not_printed"` unless a book
prints, for that row's relationship, that it keeps its shape or turns. Then it holds the answer
(`keeps` or `turns`), the book, the page (Book 1) or chapter file and line (Book 3), and the quote.

- **keeps**: the print says the relationship keeps its shape, or never flips.
- **turns**: the print says it turns around, turns over, inverts, or flips.
- Anything else, including a row Book 1 or Book 3 discusses without one of those words, stays
  `not_printed`. Nothing is inferred from `verdict`; crosses and stops are a different question
  and are never read as keeps or turns.

A link touching a row with `not_printed` is listed as "no printed answer" and not counted.

## The three places

Taken only from Book 1 v58 as printed: the reference table (pp. 170-172 and the partnerships on
p. 173) and pp. 55, 56, 116, 117, 169, 170.

1. **The physical side**, with its three properties Limited, Resistant, Radiation (p. 170).
2. **The nonphysical side**, with its three properties Limitless, Receptive, Collection (p. 170).
3. **The centre**: one energy, "there's one energy, at the center, shared by both sides" (p. 117),
   and the co-created results Awareness, Attraction, Momentum (pp. 55-56, 170), which the data's
   `co_created` field already carries. The centre is never a side and the mirror never swaps it.

The links are written in physics words, so a term is placed by matching its physics name (or its
standard symbol) to a word the reference table prints in its Physical column, or to energy. The
match list is fixed here:

| Physics term (name or symbol) | Place | Printed word, page |
|---|---|---|
| mass, rest mass, `m` | physical | "m: mass", p. 172 |
| speed of light, `c` | physical | "c: the speed of light", p. 171 |
| space, distance, length, separation, position, `x`, `L` | physical | "Space", p. 173 |
| time, time interval, duration, proper time, clock time, `t`, `τ` | physical | "Time", p. 173 |
| velocity, speed, `v` | physical | "Velocity (Space over Time)", p. 173 |
| density | physical | "Density", p. 173 |
| volume | physical | "Volume", p. 173 |
| acceleration, `a` | physical | "Acceleration", p. 173 |
| force, `F` | physical | "Force", p. 173 |
| strong force, weak force | physical | "Strong force", "Weak force", p. 173 |
| electromagnetism, electromagnetic field | physical | "Electro-Magnetic", p. 173 |
| radiation | physical | "Radiation", p. 170 |
| space-time | physical | "Space-Time", p. 171 |
| energy of any kind, `E` | centre | "there's one energy, at the center, shared by both sides", p. 117 |

Every other term is **not placed in print**: momentum, frequency, wavelength, charge, gravity,
curvature, the Lorentz factor, refractive index, temperature, probability, quantum state, and any
term not in the list. A physics word that happens to share a spelling with a nonphysical or centre
word (physics momentum and Momentum, physics frequency and Frequency) is not matched to it. No
physics term lands on the nonphysical side, because the links are written in physics words.

One tension is recorded, not resolved: p. 172 prints "Physical energy (rest and kinetic)" in the
Physical column (co-created "Conscious-physical energy"), while p. 117 puts one energy at the
centre. Energy is placed at the centre as p. 117 says; the report lists every counted link that
depends on that placement.

A link with any term not placed in print is listed separately and not counted. For every route
the report says whether it passes through the centre: a **same** link if its terms include energy,
a **chain** link if its shared term is energy, an **adds** link if its extra thing is at the
centre.

## How the links are made

1. `data/chain/statements.json`: each row's id and physics statement, nothing else. Rows with no
   physics statement (Book 1's table rows and Book 3's Ground Rule 5 rows) have nothing to strip
   and are left out; the report lists them.
2. A fresh Sonnet sub-agent, which has seen no TSR text, table or note, gets only that file and is
   told the links are for a consistency check. From textbook physics only, with a textbook
   reference for each, it writes:
   - for each row: term or relationship; for a relationship, the terms it relates, and whether it
     says "more of this gives more or less of that" (if not, what it is: a symmetry, an
     invariance, a limit, a classification);
   - **same**: two rows state one relationship, one rearranged;
   - **chain**: A relates x to y, B relates y to z, C relates x to z and follows from A and B,
     naming the shared term y;
   - **adds**: C follows from A only with something extra, naming the extra quantity or condition.
3. The links file `data/chain/blind-links.json` is committed before anything is compared, and its
   hash is reported. Links are never edited after results are seen. A bad link stays, marked
   withdrawn with the reason.
4. A relationship row that is not "more of this gives more or less of that" is left out of chains
   and listed as "not chainable as stated", with the sub-agent's reason.

## The fixed mapping for the extra thing in an adds link

Sorted by the printed table and p. 20's words ("If it depends on resistance, or on the distance
resistance makes, so that more mass or more separation means more of something"), not by outcome:

| Extra thing, as named in physics words | Sorted as |
|---|---|
| mass, rest mass, inertia, a nonzero mass, a massive body | **mass** |
| distance, separation, length, position, location, a spatial interval | **distance or separation** |
| energy of any kind | **at the centre** |
| anything else | **none of these** |

The extra thing is sorted on its own words by this table, before its answers are looked at. When
it names two things, it takes the first row of the table that matches.

## What is counted

Only links whose rows all have a printed answer and whose terms are all placed.

- **same**: both rows must carry the same printed answers, keeps or turns, and crosses or stops
  where both rows have one. Otherwise it is a fork.
- **chain**: C's answer must be the composition of A's and B's (keep is 0, turn is 1, add mod 2).
  Otherwise it is a fork. Every same and chain link, counted or not, also goes into one set of
  equations mod 2 with the printed answers fixed; any set of links that cannot all hold, even
  through rows with no printed answer, is reported. No answer is filled in by this.
- **adds**, four counts: changed (C's answer differs from A's) with the extra thing mass or
  distance; changed and it was not; stayed with mass or distance; stayed and it was not. Each case
  lists its links and marks those at the centre. The counts are not explained away.

For each fork and each adds link: the rows, the place of each term, whether the route passes
through the centre, and any printed reason (quote and page) or "none found".

Coverage: rows and links touched, counted and not counted, with why.

The printed links are a separate, labelled set: chains the books print, each with the exact quote
and page (p. 117's is one), from the v58 and proof 46 page text and Book 3's chapters. They are
reported apart from the blind set and are not added to its counts.

## The control

1,000 shuffles of the printed keeps and turns answers among the rows that have one. Seed
`20261201`, SplitMix64, Fisher-Yates, in `tsr-canon chain`. For each shuffle the same counts are
recomputed on the same links. The report gives the average, lowest and highest of each beside the
real count, and never gives a real count without them. It also states how many distinct
assignments the shuffle can make, since few rows or a lopsided mix of answers limit it.

The comparison is on **holds**: counted same and chain links that hold, plus adds links that
changed with mass or distance or stayed without them. What the report will say:

- **The real table beats nearly every shuffle** (real holds above the shuffle's in at least 950 of
  1,000): "On these links, the printed answers respect composition more often than shuffled
  answers do. This tests one law over a small set of links. It does not show any single answer is
  right."
- **About the same** (neither this case nor the next): "On these links, the printed answers respect
  composition about as often as shuffled answers do. The law does not separate the printed table
  from a shuffle here, so the check gives no support either way beyond the list of forks."
- **Worse** (real holds below the shuffle's in at least 950 of 1,000): "On these links, shuffled
  answers respect composition more often than the printed answers do. The forks below are where
  that happens. The check does not decide them."

If fewer than five links are counted, the report says that before any of the above, and that a
control on so few links cannot separate the table from chance.
