"""Round 12 tally. Counts exactly what plan12-addendum-3.txt lists. No answer key exists.
Reads the readers' replies from the session transcript (verbatim), so nothing is retyped."""
import json, re, hashlib, itertools, random, collections, math

T = "<director session transcript (.jsonl), not in the repo>"
EV = "docs/derivation-test-evidence"
S = "<director scratch directory>"
SEED = 20261201
ARMS = ["blind12n", "blind12r", "blind12t", "blind12g", "blind12h"]
NAME = {"blind12n": "N (no rule)", "blind12r": "R (rule paragraph)", "blind12t": "T (three parts)",
        "blind12g": "G (ground rules and table)", "blind12h": "H (nothing given)"}
VALID = {"blind12n": ("KEEPS", "TURNS"), "blind12r": ("KEEPS", "TURNS"), "blind12t": ("KEEPS", "TURNS"),
         "blind12g": ("CROSSES", "NO PARTNER"), "blind12h": ("CROSSES", "NO PARTNER")}
FIRST = ("RESISTANCE", "IDENTITY", "ENERGY", "NONE")

# ---------- 1. pull the replies out of the transcript, verbatim ----------
pat = re.compile(r"/sheets/(blind12[nrtgh])/reader([1-5])\.txt")
uses, results = {}, collections.defaultdict(list)
for line in open(T, encoding="utf-8"):
    try:
        o = json.loads(line)
    except Exception:
        continue
    content = (o.get("message") or {}).get("content")
    if not isinstance(content, list):
        continue
    for b in content:
        if not isinstance(b, dict):
            continue
        if b.get("type") == "tool_use":
            m = pat.search(str((b.get("input") or {}).get("prompt", "")))
            if m:
                uses[b["id"]] = (m.group(1), int(m.group(2)))
        elif b.get("type") == "tool_result":
            c = b.get("content")
            if isinstance(c, list):
                txt = "\n".join(x.get("text", "") for x in c if isinstance(x, dict) and x.get("type") == "text")
            else:
                txt = str(c)
            results[b.get("tool_use_id")].append(txt)

def answer_lines(txt):
    return [ln.strip() for ln in txt.splitlines() if re.match(r"^\s*\d+\s*\|", ln)]

raw = collections.defaultdict(list)
copies = {}
for tid, key in uses.items():
    for txt in results.get(tid, []):
        # the session record can hold the same reply more than once; keep one copy when the answer lines are identical
        if any(answer_lines(txt) == answer_lines(t) for t in raw[key]):
            copies[f"{key[0]}/reader{key[1]}"] = copies.get(f"{key[0]}/reader{key[1]}", 1) + 1
            continue
        raw[key].append(txt)
problems = []
for a in ARMS:
    for k in range(1, 6):
        if len(raw[(a, k)]) != 1:
            problems.append(f"{a} reader {k}: {len(raw[(a, k)])} replies found")

def parse(arm, txt):
    out, bad = {}, []
    for ln in txt.splitlines():
        s = ln.strip()
        m = re.match(r"^(\d+)\s*\|(.*)$", s)
        if not m:
            continue
        n = int(m.group(1))
        parts = [p.strip() for p in m.group(2).split("|")]
        if arm == "blind12t":
            if len(parts) < 4 or parts[0].upper() not in FIRST or parts[2].upper() not in VALID[arm]:
                bad.append(s); continue
            rec = dict(first=parts[0].upper(), word=parts[1], ans=parts[2].upper(), sure=parts[3].upper(),
                       reason=" | ".join(parts[4:]))
        else:
            if len(parts) < 2 or parts[0].upper() not in VALID[arm]:
                bad.append(s); continue
            rec = dict(ans=parts[0].upper(), sure=parts[1].upper(), reason=" | ".join(parts[2:]))
        if n in out or not (1 <= n <= 30):
            bad.append(s); continue
        out[n] = rec
    return out, bad

ans = {}
readable = {}
for a in ARMS:
    for k in range(1, 6):
        txt = raw[(a, k)][0] if raw[(a, k)] else ""
        d, bad = parse(a, txt)
        ans[(a, k)] = d
        readable[f"{a}/reader{k}"] = len(d)
        if bad:
            problems.append(f"{a} reader {k}: unreadable lines {bad}")
        if len(d) < 30:
            problems.append(f"{a} reader {k}: {len(d)} readable lines, missing {sorted(set(range(1,31)) - set(d))}")

# ---------- 2. fixed facts from the plan ----------
build = json.load(open(S + "/r12/build.json"))
rows = {r["n"]: r for r in build["rows"]}
MASS = sorted(n for n, r in rows.items() if r["mass"] == "yes")
kinds = sorted(set(r["kind"] for r in rows.values()))
DIRN = sorted(n for n, r in rows.items() if r["kind"].startswith("direction"))
assert MASS == [1, 2, 6, 8, 9, 10, 13, 15, 16, 19, 20, 21, 22, 23, 24], MASS
assert DIRN == [2, 4, 5, 6, 8, 11, 12, 13, 14, 15, 21, 23, 24, 26, 28], (DIRN, kinds)
IDENT = [1, 9, 18, 25]
VERB = [1, 4, 5, 6, 7, 9, 11, 21, 22]
TABLEWORD = [1, 2, 5, 6, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 29, 30]
NOWORD = [3, 4, 7, 11, 25, 26, 27, 28]
ALL = list(range(1, 31))
SUBSETS = {"all 30": ALL,
           "leaving out 5 and 26": [n for n in ALL if n not in (5, 26)],
           "leaving out 15, 16, 19 and 26": [n for n in ALL if n not in (15, 16, 19, 26)]}
PAT_KT = {"KEEPS to everything": {n: "KEEPS" for n in ALL},
          "TURNS to everything": {n: "TURNS" for n in ALL},
          "a direction turns, a symmetry keeps": {n: ("TURNS" if n in DIRN else "KEEPS") for n in ALL},
          "mass turns, no mass keeps": {n: ("TURNS" if n in MASS else "KEEPS") for n in ALL}}
PAT_CN = {"everything crosses (also the checker's version A)": {n: "CROSSES" for n in ALL},
          "everything no partner": {n: "NO PARTNER" for n in ALL},
          "the checker's version B": {n: ("NO PARTNER" if n in VERB else "CROSSES") for n in ALL}}

# ---------- 3. counts ----------
def split(a, n):
    return collections.Counter(ans[(a, k)][n]["ans"] for k in range(1, 6) if n in ans[(a, k)])

def settled(a, n):
    c = split(a, n)
    for v, cnt in c.items():
        if cnt >= 4:
            return v
    return None

def p_clear(g, l):
    t = g + l
    if t == 0:
        return 1.0
    return sum(math.comb(t, i) for i in range(g, t + 1)) / 2 ** t

def pair_share(a, subset, table=None):
    tb = table if table is not None else {k: {n: ans[(a, k)].get(n, {}).get("ans") for n in subset} for k in range(1, 6)}
    same = tot = 0
    for i, j in itertools.combinations(range(1, 6), 2):
        for n in subset:
            tot += 1
            x, y = tb[i][n], tb[j][n]
            if x is not None and x == y:
                same += 1
    return same, tot

def shuffles(a, subset):
    rng = random.Random(SEED)
    real, tot = pair_share(a, subset)
    base = {k: [ans[(a, k)].get(n, {}).get("ans") for n in subset] for k in range(1, 6)}
    vals = []
    for _ in range(1000):
        tb = {}
        for k in range(1, 6):
            v = base[k][:]
            rng.shuffle(v)
            tb[k] = dict(zip(subset, v))
        vals.append(pair_share(a, subset, tb)[0])
    return dict(real=real, of=tot, share=round(real / tot, 4), shuffle_mean=round(sum(vals) / len(vals), 1),
                shuffle_mean_share=round(sum(vals) / len(vals) / tot, 4), shuffle_max=max(vals),
                shuffles_at_or_above_real=sum(1 for v in vals if v >= real))

def arm_block(a, subset, pats):
    st = {n: settled(a, n) for n in subset}
    vals = VALID[a]
    out = dict(settled=sum(1 for v in st.values() if v), open=[n for n in subset if not st[n]],
               settled_on={v: sorted(n for n in subset if st[n] == v) for v in vals},
               patterns={}, pair_agreement=shuffles(a, subset))
    ns = [n for n in subset if st[n]]
    for name, p in pats.items():
        miss = [n for n in ns if st[n] != p[n]]
        out["patterns"][name] = dict(match=len(ns) - len(miss), of=len(ns), differ_on=miss)
    return out

def compare(a, b, subset):
    sa = {n: settled(a, n) for n in subset}
    sb = {n: settled(b, n) for n in subset}
    gains = [n for n in subset if sa[n] and not sb[n]]
    losses = [n for n in subset if sb[n] and not sa[n]]
    return dict(first=NAME[a], second=NAME[b], gains=gains, losses=losses,
                chance=round(p_clear(len(gains), len(losses)), 4), clear_gain=p_clear(len(gains), len(losses)) <= 0.05,
                chance_losses=round(p_clear(len(losses), len(gains)), 4), clear_loss=p_clear(len(losses), len(gains)) <= 0.05,
                both_same=[n for n in subset if sa[n] and sa[n] == sb[n]],
                both_opposite=[n for n in subset if sa[n] and sb[n] and sa[n] != sb[n]],
                one_only=sorted(gains + losses),
                open_in_both=[n for n in subset if not sa[n] and not sb[n]])

tally = dict(written_by="tally12.py", plan="plan12-addendum-3.txt", seed=SEED, problems=problems, readable_lines=readable,
             splits={a: {n: dict(split(a, n)) for n in ALL} for a in ARMS}, subsets={})
for sname, sub in SUBSETS.items():
    blk = dict(arms={}, compare={})
    for a in ARMS:
        blk["arms"][a] = arm_block(a, sub, PAT_KT if a in ARMS[:3] else PAT_CN)
    for a, b in (("blind12r", "blind12n"), ("blind12t", "blind12n"), ("blind12t", "blind12r"), ("blind12g", "blind12h")):
        blk["compare"][f"{a} vs {b}"] = compare(a, b, sub)
    tally["subsets"][sname] = blk

# A6 identity statements
tally["A6_identity_keeps"] = {n: {a: split(a, n).get("KEEPS", 0) for a in ARMS[:3]} for n in IDENT}
# A7 first step beside verdict
ct = collections.Counter()
for k in range(1, 6):
    for n, r in ans[("blind12t", k)].items():
        ct[(r["first"], r["ans"])] += 1
tally["A7_first_step_by_verdict"] = {f: {v: ct[(f, v)] for v in ("KEEPS", "TURNS")} for f in FIRST}
tally["A7_per_statement"] = {n: dict(first=dict(collections.Counter(ans[("blind12t", k)][n]["first"] for k in range(1, 6) if n in ans[("blind12t", k)])),
                                     verdict=dict(split("blind12t", n))) for n in ALL}
# B6
def nop(a, lst):
    return sum(1 for k in range(1, 6) for n in lst if ans[(a, k)].get(n, {}).get("ans") == "NO PARTNER")
tally["B6_no_partner_answers"] = {a: dict(table_word_statements=f"{nop(a, TABLEWORD)} of {5 * len(TABLEWORD)}",
                                          no_table_word_statements=f"{nop(a, NOWORD)} of {5 * len(NOWORD)}") for a in ("blind12g", "blind12h")}
# B7
tally["B7_T_none_beside_G"] = {n: dict(T_none=sum(1 for k in range(1, 6) if ans[("blind12t", k)].get(n, {}).get("first") == "NONE"),
                                       G_no_partner=split("blind12g", n).get("NO PARTNER", 0),
                                       H_no_partner=split("blind12h", n).get("NO PARTNER", 0)) for n in ALL}

# ---------- 4. write files ----------
with open(EV + "/keys-and-tallies/raw-12.md", "w", encoding="utf-8") as f:
    f.write("# Blind round 12: the 25 replies, as returned\n\nCopied by program from the session record. Nothing retyped.\n"
            "Each reader got one sheet and the briefing in plan12.txt. Model: Sonnet. Run 2026-12-01, after plan12-addendum-3.txt.\n")
    for a in ARMS:
        for k in range(1, 6):
            f.write(f"\n## {a} reader {k}\n\n```\n")
            txt = raw[(a, k)][0] if raw[(a, k)] else "(no reply found)"
            keep = [ln.strip() for ln in txt.splitlines() if re.match(r"^\s*\d+\s*\|", ln) or ln.strip().startswith("agentId:")]
            f.write("\n".join(keep) + "\n```\n")
json.dump(tally, open(EV + "/keys-and-tallies/tally-12.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)

# ---------- 5. readable printout ----------
def reasons(a, n):
    return "; ".join(f"r{k} {ans[(a, k)][n]['ans']}: {ans[(a, k)][n]['reason']}" for k in range(1, 6) if n in ans[(a, k)])

L = []
P = L.append
P("# Blind round 12: counts (plan12-addendum-3.txt). No answer key exists; nothing here says an answer is right.\n")
P(f"Problems with replies: {problems if problems else 'none (25 replies, 30 readable lines each)'}\n")
for sname in SUBSETS:
    blk = tally["subsets"][sname]
    P(f"\n## {sname} ({len(SUBSETS[sname])} statements)\n")
    for a in ARMS:
        ab = blk["arms"][a]
        v1, v2 = VALID[a]
        pa = ab["pair_agreement"]
        P(f"**{NAME[a]}** settled {ab['settled']} of {len(SUBSETS[sname])} ({len(ab['settled_on'][v1])} on {v1}, {len(ab['settled_on'][v2])} on {v2}); open: {ab['open']}")
        P(f"  - settled on {v2}: {ab['settled_on'][v2]}")
        for pn, pv in ab["patterns"].items():
            P(f"  - matches \"{pn}\": {pv['match']} of {pv['of']} settled; differs on {pv['differ_on']}")
        P(f"  - pair agreement {pa['real']} of {pa['of']} ({pa['share']:.1%}); shuffled mean {pa['shuffle_mean']} ({pa['shuffle_mean_share']:.1%}), shuffled max {pa['shuffle_max']}, shuffles at or above real: {pa['shuffles_at_or_above_real']} of 1000")
    for cn, c in blk["compare"].items():
        P(f"\n**{c['first']} against {c['second']}**")
        P(f"  - gains (settled in first, open in second): {c['gains']}; losses: {c['losses']}; chance of that many gains by coin {c['chance']} -> clear gain: {c['clear_gain']}; clear loss: {c['clear_loss']} (chance {c['chance_losses']})")
        P(f"  - both settled, same answer: {len(c['both_same'])} {c['both_same']}")
        P(f"  - both settled, opposite answers: {len(c['both_opposite'])} {c['both_opposite']}")
        P(f"  - settled in one only: {len(c['one_only'])} {c['one_only']}")
        P(f"  - open in both: {len(c['open_in_both'])} {c['open_in_both']}")
P("\n## A6. Identity or definition statements (1, 9, 18, 25): readers of five answering KEEPS\n")
for n in IDENT:
    P(f"  - statement {n}: N {tally['A6_identity_keeps'][n]['blind12n']}, R {tally['A6_identity_keeps'][n]['blind12r']}, T {tally['A6_identity_keeps'][n]['blind12t']}")
P("\n## A7. Arm T first step beside verdict (150 answers)\n")
for fs in FIRST:
    P(f"  - {fs}: KEEPS {tally['A7_first_step_by_verdict'][fs]['KEEPS']}, TURNS {tally['A7_first_step_by_verdict'][fs]['TURNS']}")
P("\n## B6. NO PARTNER answers\n")
for a in ("blind12g", "blind12h"):
    P(f"  - {NAME[a]}: table-word statements {tally['B6_no_partner_answers'][a]['table_word_statements']}; statements with no table word {tally['B6_no_partner_answers'][a]['no_table_word_statements']}")
P("\n## B7. Per statement: T readers saying NONE at the first step | G readers saying NO PARTNER | H readers saying NO PARTNER\n")
for n in ALL:
    b = tally["B7_T_none_beside_G"][n]
    P(f"  - {n}: T none {b['T_none']} | G no partner {b['G_no_partner']} | H no partner {b['H_no_partner']}")
P("\n## Splits on every statement (A1, B1)\n")
P("| statement | N keeps-turns | R keeps-turns | T keeps-turns | G crosses-no partner | H crosses-no partner |")
P("|---|---|---|---|---|---|")
for n in ALL:
    def kt(a):
        c = split(a, n); v1, v2 = VALID[a]
        return f"{c.get(v1, 0)}-{c.get(v2, 0)}"
    P(f"| {n} | {kt('blind12n')} | {kt('blind12r')} | {kt('blind12t')} | {kt('blind12g')} | {kt('blind12h')} |")
P("\n## Readers' reasons on every statement that is a gain, a loss or an opposite answer (all 30)\n")
blk = tally["subsets"]["all 30"]
for cn, c in blk["compare"].items():
    a, b = cn.split(" vs ")
    for label, lst in (("gain", c["gains"]), ("loss", c["losses"]), ("opposite", c["both_opposite"])):
        for n in lst:
            P(f"\n**{c['first']} against {c['second']}, statement {n} ({label}):** {rows[n]['text']}")
            P(f"  - {NAME[a]}: {reasons(a, n)}")
            P(f"  - {NAME[b]}: {reasons(b, n)}")
open(EV + "/keys-and-tallies/tally-12.md", "w", encoding="utf-8").write("\n".join(L) + "\n")
print("\n".join(L[: L.index("\n## Readers' reasons on every statement that is a gain, a loss or an opposite answer (all 30)\n")]))
for fn in ("raw-12.md", "tally-12.json", "tally-12.md"):
    print(fn, hashlib.sha256(open(EV + "/keys-and-tallies/" + fn, "rb").read()).hexdigest())
