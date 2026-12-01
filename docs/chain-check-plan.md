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

## Addendum: the mirror as a functor (2026-12-01)

Added after the owner asked for the category-theory model this trial began from (the proposal of
2026-11-30, sections 1 and 4), corrected from its two sides to the three parts. Everything above
stands. The report is now `docs/mirror-functor.md` in place of `docs/chain-check.md`; the
subcommand stays `tsr-canon chain`.

**A run has already happened.** Before this addendum, `tsr-canon chain` ran once against the
printed answers, with the composition check above (a). It counted one link, adds b3-table-12 to
b3-table-13, which stayed with an extra sorted as distance; no same or chain link was written.
Every check below (b, c, d and the centre count) is declared after that first run, and the report
labels each one "declared after the first run". The blind links file is not edited; new blind
material goes in a new file, committed before use.

### The model

- **Objects** are terms. Each sits in one of the three places by the fixed table above.
- **Arrows** are relationships between terms: a source term, a target term, and a kind. The kind
  is **direct** (more of one gives more of the other), **inverse** (more gives less), or
  **identity or definition** (two names for one thing, or one term defined from others).
- Arrows compose, and kinds compose by sign: direct with direct is direct, inverse with inverse is
  direct, one of each is inverse. Each term has its identity arrow. This is a category graded by
  the two-element group.
- **The mirror is a functor** from the physical side to the nonphysical side that leaves the
  centre where it is. On objects it is the printed table. On arrows it carries each relationship
  to its reflection. **Keeps** means the arrow is carried with the same kind; **turns** means with
  the opposite kind.

No category-theory library is used. The checks need only the arithmetic of two values.

### What the functor laws give to check

All counts use printed answers only, and each count has the 1,000-shuffle control beside it (same
seed, same shuffles as above).

**a. Composition.** As above, no change. It is reported under both laws in d.

**b. Identities and definitions.** A functor carries an isomorphism to an isomorphism, so an
identity or definition reflects to one of the same form and has nothing to turn. In the code this
is a consequence of how kinds reflect (turning an identity gives the same identity), not a flag.
- New blind file `data/chain/blind-kinds.json`, committed before use. A fresh Sonnet sub-agent,
  physics only, given only `data/chain/statements.json`, says for each row: whether it is a
  relationship; whether a textbook treats it as a definition or an identity (with a reference);
  whether it relates exactly two quantities or more; and for exactly two, the two quantities (in
  plain physics names, the same name for the same quantity on every row) and whether more of one
  gives more (direct) or less (inverse) of the other.
- Report: of the rows marked identity or definition that have a printed answer, how many print
  keeps. Each that prints turns is a fork, with its printed reason or "none found". Also: of the
  rows not so marked that have a printed answer, how many print keeps. Neither count is judged.
- Only rows in `statements.json` can be marked; a row with a printed answer but no physics
  statement is listed as not in this check.

**c. One sign for each term.** Give every term a plus or a minus; a relationship turns exactly
when its two terms carry different signs. Whether such an assignment exists is the balance
question for a signed graph (Harary 1953).
- Used: rows the blind kinds file gives as joining exactly two quantities, direct or inverse, with
  a printed answer. Terms are matched by the blind file's quantity name, exactly, ignoring case.
  Every other row is listed as "not used in the sign test", with why.
- Each used row is one equation mod 2: sign of one term plus sign of the other equals its answer
  (keep 0, turn 1).
- Report the number of independent loops: relationships minus terms plus connected pieces. If it
  is zero, an assignment always exists and the test had nothing to test; the report says so.
- If an assignment exists: for each connected piece, its two groups (signs are fixed only up to
  swapping a whole piece), the smaller group, and whether the terms the fixed extra mapping sorts
  as mass or distance are on the smaller group. If none exists: the smallest set of relationships
  that must be left out (searched by size, smallest first), each listed as a fork with its printed
  reason or "none found".
- Shuffle statistic: the smallest number of relationships that must be left out.

**d. Two composition laws.**
- **Parity**: two turns make a keep. Chain: C = A plus B mod 2. Adds: C = A, turned once if the
  extra is mass or distance.
- **Sticky**: a route that passes through mass or separation turns, however many times. Turn
  absorbs: chain C turns if A or B turns; adds C turns if A turns or the extra is mass or distance.
- For counted blind links, and separately for the printed links: how many hold under each law,
  with shuffles beside each, and a list of the links where the two laws predict differently, with
  the printed answers. Neither law is picked.

### The centre

Only these printed sentences are used: p. 55 "Limitless and limited together make Awareness."; p.
56 "Collection and radiation together make Momentum." and "Receptive and resistant together make
Attraction."; p. 170 the same three rows in the reference table; p. 117 "there's one energy, at
the center, shared by both sides"; p. 169 "The equation runs across the middle: C² × M = E = m ×
c²."
- `data/chain/centre.json` holds four centre objects, each with one foot on each side and its
  quotes: Limitless and Limited into Awareness; Receptive and Resistant into Attraction;
  Collection and Radiation into Momentum; C² × M and m × c² into E. The mirror exchanges the two
  feet and leaves the centre object fixed; a test checks that.
- Count: of the rows with a printed answer whose blind terms include a term placed at the centre,
  how many print keeps, with shuffles beside it. No explanation beyond the p. 117 quote.
- The p. 172 and p. 117 tension recorded above stays recorded and unresolved.

### The report adds

"What category theory is used here" (one plain sentence each, with what it checks) and "Not built
yet" (stops as a quotient; the filter at the centre as a reflector; culmination and entropy as
colimit and limit; the four directions as a diagram; entities as dynamical systems; any
machine-checked proof). Where a part does not fit the data, it is reported as "could not be
tested" with the reason, not forced.

## Round 12: thirty new statements (2026-12-01)

Written and committed before the stripped file, before the blind file, and before any answer to the
thirty exists. No forecast is made here of any count or of any answer.

### Inputs

- Source, read-only: `tsr_01/research/blind-test-candidate-statements-2026-12-01.md`, sha256
  `91d251897a619f77c7c6a3c883d8c87c145b692fd1f90eecd352cd9240d4d741`. Only its first two columns
  (number, statement) are used. The other columns go to no sub-agent and to no code.
- `data/chain12/statements.json`: id `n12-01` to `n12-30` and the statement text, copied by
  program, nothing else.
- `data/chain12/blind.json`: written by a fresh sub-agent that has seen no TSR text, from the
  stripped file and `data/chain/statements.json` only, each entry with a textbook reference. It
  holds: one fixed list of quantity names, each sorted as mass, distance or separation, or
  neither; for each of the 30, whether it is a relationship, the quantities it relates (names from
  the list only), its kind (direct, inverse, identity or definition, or other), and whether it
  joins exactly two quantities in a more-or-less way; links among the 30 (same, chain with the
  shared quantity, adds with the extra quantity or condition and its sort); a separately labelled
  set of links between the 30 and the 22; and the two forgetting questions (below) for each of the
  52 statements. Committed before any code reads it and never edited; a bad entry stays, marked
  withdrawn with the reason.
- The owner's answers: `data/chain12/author-key.json`, id to `keeps`, `turns`, `no_partner` or
  `skip`. It does not exist when this is written. It comes from the coordinator; it is not looked
  for.

### Rules fixed now

- Statements the owner marks `no_partner` or `skip` are left out of checks a to d and listed, with
  their mark.
- A link is counted when every statement in it has a keeps or turns answer and the blind file says
  it joins exactly two quantities in a more-or-less way. Every other link is listed as not counted,
  with why.
- The place requirement of the first run is not used here: the new quantities have no printed
  place, and none is added. Quantities with no printed place in `data/chain/places.json` are listed.
- An adds link's extra counts as mass or distance when the blind file sorts it so.
- Links among the 30 and links between the 30 and the 22 are counted and reported separately. On
  the second set, the 22 carry their printed answers from `canon.json`, unchanged.
- Control: 1,000 shuffles of the owner's keeps and turns answers among the statements the owner
  answered keeps or turns, seed `20261201`. Printed answers are never shuffled in this round. Every
  count is shown with the shuffles' average, lowest and highest beside it, and for the main count
  of each check, how often the real count is above, below and equal to the shuffle's.
- With no key, `tsr-canon chain` says the key is missing and prints only what needs no key: how
  many statements qualify for each check, how many links of each type, and how many independent
  loops the sign test will have before any statement is left out by its answer.

### Checks, and what the report will say

**a. Composition** (keep then keep keeps, turn then turn keeps, one of each turns; adds by the
first run's rule). Count: links that hold; forks.
- No counted link: "Nothing to test: no link among these statements could be counted."
- Fewer than 5 counted: the counts, then "Too few links for the control to separate the answers
  from chance."
- 5 or more, real holds above the shuffle in at least 950 of 1,000: "The answers respect
  composition more often than shuffled answers do." Below in at least 950: "less often". Otherwise:
  "about as often as shuffled answers do; the check gives no support either way beyond the list of
  forks."
- Every fork is listed with both statements, their answers, and the blind reason. No fork is
  resolved.

**b. Identities and definitions keep.** Count: statements the blind file marks identity or
definition that the owner answers keeps; each answered turns is a fork, listed. Also the unmarked
statements answered keeps. With shuffles beside each.
- None marked and answered: "Nothing to test: no marked statement has a keeps or turns answer."
- Otherwise the counts and the list of forks, with no judgement; the same 5 and 950 wording as a.

**c. One sign for each term.** On the statements the blind file gives as exactly two quantities,
direct or inverse, answered keeps or turns. Run on the 30 alone, and separately on the 30 with the
22 (the 22 with their printed answers).
- Zero independent loops: "Signs always exist with no loops, so the test had nothing to test."
- Loops, and signs exist: "Signs exist", the groups, and the smaller group, with the shuffle count
  of the smallest number to leave out beside it.
- Loops, and no signs exist: the smallest set to leave out, each a fork listed, with shuffles.

**d. Parity against sticky.** For counted links: how many hold under each law, with shuffles beside
each, and every link where the two laws predict differently, with its answers.
- No turn meets a turn on any counted link: "The two laws predict the same on every link here."
- Otherwise the two counts, the list, and no law picked.

## Stops as a forgetting step (2026-12-01)

Written and committed before the blind file and before any code. From the proposal's section 2: the
mirror factors through a step that forgets units and forgets separation, and a statement with
nothing left after that step stops at the mirror. This is tested, not assumed.

### Model

Before the functor acts, a forgetting step. A statement whose content does not survive it has no
arrow for the functor to carry, so it gets no keeps or turns: it stops. Every other statement
crosses.

The blind file answers two questions for each of the 52 statements: (i) once every unit and every
number value is forgotten, is anything left (a more-or-less relationship, an identity, an
ordering, a symmetry), or is its whole content a count, a rate in units, or a measured value; (ii)
can it be stated at all without two separate places.

Two versions, both declared now, neither picked:
- **A.** A statement stops when nothing is left after units and numbers are forgotten (i).
- **B.** A statement stops when A holds or it cannot be stated without two separate places (ii).

### Test

- The 15 rows with both a physics statement and a printed crosses or stops. For each version: how
  many of the 15 the model calls as print does, beside 1,000 shuffles of the printed crosses and
  stops among those 15 (seed `20261201`), and how often the real count is above, below and equal
  to the shuffle's. Every row where the model and print differ is listed with its printed `reason`
  and `source`, quoted, or "none found". No difference is explained or judged.
- Report wording: real count above the shuffle's in at least 950 of 1,000: "Version X calls more
  rows as print does than shuffled answers do." Below in at least 950: "fewer". Otherwise: "about
  as many as shuffled answers do; the test gives no support either way beyond the list of
  differences."
- One consistency check over all 60 rows: how many print stops and also print keeps or turns.
- Rows with a statement and no printed crosses or stops: what each version says, no judgement.
- The 30 new statements: what each version says is stored and printed, to set beside the owner's
  `no_partner` answers when the key arrives. Nothing about agreement is reported before then.

## Round 13: chain-built statements (2026-12-01)

This section was written and committed before the stripped file, before the blind file, and before
any answer to these statements exists. It makes no forecast of any count or of any answer. Stops
are not part of this round, and these statements are not linked to the thirty of round 12.

### Inputs

- **Source, read-only:** `tsr_01/research/chain-test-candidate-statements-2026-12-01.md`, sha256
  `591e37888bd553407a05902900a9e948370e1802a3ecc848ce977615330c4773`. Only the first two columns
  (number, statement) of the first 24 rows of its first table are used to build anything. The
  other columns and the lower tables go to no sub-agent and to no code. They are read once, after
  the blind file is committed, for a report of differences that changes nothing.
- **`data/chain13/statements.json`:** id `c13-01` to `c13-24` in table order, and the statement
  text. It is copied by program and holds nothing else.
- **`data/chain13/blind.json`:** written by a fresh sub-agent that has seen no TSR text. Its inputs
  are the stripped file, `data/chain/statements.json` (the 22), and ten quantity names used as a
  controlled vocabulary: mass, density, volume, distance, time, velocity, acceleration, force,
  energy, momentum. Every entry has a textbook reference. For each of the 24 it gives:
  - the quantities joined, by vocabulary name, each with a sense label when the statement uses
    the word for something physically narrower than, or different from, its use elsewhere;
  - the kind (direct, inverse, identity or definition, or other);
  - whether it joins exactly two quantities in a more-or-less way;
  - what is held fixed.

  It also gives links among the 24 (same; chain with the shared quantity and what is held fixed
  across the trip; adds with the extra and its sort), and a separately labelled set of links
  between the 24 and the 22. The file is committed before any code reads it and is never edited.
  A bad entry stays, marked withdrawn with the reason.
- **The owner's answers:** `data/chain13/author-key.json`, mapping id to `keeps`, `turns`,
  `no_partner` or `skip`. It does not exist when this is written, and it is not looked for.

### Two quantity-name versions, both declared now, neither preferred

- **Names as given:** each quantity is its vocabulary name.
- **Names split by sense:** a quantity with a sense label in the blind file becomes a separate
  quantity, "name [sense]". Two uses share a quantity only when both name and label match exactly.
  The 22 carry no sense labels, so they use the names as given in both versions.

Every count below is computed and printed in both versions.

### Rules fixed now

- **What qualifies.** A statement qualifies for checks a, c and d when the blind file says it joins
  exactly two quantities in a more-or-less way, it is not withdrawn, and (once the key exists) the
  owner answers it keeps or turns. Statements marked `no_partner` or `skip` are left out and
  listed. The loop count that remains after they are left out is printed.
- **Chain triples.** A chain link qualifies when all three statements qualify, the quantities of
  the first two share exactly one quantity, and the third joins the other two. This is tested on
  the quantity names of the version in use.
- **The 22.** These carry their printed answers from `canon.json`, unchanged. Only the two with a
  printed keeps or turns that join two quantities more or less enter the sign test: velocity with
  energy, and mass with energy. Every count is also printed with these two added.
- **Control.** 1,000 shuffles of the owner's keeps and turns answers among the statements the
  owner answered keeps or turns, with seed `20261201`. Printed answers are never shuffled. Every
  count shows the shuffles' average, lowest and highest. For the main count of each check, it also
  shows how often the real count is above, below and equal to the shuffle's.
- **The exact share of markings that fit.** Every count also sits beside a count of patterns: of
  all keeps-or-turns markings of the statements the check uses (printed answers held as printed),
  how many fit. This is a count of patterns, not a prediction of any answer.
  - **c:** markings that allow one sign per term.
  - **a:** markings under which every counted link holds (same: equal; chain: the third is the
    composition of the first two; adds: by the first run's rule).
  - **b:** markings under which every marked statement keeps.
  - **d:** for each law, markings under which every counted chain and adds link holds under that
    law. This is counted by enumeration when at most 20 statements are involved. Otherwise it is
    reported as not computed.
- **Without the key.** `tsr-canon chain` says the key is missing and prints only what needs no key,
  in both name versions:
  - how many statements qualify for the sign check, over how many quantities, in how many pieces,
    and how many independent loops (statements minus quantities plus pieces);
  - how many chain triples qualify;
  - which pairs of quantities are joined by more than one statement;
  - the same loop and chain counts with the two printed relationships added;
  - of all keeps-or-turns markings of the qualifying statements, the exact number that allow one
    sign per term.

### What the report will say

A mismatch is reported as a mismatch between the owner's answers and the model as built (one sign
per term, or the law in use). It is never reported as a fault in the book. A fit is reported as a
fit with its control and its share beside it, never as proof.

**a. Composition.**
- No counted link: "Nothing to test: no link among these statements could be counted."
- Fewer than 5 counted: the counts, then "Too few links for the control to separate the answers
  from chance."
- Otherwise, if real holds are above the shuffle's in at least 950 of 1,000: "The answers fit
  composition more often than shuffled answers do." If below in at least 950: "less often".
  Otherwise: "about as often as shuffled answers do; the check gives no support either way beyond
  the list of mismatches."
- Every link that does not hold is listed as "mismatch between the answers and composition as
  built", with its statements, their answers, and the blind reason. Nothing is resolved.

**b. Identities and definitions keep.**
- None marked and answered: "Nothing to test: no marked statement has a keeps or turns answer."
- Otherwise: the counts, with the same 5 and 950 wording as a. Each marked statement answered
  turns is listed as a mismatch with the model as built.

**c. One sign for each term.** This runs on the 24 alone, and again with the two printed
relationships added.
- Zero loops: "Signs always exist with no loops, so the test had nothing to test."
- Loops, and signs exist: "The answers fit one sign per term", the groups, the share of markings
  that fit, and the shuffles' smallest number to leave out beside 0.
- Loops, and no signs exist: "The answers do not fit one sign per term as built". Then the
  smallest set to leave out, each item listed as a mismatch, with the shuffles beside it.

**d. Parity against sticky.** The counted chain and adds links that hold under each law, with
shuffles and shares beside each, and every link where the two laws predict differently.
- No turn meets a turn on any counted link: "The two laws predict the same on every link here."
- Otherwise: both counts and the list. No law is picked. A link that does not hold under a law is
  a mismatch with that law as built.

### Amendment (2026-12-01): no author key; answer files from blind readers

Added after the sections above were committed; they are not rewritten. Where this amendment and
the text above differ, this amendment holds.

The owner will not mark these statements. There is no author key, for this set or for the thirty
of round 12. Answers come from blind readers given the printed rule. Each reader's answers are one
file, kept outside this repository.

- **Answer files.** `tsr-canon chain --answers <path>`, repeatable. Each file is labelled by its
  file name. A file maps statement id to `keeps`, `turns` or `none`. An id that is not one of the
  24 is an error. `none` and missing ids are left out and listed, with the loop count that remains.
  With no `--answers`, the command prints the no-key printout above, unchanged. The round 12
  `author-key.json` handling is not changed.
- **Checks, for each file, in both name versions.** Wherever the text above says "the owner's
  answers", read "this file's answers".
  - **c.** How many independent loops hold an odd number of turns, and the fewest answers that
    would have to change for one sign per term to fit. The independent loops are the fundamental
    loops of a spanning tree grown breadth-first from each piece's alphabetically first quantity,
    taking statements in file order. The odd count depends on that choice; whether it is zero, and
    the fewest to change, do not.
  - **a.** Which chain triples compose and which do not (adds links as above).
  - **d.** Parity against sticky, as above.
  - **b** runs as above.
- **Beside every count:**
  - 1,000 shuffles of that file's own keeps and turns among its answered statements, seed
    `20261201`;
  - the exact number of all markings that fit (as above);
  - three fixed patterns worked out from the blind file alone, over the same answered statements:
    keeps for everything; turns for everything; direct keeps, inverse turns.

**What the report says for each file, written now.** A file fits or does not fit the model as
built, with its controls beside it. Never a statement about the book, never proof.
- c, a fit: "<file>: the answers fit one sign per term as built." A miss: "<file>: the answers do
  not fit one sign per term as built", with the fewest to change listed as mismatches.
- a: "<file>: N of M counted links hold as built", then each link that does not hold as a mismatch
  between the answers and composition as built, with the 5 and 950 wording above.
- d: both laws' counts and every link where they predict differently; no law is picked.
- Whenever a fixed pattern reaches the same result as the file (fits where the file fits, or holds
  on at least as many links), the report says so: "Keeps for everything also fits; this fit says
  no more than that." (or the same with the pattern's name).
