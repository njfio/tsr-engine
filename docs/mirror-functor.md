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

## Not built yet

- Stops as a quotient that forgets units and separation.
- The filter at the centre as a reflector.
- Culmination and entropy as colimit and limit.
- The four directions as a diagram.
- Entities as dynamical systems.
- Any machine-checked proof.
