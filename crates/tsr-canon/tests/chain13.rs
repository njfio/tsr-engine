//! Round 13, on small made-up examples, and the embedded data.

use std::collections::{BTreeMap, BTreeSet};

use tsr_canon::canon;
use tsr_canon::chain::{Answer, ChainData};
use tsr_canon::chain13::{
    affine_fits, closes, fewest_left_out, file_answers, law_fits, link_equations, load_answers,
    odd_loops, report, sign_fits, AnswerFile, Data13, Equation, Names, Reply, VOCABULARY,
};
use tsr_canon::functor::{loops, signs, Edge, Law};

use Answer::{Keeps, Turns};

fn statements(ids: &[&str]) -> String {
    let rows: Vec<String> = ids
        .iter()
        .map(|id| format!(r#"{{"id": "{id}", "statement": "made up"}}"#))
        .collect();
    format!("[{}]", rows.join(","))
}

fn stmt(id: &str, a: &str, b: &str) -> String {
    format!(
        r#"{{"id": "{id}", "relationship": true, "quantities": [{a}, {b}], "kind": "direct", "kind_note": "", "two_more_or_less": true, "held_fixed": "", "reference": "-"}}"#
    )
}

fn q(name: &str) -> String {
    format!(r#"{{"name": "{name}", "sense": null}}"#)
}

fn qs(name: &str, sense: &str) -> String {
    format!(r#"{{"name": "{name}", "sense": "{sense}"}}"#)
}

/// A made-up blind file: a triangle mass-time-distance where one distance has its own sense,
/// and a second mass-time statement.
fn blind(links: &str) -> String {
    let vocabulary: Vec<String> = VOCABULARY.iter().map(|v| format!("\"{v}\"")).collect();
    format!(
        r#"{{
  "note": "made up",
  "vocabulary": [{}],
  "sense_labels": [{{"name": "distance", "sense": "gap", "meaning": "made up"}}],
  "statements": [{}, {}, {}, {}],
  "links": [{links}],
  "cross_links": [],
  "withdrawn": []
}}"#,
        vocabulary.join(", "),
        stmt("y1", &q("mass"), &q("time")),
        stmt("y2", &q("time"), &q("distance")),
        stmt("y3", &q("mass"), &qs("distance", "gap")),
        stmt("y4", &q("time"), &q("mass")),
    )
}

const CHAIN: &str = r#"{"kind": "chain", "a": "y1", "b": "y2", "c": "y3", "x": "mass", "y": "time", "z": "distance", "shared": "time", "why": "made up", "reference": "-"}"#;

fn data(links: &str) -> Data13 {
    Data13::load(
        &statements(&["y1", "y2", "y3", "y4"]),
        &blind(links),
        &BTreeSet::new(),
    )
    .expect("made-up data loads")
}

fn edge(row: &str, u: &str, v: &str, answer: Answer) -> Edge {
    Edge {
        row: row.into(),
        u: u.into(),
        v: v.into(),
        answer,
    }
}

/// Count markings of `free` (with `fixed` held) that allow signs, by trying every one.
fn brute_signs(free: &[Edge], fixed: &[Edge]) -> usize {
    (0u32..(1 << free.len()))
        .filter(|mask| {
            let mut all: Vec<Edge> = fixed.to_vec();
            for (i, e) in free.iter().enumerate() {
                let mut e = e.clone();
                e.answer = if mask & (1 << i) == 0 { Keeps } else { Turns };
                all.push(e);
            }
            signs(&all.iter().collect::<Vec<_>>()).is_some()
        })
        .count()
}

#[test]
fn splitting_a_sense_adds_a_quantity_and_removes_a_loop() {
    let d = data("");
    let given = d.edges(Names::AsGiven, None);
    let split = d.edges(Names::Split, None);
    let g: Vec<&Edge> = given.iter().collect();
    let s: Vec<&Edge> = split.iter().collect();
    // Given: 4 statements over mass, time, distance: 4 - 3 + 1 = 2 loops.
    assert_eq!(loops(&g), 2);
    // Split: distance [gap] is its own quantity: 4 - 4 + 1 = 1 loop.
    assert_eq!(loops(&s), 1);
    assert_eq!(split[2].v, "distance [gap]");
}

#[test]
fn a_chain_qualifies_only_when_its_quantities_close() {
    let d = data(CHAIN);
    let link = &d.blind.links[0].link;
    assert!(d.eligibility(Names::AsGiven, &[], link).is_empty());
    let why = d.eligibility(Names::Split, &[], link);
    assert_eq!(why.len(), 1);
    assert!(why[0].starts_with("the quantities do not close"));
}

#[test]
fn closes_needs_one_shared_quantity_and_the_other_two_joined() {
    let p = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert!(closes(&p("x", "y"), &p("y", "z"), &p("z", "x")));
    assert!(!closes(&p("x", "y"), &p("x", "y"), &p("x", "y")));
    assert!(!closes(&p("x", "y"), &p("y", "z"), &p("x", "w")));
}

#[test]
fn pairs_joined_twice_are_listed_in_each_version() {
    let d = data("");
    let given = d.shared_pairs(Names::AsGiven);
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].0, ("mass".to_string(), "time".to_string()));
    assert_eq!(given[0].1, vec!["y1".to_string(), "y4".to_string()]);
    assert_eq!(d.shared_pairs(Names::Split).len(), 1);
}

#[test]
fn sign_fits_match_brute_force_with_fixed_edges_and_a_self_loop() {
    let free = vec![
        edge("e1", "a", "b", Keeps),
        edge("e2", "b", "c", Keeps),
        edge("e3", "c", "a", Keeps),
        edge("e4", "c", "d", Keeps),
        edge("e5", "a", "b", Keeps),
    ];
    let cases: Vec<Vec<Edge>> = vec![
        vec![],
        vec![edge("f1", "a", "d", Turns)],
        vec![edge("f1", "d", "e", Keeps)],
        vec![edge("f1", "a", "a", Keeps)],
        vec![edge("f1", "a", "a", Turns)],
    ];
    for fixed in cases {
        let brute = brute_signs(&free, &fixed);
        let fit = sign_fits(&free, &fixed).map_or(0, |k| 1usize << k);
        assert_eq!(fit, brute, "fixed {fixed:?}");
    }
    // A free self-loop must keep: half the markings.
    let lone = vec![edge("s", "a", "a", Keeps)];
    assert_eq!(sign_fits(&lone, &[]), Some(0));
    assert_eq!(brute_signs(&lone, &[]), 1);
}

#[test]
fn affine_fits_count_markings_that_make_every_link_hold() {
    let v = |xs: &[&str]| xs.iter().map(|x| (*x).to_string()).collect::<Vec<_>>();
    let eq = |ids: &[&str], value| Equation { ids: v(ids), value };
    // a+b+c = 0 over three: 4 of 8.
    assert_eq!(
        affine_fits(
            &v(&["a", "b", "c"]),
            &[eq(&["a", "b", "c"], false)],
            &BTreeMap::new()
        ),
        Some(2)
    );
    // a+b = 1 and a+b = 0: none.
    assert_eq!(
        affine_fits(
            &v(&["a", "b"]),
            &[eq(&["a", "b"], true), eq(&["a", "b"], false)],
            &BTreeMap::new()
        ),
        None
    );
    // A fixed turns moves the value: a + p = 0 with p turns forces a turns.
    let fixed = BTreeMap::from([("p".to_string(), Turns)]);
    assert_eq!(
        affine_fits(&v(&["a"]), &[eq(&["a", "p"], false)], &fixed),
        Some(0)
    );
}

#[test]
fn link_equations_follow_the_link_kinds() {
    let d = data(&format!(
        r#"{CHAIN}, {{"kind": "adds", "a": "y1", "c": "y4", "extra": "mass", "extra_sort": "mass", "why": "made up", "reference": "-"}}"#
    ));
    let links: Vec<_> = d.blind.links.iter().collect();
    let eqs = link_equations(&links);
    assert_eq!(eqs[0].ids.len(), 3);
    assert!(!eqs[0].value);
    assert_eq!(eqs[1].ids, vec!["y1".to_string(), "y4".to_string()]);
    assert!(eqs[1].value);
    let vars: Vec<String> = ["y1", "y2", "y3", "y4"]
        .iter()
        .map(|s| (*s).into())
        .collect();
    // Under parity, the chain holds in 8 of 16 and the adds (changed) in 8 of 16: 4 together.
    assert_eq!(
        law_fits(Law::Parity, &links, &vars, &BTreeMap::new()),
        Some(4)
    );
}

#[test]
fn fewest_left_out_finds_the_smallest_set() {
    let es = [
        edge("e1", "a", "b", Keeps),
        edge("e2", "b", "c", Keeps),
        edge("e3", "c", "a", Turns),
        edge("e4", "a", "b", Turns),
    ];
    let refs: Vec<&Edge> = es.iter().collect();
    // Triangle odd (one fix) and the a-b pair disagrees (one fix); e1 fixes both.
    let (n, set) = fewest_left_out(&refs);
    assert_eq!(n, 1);
    assert_eq!(set.len(), 1);
    let ok = [edge("e1", "a", "b", Turns)];
    assert_eq!(fewest_left_out(&ok.iter().collect::<Vec<_>>()).0, 0);
}

#[test]
fn edges_need_a_keeps_or_turns_answer_once_a_key_exists() {
    let d = data("");
    let a = BTreeMap::from([("y2".to_string(), Turns)]);
    let e = d.edges(Names::AsGiven, Some(&a));
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].answer, Turns);
}

#[test]
fn an_answer_file_loads_and_an_unknown_id_fails() {
    let d = data("");
    let missing = std::path::Path::new("/nonexistent/round13/answers.json");
    assert!(load_answers(missing, &d).is_err());
    let dir = std::env::temp_dir().join(format!("tsr-canon-chain13-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("reader.json");
    std::fs::write(&path, r#"{"c99": "keeps"}"#).unwrap();
    assert!(load_answers(&path, &d).is_err());
    std::fs::write(&path, r#"{"y1": "maybe"}"#).unwrap();
    assert!(load_answers(&path, &d).is_err());
    std::fs::write(&path, r#"{"y2": "turns", "y3": "none"}"#).unwrap();
    let f = load_answers(&path, &d).unwrap();
    assert_eq!(f.get("y3"), Some(&Reply::None));
    assert_eq!(
        file_answers(&f),
        BTreeMap::from([("y2".to_string(), Turns)])
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn odd_loops_count_fundamental_loops_with_odd_turns() {
    // Triangle a-b-c with one turns, plus a pair a-b keeps: tree a-b (e1), a-c (e3); loops e2, e4.
    let es = [
        edge("e1", "a", "b", Keeps),
        edge("e2", "b", "c", Keeps),
        edge("e3", "c", "a", Turns),
        edge("e4", "a", "b", Keeps),
    ];
    assert_eq!(odd_loops(&es.iter().collect::<Vec<_>>()), 1);
    let even = [edge("e1", "a", "b", Turns), edge("e2", "b", "a", Turns)];
    assert_eq!(odd_loops(&even.iter().collect::<Vec<_>>()), 0);
    let lone = [edge("s", "a", "a", Turns)];
    assert_eq!(odd_loops(&lone.iter().collect::<Vec<_>>()), 1);
}

fn file(pairs: &[(&str, Reply)]) -> AnswerFile {
    pairs.iter().map(|(k, r)| ((*k).to_string(), *r)).collect()
}

fn made_up_report(files: &[(String, AnswerFile)]) -> String {
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let (kinds, _) = tsr_canon::functor::embedded().unwrap();
    report(&data(CHAIN), &chain, &kinds, files)
}

#[test]
fn a_made_up_file_that_fits_is_reported_as_a_fit_keeps_for_everything_reaches() {
    let f = file(&[
        ("y1", Reply::Keeps),
        ("y2", Reply::Keeps),
        ("y3", Reply::Keeps),
        ("y4", Reply::Keeps),
    ]);
    let out = made_up_report(&[("fits.json".to_string(), f)]);
    assert!(out.contains("=== Answer file fits.json ==="));
    assert!(out.contains("fits.json: the answers fit one sign per term as built."));
    assert!(out.contains("Keeps for everything also fits; this fit says no more than that."));
    assert!(out.contains("fits.json: 1 of 1 counted links hold as built."));
    assert!(!out.contains("No answer file was given"));
}

#[test]
fn a_made_up_file_that_does_not_fit_lists_what_to_change() {
    // y1 and y4 join the same two quantities; one keeps and one turns cannot both fit.
    let f = file(&[
        ("y1", Reply::Keeps),
        ("y2", Reply::Keeps),
        ("y3", Reply::None),
        ("y4", Reply::Turns),
    ]);
    let out = made_up_report(&[("misses.json".to_string(), f)]);
    assert!(out.contains("misses.json: the answers do not fit one sign per term as built."));
    assert!(out.contains("mismatch with one sign per term as built: y"));
    assert!(out.contains("left out 1: y3 (none)"));
    assert!(out.contains("y3 has no keeps or turns answer"));
}

#[test]
fn bad_blind_data_fails() {
    let ids = statements(&["y1", "y2", "y3", "y4"]);
    let none = BTreeSet::new();
    let unknown_name = blind("").replacen(
        r#""name": "mass", "sense": null"#,
        r#""name": "heat", "sense": null"#,
        1,
    );
    assert!(Data13::load(&ids, &unknown_name, &none).is_err());
    let unknown_sense = blind("").replace(r#""sense": "gap"}"#, r#""sense": "nope"}"#);
    assert!(Data13::load(&ids, &unknown_sense, &none).is_err());
    assert!(Data13::load(&statements(&["y1", "y2"]), &blind(""), &none).is_err());
    let no_sort = blind(
        r#"{"kind": "adds", "a": "y1", "c": "y4", "extra": "mass", "why": "-", "reference": "-"}"#,
    );
    assert!(Data13::load(&ids, &no_sort, &none).is_err());
    let stray = blind(&CHAIN.replace(r#""c": "y3""#, r#""c": "b3-table-01""#));
    assert!(Data13::load(&ids, &stray, &none).is_err());
}

#[test]
fn embedded_round13_data_loads() {
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let d = Data13::embedded(&chain).unwrap();
    assert_eq!(d.statements.len(), 24);
    assert_eq!(d.blind.statements.len(), 24);
}

#[test]
fn the_report_runs_with_and_without_a_made_up_key() {
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let (kinds, _) = tsr_canon::functor::embedded().unwrap();
    let d = Data13::embedded(&chain).unwrap();
    let none = tsr_canon::chain13::report(&d, &chain, &kinds, &[]);
    assert!(none.contains("No answer file was given"));
    assert!(none.contains("-- Names as given --"));
    assert!(none.contains("-- Names split by sense --"));
    // A made-up answer file, alternating replies; it exercises the code and stands for no one's
    // answers.
    let replies = [
        Reply::Keeps,
        Reply::Turns,
        Reply::Turns,
        Reply::Keeps,
        Reply::None,
    ];
    let f: AnswerFile = d
        .statements
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.clone(), replies[i % 5]))
        .collect();
    let with = tsr_canon::chain13::report(&d, &chain, &kinds, &[("made-up.json".to_string(), f)]);
    assert!(with.contains("=== Answer file made-up.json ==="));
    assert!(with.contains("c. One sign for each term, the 24"));
    assert!(with.contains("a. Composition, links among the 24"));
    assert!(with.contains("-- made-up.json: Names split by sense --"));
}
