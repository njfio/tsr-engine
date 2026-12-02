//! The canon checker: every printed row loads, and a claim is reported as agree, contradict
//! (with its source) or not covered — never guessed.

use std::process::Command;

use tsr_canon::{canon, load, CanonError, Claim, CoCreated, CoCreatedOutcome, Outcome, Verdict};

#[test]
fn every_row_loads_with_a_source() {
    let canon = canon().expect("the embedded data validates");
    assert_eq!(canon.rows.len(), 60);
    let table: Vec<_> = canon
        .rows
        .iter()
        .filter(|r| r.id.starts_with("b3-table-"))
        .collect();
    assert_eq!(table.len(), 22, "Book 3's equations table has 22 rows");
    for row in &canon.rows {
        assert!(!row.source.location.is_empty(), "{} has no source", row.id);
        assert!((1..=3).contains(&row.source.book), "{}", row.id);
    }
    // The verdicts, row by row, as the Book 3 table prints them (Crosses / Stop / neither).
    let printed: Vec<Verdict> = table.iter().map(|r| r.verdict).collect();
    use Verdict::{Crosses as C, Stops as S, Unstated as U};
    assert_eq!(
        printed,
        vec![C, C, C, C, C, C, U, U, U, C, S, C, C, S, C, S, C, U, S, U, U, U]
    );
}

#[test]
fn c_to_capital_c_crosses() {
    let canon = canon().unwrap();
    match canon.check("c → C", Claim::Crosses) {
        Outcome::Agree(rows) => {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, "b3-table-01");
            assert_eq!(rows[0].partner.as_deref(), Some("C"));
        }
        other => panic!("expected agree, got {other:?}"),
    }
}

#[test]
fn a_contradicting_claim_is_reported_with_its_source() {
    let canon = canon().unwrap();
    match canon.check("Δt = γ τ₀", Claim::Crosses) {
        Outcome::Contradict(rows) => {
            assert_eq!(rows.len(), 1);
            let row = rows[0];
            assert_eq!(row.id, "b3-table-14");
            assert_eq!(row.verdict, Verdict::Stops);
            assert_eq!(
                row.source.location,
                "chapters/14-every-equation-for-the-record.md line 20"
            );
            assert!(row.reason.as_deref().unwrap().starts_with("Stops."));
        }
        other => panic!("expected contradict, got {other:?}"),
    }
}

#[test]
fn an_unknown_claim_is_not_covered() {
    let canon = canon().unwrap();
    for claim in [Claim::Crosses, Claim::Stops] {
        assert!(matches!(
            canon.check("Snell's law", claim),
            Outcome::NotCovered { ref unstated } if unstated.is_empty()
        ));
    }
}

#[test]
fn a_row_printed_without_a_verdict_is_not_covered() {
    let canon = canon().unwrap();
    match canon.check("No-signaling", Claim::Stops) {
        Outcome::NotCovered { unstated } => {
            assert_eq!(unstated.len(), 1);
            assert_eq!(unstated[0].id, "b3-table-20");
        }
        other => panic!("expected not covered, got {other:?}"),
    }
}

#[test]
fn subjects_match_exactly_after_trimming_backticks_and_spaces() {
    let canon = canon().unwrap();
    assert!(matches!(
        canon.check("  `c → C` ", Claim::Crosses),
        Outcome::Agree(_)
    ));
    // Case matters: `c` and `C` are different symbols.
    assert!(matches!(
        canon.check("C → c", Claim::Crosses),
        Outcome::NotCovered { .. }
    ));
    // Close is not equal: no partial or fuzzy match.
    assert!(matches!(
        canon.check("Doppler", Claim::Stops),
        Outcome::NotCovered { .. }
    ));
}

#[test]
fn a_subject_printed_in_two_rows_agrees_with_both() {
    let canon = canon().unwrap();
    match canon.check("c = 1 / √(μ₀ ε₀)", Claim::Crosses) {
        Outcome::Agree(rows) => {
            let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, ["b3-table-01", "b3-table-17"]);
        }
        other => panic!("expected agree, got {other:?}"),
    }
}

fn one_row(fields: &str) -> String {
    format!(
        r#"{{"note":"n","rows":[{{"id":"x","physical":"a = b","physics":null,"partner":null,
        "co_created":"not_printed","verdict":"stops","reason":"Stop. a = b","keys":["a = b"],
        "source":{{"book":3,"title":"t","chapter":"c","location":"l"}}{fields}}}]}}"#
    )
}

#[test]
fn validation_rejects_bad_data() {
    assert!(load(&one_row("")).is_ok());

    let dup = r#"{"note":"n","rows":[
      {"id":"x","physical":"a","physics":null,"partner":null,"co_created":"not_printed","verdict":"stops","reason":null,"keys":["a"],"source":{"book":3,"title":"t","chapter":"c","location":"l"}},
      {"id":"x","physical":"b","physics":null,"partner":null,"co_created":"not_printed","verdict":"stops","reason":null,"keys":["b"],"source":{"book":3,"title":"t","chapter":"c","location":"l"}}]}"#;
    assert!(matches!(load(dup), Err(CanonError::DuplicateId(id)) if id == "x"));

    let key_not_printed = one_row("").replace(r#""keys":["a = b"]"#, r#""keys":["a = c"]"#);
    assert!(matches!(
        load(&key_not_printed),
        Err(CanonError::KeyNotPrinted { .. })
    ));

    let stop_with_partner = one_row("").replace(r#""partner":null"#, r#""partner":"P""#);
    assert!(matches!(
        load(&stop_with_partner),
        Err(CanonError::StopWithPartner(_))
    ));

    let no_source = one_row("").replace(r#""location":"l""#, r#""location":"""#);
    assert!(matches!(load(&no_source), Err(CanonError::Empty { .. })));

    let bad_book = one_row("").replace(r#""book":3"#, r#""book":4"#);
    assert!(matches!(load(&bad_book), Err(CanonError::Book { .. })));

    assert!(matches!(load("{"), Err(CanonError::Parse(_))));

    // The co-created field is never missing and never an empty string.
    let no_co_created = one_row("").replace(r#""co_created":"not_printed","#, "");
    assert!(matches!(load(&no_co_created), Err(CanonError::Parse(_))));
    let empty_co_created = one_row("").replace(
        r#""co_created":"not_printed""#,
        r#""co_created":{"printed":{"result":" ","page":170}}"#,
    );
    assert!(matches!(
        load(&empty_co_created),
        Err(CanonError::Empty {
            field: "co_created.result",
            ..
        })
    ));
}

fn cli(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tsr-canon"))
        .args(args)
        .output()
        .expect("run tsr-canon");
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn cli_reports_agree_contradict_and_not_covered_by_exit_code() {
    let (code, out) = cli(&["check", "c → C", "crosses"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("agree: "), "{out}");

    let (code, out) = cli(&["check", "Δt = γ τ₀", "crosses"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.starts_with("contradict: "), "{out}");
    assert!(
        out.contains("chapters/14-every-equation-for-the-record.md line 20"),
        "{out}"
    );

    let (code, out) = cli(&["check", "Snell's law", "stops"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.starts_with("not covered: "), "{out}");

    let (code, out) = cli(&["validate"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.trim(), "60 rows load and validate");
}

#[test]
fn output_claims_consistency_only() {
    let canon = canon().unwrap();
    let mut text = String::new();
    for row in &canon.rows {
        for key in &row.keys {
            for claim in [Claim::Crosses, Claim::Stops] {
                text.push_str(&canon.check(key, claim).render(key, claim));
            }
        }
    }
    text.push_str(
        &canon
            .check("Snell's law", Claim::Stops)
            .render("Snell's law", Claim::Stops),
    );
    let lower = text.to_lowercase();
    for word in ["proof", "proven", "verified", "theorem"] {
        assert!(!lower.contains(word), "output says {word:?}");
    }
}

fn printed(result: &str, page: u16) -> CoCreated {
    CoCreated::Printed {
        result: result.to_string(),
        page,
    }
}

fn row<'a>(canon: &'a tsr_canon::Canon, id: &str) -> &'a tsr_canon::Row {
    canon.rows.iter().find(|r| r.id == id).expect(id)
}

#[test]
fn every_row_has_a_printed_co_created_result_with_a_page_or_not_printed() {
    let canon = canon().unwrap();
    let mut counts = (0, 0);
    for row in &canon.rows {
        match &row.co_created {
            CoCreated::Printed { result, page } => {
                assert!(!result.trim().is_empty(), "{}", row.id);
                assert!(*page > 0, "{}", row.id);
                counts.0 += 1;
            }
            CoCreated::NotPrinted => counts.1 += 1,
        }
    }
    assert_eq!(counts, (25, 35), "(printed, not printed)");
}

#[test]
fn the_three_property_rows_give_awareness_attraction_and_momentum() {
    let canon = canon().unwrap();
    for (id, physical, partner, result) in [
        ("b1-p170-01", "Limited", "Limitless", "Awareness"),
        ("b1-p170-02", "Resistant", "Receptive", "Attraction"),
        ("b1-p170-03", "Radiation", "Collection", "Momentum"),
    ] {
        let row = row(&canon, id);
        assert_eq!(row.physical, physical);
        assert_eq!(row.partner.as_deref(), Some(partner));
        assert_eq!(row.co_created, printed(result, 170), "{id}");
        assert_eq!(
            row.verdict,
            Verdict::Unstated,
            "the table prints no crosses or stops"
        );
    }
}

#[test]
fn the_gravity_row_gives_attraction() {
    let canon = canon().unwrap();
    let row = row(&canon, "b3-table-15");
    assert_eq!(row.physical, "Curvature of space-time by energy-momentum");
    assert_eq!(row.co_created, printed("Attraction", 117));
}

/// Book 1's reference table, pp. 170-172, row by row: (checker row, nonphysical, physical,
/// co-created result, page). Rows an earlier checker row already matched keep that row's id.
const TABLE: [(&str, &str, &str, &str, u16); 24] = [
    ("b1-p170-01", "Limitless", "Limited", "Awareness", 170),
    ("b1-p170-02", "Receptive", "Resistant", "Attraction", 170),
    ("b1-p170-03", "Collection", "Radiation", "Momentum", 170),
    (
        "b1-p171-01",
        "Vibrational Reality",
        "Subjective Reality",
        "The entity: where Vibrational and Subjective overlap",
        171,
    ),
    (
        "b1-p171-02",
        "Collective Reality",
        "Objective Reality",
        "The wholes, lived individually, as Vibrational and Subjective Realities",
        171,
    ),
    (
        "b1-p171-03",
        "Vibration-Expansion",
        "Space-Time",
        "Eternal-Energetic-Entity",
        171,
    ),
    (
        "b1-p171-04",
        "Emotional",
        "Empirical",
        "Blend of emotional and empirical",
        171,
    ),
    (
        "b3-table-10",
        "Frequency = Movement × Appreciation",
        "`F = m × a`",
        "Contrast at the Point of Reflection",
        171,
    ),
    // Relational formula, `C² × M = E` | `E = m × c²` | `C² × M = E = m × c²`: carried by
    // b3-table-05, whose key `E = m × c²` is the physical cell and whose partner is the left side
    // of the nonphysical cell.
    (
        "b3-table-05",
        "C² × M",
        "`E = m × c²` and `Δm = ΔE / c²`",
        "C² × M = E = m × c²",
        171,
    ),
    (
        "b1-p171-05",
        "Future: active expansion",
        "Now: active resistance",
        "The Present",
        171,
    ),
    (
        "b1-p171-06",
        "Current: most receptive",
        "Past: most resistant",
        "The Present",
        171,
    ),
    (
        "b1-p171-07",
        "Desire: what is wanted",
        "Belief: what is true",
        "Balance of desire and belief",
        171,
    ),
    (
        "b1-p171-08",
        "Intuition: what is received",
        "Expectation: what was true",
        "Balance of intuition and expectation",
        171,
    ),
    (
        "b1-p173-10",
        "Strong frequency (Desire)",
        "Strong force (Expectation)",
        "Permanent expansion vs. hardened past",
        171,
    ),
    (
        "b1-p173-11",
        "Weak frequency (Intuition / Imagination)",
        "Weak force (Belief)",
        "Transmutation at the Point of Reflection",
        171,
    ),
    (
        "b1-p171-09",
        "C: the Current of Consciousness",
        "c: the speed of light",
        "Conscious-physical energy (E)",
        171,
    ),
    (
        "b1-p172-01",
        "M: Nonphysical Movement",
        "m: mass",
        "Energetic entity",
        172,
    ),
    ("b1-p173-06", "Tune", "Focus", "Attraction", 172),
    (
        "b1-p173-12",
        "Idle-Reflected",
        "Electro-Magnetic",
        "Momentum",
        172,
    ),
    (
        "b1-p172-02",
        "Desire × Vibrance",
        "Density × Volume",
        "A particular: Movement and mass",
        172,
    ),
    (
        "b1-p172-03",
        "Conscious energy",
        "Physical energy (rest and kinetic)",
        "Conscious-physical energy",
        172,
    ),
    (
        "b1-p172-04",
        "Realization",
        "Actualization",
        "Absorption and reflection",
        172,
    ),
    (
        "b1-p172-05",
        "Out For",
        "Out Through",
        "The outward crossing: desire and belief",
        172,
    ),
    (
        "b1-p172-06",
        "In To",
        "In From",
        "The inward crossing: intuition and expectation",
        172,
    ),
];

#[test]
fn every_reference_table_row_is_in_the_checker_with_its_co_created_result() {
    let canon = canon().unwrap();
    for (id, partner, physical, result, page) in TABLE {
        let row = row(&canon, id);
        assert_eq!(row.physical, physical, "{id}");
        assert_eq!(row.partner.as_deref(), Some(partner), "{id}");
        assert_eq!(row.co_created, printed(result, page), "{id}");
    }
    let from_table = canon
        .rows
        .iter()
        .filter(|r| {
            matches!(
                r.co_created,
                CoCreated::Printed {
                    page: 170..=172,
                    ..
                }
            )
        })
        .count();
    assert_eq!(from_table, TABLE.len());
}

#[test]
fn a_named_co_created_result_agrees_clashes_or_is_not_printed() {
    let canon = canon().unwrap();
    match canon.check_co_created("Focus → Tune", "Attraction") {
        CoCreatedOutcome::Agrees(rows) => assert_eq!(rows[0].id, "b1-p173-06"),
        other => panic!("expected agrees, got {other:?}"),
    }
    match canon.check_co_created("Focus", "Momentum") {
        CoCreatedOutcome::Clashes(rows) => {
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, "b1-p173-06");
        }
        other => panic!("expected clashes, got {other:?}"),
    }
    match canon.check_co_created("Space", "Awareness") {
        CoCreatedOutcome::NotPrinted { rows } => {
            let ids: Vec<_> = rows.iter().map(|r| r.id.as_str()).collect();
            assert_eq!(ids, ["b1-p173-01"]);
        }
        other => panic!("expected not printed, got {other:?}"),
    }
    assert!(matches!(
        canon.check_co_created("Snell's law", "Attraction"),
        CoCreatedOutcome::NotPrinted { ref rows } if rows.is_empty()
    ));
}

#[test]
fn cli_reports_the_co_created_result_alongside_the_verdict() {
    let (code, out) = cli(&["check", "Focus", "crosses", "--co-created", "Attraction"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("agree: "), "{out}");
    assert!(out.contains("co-created agrees: "), "{out}");

    let (code, out) = cli(&["check", "Focus", "crosses", "--co-created", "Momentum"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("co-created clashes: "), "{out}");
    assert!(
        out.contains("co-created result: Attraction (Book 1 p. 172)"),
        "{out}"
    );

    let (code, out) = cli(&["check", "Space", "crosses", "--co-created", "Awareness"]);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("co-created not printed: "), "{out}");

    // Without the flag the output is the verdict check alone.
    let (code, out) = cli(&["check", "Focus", "crosses"]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("co-created agrees"), "{out}");
}
