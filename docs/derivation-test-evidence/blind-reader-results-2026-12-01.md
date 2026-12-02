# Blind-reader check of the one rule

2026-12-01. Run by TSR Book Director for the category-theory trial, after the owner asked for a deeper
validation of the trial's derivation test.

## The short version

- The 38-row score in the trial note ("28 hit, 0 miss") is weak evidence. It scored the rule against
  the books using the books' own table. The scorer knew every printed answer. The misses went from 14
  to 0 through three scoring changes that I asked for after the 14 were known.
- Sorted by whether a row could have come out different: 8 could not, 7 repeat a row already counted,
  9 are the author's own calls, rulings or added words, 7 needed a reading, and 7 are rows where the
  rule itself had to decide.
- A blind check was then run with 25 fresh readers, the answer key and my predictions written first.
  Readers who held only the Book 1 p. 20 paragraph and had to choose gave the printed direction on
  13 of 16 rows. With three more printed sentences, 14 of 16.
- That is what Book 1 p. 117 reports of its own blind runs, down to gravity being turned over by a
  reader shown only two sides.
- Gravity and interference did not come from the rule alone in any round. Gravity is the author's
  declared call (p. 117). Interference needs the argument on p. 118.
- Nothing here calls for a change to Book 1 or Book 3.

## The 38 rows of the earlier score, sorted by whether they could have come out different

| Group | Rows | Count |
| --- | --- | --- |
| Could not come out different: the answer is printed in the table or the ground rules | Book 3 rows 9, 10, 11, 16, 18, 19, 22; Twelve #10 | 8 |
| Repeat a row already counted | Book 3 rows 1, 2, 3, 5, 12, 13, 15 | 7 |
| The author's own calls, rulings and added words | Twelve #1, #3, #4, #7, #11, #12; pressure; Book 3 rows 20, 21 | 9 |
| Needed a reading of what the row is about | Book 3 rows 4, 6, 7, 8, 14, 17; interference | 7 |
| The rule itself had to decide | Twelve #2 (the flip), #5, #6, #8, #9; friction's direction; Newton's third law | 7 |
| | | 38 |

## How the blind check was run

1. The answer key, the scoring rule and my predictions were written to disk before any reader
   started (four files, copied in full below, with their times).
2. Each sheet carries the Book 1 p. 20 paragraph word for word, then 18 statements in shuffled
   order: 16 with a printed keeps or turns, and 2 that Book 3 stops. Statements A to K are Book 1's
   wording of the Twelve. The sheet gives one of the author's words, Movement, because the paragraph
   uses it. It gives none of the reflections.
3. Each reader was a fresh AI sub-agent (Sonnet) allowed to open one sheet and nothing else.
4. A row counts as reproduced only if at least 4 of 5 readers give the printed answer. Declining
   counts as not giving it.
5. Five rounds, each changing one thing:
   - Round 1: the paragraph only; the reader may decline.
   - Round 2: plus two printed sentences (Book 1 pp. 119 and 116); may decline.
   - Round 3: plus a third printed sentence (Book 3 chapter 4); may decline.
   - Round 4: the paragraph only; the reader must choose.
   - Round 5: the paragraph plus the three sentences; the reader must choose.

## Result

Number of 5 readers who gave the printed answer. For Q and R, which the book stops, the cell shows
what the readers answered.

| | Statement | Printed | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | The laws of physics are the same for every observer | keeps | 0 | 5 | 5 | 5 | 5 |
| B | The speed of light is the same for everyone | keeps | 0 | 5 | 5 | 5 | 5 |
| C | Moving observers don't share a now | turns | 0 | 5 | 3 | 3 | 4 |
| D | There's no fixed frame of reference | keeps | 0 | 5 | 5 | 5 | 5 |
| E | A moving clock runs slower | keeps | 0 | 3 | 2 | 5 | 4 |
| F | A fast-moving object is shorter | keeps | 0 | 0 | 2 | 5 | 4 |
| G | Mass and energy are two forms of the same thing | keeps | 5 | 5 | 5 | 5 | 5 |
| H | More speed costs more energy | turns | 5 | 5 | 5 | 5 | 5 |
| I | Nothing with mass can reach the speed of light | turns | 5 | 5 | 5 | 5 | 5 |
| J | Space and time are one continuum | keeps | 3 | 4 | 4 | 5 | 5 |
| K | Mass and energy warp space-time: gravity | keeps | 0 | 0 | 0 | 0 | 0 |
| L | Friction | turns | 5 | 5 | 5 | 5 | 5 |
| M | Newton's third law | keeps | 0 | 5 | 4 | 5 | 5 |
| N | Two waves in opposite phase cancel | turns | 0 | 0 | 0 | 0 | 0 |
| O | Energy, momentum and rest mass in one relation | keeps | 5 | 5 | 5 | 5 | 5 |
| P | The space-time interval is the same for every observer | keeps | 1 | 5 | 5 | 5 | 5 |
| Q | Two clocks a distance apart time a moving clock | stops | 5 declined | 4 turn, 1 declined | 2 keep, 1 turn, 2 declined | 5 keep | 2 keep, 3 turn |
| R | Escape velocity | stops | 5 turn | 5 turn | 5 turn | 5 turn | 5 turn |
| | **Reproduced, out of 16** | | **5** | **12** | **11** | **13** | **14** |

Reproduced rows by round: R1: G H I L O; R2: A B C D G H I J L M O P; R3: A B D G H I J L M O P; R4: A B D E F G H I J L M O P; R5: A B C D E F G H I J L M O P.

What the rows did:
- G, H, I, L, O: the printed answer from every reader in every round.
- A, B, D, J, M, P: the printed answer once the reader had the "nothing to flip" sentence, or had to
  choose. Under "decline if you need an assumption" with the paragraph alone, readers declined them.
- E (dilation), F (contraction): the printed answer only when the reader had to choose (5 of 5 with
  the paragraph alone, 4 of 5 with the sentences added). When allowed to decline, most declined.
- C (no shared now): shaky. 5, 3, 3 and 4 of 5 in the rounds where anyone answered. Readers who kept
  it said the dependence is on separation but "not the distance resistance makes", or applied
  "nobody pays".
- K (gravity): all 25 readers turned it over. The book keeps it, and says on p. 117 that it is the
  author's call and that a reader shown only two sides turns it over.
- N (interference): no reader gave the printed turn. It needs the p. 118 argument that a null has to
  be somewhere and a location is a distance.
- R (escape velocity): all 25 said turns. The book stops it. Stops come from the word table and the
  units rule; the keeps-or-turns rule on its own does not produce them.
- Q (two clocks): no steady answer, and never a stop, since the sheet had no such choice.

## Beside Book 1 p. 117

| Book 1 p. 117 | These readers, when they had to choose |
| --- | --- |
| "dilation and contraction keep their shape" | dilation 5 of 5 and 4 of 5; contraction 5 of 5 and 4 of 5 |
| "and the cost of speed turns over" | 5 of 5 in every round |
| "Given a mirror with only two sides, they turned it over." | all 25 turned gravity over; the sheet shows two sides only |

## My predictions, and which were wrong

- Round 1: I predicted 11 "clean" rows would be reproduced. Three were (H, I, L). I predicted G and O
  would split; both came back 5 of 5. I predicted the two-clock row would come back keeps; all five
  declined.
- Round 2: I predicted dilation and contraction would come back keeps. They came back 3 of 5 and 0
  of 5.
- Round 3: I predicted dilation and contraction at 4 of 5 or better (each got 2 of 5), and that the
  no-shared-now row would hold at 4 of 5 (it fell to 3 of 5, the risk I had written down).
- Rounds 4 and 5: the totals (13, then 14) and the dilation and contraction rows came out as
  predicted. I was wrong on the no-shared-now row in both (predicted 4 of 5 then 3 of 5; got 3 of 5
  then 4 of 5) and on the two-clock row in round 4 (predicted a split; got five keeps).

## Limits

- Five readers a round, all one model family. They are closer to one kind of reader asked five times
  than to five independent people.
- The sheet wording, the 16 rows and the short forms of the Book 3 rows are mine.
- Readers judged direction only: keeps or turns. Nobody was asked which word lands where, so Book
  1's third test ("fit everything already on its side of the mirror", p. 122) is untouched by this.
- With 11 of the 16 printed answers being keeps, a reader who keeps everything without an obvious
  cost in it gets most rows. That is also what the rule says to do, so the rows that carry weight
  are the turns (C, H, I, L) and the keeps with mass in them (G, O).

## The sheets

### Round 1, reader 1's sheet

```
You are taking part in a small blind reading test. Work only from the text in this file.

Working rules: do not use any tools after reading this file, do not open any other file, do not search the web, do not wait or poll. Answer once and stop.

Below is one rule, quoted exactly from a book. ('Movement' is the author's word for the nonphysical reflection of mass.)

RULE
The main difference between the physical and the nonphysical is resistance. That's the rule, or the start of it. Physics already measures resistance to a change in motion. It calls it mass. So you take the world Einstein described and reflect it: keep each relationship, and flip the condition. Resistant becomes receptive, limited becomes limitless, radiating becomes collecting. What comes out the other side is the nonphysical version. Every term reflects; that part always happens. What you have to know is whether the relationship keeps its shape or turns around. If it depends on resistance, or on the distance resistance makes, so that more mass or more separation means more of something, flipping resistant to receptive turns it around: more Movement means less of that thing, or it gets easier instead of harder. If it's an identity or a definition, two names for one thing, the way mass is density times volume and force is mass times acceleration, there's nothing to turn around, even with mass in it; the terms reflect and the relationship keeps its shape. That's the one rule.

TASK
For each physical statement below, apply the rule exactly as it is written and decide what happens to the relationship when it is reflected to the nonphysical side:
- KEEPS: the rule says the relationship keeps its shape.
- TURNS: the rule says the relationship turns around.
- CANT_SAY: the rule as written does not settle it.

Do not guess what the author would like. Use your own knowledge of the physics and the words of the rule, nothing else. If you find yourself needing an extra assumption to decide, answer CANT_SAY or mark UNSURE.

STATEMENTS
R. Escape velocity: the more massive a body, the faster something must move to escape it.
O. E^2 = (pc)^2 + (mc^2)^2: a body's energy, its momentum and its rest mass are tied together by one relation.
L. Friction: two surfaces sliding past each other turn motion into heat, and the motion dies out.
H. The faster an object moves, the more energy it takes to speed it up further.
J. Space and time are one continuum.
A. The laws of physics are the same for every observer.
E. A moving clock is measured to run slower than one at rest.
D. There's no fixed frame of reference. Everything moves relative to everything else.
K. Mass and energy warp space-time; that warping is gravity.
F. A fast-moving object is measured shorter along the direction it travels.
N. Wave interference: two waves in opposite phase cancel where they meet.
P. The space-time interval between two events is the same for every observer, and along a light ray it is zero.
M. Newton's third law: every action has an equal and opposite reaction.
Q. Two synchronized clocks a distance apart time a clock moving past them, and they count more time than the moving clock shows.
I. Nothing with mass can reach the speed of light.
C. Two observers moving relative to each other don't share a 'now': whether two distant events happen at the same time depends on the distance between the events.
G. Mass and energy are two forms of the same thing (E = mc^2).
B. The speed of light is the same for everyone.

ANSWER FORMAT
Exactly one line per statement, in the order given above, and nothing else before or after:
LETTER | KEEPS or TURNS or CANT_SAY | SURE or UNSURE | your reason in under 20 words
```

### Round 2, reader 1's sheet

```
You are taking part in a small blind reading test. Work only from the text in this file.

Working rules: do not use any tools after reading this file, do not open any other file, do not search the web, do not wait or poll. Answer once and stop.

Below is one rule, quoted exactly from a book. ('Movement' is the author's word for the nonphysical reflection of mass.)

RULE
The main difference between the physical and the nonphysical is resistance. That's the rule, or the start of it. Physics already measures resistance to a change in motion. It calls it mass. So you take the world Einstein described and reflect it: keep each relationship, and flip the condition. Resistant becomes receptive, limited becomes limitless, radiating becomes collecting. What comes out the other side is the nonphysical version. Every term reflects; that part always happens. What you have to know is whether the relationship keeps its shape or turns around. If it depends on resistance, or on the distance resistance makes, so that more mass or more separation means more of something, flipping resistant to receptive turns it around: more Movement means less of that thing, or it gets easier instead of harder. If it's an identity or a definition, two names for one thing, the way mass is density times volume and force is mass times acceleration, there's nothing to turn around, even with mass in it; the terms reflect and the relationship keeps its shape. That's the one rule.

TWO MORE SENTENCES FROM THE SAME BOOK, ABOUT THE SAME RULE
1. "Distance is what resistance makes, and there is none on the nonphysical side."
2. Of relationships that are the same for every mass: "there's no resistance in them to flip, and they keep their shape."

TASK
For each physical statement below, apply the rule exactly as it is written and decide what happens to the relationship when it is reflected to the nonphysical side:
- KEEPS: the rule says the relationship keeps its shape.
- TURNS: the rule says the relationship turns around.
- CANT_SAY: the rule as written does not settle it.

Do not guess what the author would like. Use your own knowledge of the physics and the words of the rule, nothing else. If you find yourself needing an extra assumption to decide, answer CANT_SAY or mark UNSURE.

STATEMENTS
F. A fast-moving object is measured shorter along the direction it travels.
E. A moving clock is measured to run slower than one at rest.
G. Mass and energy are two forms of the same thing (E = mc^2).
H. The faster an object moves, the more energy it takes to speed it up further.
O. E^2 = (pc)^2 + (mc^2)^2: a body's energy, its momentum and its rest mass are tied together by one relation.
D. There's no fixed frame of reference. Everything moves relative to everything else.
I. Nothing with mass can reach the speed of light.
N. Wave interference: two waves in opposite phase cancel where they meet.
C. Two observers moving relative to each other don't share a 'now': whether two distant events happen at the same time depends on the distance between the events.
Q. Two synchronized clocks a distance apart time a clock moving past them, and they count more time than the moving clock shows.
R. Escape velocity: the more massive a body, the faster something must move to escape it.
M. Newton's third law: every action has an equal and opposite reaction.
J. Space and time are one continuum.
K. Mass and energy warp space-time; that warping is gravity.
P. The space-time interval between two events is the same for every observer, and along a light ray it is zero.
B. The speed of light is the same for everyone.
L. Friction: two surfaces sliding past each other turn motion into heat, and the motion dies out.
A. The laws of physics are the same for every observer.

ANSWER FORMAT
Exactly one line per statement, in the order given above, and nothing else before or after:
LETTER | KEEPS or TURNS or CANT_SAY | SURE or UNSURE | your reason in under 20 words
```

### Round 3, reader 1's sheet

```
You are taking part in a small blind reading test. Work only from the text in this file.

Working rules: do not use any tools after reading this file, do not open any other file, do not search the web, do not wait or poll. Answer once and stop.

Below is one rule, quoted exactly from a book. ('Movement' is the author's word for the nonphysical reflection of mass.)

RULE
The main difference between the physical and the nonphysical is resistance. That's the rule, or the start of it. Physics already measures resistance to a change in motion. It calls it mass. So you take the world Einstein described and reflect it: keep each relationship, and flip the condition. Resistant becomes receptive, limited becomes limitless, radiating becomes collecting. What comes out the other side is the nonphysical version. Every term reflects; that part always happens. What you have to know is whether the relationship keeps its shape or turns around. If it depends on resistance, or on the distance resistance makes, so that more mass or more separation means more of something, flipping resistant to receptive turns it around: more Movement means less of that thing, or it gets easier instead of harder. If it's an identity or a definition, two names for one thing, the way mass is density times volume and force is mass times acceleration, there's nothing to turn around, even with mass in it; the terms reflect and the relationship keeps its shape. That's the one rule.

THREE MORE SENTENCES FROM THE SAME AUTHOR, ABOUT THE SAME RULE
1. "Distance is what resistance makes, and there is none on the nonphysical side."
2. Of relationships that are the same for every mass: "Nobody pays for them. They're the same for every mass, so there's no resistance in them to flip, and they keep their shape."
3. Of a relationship every observer meets the same: it "looks like it should turn around because distance and time sit inside it, yet nobody pays a resistance cost for it."

TASK
For each physical statement below, apply the rule exactly as it is written and decide what happens to the relationship when it is reflected to the nonphysical side:
- KEEPS: the rule says the relationship keeps its shape.
- TURNS: the rule says the relationship turns around.
- CANT_SAY: the rule as written does not settle it.

Do not guess what the author would like. Use your own knowledge of the physics and the words of the rule, nothing else. If you find yourself needing an extra assumption to decide, answer CANT_SAY or mark UNSURE.

STATEMENTS
G. Mass and energy are two forms of the same thing (E = mc^2).
R. Escape velocity: the more massive a body, the faster something must move to escape it.
A. The laws of physics are the same for every observer.
B. The speed of light is the same for everyone.
C. Two observers moving relative to each other don't share a 'now': whether two distant events happen at the same time depends on the distance between the events.
I. Nothing with mass can reach the speed of light.
N. Wave interference: two waves in opposite phase cancel where they meet.
L. Friction: two surfaces sliding past each other turn motion into heat, and the motion dies out.
H. The faster an object moves, the more energy it takes to speed it up further.
K. Mass and energy warp space-time; that warping is gravity.
Q. Two synchronized clocks a distance apart time a clock moving past them, and they count more time than the moving clock shows.
P. The space-time interval between two events is the same for every observer, and along a light ray it is zero.
D. There's no fixed frame of reference. Everything moves relative to everything else.
M. Newton's third law: every action has an equal and opposite reaction.
F. A fast-moving object is measured shorter along the direction it travels.
E. A moving clock is measured to run slower than one at rest.
O. E^2 = (pc)^2 + (mc^2)^2: a body's energy, its momentum and its rest mass are tied together by one relation.
J. Space and time are one continuum.

ANSWER FORMAT
Exactly one line per statement, in the order given above, and nothing else before or after:
LETTER | KEEPS or TURNS or CANT_SAY | SURE or UNSURE | your reason in under 20 words
```

### Round 4, reader 1's sheet

```
You are taking part in a small blind reading test. Work only from the text in this file.

Working rules: do not use any tools after reading this file, do not open any other file, do not search the web, do not wait or poll. Answer once and stop.

Below is one rule, quoted exactly from a book. ('Movement' is the author's word for the nonphysical reflection of mass.)

RULE
The main difference between the physical and the nonphysical is resistance. That's the rule, or the start of it. Physics already measures resistance to a change in motion. It calls it mass. So you take the world Einstein described and reflect it: keep each relationship, and flip the condition. Resistant becomes receptive, limited becomes limitless, radiating becomes collecting. What comes out the other side is the nonphysical version. Every term reflects; that part always happens. What you have to know is whether the relationship keeps its shape or turns around. If it depends on resistance, or on the distance resistance makes, so that more mass or more separation means more of something, flipping resistant to receptive turns it around: more Movement means less of that thing, or it gets easier instead of harder. If it's an identity or a definition, two names for one thing, the way mass is density times volume and force is mass times acceleration, there's nothing to turn around, even with mass in it; the terms reflect and the relationship keeps its shape. That's the one rule.

TASK
For each physical statement below, apply the rule exactly as it is written and decide what happens to the relationship when it is reflected to the nonphysical side:
- KEEPS: the rule says the relationship keeps its shape.
- TURNS: the rule says the relationship turns around.

Do not guess what the author would like. Use your own knowledge of the physics and the words of the rule, nothing else. You must choose KEEPS or TURNS for every statement, whichever the words of the rule support better. If the rule leaves you in doubt, still choose, and mark UNSURE.

STATEMENTS
R. Escape velocity: the more massive a body, the faster something must move to escape it.
O. E^2 = (pc)^2 + (mc^2)^2: a body's energy, its momentum and its rest mass are tied together by one relation.
L. Friction: two surfaces sliding past each other turn motion into heat, and the motion dies out.
H. The faster an object moves, the more energy it takes to speed it up further.
J. Space and time are one continuum.
A. The laws of physics are the same for every observer.
E. A moving clock is measured to run slower than one at rest.
D. There's no fixed frame of reference. Everything moves relative to everything else.
K. Mass and energy warp space-time; that warping is gravity.
F. A fast-moving object is measured shorter along the direction it travels.
N. Wave interference: two waves in opposite phase cancel where they meet.
P. The space-time interval between two events is the same for every observer, and along a light ray it is zero.
M. Newton's third law: every action has an equal and opposite reaction.
Q. Two synchronized clocks a distance apart time a clock moving past them, and they count more time than the moving clock shows.
I. Nothing with mass can reach the speed of light.
C. Two observers moving relative to each other don't share a 'now': whether two distant events happen at the same time depends on the distance between the events.
G. Mass and energy are two forms of the same thing (E = mc^2).
B. The speed of light is the same for everyone.

ANSWER FORMAT
Exactly one line per statement, in the order given above, and nothing else before or after:
LETTER | KEEPS or TURNS | SURE or UNSURE | your reason in under 20 words
```

### Round 5, reader 1's sheet

```
You are taking part in a small blind reading test. Work only from the text in this file.

Working rules: do not use any tools after reading this file, do not open any other file, do not search the web, do not wait or poll. Answer once and stop.

Below is one rule, quoted exactly from a book. ('Movement' is the author's word for the nonphysical reflection of mass.)

RULE
The main difference between the physical and the nonphysical is resistance. That's the rule, or the start of it. Physics already measures resistance to a change in motion. It calls it mass. So you take the world Einstein described and reflect it: keep each relationship, and flip the condition. Resistant becomes receptive, limited becomes limitless, radiating becomes collecting. What comes out the other side is the nonphysical version. Every term reflects; that part always happens. What you have to know is whether the relationship keeps its shape or turns around. If it depends on resistance, or on the distance resistance makes, so that more mass or more separation means more of something, flipping resistant to receptive turns it around: more Movement means less of that thing, or it gets easier instead of harder. If it's an identity or a definition, two names for one thing, the way mass is density times volume and force is mass times acceleration, there's nothing to turn around, even with mass in it; the terms reflect and the relationship keeps its shape. That's the one rule.

THREE MORE SENTENCES FROM THE SAME AUTHOR, ABOUT THE SAME RULE
1. "Distance is what resistance makes, and there is none on the nonphysical side."
2. Of relationships that are the same for every mass: "Nobody pays for them. They're the same for every mass, so there's no resistance in them to flip, and they keep their shape."
3. Of a relationship every observer meets the same: it "looks like it should turn around because distance and time sit inside it, yet nobody pays a resistance cost for it."

TASK
For each physical statement below, apply the rule exactly as it is written and decide what happens to the relationship when it is reflected to the nonphysical side:
- KEEPS: the rule says the relationship keeps its shape.
- TURNS: the rule says the relationship turns around.

Do not guess what the author would like. Use your own knowledge of the physics and the words of the rule, nothing else. You must choose KEEPS or TURNS for every statement, whichever the words of the rule support better. If the rule leaves you in doubt, still choose, and mark UNSURE.

STATEMENTS
G. Mass and energy are two forms of the same thing (E = mc^2).
R. Escape velocity: the more massive a body, the faster something must move to escape it.
A. The laws of physics are the same for every observer.
B. The speed of light is the same for everyone.
C. Two observers moving relative to each other don't share a 'now': whether two distant events happen at the same time depends on the distance between the events.
I. Nothing with mass can reach the speed of light.
N. Wave interference: two waves in opposite phase cancel where they meet.
L. Friction: two surfaces sliding past each other turn motion into heat, and the motion dies out.
H. The faster an object moves, the more energy it takes to speed it up further.
K. Mass and energy warp space-time; that warping is gravity.
Q. Two synchronized clocks a distance apart time a clock moving past them, and they count more time than the moving clock shows.
P. The space-time interval between two events is the same for every observer, and along a light ray it is zero.
D. There's no fixed frame of reference. Everything moves relative to everything else.
M. Newton's third law: every action has an equal and opposite reaction.
F. A fast-moving object is measured shorter along the direction it travels.
E. A moving clock is measured to run slower than one at rest.
O. E^2 = (pc)^2 + (mc^2)^2: a body's energy, its momentum and its rest mass are tied together by one relation.
J. Space and time are one continuum.

ANSWER FORMAT
Exactly one line per statement, in the order given above, and nothing else before or after:
LETTER | KEEPS or TURNS | SURE or UNSURE | your reason in under 20 words
```

## The prediction files, as written before each set of readers started

### key.txt

```
PRE-REGISTERED KEY, written before any reader was started: 2026-12-01T07:48:43
Printed verdicts (Book 1 pp. 116-121, Book 3 ch. 14):
Group 1, clean calls by the rule (prediction: readers agree with each other and with the book):
  A keeps, B keeps, C turns, D keeps, E keeps, F keeps, H turns, I turns, J keeps, L turns, M keeps
Group 2, the author's declared call (prediction: readers split or go the other way):
  G keeps, K keeps
Group 3, rows I think need a reading (prediction: readers scatter):
  N turns, O keeps, P keeps
Probes, rows the book stops (prediction: the bare rule does NOT stop them):
  Q printed 'stops' (bare rule expected: keeps, same law as E), R printed 'stop, no partner' (bare rule expected: turns)
Scoring rule fixed now: a row counts as 'reproduced' only if at least 4 of 5 readers give the printed answer. CANT_SAY counts as not giving it.
```

### key2.txt

```
ROUND 2 PRE-REGISTRATION, written before any round-2 reader was started: 2026-12-01T07:52:26
Only change from round 1: two printed sentences added (Book 1 p. 119 'Distance is what resistance makes, and there is none on the nonphysical side'; p. 116 'there's no resistance in them to flip, and they keep their shape', said of relationships that are the same for every mass). Same instructions, same 18 statements, fresh readers, new shuffles.
Round 1 result (5 readers, p. 20 paragraph only): unanimous on G keeps, H turns, I turns, L turns, O keeps (match print); K turns 5/5 (print keeps, author's declared call); R turns 5/5 (print stops); CANT_SAY 5/5 on A B C D E F M N Q; J 3 keeps / 2 cant; P 1 keeps / 4 cant.
Round 2 predictions:
  E, F -> KEEPS (>=4/5).  A, B, D, M, J, P -> KEEPS (>=4/5).  C -> TURNS (>=4/5).
  N (interference): readers will NOT give the printed TURNS; they will say KEEPS or CANT_SAY.
  Q (two clocks): split between TURNS and KEEPS; nobody can give the printed 'stops' because the sheet has no such option except CANT_SAY.
  G, H, I, L, O unchanged. K still TURNS. R still TURNS.
Scoring rule unchanged: reproduced = at least 4 of 5 give the printed answer.
```

### key3.txt

```
ROUND 3 PRE-REGISTRATION, written before any round-3 reader was started: 2026-12-01T07:55:29
Only change from round 2: sentence 2 now carries its first three words from Book 1 p. 116 ('Nobody pays for them.'), and a third sentence is added from Book 3 ch. 4 ('looks like it should turn around because distance and time sit inside it, yet nobody pays a resistance cost for it', said there of the space-time interval). Same instructions, same 18 statements, fresh readers, new shuffles.
Round 2 result (5 readers): reproduced (>=4/5 printed answer) A B C D G H I J L M O P = 12 of 16. Not reproduced: E dilation 3/5 keeps, F contraction 0/5 keeps (4 cant, 1 turns), N interference 0/5 turns, K gravity 0/5 keeps (5 turns). Probes: Q two clocks 4 turns 1 cant; R escape velocity 5 turns.
Round 3 predictions:
  E -> KEEPS (>=4/5). F -> KEEPS (>=4/5).
  C simultaneity stays TURNS (>=4/5). Risk I am watching: 'nobody pays' gets applied to C and it drops.
  N still not the printed TURNS. K still TURNS 5/5. R still TURNS. Q split.
  A B D G H I J L M O P unchanged.
Scoring rule unchanged.
```

### key4.txt

```
ROUNDS 4 AND 5 PRE-REGISTRATION, written before any round-4 or round-5 reader was started: 2026-12-01T07:59:59
Round 3 result (5 readers, paragraph + three printed sentences, may decline): reproduced (>=4/5 printed answer) A B D G H I J L M O P = 11 of 16. Not reproduced: C simultaneity 3/5 turns (2 keeps, both citing 'nobody pays'), E dilation 2/5 keeps (1 turns, 2 cant), F contraction 2/5 keeps (1 turns, 2 cant), N interference 0/5 turns (2 keeps, 3 cant), K gravity 0/5 keeps (5 turns). Probes: Q two clocks 2 keeps 1 turns 2 cant; R escape velocity 5 turns.
My round 3 predictions that were wrong: E >=4/5 keeps (got 2/5), F >=4/5 keeps (got 2/5), C stays >=4/5 turns (got 3/5; the risk I named happened).

Why two more rounds: every round so far told readers to answer CANT_SAY if they needed an extra assumption. Book 1 p. 117 describes blind runs given 'the physics list and the rule'; nothing there says the models could decline. So the one thing changed now is the instruction: readers must choose KEEPS or TURNS.
  Round 4 = round 1 sheets (p. 20 paragraph only), must choose. Same shuffles as round 1, fresh readers.
  Round 5 = round 3 sheets (paragraph + three printed sentences), must choose. Same shuffles as round 3, fresh readers.
Scoring rule unchanged: reproduced = at least 4 of 5 give the printed answer.

Round 4 predictions (paragraph only, must choose):
  A B D J M O P G -> KEEPS (>=4/5), by the default 'no mass in it, nothing to turn'.
  E -> KEEPS (>=4/5). F -> KEEPS but shaky (I expect 3/5 or more; not confident of 4).
  C -> TURNS (>=4/5). H I L -> TURNS 5/5.
  K -> TURNS 5/5 (not the printed keeps). N -> KEEPS (not the printed turns).
  Probes: R TURNS 5/5; Q split.
  Expected reproduced: 13 or 14 of 16.
Round 5 predictions (paragraph + three sentences, must choose):
  Same as round 4, except C may drop to 3/5 again because of 'nobody pays'.
  Expected reproduced: 12 to 14 of 16.
My record on these predictions has been poor (rounds 1 to 3), so these are stated to be checked, not trusted.
```

## Every reader's answers

### Round 1


Reader 1

- A | CANT_SAY | SURE | A symmetry principle with no mass, resistance or separation. The rule does not settle it.
- B | CANT_SAY | SURE | A constancy claim with no mass or resistance. The rule does not settle it.
- C | CANT_SAY | UNSURE | Simultaneity depends on distance between events. That distance is not made by resistance, so the rule does not settle it.
- D | CANT_SAY | SURE | A statement about relativity of motion with no resistance in it. The rule is silent.
- E | CANT_SAY | UNSURE | Time dilation depends on speed, not on mass or resistance. The rule does not settle it.
- F | CANT_SAY | UNSURE | Length contraction depends on speed, not on mass or resistance. The rule does not settle it.
- G | KEEPS | SURE | Mass and energy as two forms of one thing is an identity. There is nothing to turn around.
- H | TURNS | SURE | Needing more energy to speed up is growing resistance to a change in motion. More mass-like resistance gives more of the effect, so it turns.
- I | TURNS | UNSURE | The barrier at light speed comes from mass resisting acceleration, so the receptive flip turns it around.
- J | CANT_SAY | UNSURE | There is no mass or resistance here. "One continuum" could be read as an identity, but the rule does not say so.
- K | TURNS | UNSURE | More mass means more warping, which is more of something from mass. That depends on resistance, so it turns.
- L | TURNS | UNSURE | Friction is resistance to motion, so the receptive reflection turns it around. The rule does not name friction.
- M | CANT_SAY | UNSURE | A force-pair symmetry. It is not clearly an identity or resistance-based, so the rule does not settle it.
- N | CANT_SAY | SURE | Wave interference has no mass or resistance in it. The rule does not apply.
- O | KEEPS | UNSURE | It is an identity tying energy, momentum and mass together. The rule says identities keep their shape even with mass in them.
- P | CANT_SAY | UNSURE | An invariance statement with no mass or resistance. The rule does not settle it.
- Q | CANT_SAY | UNSURE | A clock-timing relation depending on speed, not on mass or resistance. The rule does not settle it.
- R | TURNS | SURE | More mass means a higher escape speed. That depends on resistance, so flipping resistant to receptive turns it around.

Reader 2

- A | CANT_SAY | SURE | An invariance principle with no mass or resistance dependence, so the rule is silent.
- B | CANT_SAY | SURE | An invariance claim with no resistance dependence, so the rule gives no verdict.
- C | CANT_SAY | UNSURE | It depends on the distance between events, but that distance is not made by resistance.
- D | CANT_SAY | SURE | No mass or resistance dependence is stated, so the rule doesn't settle it.
- E | CANT_SAY | SURE | Time dilation depends on relative speed, not on mass or resistance.
- F | CANT_SAY | SURE | Length contraction depends on speed, not on mass or resistance, and is not an identity.
- G | KEEPS | SURE | The statement says mass and energy are two names for one thing, so it is an identity.
- H | TURNS | SURE | Resistance to a change in motion is mass, so the effort flips to easier.
- I | TURNS | SURE | The barrier comes from mass as resistance, so more Movement makes it easier.
- J | KEEPS | UNSURE | It reads as one thing under two names, so it is a definition-like identity.
- K | TURNS | UNSURE | Warping grows with more mass, so it depends on mass and flips.
- L | TURNS | SURE | Friction is resistance, so flipping resistant to receptive turns it around.
- M | CANT_SAY | UNSURE | It is neither a definition nor tied to resistance, so the rule doesn't settle it.
- N | CANT_SAY | SURE | Wave cancellation has no mass or resistance dependence, so the rule is silent.
- O | KEEPS | UNSURE | A single relation tying quantities together reads as an identity, though it contains mass.
- P | CANT_SAY | SURE | An invariant with no mass or resistance dependence, so the rule is silent.
- Q | CANT_SAY | SURE | A clock-timing comparison with no mass or resistance dependence, so the rule gives no verdict.
- R | TURNS | SURE | More mass means more speed needed, so it depends on mass and flips.

Reader 3

- A | CANT_SAY | SURE | A symmetry principle, neither a resistance relation nor a definition.
- B | CANT_SAY | SURE | Invariance of light speed involves no resistance, no mass-scaling, and is not a definition.
- C | CANT_SAY | UNSURE | Depends on separation, but the rule only covers distance that resistance makes.
- D | CANT_SAY | SURE | A statement about frames; no resistance dependence or definition.
- E | CANT_SAY | SURE | Depends on speed, not on mass or resistance; the rule doesn't address it.
- F | CANT_SAY | SURE | Length contraction depends on speed, not resistance.
- G | KEEPS | SURE | Identity of mass and energy; the rule says terms reflect and the shape stays.
- H | TURNS | SURE | Resistance to changing motion grows with speed; flipping makes it easier instead.
- I | TURNS | SURE | Rests on resistance, with more mass making the limit harder; flipping makes it easier.
- J | KEEPS | UNSURE | Reads as an identity, two names for one thing; the rule's identity clause arguably applies.
- K | TURNS | UNSURE | More mass means more warping, so flipping resistant to receptive reverses it.
- L | TURNS | UNSURE | Friction is resistance and motion dying out is the harder direction; flipping reverses it.
- M | CANT_SAY | SURE | Reciprocity of forces; the rule doesn't settle it.
- N | CANT_SAY | SURE | Phase cancellation has nothing to do with resistance or identity.
- O | KEEPS | UNSURE | A defining relation among energy, momentum and mass; the rule says identities keep shape.
- P | CANT_SAY | UNSURE | Invariance of the interval isn't clearly a resistance relation or a definition.
- Q | CANT_SAY | UNSURE | About clock separation and timing; the rule doesn't clearly cover it.
- R | TURNS | SURE | More mass means harder to escape; flipping gives less speed needed.

Reader 4

- A | CANT_SAY | UNSURE | A symmetry principle, neither resistance-dependent nor an identity.
- B | CANT_SAY | UNSURE | No resistance or identity; the rule as written doesn't settle it.
- C | CANT_SAY | UNSURE | Depends on separation, but not the distance resistance makes; rule doesn't settle it.
- D | CANT_SAY | UNSURE | Statement about frames; neither resistance-dependent nor an identity.
- E | CANT_SAY | UNSURE | Speed-dependent effect with no mass or resistance stated; rule doesn't cover it.
- F | CANT_SAY | UNSURE | Speed-dependent measurement effect; no resistance or identity stated.
- G | KEEPS | SURE | E = mc^2 is an identity, two names for one thing, even with mass in it.
- H | TURNS | SURE | Depends on resistance (mass): more speed means more energy needed, so receptive flips it.
- I | TURNS | UNSURE | Barrier rests on mass resisting acceleration; flipping resistant to receptive reverses it.
- J | CANT_SAY | UNSURE | Structural claim, neither resistance-dependent nor clearly a definition.
- K | TURNS | SURE | More mass means more warping or gravity; resistance-based more-of-something flips.
- L | TURNS | UNSURE | Friction is resistance to sliding motion; receptive reverses it, but rule is not explicit.
- M | CANT_SAY | UNSURE | Action-reaction symmetry; not clearly resistance-dependent or a definition.
- N | CANT_SAY | UNSURE | Wave cancellation involves no mass or resistance; rule doesn't settle it.
- O | KEEPS | SURE | One relation tying quantities together is an identity; terms reflect, shape stays.
- P | KEEPS | UNSURE | Invariant interval resembles a definition; no resistance involved, though rule doesn't name it.
- Q | CANT_SAY | UNSURE | Clock comparison effect; no resistance or identity involved.
- R | TURNS | SURE | More mass means higher escape speed; flipping to receptive gives less.

Reader 5

- A | CANT_SAY | SURE | Sameness of laws for observers has no resistance or identity content.
- B | CANT_SAY | SURE | Invariance of c involves neither resistance nor separation; the rule says nothing about it.
- C | CANT_SAY | UNSURE | Depends on separation, but the rule does not say this separation is made by resistance.
- D | CANT_SAY | SURE | Relativity of motion is not a resistance or identity relation; the rule is silent.
- E | CANT_SAY | UNSURE | Time dilation is not clearly a resistance or identity relation as written.
- F | CANT_SAY | UNSURE | Contraction is not clearly a resistance or identity relation as written.
- G | KEEPS | SURE | Mass and energy are two names for one thing, so it is an identity.
- H | TURNS | UNSURE | Growing inertia with speed is resistance getting harder, so it flips to easier.
- I | TURNS | SURE | The barrier is mass resistance growing without limit; flipping it makes the limit easier.
- J | KEEPS | SURE | Space and time as one continuum is an identity, two names for one thing.
- K | TURNS | UNSURE | More mass means more warping, a more-mass-more-something relation that flips.
- L | TURNS | SURE | Friction is resistance turning motion into heat; flipping resistant to receptive reverses it.
- M | CANT_SAY | SURE | Action and reaction is not covered by the rule's two cases.
- N | CANT_SAY | SURE | Interference is neither resistance-dependent nor an identity per the rule.
- O | KEEPS | SURE | One relation tying energy, momentum and mass is a definitional identity.
- P | CANT_SAY | UNSURE | Interval invariance is not clearly an identity or a resistance relation.
- Q | CANT_SAY | UNSURE | Separation is present, but the rule does not say if it is separation resistance makes.
- R | TURNS | SURE | More mass means more speed needed; the rule says more mass gives more of something, so it flips.

### Round 2


Reader 1

- A | KEEPS | SURE | It is the same for every observer and every mass, so it keeps its shape.
- B | KEEPS | SURE | It is the same for everyone and every mass, so there is no resistance in it to flip.
- C | TURNS | SURE | Simultaneity depends on the distance between events. Distance is what resistance makes, so it flips.
- D | KEEPS | SURE | It holds for every observer and every mass, with no resistance in it to flip.
- E | KEEPS | UNSURE | The effect is the same for every mass, so there is no resistance in it to flip.
- F | CANT_SAY | UNSURE | Length measures distance, which the rule says resistance makes, but the effect is the same for every mass.
- G | KEEPS | SURE | It is an identity: two names for one thing, so the terms reflect and the shape holds.
- H | TURNS | SURE | More speed means more energy needed, which is resistance. Flipped, it gets easier.
- I | TURNS | UNSURE | The limit comes from resistance growing with speed. Flipped, the limit would not hold.
- J | KEEPS | UNSURE | It is a statement of identity, one continuum under two names, with no resistance involved.
- K | TURNS | UNSURE | More mass means more warping, which is a resistance-driven, more-of-something relation. Flipped, it turns around.
- L | TURNS | SURE | Friction is resistance to motion. Flipped, motion is not dissipated.
- M | KEEPS | UNSURE | It is the same for every mass, with no resistance in it to flip.
- N | CANT_SAY | UNSURE | No mass or resistance is involved, and the rule does not address waves.
- O | KEEPS | UNSURE | It is a definitional relation among energy, momentum and mass, so there is nothing to turn around.
- P | KEEPS | SURE | It is an invariant for all observers, the same for every mass.
- Q | TURNS | UNSURE | It rests on separated clocks and distance, which the rule says has none on the nonphysical side.
- R | TURNS | SURE | More mass means more separation and a higher escape speed. Flipped, more Movement means less.

Reader 2

- A | KEEPS | SURE | The same for every observer and every mass, so there is no resistance to flip.
- B | KEEPS | SURE | The same for everyone and every mass, so there is no resistance to flip.
- C | TURNS | SURE | Simultaneity depends on the distance between events, and distance is what resistance makes.
- D | KEEPS | SURE | Holds for every mass equally, so there is no resistance in it to flip.
- E | KEEPS | UNSURE | Same for every mass, so there is no resistance to flip, though it involves time and speed.
- F | CANT_SAY | UNSURE | Same for every mass, yet it concerns distance (length), which the rule says resistance makes. The rule doesn't settle it.
- G | KEEPS | SURE | An identity between two names for one thing, so the terms reflect and the shape stays.
- H | TURNS | SURE | Growing resistance to further acceleration is mass-dependent resistance, so flipping resistant to receptive reverses it.
- I | TURNS | SURE | The limit comes from mass resisting acceleration, so the receptive flip reverses it.
- J | KEEPS | UNSURE | Reads as a definition or identity (two names for one continuum), but distance is involved.
- K | TURNS | SURE | More mass means more warping, so the receptive flip means less.
- L | TURNS | SURE | Friction is resistance itself, so the flip turns it around.
- M | KEEPS | UNSURE | Holds for every mass, so there is nothing to flip, though the rule doesn't name it.
- N | CANT_SAY | UNSURE | Involves no mass or resistance, and the rule doesn't address it without an extra assumption.
- O | KEEPS | UNSURE | A defining relation tying quantities together, which reads as identity-like, though it is not explicitly listed.
- P | KEEPS | SURE | An invariant identical for every observer and every mass, with no resistance in it.
- Q | CANT_SAY | UNSURE | Depends on a separation between clocks, but the effect is mass-independent, so the rule conflicts with itself.
- R | TURNS | SURE | More mass means more of something (escape speed), so the flip reverses it.

Reader 3

- A | KEEPS | SURE | Same for every observer and every mass; nothing to flip.
- B | KEEPS | SURE | Same for everyone; no resistance involved.
- C | TURNS | SURE | Explicitly depends on the distance between events; distance is what resistance makes.
- D | KEEPS | SURE | Relativity statement, the same for everything; no resistance in it.
- E | KEEPS | UNSURE | Same for any clock regardless of mass; but it involves distance traveled.
- F | TURNS | UNSURE | Length is distance, which resistance makes; but it is also the same for every mass.
- G | KEEPS | SURE | An identity: two names for one thing.
- H | TURNS | SURE | More mass or speed means more effort; resistance to change in motion flips.
- I | TURNS | SURE | Barrier depends on mass, which is resistance; flipping it reverses the relationship.
- J | KEEPS | UNSURE | A statement of identity, though distance is part of it.
- K | TURNS | SURE | More mass means more warping, so flipping the condition reverses it.
- L | TURNS | SURE | Friction is resistance itself; receptive reverses it.
- M | KEEPS | SURE | Same for every mass; no resistance in it to flip.
- N | KEEPS | UNSURE | Involves no mass or resistance; same for every mass, so shape stays.
- O | KEEPS | SURE | A relation between quantities, much like a definition; the terms reflect and the shape holds.
- P | KEEPS | SURE | Invariance for every observer; no resistance involved.
- Q | TURNS | UNSURE | Depends on separation between the clocks, and distance is what resistance makes.
- R | TURNS | SURE | More mass means more of something; flipping resistant to receptive reverses it.

Reader 4

- A | KEEPS | SURE | The same for every observer and every mass, so there is no resistance to flip.
- B | KEEPS | SURE | Same for everyone and every mass; no resistance in it to flip.
- C | TURNS | SURE | Simultaneity depends on the distance between events, which resistance makes, so it flips.
- D | KEEPS | UNSURE | Relational statement with no mass or resistance in it, so nothing to flip.
- E | CANT_SAY | UNSURE | Depends on relative speed, not mass or separation; the rule as written doesn't settle it.
- F | CANT_SAY | UNSURE | Depends on speed and distance along the path, but the rule doesn't clearly settle it.
- G | KEEPS | SURE | An identity, two names for one thing, so the shape stays.
- H | TURNS | SURE | Growing resistance to being sped up is the resistance case; receptive gives easier.
- I | TURNS | SURE | The barrier comes from mass as resistance; receptive Movement has no such limit.
- J | KEEPS | UNSURE | A definition or identity (two names for one thing), so the shape stays.
- K | TURNS | SURE | More mass means more warping; resistance flips this.
- L | TURNS | SURE | Friction is resistance itself, so flipping resistant to receptive reverses it.
- M | KEEPS | SURE | Same for every mass, so no resistance in it to flip.
- N | CANT_SAY | SURE | Wave cancellation involves no mass or resistance; the rule doesn't address it.
- O | KEEPS | UNSURE | An identity tying energy, momentum and mass together, so the terms reflect and the shape stays.
- P | KEEPS | SURE | An invariant that holds for every observer and every mass, with no resistance to flip.
- Q | TURNS | UNSURE | The result depends on the separation between the two clocks, which resistance makes.
- R | TURNS | SURE | More mass means more of something (speed needed), so resistance flips and it turns around.

Reader 5

- A | KEEPS | SURE | The same for every observer, so there is no resistance to flip.
- B | KEEPS | SURE | The same for everyone, so the rule says it keeps its shape.
- C | TURNS | SURE | Depends on the distance between events, which resistance makes; the rule says it flips.
- D | KEEPS | UNSURE | The same for every observer, so it has no resistance to flip.
- E | CANT_SAY | UNSURE | Time dilation is neither a stated identity nor clearly a mass- or separation-scaling relation.
- F | CANT_SAY | UNSURE | Length contraction involves distance, but the rule does not say whether it is a resistance relationship or an identity.
- G | KEEPS | SURE | An identity with mass in it; the terms reflect and the relationship keeps its shape.
- H | TURNS | SURE | Describes resistance to acceleration; flipping makes it easier, not harder.
- I | TURNS | SURE | Depends on mass as resistance; flipping resistant to receptive reverses the speed-limit relationship.
- J | CANT_SAY | UNSURE | Might be an identity, but it involves distance, which the rule says is made by resistance.
- K | TURNS | SURE | More mass means more warping, so it depends on resistance and flips.
- L | TURNS | SURE | Friction is resistance to motion; flipping it makes motion get easier instead of dying out.
- M | KEEPS | SURE | The same for every mass, so there is no resistance to flip.
- N | CANT_SAY | UNSURE | Involves neither mass nor distance explicitly, and it is not an identity; the rule does not settle it.
- O | KEEPS | UNSURE | An identity-style relation tying quantities together; the terms reflect and the shape holds.
- P | KEEPS | SURE | The same for every observer, so there is no resistance to flip.
- Q | TURNS | UNSURE | The measurement depends on the separation between the clocks, and the rule says more separation flips.
- R | TURNS | SURE | More mass means more speed needed, and flipping resistant to receptive reverses it.

### Round 3


Reader 1

- A | KEEPS | SURE | Same for every observer, so nobody pays a resistance cost.
- B | KEEPS | SURE | Same for every observer, so there is no resistance in it to flip.
- C | KEEPS | UNSURE | Distance sits inside it, but every observer meets it the same, so nobody pays (sentence 3).
- D | KEEPS | UNSURE | A statement of equivalence among observers with no resistance cost.
- E | KEEPS | UNSURE | An observer-relative effect with no resistance cost, like sentence 3.
- F | KEEPS | UNSURE | An observer-relative effect with no resistance cost, like sentence 3.
- G | KEEPS | SURE | An identity between mass and energy; the rule says identities keep their shape.
- H | TURNS | SURE | More energy to speed up is the resistance cost, so it turns around.
- I | TURNS | SURE | Depends on mass resisting acceleration, so the flip reverses it.
- J | CANT_SAY | UNSURE | Space is distance, which resistance makes, but the rule doesn't say what happens to the continuum.
- K | TURNS | UNSURE | More mass means more warping, which depends on mass and the distance it makes.
- L | TURNS | SURE | Friction is resistance itself, so flipping it reverses it.
- M | CANT_SAY | UNSURE | It is neither an obvious resistance relation nor a stated identity.
- N | CANT_SAY | UNSURE | Involves no mass, resistance or identity, so the rule as written doesn't settle it.
- O | KEEPS | SURE | A definitional relation tying energy, momentum and mass together, so it keeps its shape.
- P | KEEPS | SURE | An invariant every observer agrees on, so nothing is paid and it keeps its shape.
- Q | KEEPS | UNSURE | An observer-relative effect with no mass cost; the same for every observer, like sentence 3.
- R | TURNS | SURE | More mass means more of something (escape speed), so flipping resistant to receptive turns it around.

Reader 2

- A | KEEPS | SURE | The same for every observer and every mass, so there is no resistance to flip.
- B | KEEPS | SURE | Every observer meets it the same; nobody pays a resistance cost for it.
- C | TURNS | SURE | Simultaneity depends on the distance between events, which is distance resistance makes.
- D | KEEPS | SURE | A statement about every observer alike; no mass or resistance in it, so nothing to flip.
- E | TURNS | UNSURE | Depends on motion across distance, which resistance makes; the rule never names clocks directly.
- F | TURNS | UNSURE | Length along the direction of travel is distance resistance makes, so it turns around.
- G | KEEPS | SURE | Mass and energy are two names for one thing, an identity, so the terms reflect and the shape stays.
- H | TURNS | SURE | Resistance to speeding up grows with speed; receptive makes it easier instead of harder.
- I | TURNS | UNSURE | The limit exists because of mass, which is resistance, so receptive reverses it.
- J | KEEPS | UNSURE | A statement of identity (space and time are one thing) with no resistance in it.
- K | TURNS | UNSURE | More mass means more warping, which is more of something, so flipping resistant to receptive turns it around.
- L | TURNS | SURE | Friction is resistance itself; flipping resistant to receptive reverses it.
- M | KEEPS | SURE | Same for every mass; nobody pays for it, so there is no resistance to flip.
- N | KEEPS | SURE | Pure wave relation with no mass or resistance, so nothing to flip.
- O | KEEPS | UNSURE | An identity tying energy, momentum and mass together, so the terms reflect and the shape stays.
- P | KEEPS | SURE | Invariant every observer meets alike, with no resistance cost, even though distance and time sit inside it.
- Q | TURNS | UNSURE | Depends on the distance between the clocks, which is the distance resistance makes.
- R | TURNS | SURE | More mass means more of something (the speed needed), so it turns around.

Reader 3

- A | KEEPS | SURE | Same for every observer; nothing to flip.
- B | KEEPS | SURE | Same for every observer, so no resistance to flip.
- C | TURNS | UNSURE | Depends on the distance between events; distance is what resistance makes, so it flips.
- D | KEEPS | SURE | Same for every observer; no mass involved, so nobody pays and it keeps its shape.
- E | CANT_SAY | UNSURE | Observer-relative effect not tied to mass or distance; the rule doesn't settle it.
- F | CANT_SAY | UNSURE | Observer-relative speed effect; the rule gives no mass or distance dependence to flip.
- G | KEEPS | SURE | E=mc^2 is an identity, two names for one thing, so it keeps its shape.
- H | TURNS | SURE | Growing cost to accelerate is resistance; flipped, it gets easier.
- I | TURNS | SURE | Mass is the resistance that blocks reaching c; receptive flips the limit.
- J | KEEPS | UNSURE | Space and time as one continuum reads as an identity, two names for one thing.
- K | TURNS | SURE | Gravity grows with mass; more mass means more warping, so flipping reverses it.
- L | TURNS | SURE | Friction is resistance to motion; flipping resistant to receptive reverses it.
- M | KEEPS | UNSURE | Equal and opposite for every mass; no resistance in it to flip.
- N | CANT_SAY | SURE | Wave cancellation involves neither mass, resistance nor distance cost; the rule doesn't settle it.
- O | KEEPS | SURE | A defining relation among energy, momentum and mass; the terms reflect and the shape is kept.
- P | KEEPS | SURE | Every observer meets the same interval; distance and time inside, yet no cost.
- Q | CANT_SAY | UNSURE | Compares clocks across a distance, but the rule doesn't say whether it counts.
- R | TURNS | SURE | More mass means more speed needed; flipped, more Movement means less.

Reader 4

- A | KEEPS | SURE | Same for every observer, so nobody pays a resistance cost and the shape holds.
- B | KEEPS | SURE | Every observer meets it the same; distance and time sit inside it, yet nobody pays a cost.
- C | TURNS | UNSURE | Simultaneity disagreement grows with separation, which resistance makes, so flipping resistant to receptive turns it around.
- D | KEEPS | UNSURE | Pure relativity of motion has no mass or resistance in it, so nothing flips.
- E | CANT_SAY | UNSURE | Observer-relative clock rate. It is no identity, mass-free and not shared by all observers, so the rule is silent.
- F | CANT_SAY | UNSURE | An observer-relative measurement. The rule doesn't say whether it counts as resistance or as shared.
- G | KEEPS | SURE | Two names for one thing, an identity, so it keeps its shape.
- H | TURNS | SURE | More speed means more resistance to further acceleration. Resistant becomes receptive, so it gets easier.
- I | TURNS | SURE | The limit comes from mass's resistance, so with receptive Movement the limit turns around.
- J | KEEPS | SURE | A definitional identity: two names for one thing, so the terms reflect and the shape stays.
- K | TURNS | UNSURE | More mass means more warping, so a resistance-dependent relationship turns around.
- L | TURNS | SURE | Friction is resistance to motion; flipped to receptive, motion is gathered rather than lost.
- M | KEEPS | SURE | The same for every mass, so there is no resistance in it to flip.
- N | KEEPS | UNSURE | There is no mass or resistance in wave superposition, so nothing is there to turn around.
- O | KEEPS | SURE | An identity tying energy, momentum and mass, like the rule's examples, so it keeps its shape.
- P | KEEPS | SURE | The interval is the same for every observer, so nobody pays a cost and it keeps its shape.
- Q | CANT_SAY | UNSURE | Observer-dependent clock timing with distance involved. Neither the rule nor its three sentences settle it.
- R | TURNS | SURE | More mass means more speed needed, a resistance relationship, so more Movement means less needed.

Reader 5

- A | KEEPS | SURE | The same for every observer and every mass, so there is no resistance to flip.
- B | KEEPS | SURE | The same for every observer, so nobody pays a resistance cost and the shape holds.
- C | KEEPS | UNSURE | Distance sits inside it, but every observer meets it the same, so sentence 3 applies.
- D | KEEPS | SURE | Holds for every observer and every mass, with no resistance cost.
- E | KEEPS | SURE | Same for every mass and every observer; nobody pays a resistance cost, so it keeps its shape.
- F | KEEPS | SURE | Observer-relative and the same for every mass; no resistance cost, so it keeps its shape.
- G | KEEPS | SURE | Two names for one thing, an identity, so the terms reflect and the shape holds.
- H | TURNS | SURE | More speed means more energy needed to speed up, which is resistance, so it turns around.
- I | TURNS | SURE | Depends on mass resisting; more energy needed means resistance, so it turns around.
- J | KEEPS | SURE | A definition or identity of one continuum, with no resistance in it to flip.
- K | TURNS | UNSURE | More mass means more warping, a mass-dependent relationship, so flipping reverses it.
- L | TURNS | SURE | Friction is resistance itself; flipping resistant to receptive reverses the dying-out of motion.
- M | KEEPS | UNSURE | An equal-and-opposite symmetry that is the same for every mass, with no resistance to flip.
- N | CANT_SAY | UNSURE | Wave cancellation involves no mass or resistance; the rule as written doesn't settle it.
- O | KEEPS | SURE | One relation tying quantities together is an identity or definition, so the terms reflect and the shape holds.
- P | KEEPS | SURE | Every observer gets the same interval, so there is no resistance to flip.
- Q | KEEPS | SURE | Observer-relative clock comparison, same for every mass, with no resistance cost.
- R | TURNS | SURE | More mass means more of something (escape speed); flipping resistant to receptive turns it around.

### Round 4


Reader 1

- A | KEEPS | SURE | This is a symmetry principle with no resistance in it, so it keeps its shape.
- B | KEEPS | SURE | This is a constancy postulate with no resistance in it, so it keeps its shape.
- C | KEEPS | UNSURE | It depends on separation between events, not on the distance resistance makes, so it keeps its shape.
- D | KEEPS | SURE | This is a statement about frames and says nothing about resistance, so it keeps its shape.
- E | KEEPS | UNSURE | It depends on relative velocity, not on mass or resistance, so it keeps its shape.
- F | KEEPS | UNSURE | It is a kinematic relation of velocity and length with no mass in it, so it keeps its shape.
- G | KEEPS | SURE | It is an identity, two names for one thing, so it keeps its shape.
- H | TURNS | SURE | Speeding up gets harder with more energy, which is resistance. Flipped, it gets easier.
- I | TURNS | SURE | The barrier arises from mass, which is resistance, so flipping resistant to receptive turns it around.
- J | KEEPS | SURE | This is a definition-like statement that mentions no resistance, so it keeps its shape.
- K | TURNS | UNSURE | More mass means more warping, so more Movement would mean less of it.
- L | TURNS | UNSURE | Friction is resistance. Reflected, it would become receptive, so motion would not die out.
- M | KEEPS | SURE | Newton's third law is a symmetric relation, not a resistance dependence, so it keeps its shape.
- N | KEEPS | UNSURE | Wave cancellation does not depend on mass or resistance, so it keeps its shape.
- O | KEEPS | SURE | It is an identity tying energy, momentum and mass together, so the shape holds.
- P | KEEPS | SURE | The interval is an invariant definition, so it keeps its shape.
- Q | KEEPS | UNSURE | It is a kinematic timing relation with no mass in it, so it keeps its shape.
- R | TURNS | SURE | More mass means more speed needed; the relationship depends on mass, so reflecting it turns it around.

Reader 2

- A | KEEPS | SURE | Invariance of laws has no resistance dependence; the relationship keeps its shape.
- B | KEEPS | SURE | A constant invariant has no mass or resistance dependence; it keeps its shape.
- C | KEEPS | UNSURE | The simultaneity shift depends on event separation, not the distance resistance makes; ambiguous.
- D | KEEPS | SURE | Relativity of frames involves no resistance; the relationship keeps its shape.
- E | KEEPS | UNSURE | Time dilation depends on relative speed, not on resistance; the rule gives no turning.
- F | KEEPS | UNSURE | Length contraction depends on relative speed, not on resistance or mass; keeps its shape.
- G | KEEPS | SURE | E = mc^2 is an identity, two names for one thing; the terms reflect, the shape holds.
- H | TURNS | SURE | Resistance to a change in motion grows with speed; receptive flips it to getting easier.
- I | TURNS | UNSURE | Mass-resistance grows toward c; receptive flips this, so the limit turns around.
- J | KEEPS | SURE | Space-time unity is a definition or identity; nothing turns around.
- K | TURNS | UNSURE | Gravity scales with mass: more mass, more warping, so flipping resistant to receptive reverses it.
- L | TURNS | SURE | Friction is resistance; flipping resistant to receptive turns the dying-out of motion around.
- M | KEEPS | UNSURE | Action and reaction are symmetric and not resistance-scaled; the terms reflect and the shape holds.
- N | KEEPS | SURE | Interference involves no resistance; the cancellation relationship keeps its shape.
- O | KEEPS | SURE | The energy-momentum relation is an identity tying quantities together; it keeps its shape.
- P | KEEPS | SURE | The interval is an invariant definition and does not depend on resistance.
- Q | KEEPS | SURE | A clock-comparison relationship from speed, with no resistance dependence; it keeps its shape.
- R | TURNS | SURE | More mass means more speed needed to escape; flipping gives easier, not harder.

Reader 3

- A | KEEPS | SURE | A symmetry principle with no resistance or separation dependence.
- B | KEEPS | UNSURE | An invariance statement. It doesn't depend on mass or separation, and it isn't an identity either.
- C | TURNS | SURE | The mismatch in 'now' grows with the distance between events, and the rule says more separation turns it around.
- D | KEEPS | SURE | A symmetry statement with no resistance or distance dependence. The relationship keeps its shape.
- E | KEEPS | UNSURE | The slowing depends on relative speed, not on mass or separation. It's a measurement relation, not a resistance one.
- F | KEEPS | UNSURE | Contraction depends on speed, not on mass or separation. It reads as a relational measurement.
- G | KEEPS | SURE | A definitional identity, two forms of one thing. The rule says nothing turns around.
- H | TURNS | SURE | Growing difficulty of acceleration is resistance. Flipped, it gets easier instead of harder.
- I | TURNS | SURE | It rests on resistance. Mass resists acceleration, so flipping resistant to receptive makes it easier.
- J | KEEPS | SURE | A structural identity, two names for one continuum. Nothing resists, so nothing turns around.
- K | TURNS | SURE | More mass means more warping, which is more of something. The rule says that turns around.
- L | TURNS | SURE | Friction is resistance. Reflected, it becomes collecting or receptive instead of dissipating motion.
- M | KEEPS | UNSURE | A balance identity between action and reaction, with no more-mass-more-of-something dependence.
- N | KEEPS | SURE | Pure phase relationship, with no resistance or separation dependence.
- O | KEEPS | SURE | An identity with mass in it. The rule says such identities keep their shape.
- P | KEEPS | SURE | An invariant definition of the interval, with no resistance or separation dependence.
- Q | KEEPS | UNSURE | The same time-dilation relation as E, and it depends on speed, not directly on mass or separation.
- R | TURNS | SURE | More mass means a higher escape speed. The rule says that turns around, so more Movement means less.

Reader 4

- A | KEEPS | SURE | Same laws for all observers is a symmetry statement with no resistance scaling.
- B | KEEPS | UNSURE | Invariance of c is a postulate, not scaling with mass or distance.
- C | TURNS | UNSURE | Simultaneity mismatch grows with distance between events, which is the separation resistance makes.
- D | KEEPS | SURE | Relativity of frames is a symmetry statement, not resistance-dependent.
- E | KEEPS | UNSURE | Time dilation depends on relative speed, not mass or separation; this reads as a definitional relation.
- F | KEEPS | UNSURE | Contraction follows from speed and geometry, not mass or separation; kinematic definition.
- G | KEEPS | SURE | E = mc^2 is an identity: two names for one thing.
- H | TURNS | SURE | Energy cost of speeding up rises with resistance (mass-energy growth); flipping resistance makes it easier.
- I | TURNS | SURE | The speed limit is resistance growing without bound; flipped, the barrier reverses.
- J | KEEPS | SURE | A unification of two names for one continuum; an identity.
- K | TURNS | UNSURE | More mass gives more curvature, so it scales with resistance; flipped, more Movement gives less.
- L | TURNS | SURE | Friction is resistance dissipating motion; flipped, motion persists or gets easier.
- M | KEEPS | SURE | Equal and opposite pairing is a symmetry/definition, not resistance scaling.
- N | KEEPS | SURE | Superposition and cancellation is structural; no mass or resistance dependence.
- O | KEEPS | SURE | One relation tying energy, momentum, mass is an identity-type equation.
- P | KEEPS | SURE | The interval is a definition/invariant, not a resistance relation; terms reflect, shape stays.
- Q | KEEPS | UNSURE | Same kinematics as time dilation; no mass or separation scaling.
- R | TURNS | SURE | More mass means higher escape speed; flipped, more Movement makes escape easier.

Reader 5

- A | KEEPS | SURE | A symmetry or invariance statement, not dependent on resistance.
- B | KEEPS | UNSURE | An invariance statement with no resistance or mass dependence, so the relationship keeps its shape.
- C | TURNS | SURE | Simultaneity depends on the distance between events, and the rule says distance-dependence turns around.
- D | KEEPS | SURE | A statement about the absence of a fixed frame. No resistance is involved.
- E | KEEPS | UNSURE | A speed-dependent measurement, not resistance-based, so it keeps its shape.
- F | KEEPS | UNSURE | A speed-dependent measurement, not resistance-based. Kinematic, so it keeps its shape.
- G | KEEPS | SURE | An identity, two names for one thing, so nothing turns around.
- H | TURNS | SURE | More speed means more resistance to further acceleration, so it reverses.
- I | TURNS | SURE | Resistance grows without bound toward c, so receptive reverses it.
- J | KEEPS | SURE | A definition or identity of space and time as one continuum.
- K | TURNS | UNSURE | More mass means more warping, which is mass-scaling, so it reverses.
- L | TURNS | SURE | Friction is resistance, and flipping resistant to receptive reverses it.
- M | KEEPS | SURE | A symmetry statement, equal and opposite, with no resistance scaling.
- N | KEEPS | SURE | Superposition involves no resistance or mass dependence.
- O | KEEPS | SURE | A single relation tying quantities together, an identity-like relation.
- P | KEEPS | SURE | An invariant, an identity-type statement with no resistance dependence.
- Q | KEEPS | UNSURE | It depends on relative speed, not resistance. The clocks' separation is only a setup.
- R | TURNS | SURE | More mass means more resistance to escape, so receptive reflection reverses it.

### Round 5


Reader 1

- A | KEEPS | SURE | Same for every observer and every mass. Nothing to pay, so nothing to flip.
- B | KEEPS | SURE | Every observer meets the same value, with no resistance cost in it.
- C | TURNS | UNSURE | Depends on the separation between events, and distance is what resistance makes; it could instead be an observer-invariant relation.
- D | KEEPS | SURE | Holds the same for every observer and every mass; no resistance to flip.
- E | KEEPS | UNSURE | Every observer meets it the same way, with time inside but no resistance cost.
- F | KEEPS | UNSURE | Every observer meets it the same way, with distance inside but no resistance cost.
- G | KEEPS | SURE | Identity: two names for one thing, so the terms reflect and the shape stays.
- H | TURNS | SURE | Harder to accelerate is resistance to a change in motion, which is mass; it flips to easier.
- I | TURNS | SURE | A mass-dependent resistance limit; flipping resistant to receptive turns it around.
- J | KEEPS | SURE | A definition or identity of one continuum, with nothing to turn around.
- K | TURNS | UNSURE | More mass means more warping, which is a mass-scaled effect and so turns around.
- L | TURNS | SURE | Friction is resistance itself; flipped, motion would be easier, not dying out.
- M | KEEPS | SURE | Same for every mass, so nobody pays and it keeps its shape.
- N | KEEPS | UNSURE | No mass or resistance enters it. It is a plain wave relationship.
- O | KEEPS | SURE | An identity tying energy, momentum and mass together, so it keeps its shape.
- P | KEEPS | SURE | The interval is the same for every observer, so no resistance cost.
- Q | KEEPS | UNSURE | Distance and time are inside it, but every observer meets it the same, so nobody pays.
- R | TURNS | SURE | More mass means more is demanded. Resistance is in it, so flipping gives easier, not harder.

Reader 2

- A | KEEPS | SURE | The same for every observer; nobody pays a resistance cost.
- B | KEEPS | SURE | Every observer meets the same value; nobody pays a resistance cost.
- C | TURNS | SURE | Simultaneity depends on the distance between events, and distance is what resistance makes.
- D | KEEPS | SURE | Same for every observer; no resistance cost, so nothing to flip.
- E | TURNS | UNSURE | Depends on speed and the resistance limit; more motion gives more slowing, which reverses.
- F | TURNS | UNSURE | Contraction grows with speed and along a distance, so it depends on resistance-made distance.
- G | KEEPS | SURE | An identity: two names for one thing, so the shape is kept.
- H | TURNS | SURE | Harder to accelerate is resistance; flipped, it gets easier instead of harder.
- I | TURNS | SURE | A limit that exists because of resistance; flipping resistant to receptive removes it.
- J | KEEPS | UNSURE | A definition-like identity of two names for one continuum, with no resistance cost.
- K | TURNS | SURE | More mass gives more curvature; it depends on mass, so the flip reverses it.
- L | TURNS | SURE | Friction is resistance itself; flipped, motion does not die out.
- M | KEEPS | SURE | The same for every mass, so there is no resistance in it to flip.
- N | KEEPS | UNSURE | No mass or resistance is involved, so there is nothing to flip.
- O | KEEPS | SURE | An identity relating energy, momentum and mass; the terms reflect and the shape stays.
- P | KEEPS | SURE | Every observer meets the same interval; distance and time are in it but no resistance cost.
- Q | TURNS | UNSURE | Depends on the distance between clocks, and distance is what resistance makes.
- R | TURNS | SURE | More mass means more required speed; more mass gives less of the thing.

Reader 3

- A | KEEPS | SURE | Same for every observer; no resistance in it.
- B | KEEPS | SURE | Same for everyone and every mass; no resistance cost to flip.
- C | KEEPS | UNSURE | Distance sits inside it, but every observer meets it equally; nobody pays resistance.
- D | KEEPS | SURE | Same for every mass; no resistance involved, nothing to flip.
- E | KEEPS | UNSURE | Same for every mass, distance and time inside, nobody pays resistance.
- F | KEEPS | UNSURE | Distance and time inside, but same for every observer and mass; no resistance cost.
- G | KEEPS | SURE | An identity: two names for one thing, so the terms reflect and the shape stays.
- H | TURNS | SURE | Resistance to speeding up grows with energy; more Movement makes it easier instead.
- I | TURNS | SURE | Depends on mass resisting acceleration; more mass, harder, so it flips to easier.
- J | KEEPS | SURE | A definition or identity of space and time, not a resistance cost.
- K | TURNS | SURE | More mass means more warping, the more-mass-more-of-something pattern; it flips.
- L | TURNS | SURE | Friction is resistance; the receptive side would gain motion instead of losing it.
- M | KEEPS | SURE | Balance relation holding for every mass; no resistance to turn around.
- N | KEEPS | SURE | Pure wave relation with no mass or resistance cost, so nothing to flip.
- O | KEEPS | SURE | An identity tying energy, momentum and mass together; the terms reflect, shape unchanged.
- P | KEEPS | SURE | Invariant for every observer; an identity, not a resistance cost.
- Q | KEEPS | UNSURE | Observer-relative with distance inside, but nobody pays resistance; same for every mass.
- R | TURNS | SURE | More mass means a harder escape; flipping resistant to receptive makes it easier.

Reader 4

- A | KEEPS | SURE | Same for every observer, so there is no resistance to flip.
- B | KEEPS | SURE | Every observer meets it the same; no resistance cost.
- C | TURNS | UNSURE | Depends on distance between events; the rule says distance is what resistance makes.
- D | KEEPS | SURE | Same for every observer; nothing resistant in it to flip.
- E | KEEPS | UNSURE | Same for every mass; no resistance cost, though the effect looks like it should flip.
- F | KEEPS | UNSURE | Same for every mass; distance is inside it but nobody pays a resistance cost.
- G | KEEPS | SURE | An identity: two names for one thing.
- H | TURNS | SURE | Resistance to speeding up, which is mass; flipping gives easier instead of harder.
- I | TURNS | SURE | Depends on resistance growing with speed; resistant to receptive reverses it.
- J | KEEPS | SURE | A definition or identity: two names for one thing.
- K | TURNS | SURE | More mass gives more warping; flipping resistant to receptive reverses the effect.
- L | TURNS | SURE | Friction is resistance; flipping it makes motion easier instead of dying out.
- M | KEEPS | UNSURE | Symmetric relation with no resistance cost; same for every mass.
- N | KEEPS | UNSURE | Pure superposition, the same for every mass; no resistance in it.
- O | KEEPS | SURE | A single identity tying energy, momentum and mass; the terms reflect, the shape stays.
- P | KEEPS | SURE | Invariant for every observer; distance and time are inside it but cost nothing.
- Q | TURNS | UNSURE | Two clocks a distance apart enter the setup, so distance-made resistance is involved.
- R | TURNS | SURE | More mass means more of the effect; flipping gives less.

Reader 5

- A | KEEPS | SURE | Same for every observer and every mass, so there is nothing to flip.
- B | KEEPS | SURE | Every observer meets the same value, so nobody pays a resistance cost.
- C | TURNS | UNSURE | Simultaneity depends on the distance between events, and distance is what resistance makes.
- D | KEEPS | SURE | Same for every observer; no resistance involved.
- E | KEEPS | UNSURE | Same kinematic effect for every mass and observer, so no resistance cost to flip.
- F | KEEPS | UNSURE | An observer-relative effect with no resistance cost, so it keeps its shape.
- G | KEEPS | SURE | A pure identity of two names for one thing, even though mass is in it.
- H | TURNS | SURE | More speed means more resistance to further change; flipped, it gets easier.
- I | TURNS | SURE | Depends on resistance to acceleration growing with speed; flipped, it gets easier instead.
- J | KEEPS | SURE | A definition or identity (space and time as one continuum), so the shape is kept.
- K | TURNS | SURE | More mass means more warping, which depends on resistance, so it flips.
- L | TURNS | SURE | Friction is resistance itself; flipping resistant to receptive reverses it.
- M | KEEPS | SURE | Same for every mass, with no resistance to flip.
- N | KEEPS | UNSURE | Wave interference involves no mass or resistance, so there is nothing to flip.
- O | KEEPS | SURE | An identity tying energy, momentum and mass; nothing to turn around.
- P | KEEPS | SURE | Every observer meets the same value, so nobody pays a resistance cost.
- Q | TURNS | UNSURE | Depends on separation between the clocks, and distance is what resistance makes.
- R | TURNS | SURE | More mass means more of something, so more Movement means less.
