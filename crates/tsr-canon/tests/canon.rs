//! The canon checker: every printed row loads, and a claim is reported as agree, contradict
//! (with its source) or not covered — never guessed.

use std::process::Command;

use tsr_canon::{canon, load, CanonError, Claim, Outcome, Verdict};

#[test]
fn every_row_loads_with_a_source() {
    let canon = canon().expect("the embedded data validates");
    assert_eq!(canon.rows.len(), 42);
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
        "verdict":"stops","reason":"Stop. a = b","keys":["a = b"],
        "source":{{"book":3,"title":"t","chapter":"c","location":"l"}}{fields}}}]}}"#
    )
}

#[test]
fn validation_rejects_bad_data() {
    assert!(load(&one_row("")).is_ok());

    let dup = r#"{"note":"n","rows":[
      {"id":"x","physical":"a","physics":null,"partner":null,"verdict":"stops","reason":null,"keys":["a"],"source":{"book":3,"title":"t","chapter":"c","location":"l"}},
      {"id":"x","physical":"b","physics":null,"partner":null,"verdict":"stops","reason":null,"keys":["b"],"source":{"book":3,"title":"t","chapter":"c","location":"l"}}]}"#;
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
    assert_eq!(out.trim(), "42 rows load and validate");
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
