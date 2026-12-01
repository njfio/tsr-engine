//! Round 12 and stops as a forgetting step, on small made-up examples, and the embedded data.

use std::collections::{BTreeMap, BTreeSet};

use tsr_canon::chain::{Answer, ChainData, Extra, Outcome, SEED};
use tsr_canon::chain12::{
    agreement, count12, judge12, key_answers, load_key, shuffled_agreement, stops_with_answer,
    Data12, Key, Left, Link12, Mark, Version,
};
use tsr_canon::{canon, Verdict};

use Answer::{Keeps, Turns};

fn statements(ids: &[&str]) -> String {
    let rows: Vec<String> = ids
        .iter()
        .map(|id| format!(r#"{{"id": "{id}", "statement": "made up"}}"#))
        .collect();
    format!("[{}]", rows.join(","))
}

/// A made-up blind file: x1 a rate in units only, x2 needs two places, x3 survives both.
fn blind(links: &str) -> String {
    format!(
        r#"{{
  "note": "made up",
  "quantities": [
    {{"name": "p", "sort": "mass", "meaning": "made up"}},
    {{"name": "q", "sort": "distance", "meaning": "made up"}},
    {{"name": "r", "sort": "neither", "meaning": "made up"}}
  ],
  "statements": [
    {{"id": "x1", "relationship": true, "quantities": ["p"], "kind": "other", "kind_note": "", "two_more_or_less": false, "reference": "-"}},
    {{"id": "x2", "relationship": true, "quantities": ["p", "q"], "kind": "inverse", "kind_note": "", "two_more_or_less": true, "reference": "-"}},
    {{"id": "x3", "relationship": true, "quantities": ["q", "r"], "kind": "direct", "kind_note": "", "two_more_or_less": true, "reference": "-"}}
  ],
  "links": [{links}],
  "cross_links": [],
  "forgetting": [
    {{"id": "x1", "left_after_forgetting": "nothing", "what_is_left": "", "needs_two_places": false, "note": "only a rate in units", "reference": "-"}},
    {{"id": "x2", "left_after_forgetting": "something", "what_is_left": "a rise and fall", "needs_two_places": true, "note": "two places", "reference": "-"}},
    {{"id": "x3", "left_after_forgetting": "something", "what_is_left": "a rise", "needs_two_places": false, "note": "survives", "reference": "-"}}
  ],
  "withdrawn": []
}}"#
    )
}

fn data(links: &str) -> Data12 {
    Data12::load(
        &statements(&["x1", "x2", "x3"]),
        &blind(links),
        &BTreeSet::new(),
    )
    .expect("made-up data loads")
}

fn answers(pairs: &[(&str, Answer)]) -> BTreeMap<String, Answer> {
    pairs.iter().map(|(k, a)| ((*k).to_string(), *a)).collect()
}

#[test]
fn a_rate_in_units_only_stops_under_both_versions() {
    let d = data("");
    let f = d.forgetting("x1").unwrap();
    assert_eq!(f.left_after_forgetting, Left::Nothing);
    assert!(Version::A.stops(f));
    assert!(Version::B.stops(f));
}

#[test]
fn a_statement_that_needs_two_places_stops_under_b_only() {
    let d = data("");
    let f = d.forgetting("x2").unwrap();
    assert!(!Version::A.stops(f));
    assert!(Version::B.stops(f));
}

#[test]
fn a_statement_that_survives_crosses_under_both() {
    let d = data("");
    let f = d.forgetting("x3").unwrap();
    assert!(!Version::A.stops(f));
    assert!(!Version::B.stops(f));
}

#[test]
fn agreement_counts_rows_called_as_print_and_shuffles_are_repeatable() {
    let d = data("");
    // Print: x1 stops, x2 crosses, x3 crosses.
    let printed = vec![
        ("x1".to_string(), true),
        ("x2".to_string(), false),
        ("x3".to_string(), false),
    ];
    assert_eq!(agreement(Version::A, &printed, &d), 3);
    assert_eq!(agreement(Version::B, &printed, &d), 2);
    let s1 = shuffled_agreement(Version::A, &printed, &d, SEED, 50);
    let s2 = shuffled_agreement(Version::A, &printed, &d, SEED, 50);
    assert_eq!(s1, s2);
    assert_eq!(s1.len(), 50);
    // One stop among three rows: a shuffle agrees on 3 or 1 rows under A.
    assert!(s1.iter().all(|n| *n == 3 || *n == 1));
}

#[test]
fn key_leaves_out_no_partner_and_skip() {
    let key: Key = serde_json::from_str(r#"{"x1": "no_partner", "x2": "turns", "x3": "skip"}"#)
        .expect("key parses");
    assert_eq!(key.get("x1"), Some(&Mark::NoPartner));
    assert_eq!(key_answers(&key), answers(&[("x2", Turns)]));
}

#[test]
fn a_missing_key_is_none_and_an_unknown_id_fails() {
    let d = data("");
    let missing = std::path::Path::new("/nonexistent/round12/author-key.json");
    assert!(load_key(missing, &d).unwrap().is_none());
    let dir = std::env::temp_dir().join(format!("tsr-canon-chain12-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("author-key.json");
    std::fs::write(&path, r#"{"y9": "keeps"}"#).unwrap();
    assert!(load_key(&path, &d).is_err());
    std::fs::write(&path, r#"{"x2": "keeps"}"#).unwrap();
    assert_eq!(load_key(&path, &d).unwrap().unwrap().len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn adds_extra_is_sorted_by_the_blind_file() {
    let d = data(
        r#"{"kind": "adds", "a": "x2", "c": "x3", "extra": "p", "extra_sort": "mass", "why": "made up", "reference": "-"}"#,
    );
    let link: &Link12 = &d.blind.links[0];
    assert_eq!(
        judge12(link, &answers(&[("x2", Keeps), ("x3", Turns)])),
        Some(Outcome::Changed(Extra::Mass))
    );
    let n = count12(&[link], &answers(&[("x2", Keeps), ("x3", Turns)]));
    assert_eq!(n.changed_mass_or_distance, 1);
    assert_eq!(n.holds(), 1);
    // Unanswered: not judged.
    assert_eq!(judge12(link, &answers(&[("x2", Keeps)])), None);
}

#[test]
fn a_link_to_a_statement_that_is_not_two_way_is_not_counted() {
    let d = data(
        r#"{"kind": "adds", "a": "x1", "c": "x3", "extra": "p", "extra_sort": "mass", "why": "made up", "reference": "-"}"#,
    );
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let why = d.eligibility(&chain, &d.blind.links[0].link);
    assert_eq!(why.len(), 1);
    assert!(why[0].starts_with("x1 "));
}

#[test]
fn sign_edges_need_an_answer_once_a_key_exists() {
    let d = data("");
    assert_eq!(d.new_edges(None).len(), 2);
    assert_eq!(d.new_edges(Some(&answers(&[("x3", Keeps)]))).len(), 1);
}

#[test]
fn bad_blind_data_fails() {
    let bad = blind("").replace(r#""quantities": ["p"]"#, r#""quantities": ["nope"]"#);
    assert!(Data12::load(&statements(&["x1", "x2", "x3"]), &bad, &BTreeSet::new()).is_err());
    assert!(Data12::load(&statements(&["x1", "x2"]), &blind(""), &BTreeSet::new()).is_err());
    let no_sort = blind(
        r#"{"kind": "adds", "a": "x2", "c": "x3", "extra": "p", "why": "-", "reference": "-"}"#,
    );
    assert!(Data12::load(&statements(&["x1", "x2", "x3"]), &no_sort, &BTreeSet::new()).is_err());
}

#[test]
fn embedded_round12_data_loads_and_covers_all_52() {
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let d = Data12::embedded(&chain).unwrap();
    assert_eq!(d.statements.len(), 30);
    assert_eq!(d.blind.forgetting.len(), 52);
}

#[test]
fn consistency_counts_rows_that_print_stops_with_an_answer() {
    let c = canon().unwrap();
    let both = stops_with_answer(&c);
    for id in &both {
        let r = c.rows.iter().find(|r| &r.id == id).unwrap();
        assert_eq!(r.verdict, Verdict::Stops);
    }
}

#[test]
fn the_report_runs_with_and_without_a_made_up_key() {
    let c = canon().unwrap();
    let chain = ChainData::embedded(&c).unwrap();
    let (kinds, _) = tsr_canon::functor::embedded().unwrap();
    let d = Data12::embedded(&chain).unwrap();
    let none = tsr_canon::chain12::report(&d, &chain, &kinds, &c, None);
    assert!(none.contains("is not there"));
    // A made-up key, alternating marks; it exercises the code and stands for no one's answers.
    let marks = [Mark::Keeps, Mark::Turns, Mark::NoPartner, Mark::Skip];
    let key: Key = d
        .statements
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.clone(), marks[i % 4]))
        .collect();
    let with = tsr_canon::chain12::report(&d, &chain, &kinds, &c, Some(&key));
    assert!(with.contains("The owner's key is there"));
    assert!(with.contains("c. One sign for each term"));
    assert!(with.contains("== Stops as a forgetting step =="));
}
