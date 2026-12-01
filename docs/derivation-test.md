# Derivation test: can the definitions alone produce one verdict?

A trial of the outside category-theory proposal
(`tsr_01/research/category-theory-proposal-2026-11-30.md`). The question: once the two sides and the
mirror map are written down, do the book's verdicts follow without a per-row label that already holds
the answer? This version fixes three faults found in a check of the first.

**Result: a physical criterion (Rule 4) gives the three target verdicts without a per-row tag and
matches three of six further rows. It misses the rows the book stops for having no partner word.**

## The verdicts tested

The brief named "simultaneity stops" and "two-clock dilation crosses". Book 3 prints the opposite,
so the coordinator agreed to test what the book prints:

| Row | Physics | Printed verdict | Source (Book 3) |
| --- | --- | --- | --- |
| Target | `Δt = γ τ₀`, one tick timed by two clocks a distance apart | **Stops**: "needs an outside grid of synchronized clocks" | ch. 14 line 20 |
| Contrast | `dt' = γ(dt − v dx / c²)`, no shared "now" for distant events | **Crosses as the inverse**: "With no spatial distance, every Movement shares the Current's present" | ch. 14 line 8 |
| Sharpener | `dτ / dt = 1 / γ`, one moving clock over its own trip | **Crosses**, "the relationship without the number" | ch. 14 line 18 |

`tsr-canon check` agrees with all three printed verdicts and reports the brief's two as
contradictions.

## Rule 1: delete the distance term (fails)

The first version set `dx = 0`, kept `dt' = γ dt`, and called that the crossing. That was wrong. With
`dt = τ₀`, `dt' = γ dt` *is* `Δt = γ τ₀`, the row that stops.

Also, `dx = 0` in one frame is not "no distance". In the other frame `dx' = −γ v dt`, which is not
zero. "No distance at all" means `dx = 0` and `dx' = 0` together. That forces `v dt = 0`:

- `dt = 0` gives `dt' = 0`;
- `v = 0` gives `γ = 1` and one frame.

Either way `γ` drops out and only the shared now is left. That is a cleaner derivation of "crosses
as the inverse" and of "without the number", and I agree it is the right version. One caution:
with no distance and no time between them, the two "events" are one event, so the step is true but
thin.

## Rule 2: if the setup needs clocks in two places, it stops (2 of 3)

The first version said physics also puts the one-clock reading on a grid, so it stops. That was too
strong. Proper time is an invariant read along one worldline. A round trip needs no synchronized
distant clocks: the clock leaves, returns, and is compared with the stay-home clock at the same
place. Ch. 8 line 62 uses that case: "Then, and only then, do the two clocks meet side by side with a
real age gap".

Only the instantaneous ratio to coordinate time `dt` needs the grid, and setting `dt` across distance
takes a synchronization convention. Physics itself separates invariant proper time from
convention-dependent coordinate time. So the one-clock / two-clock split is a physical criterion, not
only the book's reading.

Rule 2 gets one clock (crosses) and two clocks (stops) right. It gets simultaneity wrong: it stops,
because comparing now at two places is the plainest case of needing a grid.

**Where I disagree:** the round trip does not leave "the relationship without the number". It gives
an invariant number, the ratio of elapsed times when the clocks meet. "Without the number" comes from
Ground Rule 4, not from this criterion.

## Rule 4: worldline invariants cross; convention-dependent readings collapse or invert

1. What can be established along one worldline, or where worldlines meet, crosses (without the
   number, by Ground Rule 4).
2. What needs a synchronization convention across distance does not cross as itself.
3. Remove the distance. If a definite statement is left, it is the inverse and crosses. If what is
   left is already another row, the row stops.

On the three targets:

- One clock crosses by step 1.
- Two clocks minus distance is the one-clock row, so it stops.
- Simultaneity minus distance leaves the shared now (Rule 1), so it inverts.

All three match. Each setup is taken from the physics column, not the verdict.

The other rows tested, with each setup taken from standard physics before looking at the verdict
(Book 3 ch. 14 table lines):

| Row | Printed | Rule 4 | Fit |
| --- | --- | --- | --- |
| `ds²`, `dτ = 0` along light (12) | Crosses | Timelike and null intervals are read along a worldline: crosses | Match |
| Light cones (13) | Flows kept; "the elsewhere … stop" | Timelike and null directions lie on worldlines; spacelike ones lie on none: split | Match, including the split |
| `F = m × a` (16) | Crosses | Proper acceleration is an accelerometer on one worldline: crosses | Match |
| `L = L₀ / γ` (19) | Crosses | Ch. 8 line 40 defines it by marking "nose and its tail at the same instant", so step 2 applies; minus distance it is the one-clock row: stops | **Miss**. It matches only with the traveller's reading, `L = v τ` (ch. 8 lines 71–72) |
| `v = λ f`, Doppler (17) | Stop | Each frequency is counted on one clock and the signal links them; no convention is needed: crosses | **Miss** |
| Gravitational redshift `f_∞` (22) | Stop | Two static clocks compare by signal, with no convention: crosses | **Miss** |

The Doppler and redshift misses share one cause. The book stops Doppler because "counting crests per
second has no partner across the glass" (ch. 7 lines 61–65). It stops the redshift as "wave
frequency in hertz. Chapter 7's homonym stop holds here too" (ch. 9 line 77). These are vocabulary
stops (Ground Rule 5: "Some equations have no partner"). A measurement criterion cannot see them.
Rule 4 also does not predict which crossings print "as the inverse": `E = γ m c²` (line 9) has no
distance in it and still does.

## Real criterion or cut to fit?

A real criterion is written before the verdicts are consulted, takes setups from standard physics,
predicts rows it was not built on, and reports its misses. Cut to fit means picking a clause,
reading or step order per row after seeing the verdict.

Rule 4 is mostly real. Shaped on three rows, it then predicted `ds²`, `F = m × a` and the split
inside the light-cone row with no change. It is fitted in two places:

- `L = L₀ / γ` crosses only if the traveller's reading beats the book's own definition and step 1 is
  checked before step 3.
- "Already another row" looks things up in the printed table.

Fixing the Doppler and redshift misses would need "has no partner word", which is a per-row tag.

## Plain conclusion

The split between one clock and two clocks is physics, not just the book's reading. Proper time is
invariant, while a reading taken across distance rests on a synchronization convention. A rule built
on that split gives "two-clock `Δt = γ τ₀` stops" without a per-row tag. It gives "simultaneity
crosses as the inverse" by removing distance in every frame, which leaves only a shared now with no
`γ`.

On six other printed rows it matched three. It missed length contraction unless the traveller's
reading is chosen. It missed Doppler and gravitational redshift, which the book stops because hertz
has no partner word.

So the definitions yield the measurement side of the verdicts but not the vocabulary side. "Without
the number" comes from Ground Rule 4. The regression checker (`crates/tsr-canon`) still reports only
whether a claim is consistent with what the books print.
