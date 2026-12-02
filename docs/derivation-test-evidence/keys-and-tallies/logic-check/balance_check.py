#!/usr/bin/env python3
"""balance_check.py

Do a set of keeps / turns verdicts compose without contradiction?

Each verdict joins two things. Keeps and turns compose like + and -:
keep after keep is keep, keep after turn is turn, turn after turn is keep.
So going round any closed loop of verdicts must come back to keep, which
means every loop needs an even number of turns. A set of verdicts with that
property is called balanced: it is the same as being able to give every thing
one of two marks so that a verdict is "keeps" exactly when its two things
carry the same mark.

Usage:
  balance_check.py <verdicts.json> [--closure] [--variants] [--drop-basis "<basis>"]...

  --closure      also add factor-to-factor "keeps" for every kept formula in
                 the file's "formulas" list (arithmetic of a kept definition)
  --variants     run the named what-if variants (only meaningful on the
                 director's encoding, which has the ids they refer to)
  --drop-basis   leave out relations whose basis equals this text
"""
import copy
import itertools
import json
import sys


def par(verdict):
    return 0 if verdict == "keeps" else 1


def build(things, relations):
    ids = [t["id"] for t in things]
    seen = set(ids)
    adj = {i: [] for i in ids}
    for k, r in enumerate(relations):
        for x in (r["a"], r["b"]):
            if x not in seen:
                seen.add(x)
                ids.append(x)
                adj[x] = []
        adj[r["a"]].append((r["b"], par(r["verdict"]), k))
        adj[r["b"]].append((r["a"], par(r["verdict"]), k))
    return ids, adj


def analyse(things, relations):
    ids, adj = build(things, relations)
    mark, parent, comp, tree = {}, {}, {}, set()
    ncomp = 0
    for s in ids:
        if s in mark:
            continue
        ncomp += 1
        mark[s], parent[s], comp[s] = 0, None, ncomp
        queue = [s]
        while queue:
            u = queue.pop(0)
            for v, p, k in adj[u]:
                if v not in mark:
                    mark[v] = mark[u] ^ p
                    parent[v] = (u, k)
                    comp[v] = ncomp
                    tree.add(k)
                    queue.append(v)

    def path_to_root(x):
        out = []
        while parent[x] is not None:
            u, k = parent[x]
            out.append(k)
            x = u
        return out

    conflicts = []
    for k, r in enumerate(relations):
        if k in tree:
            continue
        if mark[r["a"]] ^ mark[r["b"]] != par(r["verdict"]):
            pa, pb = path_to_root(r["a"]), path_to_root(r["b"])
            while pa and pb and pa[-1] == pb[-1]:
                pa.pop()
                pb.pop()
            conflicts.append((k, pa + pb))
    used = [i for i in ids if adj[i]]
    return {
        "balanced": not conflicts,
        "conflicts": conflicts,
        "mark": mark,
        "comp": comp,
        "ncomp_all": ncomp,
        "things_used": len(used),
        "ncomp_used": len({comp[i] for i in used}),
        "loops": len(relations) - len(used) + len({comp[i] for i in used}),
    }


def connected_without(things, relations, k):
    rest = relations[:k] + relations[k + 1:]
    ids, adj = build(things, rest)
    a, b = relations[k]["a"], relations[k]["b"]
    if a == b:
        return True
    seen, queue = {a}, [a]
    while queue:
        u = queue.pop(0)
        for v, _, _ in adj.get(u, []):
            if v == b:
                return True
            if v not in seen:
                seen.add(v)
                queue.append(v)
    return False


def tag(r):
    n = r.get("n")
    head = f"R{n} " if n is not None else ""
    return f"{head}{r['a']} - {r['b']} [{r['verdict']}]"


def report(name, things, relations, detail=True):
    res = analyse(things, relations)
    keeps = sum(1 for r in relations if r["verdict"] == "keeps")
    turns = len(relations) - keeps
    print(f"\n=== {name} ===")
    print(f"things in use: {res['things_used']}   verdicts: {len(relations)} ({keeps} keeps, {turns} turns)")
    print(f"separate groups: {res['ncomp_used']}   independent loops: {res['loops']}")
    print("RESULT:", "CONSISTENT (every loop has an even number of turns)" if res["balanced"]
          else f"CONTRADICTION ({len(res['conflicts'])} loop(s) with an odd number of turns)")
    for k, cyc in res["conflicts"]:
        print("  odd loop closed by:", tag(relations[k]))
        for j in cyc:
            print("      with:", tag(relations[j]))
    if not detail:
        return res
    if res["balanced"]:
        groups = {}
        for i, c in res["comp"].items():
            groups.setdefault(c, {0: [], 1: []})[res["mark"][i]].append(i)
        for c, g in sorted(groups.items()):
            if len(g[0]) + len(g[1]) < 2:
                continue
            print(f"  group {c}: mark A = {', '.join(g[0])}")
            print(f"  {' ' * len(f'group {c}:')} mark B = {', '.join(g[1]) if g[1] else '(none)'}")
    # leave-one-out: which verdicts can be worked out from the others?
    bridges, derivable, mismatched, unresolved = [], [], [], []
    for k, r in enumerate(relations):
        if not connected_without(things, relations, k):
            bridges.append(k)
            continue
        rest = relations[:k] + relations[k + 1:]
        rr = analyse(things, rest)
        if not rr["balanced"]:
            # the others contradict each other, so they fix nothing for this verdict
            unresolved.append(k)
            continue
        want = "keeps" if rr["mark"][r["a"]] == rr["mark"][r["b"]] else "turns"
        derivable.append(k)
        if want != r["verdict"]:
            mismatched.append((k, want))
    print(f"leave-one-out: {len(derivable)} of {len(relations)} verdicts sit in a loop, so the others fix what they must be;")
    print(f"               {len(derivable) - len(mismatched)} of those {len(derivable)} come out as given.")
    for k, want in mismatched:
        print(f"  the others require {want} for:", tag(relations[k]))
    if unresolved:
        print(f"               {len(unresolved)} verdicts sit in a loop, but the others contradict each other"
              " without them, so this check cannot test them.")
    print(f"               {len(bridges)} verdicts sit in no loop, so this check cannot test them:")
    for k in bridges:
        print("     ", tag(relations[k]))
    # single-change test
    breaks = 0
    for k in range(len(relations)):
        rel2 = copy.deepcopy(relations)
        rel2[k]["verdict"] = "turns" if rel2[k]["verdict"] == "keeps" else "keeps"
        if not analyse(things, rel2)["balanced"]:
            breaks += 1
    if res["balanced"]:
        print(f"single-change test: reversing any one verdict breaks consistency in {breaks} of {len(relations)} cases.")
    return res


def with_closure(data):
    rel = copy.deepcopy(data["relations"])
    have = {frozenset((r["a"], r["b"])) for r in rel}
    added = 0
    for f in data.get("formulas", []):
        if f.get("verdict", "keeps") != "keeps":
            continue
        members = [f["result"]] + list(f["factors"])
        for a, b in itertools.combinations(members, 2):
            if a == b or frozenset((a, b)) in have:
                continue
            have.add(frozenset((a, b)))
            rel.append({"a": a, "b": b, "verdict": "keeps", "page": f.get("page"),
                        "quote": "", "basis": "arithmetic of a kept definition"})
            added += 1
    return rel, added


def flip(rel, pairs):
    out = copy.deepcopy(rel)
    for a, b in pairs:
        hit = False
        for r in out:
            if {r["a"], r["b"]} == {a, b}:
                r["verdict"] = "turns" if r["verdict"] == "keeps" else "keeps"
                hit = True
        if not hit:
            raise SystemExit(f"variant refers to a missing relation {a} - {b}")
    return out


def min_repair(things, relations, locked, max_k=4):
    """smallest sets of other verdicts that must also reverse to restore consistency"""
    free = [k for k in range(len(relations)) if k not in locked]
    for size in range(0, max_k + 1):
        found = []
        for combo in itertools.combinations(free, size):
            rel2 = copy.deepcopy(relations)
            for k in combo:
                rel2[k]["verdict"] = "turns" if rel2[k]["verdict"] == "keeps" else "keeps"
            if analyse(things, rel2)["balanced"]:
                found.append(combo)
        if found:
            return size, found
    return None, []


def idx(relations, a, b):
    for k, r in enumerate(relations):
        if {r["a"], r["b"]} == {a, b}:
            return k
    raise SystemExit(f"missing relation {a} - {b}")


def variants(things, base):
    print("\n\n########## WHAT-IF VARIANTS (each changes the printed reading in one named way) ##########")

    # A: the flipped cost counted as energy itself, not as "each next bit"
    relA = copy.deepcopy(base)
    for r in relA:
        for side in ("a", "b"):
            if r[side] == "cost_next":
                r[side] = "energy"
    report("A  the cost in row eight counted as energy itself (not 'each next bit')", things, relA, detail=False)

    report("B1 gravity turned against mass, everything else as printed", things,
           flip(base, [("gravity", "mass")]), detail=False)
    report("B2 two-sided reading: gravity turned against mass and against energy, lensing turned against mass",
           things, flip(base, [("gravity", "mass"), ("gravity", "energy"), ("lensing", "mass")]), detail=False)

    relC = copy.deepcopy(base) + [
        {"a": "pull", "b": "mass", "verdict": "turns", "basis": "round 14 readers"},
        {"a": "pull", "b": "separation", "verdict": "turns", "basis": "round 14 readers"},
        {"a": "mass", "b": "separation", "verdict": "turns", "basis": "round 14 readers"},
    ]
    report("C  round 14 readers' pattern: all three readings of one gravitation law turned", things, relC, detail=False)

    relD = [r for r in copy.deepcopy(base) if "held_short" not in (r["a"], r["b"])]
    relD.append({"a": "speed", "b": "mass", "verdict": "turns", "basis": "variant"})
    report("D  row nine read as a plain turn between mass and speed (no separate 'held short')", things, relD, detail=False)

    report("E  force treated as a cost: force turned against mass and against acceleration", things,
           flip(base, [("force", "mass"), ("force", "acceleration")]), detail=False)
    report("E2 force turned against mass only", things, flip(base, [("force", "mass")]), detail=False)

    relF = flip(base, [("energy", "mass")])
    report("F  number seven turned (mass and energy), everything else as printed", things, relF, detail=False)
    k7 = idx(relF, "energy", "mass")
    size, sets = min_repair(things, relF, locked={k7})
    print(f"   to make a table with seven turned hold together, at least {size} other verdict(s) must reverse too. Every smallest way:")
    for combo in sets:
        print("     - " + "; ".join(tag(base[k]) for k in combo))
    kc = idx(relF, "gravity", "energy")
    size, sets = min_repair(things, relF, locked={k7, kc})
    print(f"   same, but keeping 'what curves space and time is energy' (gravity - energy) as printed: at least {size} other verdict(s). Every smallest way:")
    for combo in sets:
        print("     - " + "; ".join(tag(base[k]) for k in combo))

    relG = copy.deepcopy(base)
    for r in relG:
        if "mass" in (r["a"], r["b"]):
            r["verdict"] = "turns"
    report("G  'anything with mass in it turns' (every verdict touching mass set to turns)", things, relG, detail=False)


def main():
    args = sys.argv[1:]
    if not args:
        raise SystemExit(__doc__)
    path = args[0]
    data = json.load(open(path))
    things = data["things"]
    relations = data["relations"]
    drops = [args[i + 1] for i, a in enumerate(args) if a == "--drop-basis"]
    print(f"file: {path}")
    report("AS GIVEN", things, relations)
    if drops:
        kept = [r for r in relations if r.get("basis") not in drops]
        report(f"LEAVING OUT basis = {drops}", things, kept)
    if "--closure" in args:
        rel, added = with_closure(data)
        report(f"WITH ARITHMETIC OF KEPT FORMULAS ADDED ({added} verdicts added)", things, rel)
    if "--variants" in args:
        variants(things, relations)


if __name__ == "__main__":
    main()
