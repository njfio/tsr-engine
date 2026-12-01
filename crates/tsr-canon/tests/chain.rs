//! The chain check on small made-up examples, and the embedded data.

use std::collections::{BTreeMap, BTreeSet};

use tsr_canon::chain::{
    count, inconsistent_sets, judge, report, shuffled_counts, sort_extra, Answer, BlindLinks,
    BlindRow, ChainData, Extra, Link, Outcome, Place, PlacedTerm, Printed, SplitMix64, SEED,
};
use tsr_canon::{canon, Mirror, Verdict};

use Answer::{Keeps, Turns};

fn answers(pairs: &[(&str, Answer)]) -> BTreeMap<String, Answer> {
    pairs.iter().map(|(k, a)| ((*k).to_string(), *a)).collect()
}

fn chain(a: &str, b: &str, c: &str, shared: &str) -> Link {
    Link::Chain {
        a: a.into(),
        b: b.into(),
        c: c.into(),
        x: "x".into(),
        y: shared.into(),
        z: "z".into(),
        shared: shared.into(),
        why: String::new(),
        reference: String::new(),
    }
}

fn same(a: &str, b: &str) -> Link {
    Link::Same {
        a: a.into(),
        b: b.into(),
        why: String::new(),
        reference: String::new(),
    }
}

fn adds(a: &str, c: &str, extra: &str) -> Link {
    Link::Adds {
        a: a.into(),
        c: c.into(),
        extra: extra.into(),
        why: String::new(),
        reference: String::new(),
    }
}

fn none() -> BTreeMap<String, Verdict> {
    BTreeMap::new()
}

#[test]
fn keep_and_turn_compose_mod_two() {
    assert_eq!(Keeps.compose(Keeps), Keeps);
    assert_eq!(Turns.compose(Turns), Keeps);
    assert_eq!(Keeps.compose(Turns), Turns);
    assert_eq!(Turns.compose(Keeps), Turns);
}

#[test]
fn keep_keep_chain_holds_only_when_c_keeps() {
    let link = chain("A", "B", "C", "y");
    let ok = answers(&[("A", Keeps), ("B", Keeps), ("C", Keeps)]);
    let fork = answers(&[("A", Keeps), ("B", Keeps), ("C", Turns)]);
    assert_eq!(judge(&link, &ok, &none()), Some(Outcome::Holds));
    assert_eq!(judge(&link, &fork, &none()), Some(Outcome::Fork));
}

#[test]
fn turn_turn_chain_holds_only_when_c_keeps() {
    let link = chain("A", "B", "C", "y");
    let ok = answers(&[("A", Turns), ("B", Turns), ("C", Keeps)]);
    let fork = answers(&[("A", Turns), ("B", Turns), ("C", Turns)]);
    assert_eq!(judge(&link, &ok, &none()), Some(Outcome::Holds));
    assert_eq!(judge(&link, &fork, &none()), Some(Outcome::Fork));
}

#[test]
fn mixed_chain_holds_only_when_c_turns() {
    let link = chain("A", "B", "C", "y");
    let ok = answers(&[("A", Keeps), ("B", Turns), ("C", Turns)]);
    let fork = answers(&[("A", Turns), ("B", Keeps), ("C", Keeps)]);
    assert_eq!(judge(&link, &ok, &none()), Some(Outcome::Holds));
    assert_eq!(judge(&link, &fork, &none()), Some(Outcome::Fork));
}

#[test]
fn a_link_without_every_answer_is_not_judged() {
    let link = chain("A", "B", "C", "y");
    let partial = answers(&[("A", Keeps), ("B", Keeps)]);
    assert_eq!(judge(&link, &partial, &none()), None);
}

#[test]
fn same_link_forks_on_answers_or_on_crosses_and_stops() {
    let link = same("A", "B");
    let both_keep = answers(&[("A", Keeps), ("B", Keeps)]);
    assert_eq!(judge(&link, &both_keep, &none()), Some(Outcome::Holds));
    let split = answers(&[("A", Keeps), ("B", Turns)]);
    assert_eq!(judge(&link, &split, &none()), Some(Outcome::Fork));
    let verdicts: BTreeMap<String, Verdict> = [
        ("A".to_string(), Verdict::Crosses),
        ("B".to_string(), Verdict::Stops),
    ]
    .into_iter()
    .collect();
    assert_eq!(judge(&link, &both_keep, &verdicts), Some(Outcome::Fork));
}

#[test]
fn a_fork_is_counted_and_no_answer_changes() {
    let links = [chain("A", "B", "C", "y"), same("C", "D")];
    let refs: Vec<&Link> = links.iter().collect();
    let given = answers(&[("A", Keeps), ("B", Turns), ("C", Keeps), ("D", Keeps)]);
    let before = given.clone();
    let n = count(&refs, &given, &none());
    assert_eq!(n.chain_forks, 1);
    assert_eq!(n.same_holds, 1);
    assert_eq!(n.holds(), 1);
    assert_eq!(given, before);
}

#[test]
fn a_route_through_unanswered_rows_that_cannot_hold_is_found() {
    // A + B -> U and A + B -> W with U = W: the third link cannot hold when A and B differ,
    // whatever U and W are. U and W have no printed answer and none is filled in.
    let links = [
        chain("A", "B", "U", "y"),
        chain("A", "B", "W", "y"),
        same("U", "W"),
        chain("A", "A", "W", "y"),
    ];
    let refs: Vec<&Link> = links.iter().collect();
    let given = answers(&[("A", Keeps), ("B", Turns)]);
    let sets = inconsistent_sets(&refs, &given);
    assert!(!sets.is_empty());
    assert!(sets.iter().all(|s| s.contains(&3)));
    let fine = answers(&[("A", Keeps), ("B", Keeps)]);
    assert!(inconsistent_sets(&refs, &fine).is_empty());
}

#[test]
fn adds_extra_sorts_by_the_fixed_table() {
    assert_eq!(sort_extra("a nonzero rest mass"), Extra::Mass);
    assert_eq!(sort_extra("Inertia"), Extra::Mass);
    assert_eq!(sort_extra("the distance between them"), Extra::Distance);
    assert_eq!(sort_extra("transverse lengths unchanged"), Extra::Distance);
    assert_eq!(sort_extra("a spatial interval"), Extra::Distance);
    assert_eq!(sort_extra("energy"), Extra::Centre);
    assert_eq!(sort_extra("zero momentum (p = 0)"), Extra::None);
    // Two things named: the first row of the table that matches wins.
    assert_eq!(sort_extra("energy and a mass"), Extra::Mass);
    // Whole words only.
    assert_eq!(sort_extra("massless photons"), Extra::None);
}

#[test]
fn adds_counts_split_four_ways() {
    let links = [
        adds("A", "B", "a mass"),
        adds("A", "C", "zero momentum"),
        adds("A", "D", "the distance"),
        adds("A", "E", "energy"),
    ];
    let refs: Vec<&Link> = links.iter().collect();
    let given = answers(&[
        ("A", Keeps),
        ("B", Turns),
        ("C", Turns),
        ("D", Keeps),
        ("E", Keeps),
    ]);
    let n = count(&refs, &given, &none());
    assert_eq!(n.changed_mass_or_distance, 1);
    assert_eq!(n.changed_other, 1);
    assert_eq!(n.stayed_mass_or_distance, 1);
    assert_eq!(n.stayed_other, 1);
    assert_eq!(n.holds(), 2);
}

fn made_up_data() -> ChainData {
    let row = |id: &str, terms: &[&str]| BlindRow {
        id: id.into(),
        kind: "relationship".into(),
        terms: terms.iter().map(|t| (*t).to_string()).collect(),
        form: "monotone".into(),
        form_note: String::new(),
        reference: String::new(),
    };
    let place = |term: &str, place: Place| {
        (
            term.to_string(),
            PlacedTerm {
                term: term.into(),
                place,
                printed: None,
                page: None,
            },
        )
    };
    ChainData {
        blind: BlindLinks {
            rows: vec![
                row("A", &["mass", "energy"]),
                row("B", &["energy", "time"]),
                row("C", &["mass", "time"]),
                row("D", &["mass", "momentum"]),
            ],
            links: vec![],
        },
        places: [
            place("mass", Place::Physical),
            place("time", Place::Physical),
            place("energy", Place::Centre),
            place("momentum", Place::NotPlaced),
        ]
        .into_iter()
        .collect(),
        printed: Printed {
            note: String::new(),
            links: vec![],
            reasons: vec![],
        },
        answers: answers(&[("A", Keeps), ("B", Turns), ("C", Turns), ("D", Keeps)]),
        verdicts: BTreeMap::new(),
        ids: ["A", "B", "C", "D"]
            .iter()
            .map(|s| (*s).to_string())
            .collect::<BTreeSet<_>>(),
    }
}

#[test]
fn a_route_through_the_centre_is_marked_and_still_composes() {
    let data = made_up_data();
    let through = chain("A", "B", "C", "energy");
    let around = chain("A", "C", "B", "mass");
    assert!(data.through_centre(&through));
    assert!(!data.through_centre(&around));
    assert!(data.through_centre(&adds("A", "B", "energy")));
    assert!(!data.through_centre(&adds("A", "B", "a mass")));
    assert!(data.through_centre(&same("A", "B")));
    assert!(!data.through_centre(&same("C", "D")));
    // Keep then turn gives turn, and C turns: the route through the centre holds.
    assert_eq!(
        judge(&through, &data.answers, &data.verdicts),
        Some(Outcome::Holds)
    );
}

#[test]
fn unplaced_terms_and_missing_answers_exclude_a_link() {
    let data = made_up_data();
    assert!(data.exclusions(&same("A", "C")).is_empty());
    let unplaced = data.exclusions(&same("A", "D"));
    assert!(unplaced.iter().any(|w| w.contains("momentum")));
}

#[test]
fn the_shuffle_is_fixed_by_its_seed() {
    let mut a = SplitMix64::new(SEED);
    let mut b = SplitMix64::new(SEED);
    let mut x: Vec<u32> = (0..11).collect();
    let mut y = x.clone();
    a.shuffle(&mut x);
    b.shuffle(&mut y);
    assert_eq!(x, y);
    let mut sorted = x.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..11).collect::<Vec<_>>());

    let links = [adds("A", "B", "a mass")];
    let refs: Vec<&Link> = links.iter().collect();
    let given = answers(&[("A", Keeps), ("B", Turns), ("C", Keeps)]);
    let one = shuffled_counts(&refs, &given, &none(), SEED, 50);
    let two = shuffled_counts(&refs, &given, &none(), SEED, 50);
    assert_eq!(one, two);
}

#[test]
fn the_embedded_data_loads_and_reports() {
    let canon = canon().unwrap();
    let data = ChainData::embedded(&canon).unwrap();
    assert_eq!(data.blind.rows.len(), 22);
    let printed = canon
        .rows
        .iter()
        .filter(|r| matches!(r.mirror, Mirror::Printed { .. }))
        .count();
    assert_eq!(printed, 11);
    let text = report(&data, &canon);
    assert!(text.contains("tests one law") || text.contains("one law"));
    assert!(text.contains("1000 shuffles"));
}
