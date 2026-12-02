"""Round 13 tally. Counts exactly what plan13.txt lists. No answer key exists.
Reads the readers' replies from the session transcript (verbatim), so nothing is retyped.
Stage a: replies, statement counts, answer files.   Stage b (after the checker has run): the loops."""
import json, re, hashlib, itertools, random, collections, math, subprocess, sys, os, shutil

T = "<director session transcript (.jsonl), not in the repo>"
EV = "docs/derivation-test-evidence"
S = "<director scratch directory>"
REPO = "."
BLIND = REPO + "/crates/tsr-canon/data/chain13/blind.json"
ANSDIR = S + "/r13/answers"
KT = EV + "/keys-and-tallies"
SEED = 20261201
ARMS = ["blind13n", "blind13r", "blind13t"]
LET = {"blind13n": "N", "blind13r": "R", "blind13t": "T"}
NAME = {"blind13n": "N (no rule)", "blind13r": "R (rule paragraph)", "blind13t": "T (three parts)"}
VALID = ("KEEPS", "TURNS")
FIRST = ("RESISTANCE", "IDENTITY", "ENERGY", "NONE")
ALL = list(range(1, 25))

# ---------- 1. pull the replies out of the transcript, verbatim ----------
pat = re.compile(r"/sheets/(blind13[nrt])/reader([1-5])\.txt")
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
        if arm == "blind13t":
            if len(parts) < 4 or parts[0].upper() not in FIRST or parts[2].upper() not in VALID:
                bad.append(s); continue
            rec = dict(first=parts[0].upper(), word=parts[1], ans=parts[2].upper(), sure=parts[3].upper(),
                       reason=" | ".join(parts[4:]))
        else:
            if len(parts) < 2 or parts[0].upper() not in VALID:
                bad.append(s); continue
            rec = dict(ans=parts[0].upper(), sure=parts[1].upper(), reason=" | ".join(parts[2:]))
        if n in out or not (1 <= n <= 24):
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
        if len(d) < 24:
            problems.append(f"{a} reader {k}: {len(d)} readable lines, missing {sorted(set(ALL) - set(d))}")

# ---------- 2. fixed facts, all from the blind file and the build record ----------
build = json.load(open(S + "/r13/build13.json"))
rows = {r["n"]: r for r in build["rows"]}
blind = json.load(open(BLIND))
bs = {int(s["id"][4:]): s for s in blind["statements"]}
assert sorted(bs) == ALL
QN = {n: [q["name"] for q in bs[n]["quantities"]] for n in ALL}                                   # names as given
QS = {n: [q["name"] + (":" + q["sense"] if q["sense"] else "") for q in bs[n]["quantities"]] for n in ALL}  # names split by sense
KIND = {n: bs[n]["kind"] for n in ALL}
MASS = sorted(n for n in ALL if "mass" in QN[n])
SEP = sorted(n for n in ALL if any(q["sense"] == "separation" for q in bs[n]["quantities"]))
assert MASS == [1, 2, 6, 7, 22], MASS
assert SEP == [8], SEP
CHAINS = [(int(l["a"][4:]), int(l["b"][4:]), int(l["c"][4:])) for l in blind["links"] if l["kind"] == "chain"]
assert sorted(CHAINS) == sorted([(18, 19, 20), (1, 7, 3), (1, 22, 9), (2, 22, 10), (2, 6, 5), (23, 12, 24), (17, 13, 15), (19, 13, 21)]), CHAINS
PAIRS = [(17, 18), (8, 15), (14, 16)]
for x, y in PAIRS:
    assert sorted(QN[x]) == sorted(QN[y]), (x, y)
PATS = {"P1 keeps for everything": {n: "KEEPS" for n in ALL},
        "P2 turns for everything": {n: "TURNS" for n in ALL},
        "P3 direct keeps, inverse turns": {n: ("KEEPS" if KIND[n] == "direct" else "TURNS") for n in ALL},
        "P4 mass turns, no mass keeps": {n: ("TURNS" if n in MASS else "KEEPS") for n in ALL},
        "P5 mass or separation turns": {n: ("TURNS" if n in MASS or n in SEP else "KEEPS") for n in ALL}}
assert all(k in ("direct", "inverse") for k in KIND.values())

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
        miss = [n for n in ns if st[n] != p[n]]
        # distance from the pattern over all 24: a settled answer that differs, or an open statement
        out["patterns"][name] = dict(match=len(ns) - len(miss), of=len(ns), differ_on=miss,
                                     differ_or_open=len(miss) + (24 - len(ns)))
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

tally = dict(written_by="tally13.py", plan="plan13.txt", seed=SEED, problems=problems, readable_lines=readable,
             A1_splits={a: {n: dict(split(a, n)) for n in ALL} for a in ARMS},
             A_arms={a: arm_block(a) for a in ARMS},
             A2_compare={f"{a} vs {b}": compare(a, b) for a, b in (("blind13r", "blind13n"), ("blind13t", "blind13n"), ("blind13t", "blind13r"))})
ct = collections.Counter()
for k in range(1, 6):
    for n, r in ans[("blind13t", k)].items():
        ct[(r["first"], r["ans"])] += 1
tally["A5_first_step_by_verdict"] = {f: {v: ct[(f, v)] for v in VALID} for f in FIRST}
tally["A5_per_statement"] = {n: dict(first=dict(collections.Counter(ans[("blind13t", k)][n]["first"] for k in range(1, 6) if n in ans[("blind13t", k)])),
                                     verdict=dict(split("blind13t", n))) for n in ALL}

# ---------- 4. answer files (kept outside the repo) ----------
os.makedirs(ANSDIR, exist_ok=True)
FILES = {}  # file name -> {n: 'keeps'|'turns'|'none'}
for a in ARMS:
    for k in range(1, 6):
        FILES[f"{LET[a]}-reader{k}.json"] = {n: ans[(a, k)][n]["ans"].lower() if n in ans[(a, k)] else "none" for n in ALL}
    FILES[f"{LET[a]}-settled.json"] = {n: (settled(a, n) or "none").lower() for n in ALL}
for name, p in PATS.items():
    FILES[f"{name.split()[0]}.json"] = {n: p[n].lower() for n in ALL}
for fn, d in FILES.items():
    json.dump({f"c13-{n:02d}": d[n] for n in ALL}, open(f"{ANSDIR}/{fn}", "w"), indent=1)

with open(KT + "/raw-13.md", "w", encoding="utf-8") as f:
    f.write("# Blind round 13: the 15 replies, as returned\n\nCopied by program from the session record. Nothing retyped.\n"
            "Each reader got one sheet and the round 12 briefing. Model: Sonnet. Run 2026-12-01, after plan13.txt.\n")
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
        print(NAME[a], "settled", ab["settled"], "keeps", len(ab["settled_on"]["KEEPS"]), "turns", ab["settled_on"]["TURNS"], "open", ab["open"])
    print("answer files:", len(FILES), "in", ANSDIR)
    sys.exit(0)

# ---------- 5. part B: read from the checker's printout, then worked out again here as a cross-check ----------
CHK = S + "/r13/checker-13.txt"
ctext = open(CHK, encoding="utf-8").read()
ORDER = ([f"{L}-reader{k}.json" for L in "NRT" for k in range(1, 6)] + [f"{L}-settled.json" for L in "NRT"]
         + [f"P{i}.json" for i in range(1, 6)])
parts = re.split(r"^=== Answer file (.+?) ===$", ctext, flags=re.M)
secs = {parts[i]: parts[i + 1] for i in range(1, len(parts), 2)}
assert list(secs) == ORDER, list(secs)
VERS = (("as_given", "Names as given"), ("split", "Names split by sense"))

def shuf(label, s):
    m = re.search(re.escape(label) + r": real (\d+); shuffles average ([\d.]+), lowest (\d+), highest (\d+)", s)
    return dict(real=int(m[1]), shuffle_mean=float(m[2]), shuffle_low=int(m[3]), shuffle_high=int(m[4])) if m else None

def abe(label, s):
    m = re.search(re.escape(label) + r" above the shuffle's in (\d+) of 1000, below in (\d+), equal in (\d+)", s)
    return dict(above=int(m[1]), below=int(m[2]), equal=int(m[3])) if m else None

def sign_block(s, fn):
    m = re.search(r"(\d+) statements over (\d+) quantities, in (\d+) piece\(s\), (\d+) independent loops", s)
    k = re.search(r"\), (\d+) of (\d+) markings", s)
    fit = f"{fn}: the answers fit one sign per term as built." in s
    nofit = f"{fn}: the answers do not fit one sign per term as built." in s
    assert fit != nofit, (fn, s[:300])
    g = re.search(r"groups (\[.*?\]) and (\[.*?\]); the smaller (\[.*?\])", s)
    return dict(statements=int(m[1]), quantities=int(m[2]), pieces=int(m[3]), loops=int(m[4]),
                markings_fit=int(k[1]), markings_all=int(k[2]), fits=fit,
                odd_loops=shuf("independent loops with an odd number of turns", s),
                fewest=shuf("fewest answers to change", s), fewest_vs_shuffle=abe("Real fewest", s),
                groups=[json.loads(g[1]), json.loads(g[2])] if g else None,
                mismatch=[dict(id=a, between=b, answered=c) for a, b, c in
                          re.findall(r"mismatch with one sign per term as built: (\S+) \((.+?), answered (\w+)\)", s)],
                also_fits=re.findall(r"^\s*(.+?) also fits; this fit says no more than that\.", s, flags=re.M))

def comp_block(s, fn):
    m = re.search(re.escape(fn) + r": (\d+) of (\d+) counted links hold as built", s)
    return dict(links_hold=int(m[1]), links=int(m[2]), chain_hold=shuf("chain links that hold", s),
                chain_fail=shuf("chain links that do not", s), holds=shuf("holds (the control's comparison)", s),
                holds_vs_shuffle=abe("Real holds", s),
                mismatch=re.findall(r"mismatch between the answers and composition as built: (.+?) \(", s),
                also_fits=re.findall(r"^\s*(.+?) also fits; this fit says no more than that\.", s, flags=re.M))

B = {}
for fn in ORDER:
    sec = secs[fn]
    i1, i2 = sec.index(f"-- {fn}: {VERS[0][1]} --"), sec.index(f"-- {fn}: {VERS[1][1]} --")
    left = re.search(r"(\d+) keeps or turns; left out (\d+)", sec)
    B[fn] = dict(answered=int(left[1]), left_out=int(left[2]))
    for (key, _), v in zip(VERS, (sec[i1:i2], sec[i2:])):
        a0 = v.index("a. Composition, links among the 24")
        c0 = v.index("c. One sign for each term, the 24")
        c1 = v.index("c. One sign for each term, with the printed relationships added")
        B[fn][key] = dict(composition=comp_block(v[a0:c0], fn), sign24=sign_block(v[c0:c1], fn),
                          sign_with_printed_added=sign_block(v[c1:], fn))

# worked out again here, from the answer files and the blind file alone
def fit_stats(d, Q):
    st = [n for n in ALL if d[n] != "none"]
    qs = sorted({q for n in st for q in Q[n]})
    best, sols = None, []
    for bits in itertools.product((0, 1), repeat=len(qs) - 1):
        sign = dict(zip(qs, (0,) + bits))
        bad = tuple(n for n in st if (sign[Q[n][0]] != sign[Q[n][1]]) != (d[n] == "turns"))
        if best is None or len(bad) < best:
            best, sols = len(bad), [(bad, sign)]
        elif len(bad) == best:
            sols.append((bad, sign))
    sets = sorted({s[0] for s in sols})
    sides = None
    if best == 0:
        sg = sols[0][1]
        a_, b_ = sorted(q for q in qs if sg[q] == 0), sorted(q for q in qs if sg[q] == 1)
        sides = sorted([a_, b_], key=lambda x: (-len(x), x))
    return dict(fewest=best, cheapest_fixes=len(sets), fixes=[list(s) for s in sets[:12]],
                in_every_cheapest_fix=sorted(set.intersection(*[set(s) for s in sets])) if sets else [],
                in_some_cheapest_fix=sorted(set.union(*[set(s) for s in sets])) if sets else [], sides=sides)

def chain_stats(d):
    out = []
    for a, b, c in CHAINS:
        if "none" in (d[a], d[b], d[c]):
            out.append(dict(triple=[a, b, c], counted=False)); continue
        want = "turns" if (d[a] == "turns") != (d[b] == "turns") else "keeps"
        out.append(dict(triple=[a, b, c], counted=True, holds=d[c] == want, answers=[d[a], d[b], d[c]]))
    return out

cross = []
for fn in ORDER:
    d = FILES[fn]
    ch = chain_stats(d)
    B[fn]["chain_triples"] = ch
    B[fn]["chain_hold"] = sum(1 for c in ch if c.get("holds"))
    B[fn]["chain_counted"] = sum(1 for c in ch if c["counted"])
    B[fn]["pairs_same"] = {f"{a} and {b}": (None if "none" in (d[a], d[b]) else d[a] == d[b]) for a, b in PAIRS}
    B[fn]["distance_to_pattern"] = {name.split()[0]: sum(1 for n in ALL if d[n] != PATS[name][n].lower()) for name in PATS}
    B[fn]["turned"] = [n for n in ALL if d[n] == "turns"]
    for key, Q in (("as_given", QN), ("split", QS)):
        fs = fit_stats(d, Q)
        B[fn][key]["here"] = fs
        pr = B[fn][key]["sign24"]
        if (fs["fewest"] == 0) != pr["fits"] or fs["fewest"] != pr["fewest"]["real"]:
            cross.append(f"{fn} {key}: fit here {fs['fewest']} vs checker fits={pr['fits']} fewest={pr['fewest']['real']}")
        if pr["groups"] and fs["sides"] and sorted(map(sorted, pr["groups"])) != sorted(
                sorted(q.split(":")[0] if key == "as_given" else q for q in g) for g in fs["sides"]):
            B[fn][key]["sides_note"] = "checker's group names differ in spelling from the names here; both kept"
        cc = B[fn][key]["composition"]["chain_hold"]["real"]
        if cc != B[fn]["chain_hold"]:
            cross.append(f"{fn} {key}: chain triples here {B[fn]['chain_hold']} vs checker {cc}")
tally["B_cross_check_disagreements"] = cross

# B6: the ten readers dealt into two fives, all 252 ways
def b6(x, y):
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

B6 = {}
for key, _ in VERS:
    few = {L: [B[f"{L}-reader{k}.json"][key]["sign24"]["fewest"]["real"] for k in range(1, 6)] for L in "NRT"}
    B6[key] = {"fewest": few, "R vs N": b6(few["R"], few["N"]), "T vs N": b6(few["T"], few["N"]), "T vs R": b6(few["T"], few["R"])}
ch = {L: [B[f"{L}-reader{k}.json"]["chain_hold"] for k in range(1, 6)] for L in "NRT"}
tally["B"] = B
tally["B6"] = B6
tally["B_chain_triples_by_group"] = ch
tally["B_exact_share"] = {"as_given": "512 of 16,777,216", "split": "1,024 of 16,777,216"}
tally["sha256"] = {"plan13.txt": hashlib.sha256(open(KT + "/plan13.txt", "rb").read()).hexdigest(),
                   "checker-13.txt": hashlib.sha256(open(CHK, "rb").read()).hexdigest(),
                   "blind.json": hashlib.sha256(open(BLIND, "rb").read()).hexdigest()}

# ---------- 6. write ----------
json.dump(tally, open(KT + "/tally-13.json", "w"), indent=1, default=str)
shutil.copyfile(CHK, KT + "/checker-13.txt")
shutil.copyfile(__file__, KT + "/tally13.py")

def L(n):  # short label
    return f"{n} ({' and '.join(QS[n]).replace(':distance_travelled', ' travelled').replace(':separation', ' apart').replace(':kinetic_energy', ' of motion')}, {KIND[n]})"

md = ["# Blind round 13: counts", "", "Written by tally13.py from the 15 replies and the checker's printout. Plan: plan13.txt, sha256 "
      + tally["sha256"]["plan13.txt"] + ".", "", "## A. Statement by statement", "",
      "| n | quantities, kind | N keeps:turns | R keeps:turns | T keeps:turns |", "|---|---|---|---|---|"]
for n in ALL:
    cells = []
    for a in ARMS:
        s = split(a, n)
        cells.append(f"{s.get('KEEPS', 0)}:{s.get('TURNS', 0)}" + ("" if settled(a, n) else " open"))
    md.append(f"| {n} | {L(n).split(' (', 1)[1][:-1]} | " + " | ".join(cells) + " |")
md += ["", "| group | settled | keeps | turns | open | pairs agreeing | shuffled | shuffles at or above |", "|---|---|---|---|---|---|---|---|"]
for a in ARMS:
    ab = tally["A_arms"][a]; pa = ab["pair_agreement"]
    md.append(f"| {NAME[a]} | {ab['settled']} | {len(ab['settled_on']['KEEPS'])} | {ab['settled_on']['TURNS']} | {ab['open']} | "
              f"{pa['real']} of {pa['of']} ({pa['share']:.1%}) | {pa['shuffle_mean_share']:.1%} | {pa['shuffles_at_or_above_real']} of 1000 |")
md += ["", "Settled answers against the plain patterns (settled statements that differ; in brackets, differ or open, out of 24):", "",
       "| group | " + " | ".join(PATS) + " |", "|---|" + "---|" * len(PATS)]
for a in ARMS:
    ab = tally["A_arms"][a]
    md.append(f"| {NAME[a]} | " + " | ".join(f"{len(ab['patterns'][p]['differ_on'])} [{ab['patterns'][p]['differ_or_open']}]" for p in PATS) + " |")
md += ["", "Group against group:", ""]
for k, c in tally["A2_compare"].items():
    md.append(f"- {c['first']} against {c['second']}: same {len(c['both_same'])}; opposite {c['both_opposite']}; settled only in the first {c['gains']}; "
              f"settled only in the second {c['losses']}; open in both {c['open_in_both']}; coin chance of the gains {c['chance']}, of the losses {c['chance_losses']}.")
md += ["", "Group T, first step beside verdict (all five readers, 120 answers):", "", "| first step | keeps | turns |", "|---|---|---|"]
for f_ in FIRST:
    md.append(f"| {f_} | {tally['A5_first_step_by_verdict'][f_]['KEEPS']} | {tally['A5_first_step_by_verdict'][f_]['TURNS']} |")

md += ["", "## B. The loops", "", "Exact share of all markings that fit one sign per term: 512 of 16,777,216 with names as given, 1,024 of 16,777,216 with names split.",
       "Cross-check: fit, fewest-to-change and chain triples were worked out again in tally13.py from the answer files; disagreements with the checker: "
       + (str(cross) if cross else "none") + "."]
for key, title in VERS:
    md += ["", f"### {title}", "",
           "| file | turned | fits | fewest to change | shuffles: average, lowest to highest | below : equal : above shuffles | cheapest fixes | must change in every cheapest fix | chain triples of 8 | shuffles average | within 3 of |",
           "|---|---|---|---|---|---|---|---|---|---|---|"]
    for fn in ORDER:
        b = B[fn]; s = b[key]["sign24"]; h = b[key]["here"]; c = b[key]["composition"]
        fv = s["fewest_vs_shuffle"]
        near = [p for p, dist in b["distance_to_pattern"].items() if dist <= 3]
        md.append(f"| {fn[:-5]} | {b['turned']} | {'yes' if s['fits'] else 'no'} | {s['fewest']['real']} | {s['fewest']['shuffle_mean']}, {s['fewest']['shuffle_low']} to {s['fewest']['shuffle_high']} | "
                  + (f"{fv['below']} : {fv['equal']} : {fv['above']}" if fv else "not printed") +
                  f" | {h['cheapest_fixes']} | {h['in_every_cheapest_fix']} | {c['chain_hold']['real']} of {b['chain_counted']} | {c['chain_hold']['shuffle_mean']} | {', '.join(near) or 'none'} |")
    md += ["", "Files that fit, and the two sides:", ""]
    for fn in ORDER:
        h = B[fn][key]["here"]
        if h["sides"]:
            md.append(f"- {fn[:-5]}: {h['sides'][1] or '(nothing)'} on one side, the other {len(h['sides'][0])} quantities on the other.")
    md += ["", "Fewest-to-change, group against group (all 252 ways of dealing the ten readers into two fives):", ""]
    for k in ("R vs N", "T vs N", "T vs R"):
        r = B6[key][k]
        md.append(f"- {k}: {r['first']} mean {r['mean_first']:.1f} against {r['second']} mean {r['mean_second']:.1f}; "
                  f"{r['deals_at_least_as_large']} of 252 deals give a difference at least as large; {'clear' if r['clear'] else 'not clear'}.")
md += ["", "### Pairs of statements joining the same two quantities", "", "| file | 17 and 18 | 8 and 15 | 14 and 16 |", "|---|---|---|---|"]
for fn in ORDER:
    p = B[fn]["pairs_same"]
    md.append(f"| {fn[:-5]} | " + " | ".join({True: "same", False: "different", None: "left out"}[p[k]] for k in p) + " |")
md += ["", "### Chain triples that do not compose as built", ""]
for fn in ORDER:
    bad = [c for c in B[fn]["chain_triples"] if c["counted"] and not c["holds"]]
    if bad:
        md.append(f"- {fn[:-5]}: " + "; ".join(f"{c['triple'][0]} + {c['triple'][1]} -> {c['triple'][2]} ({', '.join(c['answers'])})" for c in bad))
open(KT + "/tally-13.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
print("\n".join(md))
for f_ in ("raw-13.md", "tally-13.json", "tally-13.md", "checker-13.txt", "tally13.py", "plan13.txt"):
    print(hashlib.sha256(open(KT + "/" + f_, "rb").read()).hexdigest(), f_)
