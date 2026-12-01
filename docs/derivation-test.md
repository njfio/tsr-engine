# Derivation test: does TSR's own rule produce the verdicts?

A trial of the outside category-theory proposal
(`tsr_01/research/category-theory-proposal-2026-11-30.md`). This version starts from the rule as
Book 1 prints it, not from criteria about measuring setups.

**Result: 24 hits and 14 misses over 38 rows** (Book 3's 22-row table: 15 hits, 7 misses. Book 1's
Twelve Reflections: 7 hits, 5 misses. Book 1's four reader rows: 2 hits, 2 misses). Eight of the
hits needed a judgment call in step (ii) or in what counts as essential. The idea is partly right. The stop side is mostly the dictionary.
Keeping shape and turning around really are one operation, and an order without numbers is enough for
it. The dictionary catches six of Book 3's seven printed stops, but it also stops five rows the book
crosses. It still does not derive the verdicts. Whether a row counts as an identity or as a dependence
stays a reading exactly at the hard cases, and Book 3 stops some rows that Book 1's rule would keep or
turn around.

**Not blind.** I built the canon data, so I knew all 22 Book 3 verdicts. Book 1 prints its own
verdict beside each of the twelve. To limit this, I fixed the procedure below before scoring, and I
applied it even where it produced a miss.

## The rule, formalized

Book 1 p. 20: "keep each relationship, and flip the condition … If it depends on resistance, or on
the distance resistance makes, so that more mass or more separation means more of something,
flipping resistant to receptive turns it around … If it's an identity or a definition, two names for
one thing … the relationship keeps its shape."

1. **Dictionary.** The dictionary is the Map's pairs (pp. 171–173), for example:
   - space → Vibration, time → Expansion, velocity → Vibration over Expansion;
   - density → Desire, volume → Vibrance, acceleration → Appreciation, force → Frequency;
   - mass → Movement, `c` → `C`, Electro-Magnetic → Idle-Reflected, physical → conscious energy.

   A term with no entry, or a bare number, unit or constant, has no image (Book 3 Ground Rules 4 and
   5).
2. **One order map.** Reverse the resistant–receptive order and leave every other order alone.
3. **Verdicts.**
   - Stop: an essential term has no image, or the row is only numbers.
   - Crosses: an identity or definition among terms that have images.
   - Crosses as the inverse: a quantity that rises with mass (resistance) or with separation.

**Is step 2 one operation? Yes, with a caveat.**
- If `Q` rises with `x`, `x` sits on the resistance order, and `Q`'s own "more" is left alone, then
  after reversal `Q` falls as `x`'s image rises: "more Movement means less of that thing" (p. 20).
  That needs only a preorder, so an order without numbers is enough. It also matches Book 1's own
  comparative wording.
- Caveat 1: equalities are kept by *any* map, not because the map reverses an order. For an identity
  with products (`m = ρV`, `F = m a`), keeping its shape means swapping symbols through the
  dictionary. A bare order has no `×` to respect. Ground Rule 4 already treats `×` as a mark, not
  arithmetic, so this fits. But the work is done by symbol substitution, not by the order map.
- Caveat 2: if `Q` itself sits on the resistance order, reversal flips both sides and the dependence
  keeps its sign. So the single operation gives the right answer only after every quantity has been
  placed on or off the resistance order. That placement is the judgment the rule needs.

Book 1 p. 116 adds a third keep-shape case that the brief's formalization leaves out: "the work of the
one energy both sides share". It is what keeps `E = mc²` and gravity.

## Book 3's 22 rows (ch. 14 lines 7–28)

"J" marks a judgment call in step (ii) or in what counts as essential.

| # | Row | (i) terms | (ii) kind | Predicted | Printed | |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `c` invariant, velocity addition | in | identity | Crosses | Crosses | Hit |
| 2 | `dt' = γ(dt − v dx/c²)` | in | separation | Inverse | Inverse | Hit |
| 3 | `γ`, `E = γmc²`, `K`, `p` | `p` out (J: not essential) | cost rises with mass | Inverse | Inverse | Hit J |
| 4 | `E² = (pc)² + (mc²)²` | `p` out, essential | — | Stop | Crosses without numbers | **Miss** J |
| 5 | `E = mc²` | in | identity (J) | Crosses | Crosses | Hit J |
| 6 | `ds²` | in | definition (J: contains `dx²`) | Crosses | Crosses | Hit J |
| 7 | Light cones | in | sorted by separation | Inverse | Flows kept; elsewhere, walls, sequence stop | **Miss** |
| 8 | `v_p = c/n` | `n` out | — | Stop | Relationship reaches the mirror | **Miss** |
| 9 | Wave quantities | out | — | Stop | Stay physical | Hit |
| 10 | `F = m a` | in | definition | Crosses | Crosses | Hit |
| 11 | `v = λ f`, Doppler | `λ`, Hz out | — | Stop | Stop | Hit |
| 12 | `dτ/dt = 1/γ` | in | no mass; nearness (J) | Crosses | Crosses | Hit J |
| 13 | `L = L₀/γ` | in | no mass; nearness (J) | Crosses | Crosses | Hit J |
| 14 | `Δt = γτ₀` | in | same law as 12 | Crosses | Stops | **Miss** |
| 15 | Curvature by energy-momentum | gravity has no Map pair | rises with mass | Stop (or Inverse) | Crosses as Attraction | **Miss** |
| 16 | `r_s`, `f_∞`, `v_esc`, `T_H` | `G`, Hz, temperature out | — | Stop | Stop | Hit |
| 17 | `c = 1/√(μ₀ε₀)`, ground state | EM in; constants dropped (J) | identity | Crosses | Crosses | Hit J |
| 18 | `E_0 = ½ℏω`, `ρ_vac` | `ℏ`, `ω` out | — | Stop | Numbers stay physical | Hit |
| 19 | Gauss, Coulomb | `q` out | — | Stop | Stop | Hit |
| 20 | No-signaling `ρ_A' = ρ_A` | `ρ` out | — | Stop | Matches Sovereignty | **Miss** |
| 21 | Superposition, Born, decoherence | `ψ`, `H`, `ℏ` out | — | Stop | Read as Actualization / Realization | **Miss** |
| 22 | Bell, CHSH | numbers only | — | Stop | Numbers stay physical | Hit |

Book 3 prints seven stops (rows 9, 11, 14, 16, 18, 19, 22). The dictionary alone catches six of
them; it misses row 14. It also predicts stop for five rows the book crosses (4, 8, 15, 20, 21).

## Book 1's own rows

**Twelve Reflections (pp. 119–121).**
- **Hits (7):** 2 (`c` keeps shape, and the no-shared-now part turns over), 5 dilation and 6
  contraction (kept), 7 `E = mc²` (kept, J), 8 cost of speed (inverted, J), 9 "nothing with mass
  reaches `c`" (inverted), and 10 one continuum (kept).
- **Misses (5):**
  - 1, 3 and 4 are framing statements whose terms ("laws", "observer", "frame", gravity) have no Map
    entry. The rule predicts stop, but the book reflects them.
  - 11 and 12 are gravity. More mass means more curvature, so the rule predicts it turns around; the
    book keeps the shape. Book 1 says this is "the one call in it that's mine" and that blind models
    split on it (p. 117).

**Reader rows (pp. 117–119).**
- **Hits:** Newton's third law (identity, kept) and interference (conservation kept; a null at a
  location turns into resonance).
- **Misses:** friction and pressure have no Map entry, so the rule predicts stop. But Book 1 reflects
  friction as resonance, and pressure as something that "can only exist where the two sides touch".

## The hard cases

- **`E = mc²` versus `E = γmc²`.** Both are formulas for a body's energy, and both rise with `m`.
  The book keeps the first as "an equivalence" and inverts the second as "a cost that rises with
  resistance" (pp. 116–117). The difference is what the row is *about*, not the formula. A mechanical
  sign test on `m` inverts both and misses `E = mc²`, `F = m a` and `m = ρV`: every identity with mass
  in it.
- **Dilation and contraction.** Book 1 keeps their shape because they are "the same for every mass,
  so there's no resistance in them to flip" (p. 116) and "dilation reads off the nearness, not off
  the mass, which is why the row doesn't flip" (p. 115). The sign test on `m` (zero) agrees. But
  velocity is space over time, so whether "nearness" counts as "the distance resistance makes" is a
  judgment.
- **The two-clock row.** It is the same law as row 12 (Book 3 ch. 8: "not two different laws"), and
  every term has an image. It is no more a count than row 12 is. Book 1 never mentions
  synchronization or two clocks. If distance makes the difference, Book 1's rule says distance-
  dependence *turns around*; it never says it *stops*. This is a real tension between the books. The
  grid stop is a Book 3 criterion that Book 1's rule does not contain.
- **Light cones.** The same pattern applies. Book 1 p. 119 turns no-shared-now into "every Movement
  shares the Current", but Book 3 stops "the elsewhere" and "the spatial walls" instead of turning
  them around.
- **Quantum rows 20 and 21.** The book crosses relationships (no remote control ↔ Sovereignty;
  clicks ↔ Actualization) whose terms are not in the Map. These rows are outside the rule's reach,
  and they are crossed by reading.
- **The dictionary itself.** Book 1 finds new words when a term has no entry (friction → resonance).
  Book 3 says "Where the table stops, the book stops." So step (i) is not one rule across the books.

## What the rule cannot decide

- **Settled mechanically:** the dictionary check, and the stop verdicts that follow from it (6 of
  Book 3's 7 printed stops, with 5 false stops). The sign of `∂Q/∂m` and `∂Q/∂(separation)` is also mechanical. Two people would get
  the same answer for both.
- **Left to a reader:**
  - whether a row is an identity (exempt even with mass in it) or a dependence;
  - whether energy counts as "the one energy both sides share";
  - whether nearness counts as distance;
  - which terms are essential (`p` in rows 3 and 4, the constants in row 17).

  These are the nine "J" rows (eight hits, one miss), and every hard case turns on one of these
  questions. The rule also cannot give the
  two-clock or light-cone stops, or the gravity and quantum crossings.

## What was tried first, and why it was the wrong place to start

Earlier versions of this note tried four criteria about measuring setups:
1. delete `dx`;
2. stop if the setup needs clocks in two places;
3. combine the two;
4. worldline invariants cross, readings that need a synchronization convention collapse or invert.

Rule 4 matched the three target rows and some others, but none of these is TSR's rule. They tested
whether physics could reproduce Book 3's grid split, not whether the book's own rule produces its
verdicts. The one lasting point: the one-clock versus two-clock split is real physics (proper time
is invariant, coordinate time rests on a convention). It is also what Book 3 adds on top of Book 1's
rule.

## Plain conclusion

Formalizing Book 1's rule as a partial dictionary plus one reversal of the resistance order works as
far as it goes. Stops follow from missing dictionary entries. Keeping shape and turning around are
one operation, and no numbers are needed. It does not derive the verdicts. On 38 rows it scores 24
hits and 14 misses. Eight of the hits needed a reading of what a row is about. The misses cluster where
Book 3 stops what Book 1's rule would turn around (two clocks, light cones), where the book makes a
declared call (gravity), and where the book crosses terms that have no dictionary entry (quantum,
friction). The checker in `crates/tsr-canon` still reports only whether a claim is consistent with
what the books print.
