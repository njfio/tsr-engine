# Is the logic right? The same check, run on Book 3

1 December 2026. The owner asked: "yes run the same check on Book 3". Same method as Book 1: a locked list, the unchanged checker, two independent readers. Nothing in the book was changed.

## Answer

**Book 3's printed verdicts hold together, with one sentence that holds only when it is read one way.**

- **My list** (40 verdicts, locked before either reader started): 14 closed loops, every one comes out even. No contradiction.
- **Reader B's list** (28 verdicts once repeated lines are merged): 4 loops, no contradiction. None of its 6 turns sits in a loop, so on that list the check only tested keeps against keeps.
- **Reader A's list** (34 verdicts once repeated lines are merged): **it contradicts itself.** 5 loops come out odd, and every one of them runs through a single line: the ceiling. Reader A filed "Unreachable `c` for anything with mass ... flips upside down" as *the tie between a body's speed and the speed of light* turning. With only that line taken out, reader A's list holds (9 loops, all even). Filed the way reader B and I filed the same sentence, as the holding back itself turning, it also holds.
- **Neither reader gave a different verdict from mine on any pair we both listed.** Reader A: 35 lines the same, 0 different. Reader B: 29 the same, 0 different.

**How much this really tested.** A loop check can only catch a turn that sits in a loop. In Book 3 those turns are all about one thing: the cost of pushing mass toward `c`. The cost turns against speed, against mass, against the nearness factor `γ` and against `c`, and those four ties agree with everything else the book prints in every list that tests them (reader A's four once its ceiling line is taken out, my two). Three turns sit in no loop in any list, so this check says nothing for or against them: not sharing a now, where strength sits, and spreading. Most of what the check confirms is keeps agreeing with keeps, which is the easy part.

## What the check is

Keeps and turns compose like plus and minus: two turns in a row make a keep. So going round any closed loop of verdicts must come back to keep, which means every loop needs an even number of turns. That is the same as being able to give each thing one of two marks, carries straight or reverses, so that a verdict is "keeps" exactly when its two things carry the same mark.

The check never produces a verdict from nothing. It only ties verdicts to each other.

## What was run

1. **A frozen copy of Book 3's text**: the sixteen manuscript files, copied at 15:10 with a checksum for each. All sixteen still match. Edits made by the book thread after that time are not covered.
2. **My list, locked first.** Every place where Book 3 says which way a physical relationship goes: 30 things, 40 verdicts (34 keeps, 6 turns). Its checksum was recorded at 15:32, before either reader was started. One of the 40 is my own inference and is marked as such (the ceiling and the rising cost are one story, from Chapter 2: "every extra slice of speed costs more energy than the last. Nothing carrying resistance ever reaches `c`."). Every run is shown with and without it.
3. **The checker is the one used on Book 1.** After this run its leave-one-out count was corrected: it had counted a verdict as pinned down, and as given, even when the other verdicts contradict each other and so pin down nothing. The results below were rerun with the corrected checker on the same inputs. No Result changed; only the pinned-down counts for reader A's lists and the pooled list did.
4. **Two fresh readers**, each given only the sixteen files and the same written instructions. They did not see my list, the Book 1 results, the checker, or what the list was for. Their files were checksummed as they arrived and were not edited.
5. **Every quote was checked against the frozen text.** Reader A: 49 of 49 found word for word on the line cited. Reader B: 35 of 35.
6. **An independent recount.** A second script that shares no graph code with the checker recounted loops, consistency and tested turns for all seventeen runs. It matches the checker on every one.

### What was different from the Book 1 run

- Readers cite file and line, since the chapters have no page numbers yet.
- Readers were given a place to put "the book seems to say two things here" (a `conflicts` list) so they would not have to force a verdict.
- Otherwise the instructions are Book 1's.

### Weak points of the reader step

- **The instructions say a relation is between exactly two things.** The ceiling is a limit (`v < c`), and a limit is not a tie between two things moving together. That instruction pushed a reader to pick two things for it. Reader A picked speed and `c`; the book itself writes it as `v < c` in Chapter 2, so that was a fair pick.
- **Readers repeat themselves.** Both listed some pairs several times from different chapters. Two lines on one pair with the same verdict count as a loop in the checker and inflate its counts, so each reader's list was also run with one line per pair. Those are the numbers reported; the as-written numbers are beside them.
- **Matching a reader's things to mine was done by me, after their lists existed.** It could not be done earlier. The maps are in the folder.
- **The two readers are two runs of one model.** They are independent of my list, and less independent of each other than two people would be.
- **14 of my 40 verdicts were listed by neither reader**, so those rest on my reading alone: gravity and energy, gravity and momentum, light bent by mass, the electric and magnetic pair, the moving clock and length against `γ`, kinetic energy against speed, the interval against the observer, `c` against space and against time from Chapter 1, the flows meeting at one point, spreading, one-wayness, and my one inference.

## Results

| Reading | Verdicts | Loops | Result | Verdicts the others pin down | Turns that sit in a loop |
|---|---|---|---|---|---|
| **My list**, as locked | 34 keeps, 6 turns | 14 | Consistent | 30 of 40, all as given | 3 of 6 |
| My list, with formula arithmetic | 38 keeps, 6 turns | 18 | Consistent | 35 of 44, all as given | 3 of 6 |
| My list, without my one inference | 33 keeps, 6 turns | 13 | Consistent | 28 of 39, all as given | 2 of 6 |
| **Reader A**, as written (with repeats) | 36 keeps, 13 turns | 25 | **Contradiction**, 8 odd loops | 0 of 49; 46 cannot be tested, because the others contradict each other | inflated by repeats |
| Reader A, one line per pair | 27 keeps, 7 turns | 10 | **Contradiction**, 5 odd loops | 1 of 34, the ceiling line, which the others require to keep; 24 cannot be tested | 5 of 7 |
| Reader A, with formula arithmetic | 34 keeps, 7 turns | 17 | **Contradiction**, 6 odd loops | 1 of 41, the ceiling line, which the others require to keep; 33 cannot be tested | 5 of 7 |
| Reader A, on my things | 25 keeps, 7 turns | 11 | **Contradiction**, 1 odd loop | 1 of 32, the ceiling line, which the others require to keep; 23 cannot be tested | 5 of 7 |
| *What-if:* reader A, only the ceiling line removed | 27 keeps, 6 turns | 9 | Consistent | 24 of 33, all as given | 4 of 6 |
| *What-if:* same, with formula arithmetic | 34 keeps, 6 turns | 16 | Consistent | 33 of 40, all as given | 4 of 6 |
| *What-if:* reader A, the ceiling filed as the holding back | 27 keeps, 7 turns | 9 | Consistent | 24 of 34, all as given | 4 of 7 |
| **Reader B**, as written (with repeats) | 25 keeps, 10 turns | 11 | Consistent | 24 of 35 | inflated by repeats |
| Reader B, one line per pair | 22 keeps, 6 turns | 4 | Consistent | 11 of 28, all as given | 0 of 6 |
| Reader B, with formula arithmetic | 28 keeps, 6 turns | 10 | Consistent | 21 of 34, all as given | 0 of 6 |
| Reader B, on my things | 20 keeps, 6 turns | 4 | Consistent | 10 of 26, all as given | 0 of 6 |
| **All three pooled** on my things | 42 keeps, 11 turns | 19 | **Contradiction**, 1 odd loop (reader A's ceiling line) | 1 of 53, reader A's ceiling line, which the others require to keep; 34 cannot be tested | 6 of 11 |
| *What-if:* pooled, reader A's ceiling line removed | 42 keeps, 10 turns | 18 | Consistent | 34 of 52, all as given | 5 of 10 |
| **Book 1 and Book 3 joined** (my lists) | 46 keeps, 8 turns | 21 | Consistent | 41 of 54, all as given | 3 of 8 |

The pooled list has 53 lines on 53 pairs. 18 were listed by all three of us, 9 by two, 14 by me only, 12 by one reader only. No pair was given both verdicts by different lists.

Book 1 and Book 3 share 17 pairs, and the two books give the same verdict on all 17. Both of those lists are mine, so that agreement has one reader behind it.

## The one line that breaks reader A's list

The sentence, Chapter 1: "Unreachable `c` for anything with mass really is a ceiling built by resistance, so that one flips upside down." Chapter 2 repeats it: "Nothing with mass can ever reach the speed of light `c`. Inverted, nothing a Movement expands into can ever fall short of the Current."

Reader A recorded it as: a massive body's speed against the speed of light, turns.

Why that collides. Book 3 also prints these, and reader A listed all of them as keeps:

- "Speed is space over time, and its reflection is Vibration over Expansion" (Chapter 8). So speed carries straight with space and with time.
- "swap space for Vibration, time for Expansion, and `c` for `C`. The null interval keeps its shape across the glass." (Chapter 4). So `c` carries straight with space and with time.

If speed and `c` each carry straight with space and time, the tie between speed and `c` cannot turn. That is the odd loop: one turn, three keeps.

Reader B and I filed the same sentence differently: the thing that flips is the being held short, the ceiling itself, and it turns against mass. The sentence names it that way: "a ceiling built by resistance". Filed like that, nothing collides, in my list, in reader B's, and in reader A's own list when its one line is re-filed.

So Book 3's consistency at this spot rests on reading the flip as belonging to the ceiling, and not to speed, to `c`, or to the tie between them. Two of three listings read it that way and one did not. Before either reader's list came back I had tried a neighbouring reading as a what-if on my own list (the ceiling as a plain turn between speed and mass) and it also broke.

## What reverses and what carries straight

In my list, giving each thing one of two marks works out as follows.

- **Reverses:** what the next bit of speed costs; being held short of the limit; two observers not sharing a now; things spreading apart.
- **Carries straight:** the speed of light, who is measuring, space, time, speed, mass, energy, momentum, kinetic energy, the nearness factor, the moving clock, the moving length, the interval, force, acceleration, gravity, light bent by mass, the electric and magnetic pair, what light passes through, going one way.
- **Their own small groups:** where strength sits against earlier or later (opposite marks); the flows and the one point where they meet (same mark); what one party does far away and what the other gets locally (same mark).

Reader A's list, with the ceiling line out, gives the same picture where it overlaps: the cost is the one thing in its main group that reverses.

## Where the check has force

- **The cost.** In reader A's list the cost turns against speed, against `γ`, against mass and against `c`. With reader A's ceiling line taken out, those four turns sit in loops with the keeps that tie speed, `γ`, mass and `c` to each other, and all four come out as given. With the ceiling line in, the rest of reader A's list contradicts itself, so the check cannot test them there. In my list the cost turns against speed and against mass; both sit in loops and come out as given. Reader B listed the cost on one line only, against speed, so no loop passes through it there.
- **The ceiling.** In my list it sits in a loop only through my own inference. Without the inference it sits in no loop. In reader A's reading it sits in loops and fails.
- **Not tested by any list:** not sharing a now, where strength sits, spreading. Each joins the rest of the record by one line only, so no loop passes through it. Spreading was listed by me alone.
- **Can the check fail on this record?** Yes. Eight altered copies of my list were run at 15:35, before either reader's list came back (15:37 and 15:39), one of them a plain control with a single verdict reversed. All eight come out as contradictions. And one of the two independent lists failed for real.

## What the consistency rests on

Four readings, each shown by an altered copy that breaks when the reading is dropped:

1. **The cost is its own thing.** Treated as the same thing as energy, or as kinetic energy, the list breaks (4 and 3 odd loops).
2. **The ceiling is its own thing.** Filed as a turn between speed and mass it breaks (1 odd loop). Filed as a turn between speed and `c`, which is reader A's actual reading, it breaks.
3. **The record's cost row means the cost turns, not each formula on the row.** With every formula on that row set to turn, the list breaks (7 odd loops; 4 when only the new pairs turn).
4. **Spreading and going one way are two things.** Treated as one, the list breaks (1 odd loop).

Also run: "anything with mass in it turns" breaks (2 odd loops), which is the reading the earlier blind rounds showed strangers fall into.

## Where the readers hesitated

These are places where a careful reader could not tell which two things a verdict is about, or read two sentences as pointing different ways. They are wording points for the book thread and the owner's call. Nothing was changed from here, and none of them is a physics question.

1. **The ceiling** (Chapter 1 line 91; Chapter 2 lines 71 and 89 to 91). Described above. Reader A's list breaks on it.
2. **The record's row 2** (Chapter 14 line 9) puts one "Crosses as the inverse" on `γ`, `E = γ m c²`, `K = (γ − 1) m c²` and `p = γ m v` together. Chapter 8 says "`γ` by itself never flips", and Chapter 3 has `p = m × v` reflecting straight. Reader B filed this as a conflict. Reader A filed it as unsure and logged the turn against the cost only. My altered copies 3 above show what happens if the row is read formula by formula. The row's own words name the cost ("The energy cost of pushing mass climbs without end"), and read by its words it passes.
3. **Entropy and culmination** (Chapter 11 lines 64 to 68; Chapter 14 line 27). Line 68 says the relation "cannot disperse. It gathers", and two sentences later "Time's one direction and expansion's one direction are one relationship seen from both sides". Reader B filed a conflict; reader A wrote that it "could not tell which two things the verdict is about". Neither listed a verdict. Read as two relationships, spreading turning into gathering and one-wayness keeping, it holds. The passage does not say they are two.
4. **Hovering and free fall** (Chapter 9 lines 89 and 91). I left it out because the two sentences seemed to point opposite ways. Reader A filed it as unsure. Reader B listed it as an implied turn.
5. **Smaller notes, each from one reader.** "`γ` by itself never flips" does not say which two things (reader B). The glass in Chapter 6 flips a condition and keeps a lag in one sentence (both readers unsure, and I left it out). Chapter 5 line 95 has direction reflecting straight while Chapter 1 line 80 has radiating flip to collecting, and reader A wrote "the text does not reconcile them". Chapter 9 line 78, a gravity well on one side and a Vortex on the other, "reads like a turn" to reader A with no verdict word; the record says "Crosses as Attraction".

## What the check cannot say

- **It tracks direction only.** Which way two things move together. It does not see the shape of a curve, and it does not model a limit. The cost claim is about a curve and the ceiling is a limit, so the two places where Book 3's turns matter most are the two places this check sees least well.
- **It cannot show any verdict is right.** It shows the verdicts do not contradict each other.
- **It never forces a verdict from nothing.** A verdict in no loop can be reversed without the check noticing: 10 of my 40.
- **I chose which two things each verdict joins.** The readers are the guard on that. They agree with me wherever we overlap, and reader A shows what happens when one sentence is joined to different things.
- **Stops are outside it.** Everything the record marks "Stop. No partner" was left out by all three of us.

## Files

All in `docs/derivation-test-evidence/keys-and-tallies/logic-check/`

| File | What it is |
|---|---|
| `balance_check.py` | The checker. Its leave-one-out count was corrected after the Book 3 run, and the results here were regenerated with it. Checksum `6a1dc856…7447` (before the correction, and in the Book 1 run, `f853cc22…bfb5`) |
| `book3/sources/` and `book3/sources.sha256` | The frozen copy of the sixteen manuscript files |
| `book3/printed-verdicts-book3-director.json` | My list, locked 15:32. Checksum `184fdb63…3c46` |
| `book3/reader-brief.md` | The instructions both readers got |
| `book3/extract-A.json`, `book3/extract-B.json` | The readers' lists as they arrived. Checksums `3456ba21…5142` and `a0c9e658…4600` |
| `book3/extract-A-onepair.json`, `book3/extract-B-onepair.json` | The same lists with one line per pair |
| `book3/map-A-to-director-things.json`, `book3/map-B-to-director-things.json` | My matching of each reader's things to mine |
| `book3/extract-A-on-director-things.json`, `book3/extract-B-on-director-things.json` | Each reader's verdicts placed on my things |
| `book3/compare-A.txt`, `book3/compare-B.txt` | Quote checks and the pair-by-pair comparison with my list |
| `book3/result-book3-director.txt` | The checker on my list, three ways |
| `book3/result-extract-A.txt`, `book3/result-extract-B.txt` | The checker on each reader's list, four ways |
| `book3/whatif-A-without-ceiling-line.json`, `book3/whatif-A-ceiling-read-as-held-short.json`, `book3/result-whatif-A-ceiling.txt` | Reader A's list with the one line removed, and re-filed |
| `book3/pooled-director-A-B.json`, `book3/result-pooled.txt` | All three lists pooled |
| `book3/whatif-pooled-without-readerA-ceiling-line.json`, `book3/result-whatif-pooled-without-ceiling.txt` | The pool without reader A's ceiling line |
| `book3/whatif-*.json`, `book3/result-book3-whatifs.txt` | The eight altered copies of my list |
| `book3/merged-book1-book3-director.json`, `book3/result-merged-book1-book3.txt` | Book 1 and Book 3 joined |
| `book3/recount-all-runs.txt` | The independent recount of all seventeen runs |
| `logic-check-printed-verdicts.md` | The Book 1 report |
