Brief given to each independent reader for Book 3 (identical for A and B apart from the output file name).
Neither reader was shown the director's list, the Book 1 results, or what the list was for.

---

You are making a faithful list from a book's text. Sixteen markdown files hold the chapters of a book called The Current of Consciousness. They are all in this folder:

docs/derivation-test-evidence/keys-and-tallies/logic-check/book3/sources/

- 00-ground-rules.md
- 00-terms-at-a-glance.md
- 01-one-speed-every-observer.md
- 02-the-limit-that-isnt-a-wall.md
- 03-the-exchange-rate.md
- 04-light-takes-no-time.md
- 05-the-cone-of-the-possible.md
- 06-slow-light-same-c.md
- 07-the-word-that-doesnt-cross.md
- 08-expansion-dilation-vibrational-contraction.md
- 09-the-horizon.md
- 10-the-vacuum-is-not-nothing.md
- 11-entanglement-sends-no-signal.md
- 12-the-current-plainly.md
- 14-every-equation-for-the-record.md
- 15-notes.md

The book applies one rule (stated in Chapter 1): every physical relationship, when reflected to the "nonphysical" side, either KEEPS ITS SHAPE or TURNS AROUND (the book also says flips, flipped, inverted, turns upside down, crosses as the inverse). A third outcome, a stop (no partner, stays physical, does not cross), is outside your list. Your job: list every place in these files where the text says, about a specific physical relationship, which of the two it does.

Read all sixteen files in full with the Read tool (it shows line numbers). Then write ONE JSON file at exactly this path:

OUTPUT_PATH

with this shape:

{
  "things": [{"id": "snake_case_id", "label": "plain description of the physical thing, with the book's nonphysical partner in brackets if it names one"}],
  "relations": [{"a": "thing id", "b": "thing id", "verdict": "keeps" or "turns", "file": "file name", "line": N, "quote": "short verbatim quote from that line, under 40 words, that supports the verdict", "basis": "stated" or "implied"}],
  "formulas": [{"result": "thing id", "factors": ["thing id", "..."], "verdict": "keeps" or "turns", "file": "file name", "line": N}],
  "conflicts": [{"what": "the relationship in plain words", "passages": [{"file": "file name", "line": N, "quote": "..."}], "why": "..."}],
  "unsure": [{"file": "file name", "line": N, "quote": "...", "why": "..."}]
}

Rules:
1. A relation is between exactly two things: "as a goes up, b goes up (or down)", or "a is defined from b", or "a and b are two forms of one thing". For a statement that relates three or more things (a formula like X = Y times Z), put it in "formulas" AND also add one relation from the result to each factor, carrying the verdict the book gives the formula.
2. Use one id per distinct thing. Reuse the id whenever the book means the same thing. Give separate ids when the book itself treats two things as different kinds of statement even though they come from the same physics. For example, if the book says one statement involving speed keeps and another statement involving speed turns, work out from the text what each statement is actually about and name those things separately.
3. basis "stated" = the text uses keeps its shape / never flips / an identity / flips / flipped / inverted / turns upside down / crosses as the inverse (or the same in other plain words) for that relationship. basis "implied" = the text gives the relationship on both sides so the direction is plain, without one of those verdict words; this includes a row of the record table in file 14 that says only "Crosses" and then gives the partner relationship. Use "implied" only when the direction is unambiguous in the text.
4. Name the physical things; mention the nonphysical partner only in the label.
5. Add nothing the text does not say. Do not use outside physics knowledge to add relations or to decide a verdict. If you cannot tell which two things a verdict is about, or whether it keeps or turns, put it in "unsure" and do not guess.
6. If two passages give different verdicts (one keeps, one turns) for what still reads to you as the same relationship after rule 2, do not settle it yourself: list both passages in "conflicts" and leave that relationship out of "relations".
7. Leave out anything the book says stops, has no partner, stays physical, or does not cross. Only keeps and turns.
8. Every id used in "relations" and "formulas" must appear in "things". Each quote must be copied exactly from the line you cite. The file must be valid JSON (check it by loading it with python3 -c "import json;json.load(open(PATH))").

Working rules: work alone, do not start any further subagents. Do not poll, sleep, or loop on status checks. If this is taking more than about ten minutes, stop and write what you have. Write only that one file; change nothing else anywhere.

When done, reply with: the number of things, the number of relations (how many keeps, how many turns, how many stated, how many implied), and the full list of anything you put in "conflicts" and "unsure".
