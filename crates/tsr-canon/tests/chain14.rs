//! Round 14, on small made-up cases, the embedded data, and rounds 12 and 13 unchanged.

use std::collections::BTreeMap;
use std::process::Command;

use tsr_canon::chain::Answer;
use tsr_canon::chain13::{affine_fits, Equation};
use tsr_canon::chain14::{
    chains_hold, law1, law2, matches, requirements, round14_answers, triangles_pass, turned_chains,
    Clause, Data14, Model,
};
use tsr_canon::functor;

use Answer::{Keeps, Turns};

// ---- The new laws on hand-made cases ----

#[test]
fn law1_two_turns_compose_to_keeps() {
    assert!(law1(Turns, Turns, Keeps));
    assert!(!law1(Turns, Turns, Turns));
    assert!(law1(Keeps, Keeps, Keeps));
    assert!(law1(Keeps, Turns, Turns));
    assert!(law1(Turns, Keeps, Turns));
    assert!(!law1(Keeps, Turns, Keeps));
}

#[test]
fn law2_one_or_three_turned_fail_none_or_two_pass() {
    assert!(law2(Keeps, Keeps, Keeps));
    assert!(law2(Turns, Turns, Keeps));
    assert!(law2(Turns, Keeps, Turns));
    assert!(law2(Keeps, Turns, Turns));
    assert!(!law2(Turns, Keeps, Keeps));
    assert!(!law2(Keeps, Turns, Keeps));
    assert!(!law2(Keeps, Keeps, Turns));
    assert!(!law2(Turns, Turns, Turns));
}

#[test]
fn exact_share_of_one_chain_and_one_triangle() {
    // Three statements, one equation a + b + c = 0: 4 of 8 markings pass.
    let vars: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_string()).collect();
    let eq = Equation {
        ids: vars.clone(),
        value: false,
    };
    assert_eq!(
        affine_fits(&vars, std::slice::from_ref(&eq), &BTreeMap::new()),
        Some(2)
    );
}

// ---- The sorts on a small fixture ----

fn q(name: &str, class: &str) -> String {
    format!(r#"{{"name": "{name}", "sense": "made up", "class": "{class}"}}"#)
}

fn s(id: &str, a: &str, b: &str, kind: &str, relation_kind: &str) -> String {
    format!(
        r#"{{"id": "{id}", "quantities": [{a}, {b}], "kind": "{kind}", "relation": "made up", "relation_kind": "{relation_kind}"}}"#
    )
}

/// d1 a marked definition with a mass; n1 a marked law named in print; g1, g2, g3 a law triangle
/// (mass, separation, both); x1 mass and separation outside any triangle; o1 no mass or separation;
/// c1 follows g1 then g2; c2 follows g1 then o1 but is (iv) on its own; r1 rest energy and mass;
/// e1 a law with energy and no mass.
fn fixture() -> Data14 {
    let rows = [
        s(
            "d1",
            &q("mass", "mass"),
            &q("bulk", "other"),
            "direct",
            "definition",
        ),
        s(
            "n1",
            &q("mass", "mass"),
            &q("push", "other"),
            "direct",
            "law",
        ),
        s(
            "g1",
            &q("mass", "mass"),
            &q("pull", "other"),
            "direct",
            "law",
        ),
        s(
            "g2",
            &q("gap", "separation"),
            &q("pull", "other"),
            "inverse",
            "law",
        ),
        s(
            "g3",
            &q("mass", "mass"),
            &q("gap", "separation"),
            "direct",
            "law",
        ),
        s(
            "x1",
            &q("mass", "mass"),
            &q("gap", "separation"),
            "direct",
            "law",
        ),
        s(
            "o1",
            &q("pull", "other"),
            &q("spin", "other"),
            "direct",
            "law",
        ),
        s(
            "c1",
            &q("mass", "mass"),
            &q("pull", "other"),
            "direct",
            "law",
        ),
        s(
            "c2",
            &q("lap", "other"),
            &q("spin", "other"),
            "direct",
            "law",
        ),
        s(
            "r1",
            &q("mass", "mass"),
            &q("rest energy", "energy"),
            "direct",
            "law",
        ),
        s(
            "e1",
            &q("push", "other"),
            &q("work", "energy"),
            "direct",
            "law",
        ),
    ];
    let ids = [
        "d1", "n1", "g1", "g2", "g3", "x1", "o1", "c1", "c2", "r1", "e1",
    ];
    let statements: Vec<String> = ids
        .iter()
        .map(|id| format!(r#"{{"id": "{id}", "statement": "made up {id}"}}"#))
        .collect();
    let blind = format!(
        r#"{{"note": "made up", "statements": [{}],
  "triangles": [{{"statements": ["g1", "g2", "g3"], "relation": "made up"}}],
  "links": [
    {{"kind": "chain", "a": "g1", "b": "g2", "c": "c1", "shared": "pull"}},
    {{"kind": "chain", "a": "g1", "b": "o1", "c": "c2", "shared": "pull"}}
  ],
  "withdrawn": []}}"#,
        rows.join(",")
    );
    Data14::load(
        &format!("[{}]", statements.join(",")),
        &blind,
        r#"{"note": "made up", "ids": ["n1"]}"#,
    )
    .expect("fixture loads")
}

fn model(data: &Data14) -> Model {
    let (_, centre) = functor::embedded().expect("centre parses");
    Model::build(data, &centre)
}

#[test]
fn sorts_on_a_fixture() {
    let data = fixture();
    let m = model(&data);
    let clause =
        |id: &str| -> Vec<Clause> { m.get(id).unwrap().clauses.iter().map(|c| c.0).collect() };
    assert_eq!((m.sort("d1"), clause("d1")), (Some(Keeps), vec![Clause::I]));
    assert_eq!((m.sort("n1"), clause("n1")), (Some(Keeps), vec![Clause::I]));
    assert_eq!(
        (m.sort("g1"), clause("g1")),
        (Some(Turns), vec![Clause::II])
    );
    assert_eq!(
        (m.sort("g2"), clause("g2")),
        (Some(Turns), vec![Clause::II])
    );
    assert_eq!(
        (m.sort("g3"), clause("g3")),
        (Some(Keeps), vec![Clause::III])
    );
    assert_eq!(
        (m.sort("x1"), clause("x1")),
        (Some(Turns), vec![Clause::II])
    );
    assert_eq!(
        (m.sort("o1"), clause("o1")),
        (Some(Keeps), vec![Clause::IV])
    );
    // c1: (ii) turns on its own, (v) gives turns then turns = keeps: a conflict.
    assert_eq!(m.sort("c1"), None);
    assert_eq!(clause("c1"), vec![Clause::II, Clause::V]);
    // c2: (iv) keeps, (v) turns then keeps = turns: a conflict.
    assert_eq!(m.sort("c2"), None);
    // r1: (vi) keeps and (ii) turns: a conflict, no sort claimed.
    assert_eq!(m.sort("r1"), None);
    assert_eq!(clause("r1"), vec![Clause::VI, Clause::II]);
    assert_eq!(m.sort("e1"), Some(Keeps));

    // The rule read alone, and the pull statements.
    let rule = |id: &str| m.get(id).unwrap().rule;
    assert_eq!(rule("d1"), Keeps);
    assert_eq!(rule("n1"), Keeps);
    assert_eq!(rule("g3"), Turns);
    assert_eq!(rule("r1"), Turns);
    assert_eq!(m.pulls(), vec!["g3"]);

    // Every conflict is printed with both sides.
    let conflicts = m.conflicts(&data);
    assert_eq!(conflicts.len(), 3, "{conflicts:#?}");
    assert!(conflicts
        .iter()
        .any(|c| c.starts_with("c1: (ii) gives TURNS; (v) gives KEEPS")));
    assert!(conflicts
        .iter()
        .any(|c| c.starts_with("c2: (iv) gives KEEPS; (v) gives TURNS")));
    assert!(conflicts
        .iter()
        .any(|c| c.starts_with("r1: (vi) gives KEEPS; (ii) gives TURNS")));

    // The centre model: the centre object E for r1, nothing for e1; nothing listed as centre.
    assert_eq!(
        m.get("r1").unwrap().centre.as_ref().map(|c| c.0),
        Some(Keeps)
    );
    assert!(m.get("e1").unwrap().centre.is_none());
    assert!(m.sorted.iter().all(|s| !s.centre_listed));
}

#[test]
fn counts_on_a_fixture() {
    let data = fixture();
    let m = model(&data);
    let marking = |pairs: &[(&str, Answer)]| -> BTreeMap<String, Answer> {
        pairs.iter().map(|(k, a)| ((*k).to_string(), *a)).collect()
    };
    let a = marking(&[
        ("g1", Turns),
        ("g2", Turns),
        ("g3", Keeps),
        ("c1", Keeps),
        ("o1", Keeps),
    ]);
    assert_eq!(
        chains_hold(&data, &a),
        1,
        "c2 is unanswered and does not hold"
    );
    assert_eq!(turned_chains(&data, &a), (1, 1));
    assert_eq!(triangles_pass(&data, &a), 1);
    let b = marking(&[("g1", Turns), ("g2", Keeps), ("g3", Keeps), ("c1", Turns)]);
    assert_eq!(chains_hold(&data, &b), 1);
    assert_eq!(turned_chains(&data, &b), (0, 0));
    assert_eq!(triangles_pass(&data, &b), 0, "one turned side fails");
    let sorts = m.sorts();
    assert_eq!(
        matches(&["g1", "g2", "g3", "c1"], &sorts, &a),
        3,
        "c1 has no sort"
    );
    assert_eq!(matches(&m.pulls(), &sorts, &a), 1);
}

// ---- The embedded data ----

#[test]
fn embedded_round14() {
    let data = Data14::embedded().expect("round 14 data loads");
    let m = model(&data);
    assert_eq!(data.live().len(), 34);
    assert_eq!(m.pulls(), vec!["c14-18", "c14-21", "c14-24", "c14-27"]);
    let conflicts = m.conflicts(&data);
    assert_eq!(
        conflicts,
        vec!["c14-28: (vi) gives KEEPS; (ii) gives TURNS. No sort claimed."]
    );
    for r in requirements(&data, &m).expect("requirements count") {
        assert!(r.met, "{} not met: {}", r.what, r.reached);
    }
}

#[test]
fn answer_files_go_to_their_round() {
    let data = Data14::embedded().expect("round 14 data loads");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let write = |name: &str, body: &str| {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p
    };
    let r14 = write("r14.json", r#"{"c14-01": "keeps", "c14-02": "none"}"#);
    assert_eq!(
        round14_answers(&r14, &data).unwrap().map(|f| f.len()),
        Some(2)
    );
    let r13 = write("r13.json", r#"{"c13-01": "keeps"}"#);
    assert!(round14_answers(&r13, &data).unwrap().is_none());
    let empty = write("empty.json", "{}");
    assert!(round14_answers(&empty, &data).unwrap().is_none());
    let unknown = write("unknown.json", r#"{"c14-99": "keeps"}"#);
    assert!(round14_answers(&unknown, &data).is_err());
}

// ---- Rounds 12 and 13 unchanged ----

const GOLDEN_NO_ANSWERS: &str = include_str!("golden/chain-no-answers.txt");
const GOLDEN_MADE_UP_R13: &str = include_str!("golden/chain-made-up-r13.txt");

fn chain(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tsr-canon"))
        .arg("chain")
        .args(args)
        .output()
        .expect("tsr-canon runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

#[test]
fn rounds_12_and_13_unchanged_with_no_answers() {
    let out = chain(&[]);
    let rest = out
        .strip_prefix(GOLDEN_NO_ANSWERS)
        .expect("the printout before round 14 is byte for byte the golden one");
    assert!(rest.starts_with("\n== Round 14: the model sorts relationships"));
    assert!(rest.contains("No round 14 answer file was given"));
}

#[test]
fn rounds_12_and_13_unchanged_with_a_round13_file() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/made-up-r13.json");
    let out = chain(&["--answers", path]);
    let rest = out
        .strip_prefix(GOLDEN_MADE_UP_R13)
        .expect("the printout before round 14 is byte for byte the golden one");
    assert!(rest.starts_with("\n== Round 14: the model sorts relationships"));
    assert!(rest.contains("No round 14 answer file was given"));
}
