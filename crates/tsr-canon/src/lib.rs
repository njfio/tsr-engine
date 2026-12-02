//! # tsr-canon — the crossings and stops the TSR books print
//!
//! `data/canon.json` holds, row by row, what Books 1 to 3 print about whether a physical
//! relationship crosses the mirror or stops there: Book 3's equations table (22 rows), the stops
//! Book 3's Ground Rule 5 names, and Book 1's "Reflected partnerships" table (v58 p. 173). Book 2
//! prints no such table. Every text field is copied from the printed source; nothing is inferred.
//!
//! [`Canon::check`] compares a claim ("X crosses" / "X stops") with those rows and says one thing
//! only: the claim is consistent with what the books print ([`Outcome::Agree`]), inconsistent with
//! it ([`Outcome::Contradict`], with the source), or the books print no verdict for it
//! ([`Outcome::NotCovered`]). A subject matches a row only when it equals one of the row's `keys`
//! exactly (after trimming spaces and backticks); there is no partial or fuzzy match, so an
//! unknown subject is never guessed.
//!
//! Every row also carries the co-created result Book 1 prints for it (the third column of the
//! reference table, pp. 170-172, or gravity's Attraction, p. 117), or says it is not printed.
//! [`Canon::check_co_created`] compares a named co-created result with that field in the same
//! way: it agrees, clashes, or Book 1 prints none. The checker does not run the rule.

#![forbid(unsafe_code)]

pub mod chain;
pub mod chain12;
pub mod chain13;
pub mod chain14;
pub mod functor;

use std::collections::BTreeSet;

use serde::Deserialize;

/// The data file, embedded at build time.
pub const CANON_JSON: &str = include_str!("../data/canon.json");

/// What a row prints about crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Crosses,
    Stops,
    /// The printed text gives no single crosses or stops verdict; claims on it are not covered.
    Unstated,
}

/// A candidate claim about a relationship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    Crosses,
    Stops,
}

impl Claim {
    fn word(self) -> &'static str {
        match self {
            Claim::Crosses => "crosses",
            Claim::Stops => "stops",
        }
    }

    fn verdict(self) -> Verdict {
        match self {
            Claim::Crosses => Verdict::Crosses,
            Claim::Stops => Verdict::Stops,
        }
    }
}

/// The co-created result Book 1 prints for a row: what the two sides make together.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoCreated {
    /// Book 1 prints no co-created result for this row.
    NotPrinted,
    /// The result word for word, and the Book 1 (v58) page it is printed on.
    Printed { result: String, page: u16 },
}

/// Whether a book prints that the row's relationship keeps its shape or turns around across the
/// mirror (Book 1 v58 p. 20). Never inferred from `verdict`. Absent reads as not printed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mirror {
    /// No book prints keeps or turns for this row.
    #[default]
    NotPrinted,
    /// The answer, the book, the page or chapter file and line, and the quote.
    Printed {
        answer: chain::Answer,
        book: u8,
        #[serde(rename = "where")]
        location: String,
        quote: String,
    },
}

/// Where a row is printed.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Source {
    /// 1, 2 or 3.
    pub book: u8,
    pub title: String,
    pub chapter: String,
    /// Page, or manuscript file and line.
    pub location: String,
}

/// One printed crossing or stop.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Row {
    pub id: String,
    /// The physical form as printed.
    pub physical: String,
    /// What it does in physics, where the source prints a column for it.
    pub physics: Option<String>,
    /// The nonphysical partner, only where the printed text names one.
    pub partner: Option<String>,
    pub co_created: CoCreated,
    #[serde(default)]
    pub mirror: Mirror,
    pub verdict: Verdict,
    /// The printed reason, verbatim.
    pub reason: Option<String>,
    /// Subjects a claim may use; each appears verbatim in the row's printed text.
    pub keys: Vec<String>,
    pub source: Source,
}

/// The whole data file.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Canon {
    pub note: String,
    pub rows: Vec<Row>,
}

#[derive(Debug, thiserror::Error)]
pub enum CanonError {
    #[error("canon data does not parse: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("row id {0:?} appears twice")]
    DuplicateId(String),
    #[error("row {id}: {field} is empty")]
    Empty { id: String, field: &'static str },
    #[error("row {id}: book {book} is not 1, 2 or 3")]
    Book { id: String, book: u8 },
    #[error("row {id}: key {key:?} is not in the row's printed text")]
    KeyNotPrinted { id: String, key: String },
    #[error("row {0}: a stop cannot name a partner")]
    StopWithPartner(String),
}

/// The result of checking one claim.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<'a> {
    /// Every row that gives the subject a verdict gives the claimed one.
    Agree(Vec<&'a Row>),
    /// These rows print the other verdict.
    Contradict(Vec<&'a Row>),
    /// No row gives the subject a verdict. `unstated` lists rows that print the subject without one.
    NotCovered { unstated: Vec<&'a Row> },
}

/// The result of comparing a named co-created result with the printed rows.
#[derive(Debug, PartialEq, Eq)]
pub enum CoCreatedOutcome<'a> {
    /// Every row that prints a co-created result for the subject prints the named one.
    Agrees(Vec<&'a Row>),
    /// These rows print a different co-created result.
    Clashes(Vec<&'a Row>),
    /// No row prints a co-created result for the subject. `rows` lists rows that match it.
    NotPrinted { rows: Vec<&'a Row> },
}

/// Parse and validate canon data.
pub fn load(json: &str) -> Result<Canon, CanonError> {
    let canon: Canon = serde_json::from_str(json)?;
    canon.validate()?;
    Ok(canon)
}

/// The embedded canon data.
pub fn canon() -> Result<Canon, CanonError> {
    load(CANON_JSON)
}

fn normalize(subject: &str) -> String {
    subject
        .trim()
        .trim_matches('`')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl Canon {
    fn validate(&self) -> Result<(), CanonError> {
        let mut ids = BTreeSet::new();
        for row in &self.rows {
            if !ids.insert(row.id.as_str()) {
                return Err(CanonError::DuplicateId(row.id.clone()));
            }
            let empty = |field| CanonError::Empty {
                id: row.id.clone(),
                field,
            };
            for (field, value) in [
                ("id", &row.id),
                ("physical", &row.physical),
                ("source.title", &row.source.title),
                ("source.chapter", &row.source.chapter),
                ("source.location", &row.source.location),
            ] {
                if value.trim().is_empty() {
                    return Err(empty(field));
                }
            }
            if row.keys.is_empty() {
                return Err(empty("keys"));
            }
            if !(1..=3).contains(&row.source.book) {
                return Err(CanonError::Book {
                    id: row.id.clone(),
                    book: row.source.book,
                });
            }
            if let CoCreated::Printed { result, .. } = &row.co_created {
                if result.trim().is_empty() {
                    return Err(empty("co_created.result"));
                }
            }
            if let Mirror::Printed {
                book,
                location,
                quote,
                ..
            } = &row.mirror
            {
                if location.trim().is_empty() {
                    return Err(empty("mirror.where"));
                }
                if quote.trim().is_empty() {
                    return Err(empty("mirror.quote"));
                }
                if !(1..=3).contains(book) {
                    return Err(CanonError::Book {
                        id: row.id.clone(),
                        book: *book,
                    });
                }
            }
            if row.verdict == Verdict::Stops && row.partner.is_some() {
                return Err(CanonError::StopWithPartner(row.id.clone()));
            }
            let printed = [
                Some(&row.physical),
                row.physics.as_ref(),
                row.partner.as_ref(),
                row.reason.as_ref(),
            ];
            for key in &row.keys {
                let in_text = printed.iter().flatten().any(|t| t.contains(key.as_str()));
                // A Book 1 pair key "physical → partner" is the printed pair itself.
                let is_pair = row
                    .partner
                    .as_ref()
                    .is_some_and(|p| key == &format!("{} → {}", row.physical, p));
                if key.trim().is_empty() || !(in_text || is_pair) {
                    return Err(CanonError::KeyNotPrinted {
                        id: row.id.clone(),
                        key: key.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    fn matching(&self, subject: &str) -> Vec<&Row> {
        let subject = normalize(subject);
        self.rows
            .iter()
            .filter(|r| r.keys.iter().any(|k| normalize(k) == subject))
            .collect()
    }

    /// Check a claim about `subject` against the printed rows.
    pub fn check(&self, subject: &str, claim: Claim) -> Outcome<'_> {
        let matched = self.matching(subject);
        let (unstated, judged): (Vec<&Row>, Vec<&Row>) = matched
            .into_iter()
            .partition(|r| r.verdict == Verdict::Unstated);
        let contradicting: Vec<&Row> = judged
            .iter()
            .copied()
            .filter(|r| r.verdict != claim.verdict())
            .collect();
        if !contradicting.is_empty() {
            Outcome::Contradict(contradicting)
        } else if !judged.is_empty() {
            Outcome::Agree(judged)
        } else {
            Outcome::NotCovered { unstated }
        }
    }

    /// Compare a co-created result named for `subject` with the one Book 1 prints.
    pub fn check_co_created(&self, subject: &str, result: &str) -> CoCreatedOutcome<'_> {
        let named = normalize(result);
        let (printed, rows): (Vec<&Row>, Vec<&Row>) = self
            .matching(subject)
            .into_iter()
            .partition(|r| matches!(r.co_created, CoCreated::Printed { .. }));
        let clashing: Vec<&Row> = printed
            .iter()
            .copied()
            .filter(|r| match &r.co_created {
                CoCreated::Printed { result, .. } => normalize(result) != named,
                CoCreated::NotPrinted => false,
            })
            .collect();
        if !clashing.is_empty() {
            CoCreatedOutcome::Clashes(clashing)
        } else if !printed.is_empty() {
            CoCreatedOutcome::Agrees(printed)
        } else {
            CoCreatedOutcome::NotPrinted { rows }
        }
    }
}

fn describe(row: &Row) -> String {
    let verdict = match row.verdict {
        Verdict::Crosses => "crosses",
        Verdict::Stops => "stops",
        Verdict::Unstated => "no crosses/stops verdict printed",
    };
    let mut line = format!(
        "  {} [{}] Book {} ({}), {}, {}",
        row.id, verdict, row.source.book, row.source.title, row.source.chapter, row.source.location
    );
    if let Some(partner) = &row.partner {
        line.push_str(&format!("\n    partner: {partner}"));
    }
    match &row.co_created {
        CoCreated::Printed { result, page } => line.push_str(&format!(
            "\n    co-created result: {result} (Book 1 p. {page})"
        )),
        CoCreated::NotPrinted => line.push_str("\n    co-created result: not printed"),
    }
    if let Some(reason) = &row.reason {
        line.push_str(&format!("\n    printed: {reason}"));
    }
    line.push('\n');
    line
}

impl Outcome<'_> {
    /// Plain-text report of this outcome for `subject` claimed to `claim`.
    pub fn render(&self, subject: &str, claim: Claim) -> String {
        let subject = normalize(subject);
        let (head, rows) = match self {
            Outcome::Agree(rows) => (
                format!(
                    "agree: \"{subject} {}\" is consistent with what the books print",
                    claim.word()
                ),
                rows,
            ),
            Outcome::Contradict(rows) => (
                format!(
                    "contradict: \"{subject} {}\" is inconsistent with what the books print",
                    claim.word()
                ),
                rows,
            ),
            Outcome::NotCovered { unstated } => (
                format!(
                    "not covered: no printed row gives \"{subject}\" a crosses or stops verdict"
                ),
                unstated,
            ),
        };
        let mut out = head;
        out.push('\n');
        for row in rows {
            out.push_str(&describe(row));
        }
        out
    }
}

impl CoCreatedOutcome<'_> {
    /// Plain-text report of this outcome for `result` named as `subject`'s co-created result.
    pub fn render(&self, subject: &str, result: &str) -> String {
        let subject = normalize(subject);
        let result = normalize(result);
        let (head, rows) = match self {
            CoCreatedOutcome::Agrees(rows) => (
                format!("co-created agrees: Book 1 prints \"{result}\" as what \"{subject}\" co-creates"),
                rows,
            ),
            CoCreatedOutcome::Clashes(rows) => (
                format!("co-created clashes: Book 1 prints a co-created result for \"{subject}\" other than \"{result}\""),
                rows,
            ),
            CoCreatedOutcome::NotPrinted { rows } => (
                format!("co-created not printed: Book 1 prints no co-created result for \"{subject}\""),
                rows,
            ),
        };
        let mut out = head;
        out.push('\n');
        for row in rows {
            out.push_str(&describe(row));
        }
        out
    }
}
