# Derivation test: can the definitions alone produce one verdict?

A trial of the outside category-theory proposal
(`tsr_01/research/category-theory-proposal-2026-11-30.md`). The question is narrow: if I write down
the two sides and the mirror map, do the book's verdicts fall out on their own, with no per-row
label that already holds the answer?

**Result: it partly works, and it does not derive the target verdict.** Details below.

## The verdicts tested

The brief first named "simultaneity stops" and "two-clock dilation crosses". Book 3 prints the
opposite, so the coordinator agreed to swap them and test what the book actually prints:

| Row | Physics | Printed verdict | Source |
| --- | --- | --- | --- |
| Target | `Δt = γ τ₀`: a moving clock's tick, timed by two clocks a distance apart | **Stops.** "needs an outside grid of synchronized clocks" | ch. 14 line 20; ch. 8 line 80 |
| Contrast | `dt' = γ(dt − v dx / c²)`: observers in motion do not share one "now" | **Crosses as the inverse.** "With no spatial distance, every Movement shares the Current's present" | ch. 14 line 8; ch. 1 lines 115–119 |
| Sharpener | `dτ / dt = 1 / γ`: one moving clock ticks less over its own trip | **Crosses** as Expansion Dilation | ch. 14 line 18 |

`tsr-canon check` agrees with all three printed verdicts and reports the brief's original two as
contradictions.

## The structures I tried

- **Physical side.** Events have a time and a place. Clocks travel along paths. A reading is an
  equation plus the measuring setup it needs: which clocks, and where they are.
- **Nonphysical side.** Only what the canon gives: no distance, no place, no numbers. Marks there
  hold relationships, not amounts (Ground Rule 4).
- **Mirror map.** The fixed table pairs (`c → C`, time → Expansion, and so on). Distance has no
  image, so anything that needs distance has to be dealt with before mapping.

The open question is what "dealt with" means. I tried three rules.

## Rule 1: delete the distance term from the equation, keep what is left

- *Simultaneity.* With `dx` set to zero, the equation becomes `dt' = γ dt`. Two events that are
  simultaneous in one frame (`dt = 0`) are then simultaneous in every frame (`dt' = 0`). That is a
  real step, not a label: the physics formula itself says that with no distance the "now" is
  shared. Calling it the *inverse* (a shared present across the mirror) needs only the canon's
  global rule that the other side has no distance. **Matches the book.**
- *One clock, `dτ / dt = 1 / γ`.* The equation has no `dx`, so it passes unchanged. **Matches.**
- *Two clocks, `Δt = γ τ₀`.* This equation has no `dx` either, so it also passes, and that gives
  "crosses". **Wrong.**

The reason Rule 1 fails is basic. `Δt = γ τ₀` and `dτ / dt = 1 / γ` are the same equation turned
around. Book 3 says so itself (ch. 8): "Those two readings are not two different laws. Both come
from the same ratio." **A rule that only looks at the equation must give both the same verdict.**
The book gives them opposite verdicts, so no rule that reads the equation alone can reproduce the
table. This is the proposal's own fault: its "drop dx" step gives these rows different answers only
because a person tagged them differently.

## Rule 2: if the measuring setup needs clocks in two places, it stops

This adds the setup to each reading, which is ordinary physics and not a verdict tag.

- *Two clocks.* The textbook setup times the moving clock as it passes two lab clocks that are a
  distance apart and synchronized. **Stops. Matches.**
- *Simultaneity.* Comparing "now" at two distant places is the clearest case of needing
  synchronized clocks in two places. **Stops. Wrong:** the book says it crosses.
- *One clock.* The `τ` in the ratio is read on the clock the traveller carries. But the `dt` is the
  lab's time, and in physics that also comes from synchronized lab clocks at both ends of the trip
  (or from the rest length `L₀` divided by `v`, which is the same grid). Under an honest physics
  setup, this one also **stops. Wrong.**

## Rule 3: distance in the equation is inverted; distance only in the setup stops

This combines the first two. If `dx` appears in the formula, evaluate it with no separation and
keep the result (Rule 1). If distance appears only in the setup, the reading stops (Rule 2). If
there is no distance anywhere, the shape is kept.

This gives all three printed verdicts, **but only if the one-clock reading's setup is written as
"one clock, nothing else"**. Physics does not give that setup (see Rule 2). The book does: it holds
the journey fixed and looks only at the clock you carry ("Proper time needs only the clock you
carry with you"). Writing that down as the setup *is* the verdict for that row. It is the same
hand-assigned tag the proposal used, moved one step earlier.

Rule 3 is also cut to fit. Nothing in the definitions says distance inside a formula should be
inverted while distance in a setup should stop. I picked that split because it matches the three
rows.

## Where a human reading was needed

1. **One clock or two.** Physics treats the two readings of `γ` as one law. The difference the book
   relies on (a carried clock versus an outside grid) is a choice about what to hold fixed. It is a
   sound choice and the book explains it, but it comes from reading, not from the definitions.
2. **Inverted rather than dropped.** The definitions allow simultaneity to stop (it needs distance)
   or to invert (with no distance the now is shared). The book picks inversion. Rule 1 gives that
   step for free, but deciding to apply Rule 1 and not Rule 2 to this row is a reading.
3. **What counts as setup.** Every rule that worked needed a person to write down each row's
   measuring setup, and for the one-clock row that write-up decided the outcome.

## Plain conclusion

One honest piece came out: with no distance, the relativity-of-simultaneity formula itself gives a
shared now. That is a small real derivation of the "crosses as the inverse" row. The target, "two-clock
dilation stops", does not derive. It shares its equation with a row that crosses, so the verdict
depends on how the measurement is read, and that reading is the book's, not the math's. Here,
category theory restates the book's verdicts but does not produce them. The useful output of this
trial is the regression checker (`crates/tsr-canon`). It says whether a claim is consistent with
what the books print, and claims nothing more.
