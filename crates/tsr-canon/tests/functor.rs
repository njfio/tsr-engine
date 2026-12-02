//! The mirror as a functor, on small made-up examples, and the embedded centre.

use std::collections::BTreeMap;

use tsr_canon::chain::{Answer, Link};
use tsr_canon::functor::{
    embedded, holds_under, identities, loops, predict, signs, smallest_left_out, BlindKinds, Edge,
    Kind, KindRow, Law,
};

use Answer::{Keeps, Turns};

fn answers(pairs: &[(&str, Answer)]) -> BTreeMap<String, Answer> {
    pairs.iter().map(|(k, a)| ((*k).to_string(), *a)).collect()
}

fn edge(row: &str, u: &str, v: &str, answer: Answer) -> Edge {
    Edge {
        row: row.into(),
        u: u.into(),
        v: v.into(),
        answer,
    }
}

#[test]
fn kinds_compose_by_sign_with_identity_as_unit() {
    assert_eq!(Kind::Direct.compose(Kind::Direct), Kind::Direct);
    assert_eq!(Kind::Inverse.compose(Kind::Inverse), Kind::Direct);
    assert_eq!(Kind::Direct.compose(Kind::Inverse), Kind::Inverse);
    assert_eq!(Kind::Identity.compose(Kind::Inverse), Kind::Inverse);
    assert_eq!(Kind::Direct.compose(Kind::Identity), Kind::Direct);
}

#[test]
fn keeps_carries_the_kind_and_turns_carries_the_opposite() {
    assert_eq!(Kind::Direct.reflect(Keeps), Kind::Direct);
    assert_eq!(Kind::Direct.reflect(Turns), Kind::Inverse);
    assert_eq!(Kind::Inverse.reflect(Turns), Kind::Direct);
}

#[test]
fn reflection_respects_composition() {
    let kinds = [Kind::Direct, Kind::Inverse];
    for f in kinds {
        for g in kinds {
            for a in [Keeps, Turns] {
                for b in [Keeps, Turns] {
                    assert_eq!(
                        f.reflect(a).compose(g.reflect(b)),
                        f.compose(g).reflect(a.compose(b))
                    );
                }
            }
        }
    }
}

#[test]
fn an_identity_has_nothing_to_turn_so_a_printed_turn_on_one_is_a_fork() {
    assert_eq!(Kind::Identity.reflect(Turns), Kind::Identity);
    assert!(Kind::Identity.cannot_carry(Turns));
    assert!(!Kind::Identity.cannot_carry(Keeps));
    assert!(!Kind::Direct.cannot_carry(Turns));
}

fn row(id: &str, identity: bool) -> KindRow {
    KindRow {
        id: id.into(),
        relationship: true,
        identity_or_definition: identity,
        identity_reference: None,
        arity: Some("two".into()),
        quantities: vec!["mass".into(), "energy".into()],
        kind: Some("direct".into()),
        kind_note: None,
        reference: None,
    }
}

#[test]
fn identity_counts_come_from_the_blind_mark_and_the_printed_answer() {
    let kinds = BlindKinds {
        note: String::new(),
        rows: vec![
            row("A", true),
            row("B", true),
            row("C", false),
            row("D", false),
        ],
    };
    let n = identities(
        &kinds,
        &answers(&[("A", Keeps), ("B", Turns), ("C", Keeps), ("D", Turns)]),
    );
    assert_eq!(n.marked, ["A", "B"]);
    assert_eq!(n.marked_keeps, 1);
    assert_eq!(n.forks, ["B"]);
    assert_eq!(n.unmarked_keeps, 1);
}

#[test]
fn a_tree_has_no_loops_and_always_has_signs() {
    let e = [
        edge("1", "mass", "energy", Keeps),
        edge("2", "velocity", "energy", Turns),
    ];
    let refs: Vec<&Edge> = e.iter().collect();
    assert_eq!(loops(&refs), 0);
    let s = signs(&refs).unwrap();
    assert_eq!(s["mass"], s["energy"]);
    assert_ne!(s["velocity"], s["energy"]);
    assert_eq!(smallest_left_out(&refs), Some(vec![]));
}

#[test]
fn a_loop_with_an_odd_number_of_turns_has_no_signs() {
    let e = [
        edge("1", "a", "b", Turns),
        edge("2", "b", "c", Turns),
        edge("3", "a", "c", Turns),
    ];
    let refs: Vec<&Edge> = e.iter().collect();
    assert_eq!(loops(&refs), 1);
    assert!(signs(&refs).is_none());
    assert_eq!(smallest_left_out(&refs).map(|v| v.len()), Some(1));

    let even = [
        edge("1", "a", "b", Turns),
        edge("2", "b", "c", Turns),
        edge("3", "a", "c", Keeps),
    ];
    let refs: Vec<&Edge> = even.iter().collect();
    assert!(signs(&refs).is_some());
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

#[test]
fn parity_and_sticky_differ_only_where_a_turn_meets_a_turn() {
    let turn_then_mass = adds("A", "B", "a mass");
    let keep_then_mass = adds("C", "B", "a mass");
    let given = answers(&[("A", Turns), ("B", Turns), ("C", Keeps)]);
    assert_eq!(predict(Law::Parity, &turn_then_mass, &given), Some(Keeps));
    assert_eq!(predict(Law::Sticky, &turn_then_mass, &given), Some(Turns));
    assert_eq!(predict(Law::Parity, &keep_then_mass, &given), Some(Turns));
    assert_eq!(predict(Law::Sticky, &keep_then_mass, &given), Some(Turns));

    let chain = Link::Chain {
        a: "A".into(),
        b: "A".into(),
        c: "C".into(),
        x: "x".into(),
        y: "y".into(),
        z: "z".into(),
        shared: "y".into(),
        why: String::new(),
        reference: String::new(),
    };
    let links = [&chain, &turn_then_mass];
    assert_eq!(holds_under(Law::Parity, &links, &given), 1);
    assert_eq!(holds_under(Law::Sticky, &links, &given), 1);
}

#[test]
fn the_mirror_exchanges_the_feet_and_leaves_the_centre_fixed() {
    let (_, centre) = embedded().unwrap();
    let names: Vec<&str> = centre.objects.iter().map(|o| o.object.as_str()).collect();
    assert_eq!(names, ["Awareness", "Attraction", "Momentum", "E"]);
    for o in &centre.objects {
        let m = o.mirror();
        assert_eq!(m.object, o.object);
        assert_eq!(m.nonphysical, o.physical);
        assert_eq!(m.physical, o.nonphysical);
        assert_eq!(m.mirror(), *o);
        assert!(!o.quotes.is_empty());
    }
}

#[test]
fn the_blind_kinds_cover_every_statement_row() {
    let (kinds, _) = embedded().unwrap();
    assert_eq!(kinds.rows.len(), 22);
}
