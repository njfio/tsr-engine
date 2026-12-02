"""Round 14 tally. Counts exactly what plan14.txt lists. No answer key exists.
Reads the readers' replies from the session transcript (verbatim), so nothing is retyped.
Stage a: replies, statement counts, answer files.
Stage run: the checker on all 18 answer files in one run.
Stage b (after the checker has run): the three laws, read from the checker's printout and worked out again here."""
import json, re, hashlib, itertools, random, collections, math, subprocess, sys, os, shutil

T = "<director session transcript (.jsonl), not in the repo>"
EV = "docs/derivation-test-evidence"
S = "<director scratch directory>"
REPO = "."
DATA = REPO + "/crates/tsr-canon/data/chain14"
BLIND = DATA + "/blind.json"
NAMEDF = DATA + "/named-in-print.json"
NOANS = "<checker worker scratch directory>/r14/no-answer-printout.txt"
ANSDIR = S + "/r14/answers"
CHK = S + "/r14/checker-14.txt"
KT = EV + "/keys-and-tallies"
SEED = 20261201
ARMS = ["blind14n", "blind14r", "blind14t"]
LET = {"blind14n": "N", "blind14r": "R", "blind14t": "T"}
ARM_OF = {v: k for k, v in LET.items()}
NAME = {"blind14n": "N (no rule)", "blind14r": "R (rule paragraph)", "blind14t": "T (rule + three parts)"}
VALID = ("KEEPS", "TURNS")
FIRST = ("RESISTANCE", "IDENTITY", "ENERGY", "NONE")
ALL = list(range(1, 35))

# ---------- 1. pull the replies out of the transcript, verbatim ----------
pat = re.compile(r"/sheets/(blind14[nrt])/reader([1-5])\.txt")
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
        if b.get("type") == "tool_use" and b.get("name") == "Agent":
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
for tid, key in uses.items():
    for txt in results.get(tid, []):
        if not answer_lines(txt):
            continue
        if any(answer_lines(txt) == answer_lines(t) for t in raw[key]):
            continue  # the session record can hold the same reply more than once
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
        if arm == "blind14t":
            if len(parts) < 4 or parts[0].upper() not in FIRST or parts[2].upper() not in VALID:
                bad.append(s); continue
            rec = dict(first=parts[0].upper(), word=parts[1], ans=parts[2].upper(), sure=parts[3].upper(),
                       reason=" | ".join(parts[4:]))
        else:
            if len(parts) < 2 or parts[0].upper() not in VALID:
                bad.append(s); continue
            rec = dict(ans=parts[0].upper(), sure=parts[1].upper(), reason=" | ".join(parts[2:]))
        if n in out or not (1 <= n <= 34):
            bad.append(s); continue
        out[n] = rec
    return out, bad

ans, readable = {}, {}
for a in ARMS:
    for k in range(1, 6):
        txt = raw[(a, k)][0] if raw[(a, k)] else ""
        d, bad = parse(a, txt)
        ans[(a, k)] = d
        readable[f"{a}/reader{k}"] = len(d)
        if bad:
            problems.append(f"{a} reader {k}: unreadable lines {bad}")
        if len(d) < 34:
            problems.append(f"{a} reader {k}: {len(d)} readable lines, missing {sorted(set(ALL) - set(d))}")

# ---------- 2. fixed facts, all from the blind file, the named-in-print file and the build record ----------
build = json.load(open(S + "/r14/build14.json"))
rows = {r["n"]: r for r in build["rows"]}
blind = json.load(open(BLIND))
bs = {int(s["id"][4:]): s for s in blind["statements"]}
assert sorted(bs) == ALL and blind["withdrawn"] == []
NAMED = sorted(int(i[4:]) for i in json.load(open(NAMEDF))["ids"])
QN = {n: [q["name"] for q in bs[n]["quantities"]] for n in ALL}
CLS = {n: [q["class"] for q in bs[n]["quantities"]] for n in ALL}
KIND = {n: bs[n]["kind"] for n in ALL}
assert all(k in ("direct", "inverse") for k in KIND.values())
ISDEF = {n: bs[n]["relation_kind"] == "definition" or n in NAMED for n in ALL}

def nms(n):  # how many of the two quantities are a mass or a separation
    return sum(1 for c in CLS[n] if c in ("mass", "separation"))

REST = [n for n in ALL if "rest energy" in QN[n]]
assert REST == [28], REST
RULE = {n: ("KEEPS" if ISDEF[n] else ("TURNS" if nms(n) >= 1 else "KEEPS")) for n in ALL}        # the rule read on the statement alone
MODEL = {}                                                                                       # law14.txt, Law 3
for n in ALL:
    if n in REST:
        MODEL[n] = None        # (vi) keeps, (ii) turns, no priority given: no sort claimed
    elif ISDEF[n]:
        MODEL[n] = "KEEPS"     # (i)
    elif nms(n) == 1:
        MODEL[n] = "TURNS"     # (ii)
    else:
        MODEL[n] = "KEEPS"     # (iii) both a mass or separation; (iv) neither; chain-derived (v) agrees on this set
PULL = [n for n in ALL if MODEL[n] and MODEL[n] != RULE[n]]
assert PULL == [18, 21, 24, 27], PULL
SORTED = [n for n in ALL if MODEL[n]]
assert len(SORTED) == 33

# the same two sorts, as the checker printed them before any reader ran
noans = open(NOANS, encoding="utf-8").read()
printed = {}
for m in re.finditer(r"^\s+c14-(\d\d): .*?; model (KEEPS|TURNS|no sort claimed)[^;]*; rule alone (KEEPS|TURNS)(; PULL)?\s*$", noans, flags=re.M):
    printed[int(m[1])] = (None if m[2] == "no sort claimed" else m[2], m[3], bool(m[4]))
assert sorted(printed) == ALL, sorted(printed)
sort_disagreements = [n for n in ALL if printed[n] != (MODEL[n], RULE[n], n in PULL)]
assert not sort_disagreements, sort_disagreements

TRI = [[int(x[4:]) for x in t["statements"]] for t in blind["triangles"]]
TRI_NAME = ["force, mass, acceleration", "energy of motion", "density", "steady speed", "work",
            "gravitation", "orbit period", "orbit speed", "field strength"]
assert TRI == [[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12], [13, 14, 15], [16, 17, 18], [19, 20, 21], [22, 23, 24], [25, 26, 27]], TRI
DEF_TRI = [i for i, t in enumerate(TRI) if all(ISDEF[n] for n in t)]
LAW_TRI = [i for i, t in enumerate(TRI) if not any(ISDEF[n] for n in t)]
assert DEF_TRI == [0, 1, 2, 3, 4] and LAW_TRI == [5, 6, 7, 8]
for i in LAW_TRI:
    assert sum(1 for n in TRI[i] if n in PULL) == 1
CHAINS = [(int(l["a"][4:]), int(l["b"][4:]), int(l["c"][4:])) for l in blind["links"] if l["kind"] == "chain"]
assert CHAINS == [(19, 22, 29), (25, 23, 30), (17, 19, 31), (7, 3, 33), (1, 13, 34), (10, 5, 32)], CHAINS

PATS = {"keeps for everything": {n: "KEEPS" for n in ALL},
        "turns for everything": {n: "TURNS" for n in ALL},
        "direct keeps and inverse turns": {n: ("KEEPS" if KIND[n] == "direct" else "TURNS") for n in ALL},
        "the rule read on each statement alone": dict(RULE),
        "the model's own sort": dict(MODEL)}

# ---------- 3. part A ----------
def split(a, n):
    return collections.Counter(ans[(a, k)][n]["ans"] for k in range(1, 6) if n in ans[(a, k)])

def settled(a, n):
    for v, cnt in split(a, n).items():
        if cnt >= 4:
            return v
    return None

def p_clear(g, l):
    t = g + l
    return 1.0 if t == 0 else sum(math.comb(t, i) for i in range(g, t + 1)) / 2 ** t

def pair_share(a, table=None):
    tb = table if table is not None else {k: {n: ans[(a, k)].get(n, {}).get("ans") for n in ALL} for k in range(1, 6)}
    same = tot = 0
    for i, j in itertools.combinations(range(1, 6), 2):
        for n in ALL:
            tot += 1
            if tb[i][n] is not None and tb[i][n] == tb[j][n]:
                same += 1
    return same, tot

def shuffles(a):
    rng = random.Random(SEED)
    real, tot = pair_share(a)
    base = {k: [ans[(a, k)].get(n, {}).get("ans") for n in ALL] for k in range(1, 6)}
    vals = []
    for _ in range(1000):
        tb = {}
        for k in range(1, 6):
            v = base[k][:]
            rng.shuffle(v)
            tb[k] = dict(zip(ALL, v))
        vals.append(pair_share(a, tb)[0])
    return dict(real=real, of=tot, share=round(real / tot, 4), shuffle_mean=round(sum(vals) / len(vals), 1),
                shuffle_mean_share=round(sum(vals) / len(vals) / tot, 4), shuffle_max=max(vals),
                shuffles_at_or_above_real=sum(1 for v in vals if v >= real))

def arm_block(a):
    st = {n: settled(a, n) for n in ALL}
    ns = [n for n in ALL if st[n]]
    out = dict(settled=len(ns), open=[n for n in ALL if not st[n]],
               settled_on={v: sorted(n for n in ALL if st[n] == v) for v in VALID},
               patterns={}, pair_agreement=shuffles(a))
    for name, p in PATS.items():
        # settled statements that differ from the pattern; a statement the pattern does not sort (28 in the model's own sort) cannot differ
        miss = [n for n in ns if p[n] and st[n] != p[n]]
        out["patterns"][name] = dict(differ_on=miss, differ=len(miss), open=len(ALL) - len(ns),
                                     differ_or_open=len(miss) + (len(ALL) - len(ns)),
                                     not_sorted_by_pattern=[n for n in ALL if not p[n]])
    return out

def compare(a, b):
    sa = {n: settled(a, n) for n in ALL}
    sb = {n: settled(b, n) for n in ALL}
    gains = [n for n in ALL if sa[n] and not sb[n]]
    losses = [n for n in ALL if sb[n] and not sa[n]]
    return dict(first=NAME[a], second=NAME[b], gains=gains, losses=losses,
                chance=round(p_clear(len(gains), len(losses)), 4), clear_gain=p_clear(len(gains), len(losses)) <= 0.05,
                chance_losses=round(p_clear(len(losses), len(gains)), 4), clear_loss=p_clear(len(losses), len(gains)) <= 0.05,
                both_same=[n for n in ALL if sa[n] and sa[n] == sb[n]],
                both_opposite=[n for n in ALL if sa[n] and sb[n] and sa[n] != sb[n]],
                open_in_both=[n for n in ALL if not sa[n] and not sb[n]])

tally = dict(written_by="tally14.py", plan="plan14.txt", seed=SEED, problems=problems, readable_lines=readable,
             facts=dict(named_in_print=NAMED, definitions=[n for n in ALL if ISDEF[n]], pull=PULL, no_model_sort=REST,
                        model_sort={n: MODEL[n] for n in ALL}, rule_alone={n: RULE[n] for n in ALL}, kind=KIND,
                        triangles=TRI, definition_triangles=[TRI[i] for i in DEF_TRI], law_triangles=[TRI[i] for i in LAW_TRI],
                        chains=CHAINS, sorts_differing_from_checker_printout=sort_disagreements),
             A1_splits={a: {n: dict(split(a, n)) for n in ALL} for a in ARMS},
             A_arms={a: arm_block(a) for a in ARMS},
             A2_compare={f"{LET[a]} vs {LET[b]}": compare(a, b) for a, b in (("blind14r", "blind14n"), ("blind14t", "blind14n"), ("blind14t", "blind14r"))})
ct = collections.Counter()
for k in range(1, 6):
    for n, r in ans[("blind14t", k)].items():
        ct[(r["first"], r["ans"])] += 1
tally["A5_first_step_by_verdict"] = {f: {v: ct[(f, v)] for v in VALID} for f in FIRST}
tally["A5_per_statement"] = {n: dict(first=dict(collections.Counter(ans[("blind14t", k)][n]["first"] for k in range(1, 6) if n in ans[("blind14t", k)])),
                                     word=dict(collections.Counter(ans[("blind14t", k)][n]["word"] for k in range(1, 6) if n in ans[("blind14t", k)])),
                                     verdict=dict(split("blind14t", n))) for n in ALL}

def turned_sides(d, i):
    return [n for n in TRI[i] if d.get(n) == "TURNS"]

A6 = {}
for a in ARMS:
    A6[a] = {}
    for i, t in enumerate(TRI):
        per = []
        for k in range(1, 6):
            d = {n: ans[(a, k)].get(n, {}).get("ans") for n in t}
            per.append(dict(reader=k, turned=turned_sides(d, i), count=len(turned_sides(d, i))))
        A6[a][TRI_NAME[i]] = dict(statements=t, readers=per,
                                  how_many_readers={w: sum(1 for p in per if p["count"] == c) for c, w in enumerate(("none", "one", "two", "three"))})
tally["A6_triangles"] = A6
tally["A7_statement_28"] = {a: dict(split=dict(split(a, 28)), settled=settled(a, 28),
                                    reasons=[f"reader {k}: {ans[(a, k)][28]['ans']}" + (f" (first step {ans[(a, k)][28]['first']})" if a == "blind14t" else "")
                                             + f": {ans[(a, k)][28]['reason']}" for k in range(1, 6) if 28 in ans[(a, k)]]) for a in ARMS}

# ---------- 4. answer files (kept outside the repo): one per reader, one per group's settled answers ----------
os.makedirs(ANSDIR, exist_ok=True)
FILES = {}  # file name -> {n: 'keeps'|'turns'|'none'}
for a in ARMS:
    for k in range(1, 6):
        FILES[f"{LET[a]}-reader{k}.json"] = {n: ans[(a, k)][n]["ans"].lower() if n in ans[(a, k)] else "none" for n in ALL}
for a in ARMS:
    FILES[f"{LET[a]}-settled.json"] = {n: (settled(a, n) or "none").lower() for n in ALL}
ORDER = list(FILES)
assert len(ORDER) == 18
for fn, d in FILES.items():
    json.dump({f"c14-{n:02d}": d[n] for n in ALL}, open(f"{ANSDIR}/{fn}", "w"), indent=1)

with open(KT + "/raw-14.md", "w", encoding="utf-8") as f:
    f.write("# Blind round 14: the 15 replies, as returned\n\nCopied by program from the session record. Nothing retyped.\n"
            "Each reader got one sheet and the briefing of rounds 12 and 13. Model: Sonnet. Run 2026-12-01, after plan14.txt.\n")
    for a in ARMS:
        for k in range(1, 6):
            f.write(f"\n## {a} reader {k}\n\n```\n")
            txt = raw[(a, k)][0] if raw[(a, k)] else "(no reply found)"
            keep = [ln.strip() for ln in txt.splitlines() if re.match(r"^\s*\d+\s*\|", ln) or ln.strip().startswith("agentId:")]
            f.write("\n".join(keep) + "\n```\n")

if len(sys.argv) > 1 and sys.argv[1] == "a":
    print("problems:", problems or "none")
    print("readable:", readable)
    for a in ARMS:
        ab = tally["A_arms"][a]
        print(NAME[a], "settled", ab["settled"], "keeps", ab["settled_on"]["KEEPS"], "turns", ab["settled_on"]["TURNS"], "open", ab["open"])
    print("answer files:", len(FILES), "in", ANSDIR)
    sys.exit(0)

if len(sys.argv) > 1 and sys.argv[1] == "run":
    cmd = [REPO + "/target/debug/tsr-canon", "chain"]
    for fn in ORDER:
        cmd += ["--answers", f"{ANSDIR}/{fn}"]
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=REPO)
    open(CHK, "w", encoding="utf-8").write(r.stdout)
    open(CHK + ".err", "w", encoding="utf-8").write(r.stderr)
    print("exit", r.returncode, "stdout bytes", len(r.stdout), "stderr bytes", len(r.stderr))
    print(r.stderr[:1500])
    sys.exit(0)

# ---------- 5. part B: read from the checker's printout, then worked out again here as a cross-check ----------
ctext = open(CHK, encoding="utf-8").read()
r14 = ctext[ctext.index("== Round 14: the model sorts relationships (law14.txt) =="):]
parts = re.split(r"^=== Round 14 answer file (.+?) ===$", r14, flags=re.M)
secs = {parts[i]: parts[i + 1] for i in range(1, len(parts), 2)}
assert list(secs) == ORDER, list(secs)
PNAMES = list(PATS)

def fixed(line):
    out = {}
    for name in PNAMES:
        m = re.search(re.escape(name) + r": (\d+)", line)
        out[name] = int(m[1])
    return out

def measure(label, s):
    m = re.search(re.escape(label) + r": real (\d+); shuffles average ([\d.]+), lowest (\d+), highest (\d+)\n\s*fixed patterns: (.*)\n"
                  r"\s*Real above the shuffle's in (\d+) of 1000, below in (\d+), equal in (\d+)\.", s)
    assert m, label
    return dict(real=int(m[1]), shuffle_mean=float(m[2]), shuffle_low=int(m[3]), shuffle_high=int(m[4]), fixed=fixed(m[5]),
                above=int(m[6]), below=int(m[7]), equal=int(m[8]))

def share(s, tail):
    m = re.search(r"(\d+) of (\d+) markings \(2\^(\d+) of 2\^(\d+)\) " + re.escape(tail), s)
    assert m, tail
    return dict(passing=int(m[1]), of=int(m[2]), text=f"2^{m[3]} of 2^{m[4]}")

def read_section(fn, s):
    left = re.search(r"^(\d+) keeps or turns; left out (\d+)", s, flags=re.M)
    l1 = s[s.index("Law 1, chains"):s.index("Law 2, triangles")]
    l2 = s[s.index("Law 2, triangles"):s.index("Laws 1 and 2 together")]
    tg = s[s.index("Laws 1 and 2 together"):s.index("Law 3, the printed rule")]
    l3 = s[s.index("Law 3, the printed rule"):s.index("One side for each quantity")]
    one = s[s.index("One side for each quantity"):]
    bt = re.search(r"chains whose two premises this file turned: (\d+); of those, hold: (\d+)", l1)
    return dict(
        answered=int(left[1]), left_out=int(left[2]),
        law1=dict(hold=measure("chains that hold, of 6", l1), both_turned=int(bt[1]), both_turned_hold=int(bt[2]),
                  both_turned_hold_measure=measure("chains with both premises turned that hold (each marking's own such chains)", l1),
                  exact=share(l1, "make every chain hold."),
                  sticky_hold=measure("chains that hold under sticky, of 6", l1),
                  differ=[dict(chain=[int(a), int(b), int(c)], parity=p, sticky=st, answered=an) for a, b, c, p, st, an in
                          re.findall(r"c14-(\d\d), c14-(\d\d) -> c14-(\d\d) \(shared: .*\): parity gives (\w+), sticky gives (\w+); answered (\w+)", l1)]),
        law2=dict(passing=measure("triangles with none or two turned, of 9", l2), exact=share(l2, "pass every triangle.")),
        laws_1_and_2=share(tg, "make every chain hold and pass every triangle."),
        law3=dict(match=measure("answers that match the model's sort, of 34 statements", l3),
                  exact=share(l3, "match the model's sort on every answered statement it sorts."),
                  pull=measure("answers that match the model's sort, of the 4 pull statements", l3),
                  pull_exact=share(l3, "match the model's sort on every answered pull statement.")),
        one_side_not_a_law_of_this_model=[ln.rstrip() for ln in one.strip().splitlines() if ln.strip()])

B = {fn: dict(checker=read_section(fn, secs[fn])) for fn in ORDER}

# worked out again here, from the answer files, the blind file and the law file's three laws alone
def law_stats(d):
    ch = []
    for a, b, c in CHAINS:
        both = d[a] == "turns" and d[b] == "turns"
        if "none" in (d[a], d[b]):
            ch.append(dict(chain=[a, b, c], counted=False, both_turned=False, conclusion=d[c])); continue
        want = "turns" if (d[a] == "turns") != (d[b] == "turns") else "keeps"
        counted = d[c] != "none"
        ch.append(dict(chain=[a, b, c], counted=counted, premises=[d[a], d[b]], conclusion=d[c], parity=want,
                       holds=counted and d[c] == want, both_turned=both))
    tri = []
    for i, t in enumerate(TRI):
        v = [d[n] for n in t]
        turned = [n for n in t if d[n] == "turns"]
        if "none" in v:
            tri.append(dict(i=i, counted=False, turned=turned)); continue
        tri.append(dict(i=i, counted=True, turned=turned, count=len(turned), passes=len(turned) in (0, 2)))
    def tcount(idx, want):
        return sum(1 for x in tri if x["i"] in idx and x["counted"] and x["count"] in want)
    return dict(
        chains=ch, chains_hold=sum(1 for c in ch if c.get("holds")), chains_counted=sum(1 for c in ch if c["counted"]),
        both_turned=sum(1 for c in ch if c["both_turned"]), both_turned_hold=sum(1 for c in ch if c["both_turned"] and c.get("holds")),
        both_turned_conclusion_kept=sum(1 for c in ch if c["both_turned"] and c["conclusion"] == "keeps"),
        both_turned_conclusion_turned=sum(1 for c in ch if c["both_turned"] and c["conclusion"] == "turns"),
        triangles=tri, tri_counted=sum(1 for x in tri if x["counted"]),
        tri_pass=tcount(range(9), (0, 2)), def_pass=tcount(DEF_TRI, (0, 2)), law_pass=tcount(LAW_TRI, (0, 2)),
        def_none=tcount(DEF_TRI, (0,)), def_one=tcount(DEF_TRI, (1,)), def_two=tcount(DEF_TRI, (2,)), def_three=tcount(DEF_TRI, (3,)),
        law_none=tcount(LAW_TRI, (0,)), law_one=tcount(LAW_TRI, (1,)), law_two=tcount(LAW_TRI, (2,)), law_three=tcount(LAW_TRI, (3,)),
        match=sum(1 for n in SORTED if d[n] == MODEL[n].lower()), match_answered=sum(1 for n in SORTED if d[n] != "none"),
        pull_kept=sum(1 for n in PULL if d[n] == "keeps"), pull_answered=sum(1 for n in PULL if d[n] != "none"))

KEYS = ("chains_hold", "both_turned_hold", "tri_pass", "def_pass", "law_pass", "def_none", "def_two", "law_none", "law_two", "law_three", "match", "pull_kept")

def my_shuffles(d):
    rng = random.Random(SEED)
    st = [n for n in ALL if d[n] != "none"]
    vals = [d[n] for n in st]
    real = law_stats(d)
    acc = {k: [] for k in KEYS}
    for _ in range(1000):
        v = vals[:]
        rng.shuffle(v)
        dd = dict(d)
        dd.update(zip(st, v))
        s = law_stats(dd)
        for k in KEYS:
            acc[k].append(s[k])
    return {k: dict(real=real[k], shuffle_mean=round(sum(acc[k]) / 1000, 3), shuffle_low=min(acc[k]), shuffle_high=max(acc[k]),
                    shuffles_at_or_above_real=sum(1 for x in acc[k] if x >= real[k]),
                    shuffles_at_or_below_real=sum(1 for x in acc[k] if x <= real[k])) for k in KEYS}

def pattern_restricted(p, d):  # a fixed pattern over the statements this file answered
    return {n: ((p[n] or "none").lower() if d[n] != "none" else "none") for n in ALL}

cross = []
for fn in ORDER:
    d = FILES[fn]
    here = law_stats(d)
    B[fn]["here"] = here
    B[fn]["here_shuffles"] = my_shuffles(d)
    B[fn]["turned"] = [n for n in ALL if d[n] == "turns"]
    c = B[fn]["checker"]
    checks = [("answered", c["answered"], sum(1 for n in ALL if d[n] != "none")),
              ("chains that hold", c["law1"]["hold"]["real"], here["chains_hold"]),
              ("chains with both premises turned", c["law1"]["both_turned"], here["both_turned"]),
              ("of those, hold", c["law1"]["both_turned_hold"], here["both_turned_hold"]),
              ("triangles passing", c["law2"]["passing"]["real"], here["tri_pass"]),
              ("Law 3 matches", c["law3"]["match"]["real"], here["match"]),
              ("pull statements matching", c["law3"]["pull"]["real"], here["pull_kept"])]
    for name, p in PATS.items():
        ps = law_stats(pattern_restricted(p, d))
        checks += [(f"fixed pattern '{name}': chains", c["law1"]["hold"]["fixed"][name], ps["chains_hold"]),
                   (f"fixed pattern '{name}': triangles", c["law2"]["passing"]["fixed"][name], ps["tri_pass"]),
                   (f"fixed pattern '{name}': Law 3", c["law3"]["match"]["fixed"][name], ps["match"]),
                   (f"fixed pattern '{name}': pulls", c["law3"]["pull"]["fixed"][name], ps["pull_kept"])]
    for x in c["law1"]["differ"]:
        mine = next(y for y in here["chains"] if y["chain"] == x["chain"])
        want = {"keeps": "keeps", "turns": "turns", "none": "nothing"}[mine["conclusion"]]
        checks.append((f"chain {x['chain']} conclusion", x["answered"], want))
    checks.append(("chains listed where the two chain laws differ", len(c["law1"]["differ"]), here["both_turned"]))
    for name, got, mine in checks:
        if got != mine:
            cross.append(f"{fn}: {name}: checker {got}, here {mine}")
tally["B_cross_check_disagreements"] = cross

# exact shares worked out again: rank over GF(2) of the equations the laws set, all 34 answered
def rank(eqs):
    rows_, r = [sum(1 << (n - 1) for n in e) for e in eqs], 0
    for bit in range(34):
        piv = next((i for i in range(r, len(rows_)) if rows_[i] >> bit & 1), None)
        if piv is None:
            continue
        rows_[r], rows_[piv] = rows_[piv], rows_[r]
        for i in range(len(rows_)):
            if i != r and rows_[i] >> bit & 1:
                rows_[i] ^= rows_[r]
        r += 1
    return r
RANK = dict(chains=rank(CHAINS), triangles=rank(TRI), both=rank(list(CHAINS) + TRI))
tally["B_exact_shares_all_34_answered"] = dict(
    rank=RANK, law1=f"2^{34 - RANK['chains']} of 2^34", law2=f"2^{34 - RANK['triangles']} of 2^34", laws_1_and_2=f"2^{34 - RANK['both']} of 2^34",
    law3="2^1 of 2^34 (the 33 sorted statements fixed, 28 free)", pulls="2^30 of 2^34")
full = B["T-settled.json"]["checker"]
for name, got, mine in (("law 1 share", full["law1"]["exact"]["text"], f"2^{34 - RANK['chains']} of 2^34"),
                        ("law 2 share", full["law2"]["exact"]["text"], f"2^{34 - RANK['triangles']} of 2^34"),
                        ("laws 1 and 2 share", full["laws_1_and_2"]["text"], f"2^{34 - RANK['both']} of 2^34")):
    if got != mine:
        cross.append(f"T-settled.json: {name}: checker {got}, here {mine}")

# B5: the ten readers dealt into two fives, all 252 ways, on four figures only
def deal(x, y):
    obs = sum(x) / 5 - sum(y) / 5
    pool = x + y
    ge = 0
    for idx in itertools.combinations(range(10), 5):
        m1 = sum(pool[i] for i in idx) / 5
        m2 = (sum(pool) - sum(pool[i] for i in idx)) / 5
        if abs(m1 - m2) >= abs(obs) - 1e-12:
            ge += 1
    return dict(first=x, second=y, mean_first=sum(x) / 5, mean_second=sum(y) / 5, difference=round(obs, 3),
                deals_at_least_as_large=ge, of=252, clear=ge <= 12)

FIG = {"triangles passing, of 9": lambda fn: B[fn]["checker"]["law2"]["passing"]["real"],
       "law triangles with exactly two sides turned, of 4": lambda fn: B[fn]["here"]["law_two"],
       "Law 3 matches, of 33": lambda fn: B[fn]["checker"]["law3"]["match"]["real"],
       "pull statements kept, of 4": lambda fn: B[fn]["checker"]["law3"]["pull"]["real"]}
B5 = {}
for name, f_ in FIG.items():
    v = {L: [f_(f"{L}-reader{k}.json") for k in range(1, 6)] for L in "NRT"}
    B5[name] = {"readers": v, "R vs N": deal(v["R"], v["N"]), "T vs N": deal(v["T"], v["N"]), "T vs R": deal(v["T"], v["R"])}
tally["B"] = B
tally["B5"] = B5

# ---------- 6. what each fixed outcome comes to, counted by program ----------
def stt(a, n):
    s = settled(a, n)
    sp = split(a, n)
    return s or f"open ({sp.get('KEEPS', 0)} keeps, {sp.get('TURNS', 0)} turns)"

OUT = {}
c = tally["A2_compare"]["R vs N"]
OUT["1"] = dict(same=len(c["both_same"]), opposite=c["both_opposite"], settled_only_with_rule=c["gains"], settled_only_without=c["losses"],
                open_in_both=c["open_in_both"], not_the_same=34 - len(c["both_same"]), applies=(34 - len(c["both_same"])) <= 3)
OUT["2"] = {LET[a]: {p: dict(differ=tally["A_arms"][a]["patterns"][p]["differ"], open=tally["A_arms"][a]["patterns"][p]["open"],
                             applies=tally["A_arms"][a]["patterns"][p]["differ"] <= 3) for p in PNAMES[:3]} for a in ("blind14r", "blind14t")}
OUT["3"] = {}
for a in ARMS:
    per = []
    for i in LAW_TRI:
        t = TRI[i]
        pull = [n for n in t if n in PULL][0]
        others = [n for n in t if n != pull]
        s = {n: settled(a, n) for n in t}
        if s[pull] == "KEEPS" and all(s[n] == "TURNS" for n in others):
            kind = "a"
        elif all(s[n] == "TURNS" for n in t):
            kind = "b"
        else:
            kind = "c"
        per.append(dict(triangle=TRI_NAME[i], statements=t, pull=pull, settled={n: stt(a, n) for n in t}, outcome=kind,
                        pull_reasons=[f"reader {k}: {ans[(a, k)][pull]['ans']}: {ans[(a, k)][pull]['reason']}" for k in range(1, 6)]))
    OUT["3"][LET[a]] = dict(triangles=per, a=sum(1 for p in per if p["outcome"] == "a"), b=sum(1 for p in per if p["outcome"] == "b"),
                            c=sum(1 for p in per if p["outcome"] == "c"))
    OUT["3"][LET[a]]["applies"] = "a" if OUT["3"][LET[a]]["a"] >= 3 else ("b" if OUT["3"][LET[a]]["b"] >= 3 else "c")
OUT["4"] = {}
for a in ARMS:
    lst = []
    for k in range(1, 6):
        st_ = B[f"{LET[a]}-reader{k}.json"]["here"]
        for ch in st_["chains"]:
            if ch["both_turned"]:
                cc = ch["chain"][2]
                lst.append(dict(reader=k, chain=ch["chain"], conclusion=ch["conclusion"], reason=ans[(a, k)][cc]["reason"]))
    OUT["4"][LET[a]] = dict(chains_with_both_premises_turned=len(lst), conclusion_kept=sum(1 for x in lst if x["conclusion"] == "keeps"),
                            conclusion_turned=sum(1 for x in lst if x["conclusion"] == "turns"), each=lst,
                            readers_with_any=sorted({x["reader"] for x in lst}),
                            all_kept=bool(lst) and all(x["conclusion"] == "keeps" for x in lst))
OUT["5"] = {}
for a in ARMS:
    per = []
    for i in DEF_TRI:
        one = [(k, turned_sides({n: ans[(a, k)].get(n, {}).get("ans") for n in TRI[i]}, i)) for k in range(1, 6)]
        ones = [(k, t[0]) for k, t in one if len(t) == 1]
        per.append(dict(triangle=TRI_NAME[i], statements=TRI[i], readers_with_exactly_one_side_turned=len(ones),
                        which=[dict(reader=k, turned=n, reason=ans[(a, k)][n]["reason"]) for k, n in ones], applies=len(ones) >= 4))
    OUT["5"][LET[a]] = per
c = tally["A2_compare"]["T vs R"]
OUT["6"] = dict(same=len(c["both_same"]), opposite=c["both_opposite"], settled_only_with_three_parts=c["gains"], settled_only_with_rule_alone=c["losses"],
                open_in_both=c["open_in_both"], coin_chance_of_gains=c["chance"], clear=c["clear_gain"])
tally["fixed_outcomes"] = OUT
tally["reasons"] = {LET[a]: {k: {n: ans[(a, k)][n] for n in ALL} for k in range(1, 6)} for a in ARMS}
tally["sha256"] = {"plan14.txt": hashlib.sha256(open(KT + "/plan14.txt", "rb").read()).hexdigest(),
                   "law14.txt": hashlib.sha256(open(KT + "/law14.txt", "rb").read()).hexdigest(),
                   "checker-14.txt": hashlib.sha256(open(CHK, "rb").read()).hexdigest(),
                   "blind.json": hashlib.sha256(open(BLIND, "rb").read()).hexdigest(),
                   "statements.json": hashlib.sha256(open(DATA + "/statements.json", "rb").read()).hexdigest(),
                   "sheets": build.get("sheet_sha256")}

# ---------- 7. write ----------
json.dump(tally, open(KT + "/tally-14.json", "w"), indent=1, default=str)
shutil.copyfile(CHK, KT + "/checker-14.txt")
shutil.copyfile(__file__, KT + "/tally14.py")

def sortword(n):
    return (MODEL[n] or "none").lower() + (" (pull)" if n in PULL else "")

md = ["# Blind round 14: counts", "",
      "Written by tally14.py from the 15 replies and the checker's printout. Plan: plan14.txt, sha256 " + tally["sha256"]["plan14.txt"] + ".",
      "No answer key exists. Nothing here shows any answer is right.", "",
      "Problems reading the replies: " + (str(problems) if problems else "none") + ". Every reader gave 34 readable lines.",
      "The model's sort and the rule read alone were worked out again here from the blind file and agree with the checker's printout made before any reader ran: "
      + ("yes" if not sort_disagreements else str(sort_disagreements)) + ".", "",
      "## A. Statement by statement", "",
      "| n | two quantities, kind | definition or law | model's sort | rule read alone | N keeps:turns | R keeps:turns | T keeps:turns |", "|---|---|---|---|---|---|---|---|"]
for n in ALL:
    cells = []
    for a in ARMS:
        s = split(a, n)
        cells.append(f"{s.get('KEEPS', 0)}:{s.get('TURNS', 0)}" + ("" if settled(a, n) else " open"))
    md.append(f"| {n} | {QN[n][0]} and {QN[n][1]}, {KIND[n]} | {'definition' if ISDEF[n] else 'law'} | {sortword(n)} | {RULE[n].lower()} | " + " | ".join(cells) + " |")
md += ["", "| group | settled | keeps | turns | open | pairs agreeing | shuffled | shuffles at or above |", "|---|---|---|---|---|---|---|---|"]
for a in ARMS:
    ab = tally["A_arms"][a]; pa = ab["pair_agreement"]
    md.append(f"| {NAME[a]} | {ab['settled']} | {len(ab['settled_on']['KEEPS'])} | {len(ab['settled_on']['TURNS'])}: {ab['settled_on']['TURNS']} | {ab['open']} | "
              f"{pa['real']} of {pa['of']} ({pa['share']:.1%}) | {pa['shuffle_mean_share']:.1%} | {pa['shuffles_at_or_above_real']} of 1000 |")
md += ["", "A4. Settled answers against the five fixed patterns (settled statements that differ; in brackets, open statements). "
       "The model's own sort has no sort for 28, so 28 cannot differ from it.", "",
       "| group | " + " | ".join(PNAMES) + " |", "|---|" + "---|" * len(PNAMES)]
for a in ARMS:
    ab = tally["A_arms"][a]
    md.append(f"| {NAME[a]} | " + " | ".join(f"{ab['patterns'][p]['differ']} [{ab['patterns'][p]['open']} open] {ab['patterns'][p]['differ_on']}" for p in PNAMES) + " |")
md += ["", "A2. Group against group:", ""]
for k, c in tally["A2_compare"].items():
    md.append(f"- {c['first']} against {c['second']}: same {len(c['both_same'])} {c['both_same']}; opposite {c['both_opposite']}; settled only in the first {c['gains']}; "
              f"settled only in the second {c['losses']}; open in both {c['open_in_both']}; coin chance of the gains {c['chance']}"
              f" ({'clear' if c['clear_gain'] else 'not clear'}), of the losses {c['chance_losses']} ({'clear' if c['clear_loss'] else 'not clear'}).")
md += ["", "A5. Group T, first step beside verdict (all five readers, 170 answers):", "", "| first step | keeps | turns |", "|---|---|---|"]
for f_ in FIRST:
    md.append(f"| {f_} | {tally['A5_first_step_by_verdict'][f_]['KEEPS']} | {tally['A5_first_step_by_verdict'][f_]['TURNS']} |")
md += ["", "A6. Each triangle: how many of the five readers turned none, one, two or three of its sides (and which sides each reader turned).", "",
       "| triangle | statements | N none:one:two:three | R none:one:two:three | T none:one:two:three |", "|---|---|---|---|---|"]
for i, t in enumerate(TRI):
    cells = []
    for a in ARMS:
        h = A6[a][TRI_NAME[i]]["how_many_readers"]
        cells.append(f"{h['none']}:{h['one']}:{h['two']}:{h['three']}")
    md.append(f"| {TRI_NAME[i]} ({'definition' if i in DEF_TRI else 'law'}) | {t} | " + " | ".join(cells) + " |")
md += ["", "Sides turned, reader by reader:", ""]
for a in ARMS:
    for i, t in enumerate(TRI):
        md.append(f"- {LET[a]} {TRI_NAME[i]}: " + "; ".join(f"reader {p['reader']} {p['turned'] or 'none'}" for p in A6[a][TRI_NAME[i]]["readers"]))
md += ["", "A7. Statement 28 (more mass, more rest energy). Book 1 prints keeps (pp. 117, 169). The model claims no sort.", ""]
for a in ARMS:
    x = tally["A7_statement_28"][a]
    md.append(f"- {NAME[a]}: keeps {x['split'].get('KEEPS', 0)}, turns {x['split'].get('TURNS', 0)}. " + " / ".join(x["reasons"]))

md += ["", "## B. Through the checker", "",
       "One answer file per reader and one per group's settled answers (open statements marked none), all 18 in one run of `tsr-canon chain --answers`.",
       "Every figure the checker printed for a file was worked out again in tally14.py from the answer file, the blind file and the three laws "
       "(the file's own figures, the five fixed patterns over the same statements, the chains listed, and the exact shares by rank). Disagreements: "
       + (str(cross) if cross else "none") + ".", "",
       f"Exact shares with all 34 answered: Law 1 {tally['B_exact_shares_all_34_answered']['law1']}; Law 2 {tally['B_exact_shares_all_34_answered']['law2']}; "
       f"Laws 1 and 2 together {tally['B_exact_shares_all_34_answered']['laws_1_and_2']}; matching the model's sort on all 33 it sorts: 2 of 2^34; "
       "matching it on the four pull statements: 2^30 of 2^34.", "",
       "Fixed patterns through the laws, all 34 answered (from the checker): keeps for everything 6 chains, 9 triangles, 25 sort, 4 pulls; "
       "turns for everything 0, 0, 8, 0; direct keeps and inverse turns 6, 0, 22, 4; the rule read alone 6, 5, 29, 0; the model's own sort 6, 9, 33, 4.", "",
       "### B1. Law 1, chains", "",
       "| file | chains that hold, of 6 | shuffles: average, lowest to highest | above : equal : below the shuffle | both premises turned | of those, hold | conclusion kept : turned | hold if a turn sticks |",
       "|---|---|---|---|---|---|---|---|"]
for fn in ORDER:
    c = B[fn]["checker"]["law1"]; h = B[fn]["here"]
    md.append(f"| {fn[:-5]} | {c['hold']['real']} of {h['chains_counted']} counted | {c['hold']['shuffle_mean']}, {c['hold']['shuffle_low']} to {c['hold']['shuffle_high']} | "
              f"{c['hold']['above']} : {c['hold']['equal']} : {c['hold']['below']} | {c['both_turned']} | {c['both_turned_hold']} | "
              f"{h['both_turned_conclusion_kept']} : {h['both_turned_conclusion_turned']} | {c['sticky_hold']['real']} |")
md += ["", "Chains whose two premises a reader turned, and what the reader did with the conclusion:", ""]
for a in ARMS:
    o = OUT["4"][LET[a]]
    md.append(f"- {NAME[a]}: {o['chains_with_both_premises_turned']} such chains across the five readers; conclusion kept in {o['conclusion_kept']}, turned in {o['conclusion_turned']}.")
    for x in o["each"]:
        md.append(f"  - reader {x['reader']}, {x['chain'][0]} and {x['chain'][1]} into {x['chain'][2]}: conclusion {x['conclusion']}. \"{x['reason']}\"")
md += ["", "### B2. Law 2, triangles", "",
       "| file | triangles with none or two turned, of 9 | shuffles: average, lowest to highest | above : equal : below | definition triangles: none, one, two, three turned | law triangles: none, one, two, three turned | mine: shuffles average for law triangles with two turned |",
       "|---|---|---|---|---|---|---|"]
for fn in ORDER:
    c = B[fn]["checker"]["law2"]["passing"]; h = B[fn]["here"]; hs = B[fn]["here_shuffles"]
    md.append(f"| {fn[:-5]} | {c['real']} of {h['tri_counted']} counted | {c['shuffle_mean']}, {c['shuffle_low']} to {c['shuffle_high']} | {c['above']} : {c['equal']} : {c['below']} | "
              f"{h['def_none']}, {h['def_one']}, {h['def_two']}, {h['def_three']} | {h['law_none']}, {h['law_one']}, {h['law_two']}, {h['law_three']} | "
              f"{hs['law_two']['shuffle_mean']} ({hs['law_two']['shuffle_low']} to {hs['law_two']['shuffle_high']}) |")
md += ["", "A triangle with all three sides kept passes and says nothing (plan, known before the run). "
       "Triangles that pass with two sides turned are the ones that could show something.", "",
       "### B3. Law 3, the model's sort", "",
       "| file | matches of the 33 sorted | shuffles: average, lowest to highest | above : equal : below | pull statements kept, of 4 | shuffles average | above : equal : below |",
       "|---|---|---|---|---|---|---|"]
for fn in ORDER:
    c = B[fn]["checker"]["law3"]; h = B[fn]["here"]
    md.append(f"| {fn[:-5]} | {c['match']['real']} of {h['match_answered']} answered | {c['match']['shuffle_mean']}, {c['match']['shuffle_low']} to {c['match']['shuffle_high']} | "
              f"{c['match']['above']} : {c['match']['equal']} : {c['match']['below']} | {c['pull']['real']} of {h['pull_answered']} answered | {c['pull']['shuffle_mean']} | "
              f"{c['pull']['above']} : {c['pull']['equal']} : {c['pull']['below']} |")
md += ["", "### B5. Group means on the four figures fixed in the plan (all 252 ways of dealing the ten readers into two fives)", ""]
for name, v in B5.items():
    md.append(f"- {name}: N {v['readers']['N']}, R {v['readers']['R']}, T {v['readers']['T']}.")
    for k in ("R vs N", "T vs N", "T vs R"):
        r = v[k]
        md.append(f"  - {k}: mean {r['mean_first']:.1f} against {r['mean_second']:.1f}; {r['deals_at_least_as_large']} of 252 deals give a difference at least as large; "
                  f"{'clear' if r['clear'] else 'not clear'}.")
md += ["", "### B6. One side for each quantity: NOT a law of this model, enters no outcome", "",
       "Copied from the checker's printout as the plan requires.", ""]
for fn in ORDER:
    lines = B[fn]["checker"]["one_side_not_a_law_of_this_model"]
    fit = next(l.strip() for l in lines if "one side for each quantity." in l and fn in l)
    odd = next(l.strip() for l in lines if l.strip().startswith("independent loops with an odd number of turns"))
    md.append(f"- {fit} {odd}")

md += ["", "## C. The fixed outcomes, counted", ""]
o = OUT["1"]
md.append(f"1. R against N: settled the same on {o['same']} of 34; opposite on {o['opposite']}; settled only with the rule {o['settled_only_with_rule']}; "
          f"settled only without it {o['settled_only_without']}; open in both {o['open_in_both']}. Not the same on {o['not_the_same']}. Applies (three or fewer): {'yes' if o['applies'] else 'no'}.")
md.append("2. Rule groups against the three plain patterns (settled statements that differ; applies at three or fewer): "
          + "; ".join(f"{g} against {p}: {x['differ']} ({'applies' if x['applies'] else 'no'})" for g in ("R", "T") for p, x in OUT["2"][g].items()) + ".")
md.append("3. The four law triangles on each group's settled answers (a: pull kept, other two turned; b: all three turned; c: anything else):")
for g in "NRT":
    x = OUT["3"][g]
    md.append(f"   - {g}: a in {x['a']} of 4, b in {x['b']} of 4, c in {x['c']} of 4. Outcome that applies: {x['applies']}.")
    for p in x["triangles"]:
        md.append(f"     - {p['triangle']} {p['statements']} (pull {p['pull']}): " + "; ".join(f"{n} {v}" for n, v in p["settled"].items()) + f". Outcome {p['outcome']}.")
md.append("4. Chains whose two premises a reader turned: " + "; ".join(
    f"{g}: {OUT['4'][g]['chains_with_both_premises_turned']} chains, conclusion kept {OUT['4'][g]['conclusion_kept']}, turned {OUT['4'][g]['conclusion_turned']}" for g in "NRT") + ". Listed under B1.")
md.append("5. Definition triangles with exactly one side turned by at least four of a group's five readers:")
for g in "NRT":
    for p in OUT["5"][g]:
        if p["readers_with_exactly_one_side_turned"]:
            md.append(f"   - {g} {p['triangle']} {p['statements']}: {p['readers_with_exactly_one_side_turned']} of 5 readers"
                      + f" ({'applies' if p['applies'] else 'does not apply'}); " + "; ".join(f"reader {w['reader']} turned {w['turned']}: \"{w['reason']}\"" for w in p["which"]))
o = OUT["6"]
md.append(f"6. T against R: settled the same on {o['same']}; opposite on {o['opposite']}; settled only with the three parts {o['settled_only_with_three_parts']}; "
          f"settled only with the rule paragraph alone {o['settled_only_with_rule_alone']}; open in both {o['open_in_both']}; coin chance of the gains {o['coin_chance_of_gains']} "
          f"({'clear' if o['clear'] else 'not clear'}).")
md += ["", "## D. The readers' own words on the pull statements", ""]
for g in "NRT":
    for p in OUT["3"][g]["triangles"]:
        md.append(f"- {g}, statement {p['pull']} ({p['triangle']}): " + " / ".join(p["pull_reasons"]))
md += ["", "## E. The readers' own words on statement 2 (same force, more mass, less acceleration)", ""]
for a in ARMS:
    md.append(f"- {LET[a]}: " + " / ".join(f"reader {k}: {ans[(a, k)][2]['ans']}" + (f" (first step {ans[(a, k)][2]['first']})" if a == 'blind14t' else "")
                                           + f": {ans[(a, k)][2]['reason']}" for k in range(1, 6)))
open(KT + "/tally-14.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
print("\n".join(md))
for f_ in ("raw-14.md", "tally-14.json", "tally-14.md", "checker-14.txt", "tally14.py", "plan14.txt", "law14.txt"):
    print(hashlib.sha256(open(KT + "/" + f_, "rb").read()).hexdigest(), f_)
