# The mirror as a functor

This is the category-theory model the trial began from (the proposal of 2026-11-30), corrected
from two sides to three parts: the physical side, the nonphysical side, and the centre. It tests
one law, composition, over a small set of links, and then three more laws of the same model over a
small set of rows. It does not show that any single answer is right,
and it changes no answer. The plan, written before the runs, is `docs/chain-check-plan.md`. Run it
with `cargo run -p tsr-canon -- chain` (the subcommand keeps the name `chain`).

## Order of work

| Step | Commit |
|---|---|
| Plan | `5c8685d` |
| Stripped statements and blind links | `b82671f` |
| Printed answers (`mirror` field), term places, printed links | `a02019c` |
| Plan addendum: the mirror as a functor | `0943280` |
| Blind kinds | `9bc9d71` |
| Code and tests | `6af8983` |

The composition check (a) ran once against the printed answers before the addendum. Checks b, c, d
and the centre count were declared after that first run, and the program labels them so.

## What category theory is used here

- **Three places as categories of terms and relationships.** Terms are objects; relationships are
  arrows that are direct, inverse, or an identity or definition, and kinds compose by sign. It
  checks nothing alone; it is the frame the checks below use.
- **The mirror as a functor.** It carries each arrow across with its kind (keeps) or the opposite
  kind (turns), and leaves the centre where it is. A test checks that reflecting respects
  composition for every pair of kinds and answers.
- **Composition (a).** Keep then keep keeps, turn then turn keeps, one of each turns. It checks the
  blind links.
- **Identities and definitions keep (b).** A functor carries an isomorphism to an isomorphism, so an
  identity has nothing to turn. It checks the rows a blind reader marked as identities or
  definitions.
- **One sign for each term (c).** If turning belongs to terms, every term gets a plus or a minus,
  and a relationship turns when its two terms differ. It checks whether such signs exist.
- **The centre as the object both sides land on.** Each centre object has one foot on each side;
  the mirror swaps the feet and fixes the object. It checks the four printed centre objects.

## Coverage

- 60 canon rows. 22 have a physics statement and went to the blind readers; the other 38 (Book 1's
  table rows and Book 3's Ground Rule 5 rows) have nothing to strip and are left out.
- 11 rows have a printed keeps or turns: 9 keeps, 2 turns. That allows 55 distinct shuffles.
- Blind links: 0 same, 0 chain, 5 adds. One adds link is counted.

## a. Composition

| Count | Real | Shuffles: average, lowest, highest |
|---|---|---|
| same links that hold / fork | 0 / 0 | 0, 0, 0 |
| chain links that hold / fork | 0 / 0 | 0, 0, 0 |
| adds: changed, extra mass or distance | 0 | 0.352, 0, 1 |
| adds: changed, extra not | 0 | 0, 0, 0 |
| adds: stayed, extra mass or distance | 1 | 0.648, 0, 1 |
| adds: stayed, extra not | 0 | 0, 0, 0 |
| holds (the control's comparison) | 0 | 0.352, 0, 1 |

Only one link is counted, so a control on so few links cannot separate the table from chance. The
real holds count was above the shuffle's in 0 of 1,000, below in 352, and equal in 648. As the plan
fixed: on these links, the printed answers respect composition about as often as shuffled
answers do, so the check gives no support either way beyond the list of forks.

**Forks: none.** No same or chain link was written, and no set of same and chain links is
inconsistent.

**Adds links.** None passes through the centre.

| Link | Answers | Extra, sorted | Counted | Printed reason |
|---|---|---|---|---|
| 12 to 13 | keeps, keeps | distance | yes: stayed | p. 116, "Time dilation and length contraction say what time and distance do..." |
| 04 to 05 | keeps, keeps | none | no: 04 is not "more gives more"; momentum not placed | Book 3 ch. 3 line 61, "Here, `E = mc²` is an identity: two names for one conserved energy." |
| 04 to 03 | keeps, turns | mass | no: same reasons | Book 3 ch. 2 line 71, "What flips first is the rising energy cost of pushing mass closer to `c`..." |
| 01 to 12 | keeps, keeps | distance | no: 01 is an invariance | p. 116, as above |
| 01 to 07 | keeps, no answer | none | no: 01 invariance, 07 classification, interval not placed, 07 has no answer | none found |

**Printed links**, a separate set not added to the counts:
- same 12 and 13 (p. 114): holds.
- adds 05 to 15, extra energy, at the centre (p. 117): stayed.
- adds 12 to 03, extra a mass (p. 116): changed.
- adds 01 to 02, extra the distance between them (p. 119): changed.

## b. Identities and definitions

The blind reader marked two rows: b3-table-05 and b3-table-08. Only 05 has a printed answer.

| Count | Real | Shuffles |
|---|---|---|
| marked rows printing keeps (of 1) | 1 | 0.823, 0, 1 |
| marked rows printing turns: forks | 0 | 0.177, 0, 1 |
| unmarked rows printing keeps (of 9) | 7 | 7.365, 7, 9 |

b1-p172-02 has a printed answer but no physics statement, so it is not in this check.

## c. One sign for each term

Two relationships qualify: b3-table-03 (velocity and energy, prints turns) and b3-table-05 (mass
and energy, prints keeps). Twenty rows are not used: eleven are not relationships to the blind
reader, eight join three quantities, and 08 has no printed answer.

Three terms, one piece, **zero independent loops**. With no loops, signs always exist, so this test
had nothing to test here. The signs found put mass and energy in one group and velocity in the
other; the smaller group is {velocity}. Smallest number of relationships to leave out: real 0;
shuffles 0, 0, 0.

## d. Two composition laws

Parity (two turns make a keep) and sticky (a route through mass or separation turns, however many
times).

| Set | Holds under parity | Holds under sticky |
|---|---|---|
| counted blind links (1) | 0; shuffles 0.352, 0, 1 | 0; shuffles 0.194, 0, 1 |
| printed adds links (3) | 3; shuffles 1.363, 0, 3 | 3; shuffles 1.074, 0, 3 |

The two laws predict the same on every link here, so nothing tells them apart. They differ only
when a turn meets a turn, and no link has one.

## The centre

Four objects, each with its quotes: Awareness (Limitless, Limited; p. 55 and p. 170), Attraction
(Receptive, Resistant; p. 56 and p. 170), Momentum (Collection, Radiation; p. 56 and p. 170), and E
(C² × M, m × c²; p. 169 "The equation runs across the middle: C² × M = E = m × c²."). A test checks
that the mirror swaps each pair of feet and leaves the object fixed.

Rows with a printed answer and a term at the centre: b3-table-03, 04, 05. Of those, printing
keeps: real 2; shuffles 2.466, 1, 3. p. 117: "there’s one energy, at the center, shared by both
sides". p. 172 prints "Physical energy (rest and kinetic)" in the Physical column; that tension
stays recorded and unresolved.

## Round 12: thirty new statements

The thirty statements are in `crates/tsr-canon/data/chain12/statements.json` (id and text only),
and the blind reading is in `data/chain12/blind.json`. Both were committed before any code read
them. The rules are in `docs/chain-check-plan.md`, under "Round 12". `tsr-canon chain` reads the
owner's key from `data/chain12/author-key.json` when that file exists. When it does not, the
command says so and prints only what needs no key. At this commit there is no key, and it prints:

- **a and d.** There are 3 adds links among the thirty and 1 between the thirty and the 22. There
  are no same or chain links. None of the four can be counted under any answers. Each one has an
  end that the blind file does not mark as joining exactly two quantities in a more-or-less way.
- **b.** Four statements are marked identity or definition: n12-01, n12-09, n12-18 and n12-25.
- **c.** The thirty alone give 13 relationships, 20 terms, 7 pieces and 0 independent loops. With
  the 22 added (b3-table-03 and b3-table-05, at their printed answers), they give 15
  relationships, 22 terms, 7 pieces and 0 loops. Answers can only remove relationships, so the
  sign test will have no loop whatever the key says.
- The quantities are matched to `data/chain/places.json` by exact name, and none of the 40 matches.
  The place requirement is not used in this round.

## Stops as a forgetting step

This tests the forgetting step from the proposal's section 2. The step acts before the functor.
A statement with nothing left after it gets no keeps or turns: it stops. Two versions were
declared in the plan before the run, and neither is picked:

- **A** stops when nothing is left once units and numbers are forgotten (blind question i).
- **B** stops when A holds, or when the statement cannot be made without two separate places
  (blind question ii).

There are 15 rows with a statement and a printed crosses or stops: 11 cross and 4 stop. The
control shuffles those printed answers among the 15 rows 1,000 times, with seed 20261201.

| Version | Called as print | Shuffles (average, lowest, highest) | Real above / below / equal |
|---|---|---|---|
| A | 10 of 15 | 10.580, 10, 12 | 0 / 290 / 710 |
| B | 10 of 15 | 9.678, 8, 14 | 340 / 165 / 495 |

Neither version reaches 950, so for each one the test gives no support either way beyond the list
of differences. That list follows, with each row's own `reason` from `canon.json`. Every source is
Book 3, `chapters/14-every-equation-for-the-record.md`, at the line given.

- A: b3-table-10 (print crosses, A stops; line 16, "Crosses. `Frequency = Movement ×
  Appreciation`"); b3-table-11 (print stops; line 17, "Stop. No partner"); b3-table-14 (print
  stops; line 20, "Stops. The two-clock reading stays physical because it needs an outside grid of
  synchronized clocks"); b3-table-16 (print stops; line 22, "Stop. No partner. A Vortex is not a
  thing you escape"); b3-table-19 (print stops; line 25, "Stop. No partner for `±q`, ...").
- B: b3-table-02 (print crosses, B stops; line 8, "Crosses as the inverse. With no spatial
  distance, every Movement shares the Current's present"); b3-table-10, b3-table-11, b3-table-16
  and b3-table-19, as for A.

Of the 60 rows, 0 print stops and also print keeps or turns.

For the rows with a statement and no printed verdict, A says crosses for all of them. B says stops
for b3-table-07, 20 and 22, and crosses for 08, 09, 18 and 21.

For the thirty new statements, A says crosses for all thirty. B says stops for n12-01, 04, 05, 06,
07, 09, 11, 21 and 22. These answers are stored so they can be set beside the owner's no partner
marks. The plan declared no agreement count for them, so none is reported.

## Could not be tested, and limits

- **Composition beyond one link.** The blind reader wrote no same or chain links, and four of five
  adds links touch a row that is not "more gives more" or a term print does not place.
- **One sign for each term.** Only two relationships qualify and they form no loop.
- **Parity against sticky.** No link has two turns meeting, so the laws cannot disagree here.
- Book 3 ch. 1 lines 88 to 92 say three pieces "go their own ways"; that is not a derivation, so
  it is not listed as a printed link.
- The `mirror` field reads as `not_printed` when absent, so the existing tests stay unchanged;
  every row in `canon.json` carries it explicitly.
- Terms in the sign test match by the blind reader's quantity name, exactly.
- **Round 12, a and d.** No link can be counted: every link has an end that is not two-way.
- **Round 12, c.** There are no loops, so the sign test has nothing to test.
- **Stops.** The model reads only the blind file's two forgetting questions. The blind reader
  flagged its own answers as uncertain for b3-table-09, 10, 11, 14, 16 and 18, and for n12-11, 12,
  15, 16, 23 and 26 (see the `note` fields). Those entries stand as written.

## Not built yet

- The filter at the centre as a reflector.
- Culmination and entropy as colimit and limit.
- The four directions as a diagram.
- Entities as dynamical systems.
- Any machine-checked proof.
