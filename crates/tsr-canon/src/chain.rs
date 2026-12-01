//! # The chain check: keeps and turns must compose
//!
//! Book 1 (v58 p. 20) prints that every relationship reflected across the mirror keeps its shape
//! or turns around. Read as a grading, the answers must compose: keep then keep keeps, turn then
//! turn keeps, one of each turns. This module tests that one law over a small set of links
//! between rows, and nothing else. A link where it fails is a fork; the check reports forks and
//! never decides or changes an answer. The method, the three places and the fixed mappings are in
//! `docs/chain-check-plan.md`, written before the run.
//!
//! The links (`data/chain/blind-links.json`) were written blind from textbook physics. A link is
//! counted only when every row it touches has a printed answer, every row it chains through says
//! "more of this gives more or less of that", and every term it uses is placed by print.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Deserialize;

use crate::{Canon, Mirror, Verdict};

/// The blind links, committed before any comparison.
pub const BLIND_LINKS_JSON: &str = include_str!("../data/chain/blind-links.json");
/// Where each blind term sits, by the plan's fixed list.
pub const PLACES_JSON: &str = include_str!("../data/chain/places.json");
/// The links and reasons the books print.
pub const PRINTED_JSON: &str = include_str!("../data/chain/printed.json");

/// The fixed seed for the shuffle control (`docs/chain-check-plan.md`).
pub const SEED: u64 = 20_261_201;
/// The number of shuffles in the control.
pub const SHUFFLES: usize = 1_000;

/// A printed answer. Keep is 0 and turn is 1; answers compose by adding mod 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    Keeps,
    Turns,
}

impl Answer {
    /// Keep then keep keeps, turn then turn keeps, one of each turns.
    #[must_use]
    pub fn compose(self, other: Answer) -> Answer {
        if self == other {
            Answer::Keeps
        } else {
            Answer::Turns
        }
    }

    /// Keep is false, turn is true.
    #[must_use]
    pub fn bit(self) -> bool {
        self == Answer::Turns
    }

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Answer::Keeps => "keeps",
            Answer::Turns => "turns",
        }
    }
}

/// The three places, and the mark for a term print does not place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Physical,
    Nonphysical,
    /// One energy, and Awareness, Attraction and Momentum. Never a side; the mirror never swaps it.
    Centre,
    NotPlaced,
}

impl Place {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Place::Physical => "physical side",
            Place::Nonphysical => "nonphysical side",
            Place::Centre => "centre",
            Place::NotPlaced => "not placed in print",
        }
    }
}

/// The fixed sort of an adds link's extra thing (`docs/chain-check-plan.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extra {
    Mass,
    Distance,
    Centre,
    None,
}

impl Extra {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Extra::Mass => "mass",
            Extra::Distance => "distance or separation",
            Extra::Centre => "at the centre",
            Extra::None => "none of these",
        }
    }

    /// Mass, or distance or separation: what p. 20 names.
    #[must_use]
    pub fn mass_or_distance(self) -> bool {
        matches!(self, Extra::Mass | Extra::Distance)
    }
}

/// Sort an extra thing on its own words, taking the first row of the plan's table that matches.
#[must_use]
pub fn sort_extra(text: &str) -> Extra {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphabetic() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    let has = |list: &[&str]| {
        words.iter().any(|w| {
            list.iter()
                .any(|l| *w == *l || w.strip_suffix('s') == Some(l))
        })
    };
    if has(&["mass", "inertia", "massive"]) {
        Extra::Mass
    } else if has(&["distance", "separation", "length", "position", "location"])
        || lower.contains("spatial interval")
    {
        Extra::Distance
    } else if has(&["energy"]) {
        Extra::Centre
    } else {
        Extra::None
    }
}

/// One row as the blind sub-agent read it.
#[derive(Clone, Debug, Deserialize)]
pub struct BlindRow {
    pub id: String,
    pub kind: String,
    pub terms: Vec<String>,
    /// `monotone` when the statement says more of one gives more or less of another.
    pub form: String,
    pub form_note: String,
    pub reference: String,
}

/// A blind link.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Link {
    /// Two rows state one relationship.
    Same {
        a: String,
        b: String,
        why: String,
        reference: String,
    },
    /// A relates x to y, B relates y to z, C relates x to z and follows from A and B.
    Chain {
        a: String,
        b: String,
        c: String,
        x: String,
        y: String,
        z: String,
        shared: String,
        why: String,
        reference: String,
    },
    /// C follows from A only with something extra.
    Adds {
        a: String,
        c: String,
        extra: String,
        why: String,
        reference: String,
    },
}

impl Link {
    /// The rows the link touches.
    #[must_use]
    pub fn rows(&self) -> Vec<&str> {
        match self {
            Link::Same { a, b, .. } => vec![a, b],
            Link::Chain { a, b, c, .. } => vec![a, b, c],
            Link::Adds { a, c, .. } => vec![a, c],
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Link::Same { .. } => "same",
            Link::Chain { .. } => "chain",
            Link::Adds { .. } => "adds",
        }
    }

    /// A short name for the link.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Link::Same { a, b, .. } => format!("same {a} = {b}"),
            Link::Chain { a, b, c, .. } => format!("chain {a} + {b} -> {c}"),
            Link::Adds { a, c, .. } => format!("adds {a} -> {c}"),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct BlindLinks {
    pub rows: Vec<BlindRow>,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PlacedTerm {
    pub term: String,
    pub place: Place,
    pub printed: Option<String>,
    #[serde(rename = "where")]
    pub page: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Places {
    pub note: String,
    pub terms: Vec<PlacedTerm>,
}

/// A link a book prints, kept apart from the blind set.
#[derive(Clone, Debug, Deserialize)]
pub struct PrintedLink {
    pub kind: String,
    pub a: String,
    pub b: Option<String>,
    pub c: Option<String>,
    pub extra: Option<String>,
    pub book: u8,
    #[serde(rename = "where")]
    pub page: String,
    pub quote: String,
}

/// A printed reason the report quotes for a blind link.
#[derive(Clone, Debug, Deserialize)]
pub struct Reason {
    pub a: String,
    pub c: String,
    pub book: u8,
    #[serde(rename = "where")]
    pub page: String,
    pub quote: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Printed {
    pub note: String,
    pub links: Vec<PrintedLink>,
    pub reasons: Vec<Reason>,
}

/// Everything the check reads.
#[derive(Clone, Debug)]
pub struct ChainData {
    pub blind: BlindLinks,
    pub places: BTreeMap<String, PlacedTerm>,
    pub printed: Printed,
    /// Printed keeps or turns, by row id. Rows without one are absent.
    pub answers: BTreeMap<String, Answer>,
    /// Printed crosses or stops, by row id. Unstated rows are absent.
    pub verdicts: BTreeMap<String, Verdict>,
    /// Every row id in the canon.
    pub ids: BTreeSet<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChainError {
    #[error("chain data does not parse: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("link or row names {0:?}, which is not a canon row")]
    UnknownRow(String),
    #[error("blind row {0:?} has no statement in the links file")]
    NoBlindRow(String),
    #[error("term {0:?} has no place in places.json")]
    Unplaced(String),
}

impl ChainData {
    /// Read the chain data against the canon, and check every id and term resolves.
    pub fn load(
        canon: &Canon,
        blind: &str,
        places: &str,
        printed: &str,
    ) -> Result<ChainData, ChainError> {
        let blind: BlindLinks = serde_json::from_str(blind)?;
        let places: Places = serde_json::from_str(places)?;
        let printed: Printed = serde_json::from_str(printed)?;
        let ids: BTreeSet<String> = canon.rows.iter().map(|r| r.id.clone()).collect();
        let answers = canon
            .rows
            .iter()
            .filter_map(|r| match &r.mirror {
                Mirror::Printed { answer, .. } => Some((r.id.clone(), *answer)),
                Mirror::NotPrinted => None,
            })
            .collect();
        let verdicts = canon
            .rows
            .iter()
            .filter(|r| r.verdict != Verdict::Unstated)
            .map(|r| (r.id.clone(), r.verdict))
            .collect();
        let data = ChainData {
            places: places
                .terms
                .into_iter()
                .map(|t| (t.term.clone(), t))
                .collect(),
            blind,
            printed,
            answers,
            verdicts,
            ids,
        };
        data.validate()?;
        Ok(data)
    }

    /// The embedded data, against the embedded canon.
    pub fn embedded(canon: &Canon) -> Result<ChainData, ChainError> {
        ChainData::load(canon, BLIND_LINKS_JSON, PLACES_JSON, PRINTED_JSON)
    }

    fn validate(&self) -> Result<(), ChainError> {
        let known = |id: &str| {
            if self.ids.contains(id) {
                Ok(())
            } else {
                Err(ChainError::UnknownRow(id.to_string()))
            }
        };
        for row in &self.blind.rows {
            known(&row.id)?;
            for t in &row.terms {
                self.place(t)?;
            }
        }
        for link in &self.blind.links {
            for id in link.rows() {
                known(id)?;
                self.blind_row(id)?;
            }
            if let Link::Chain { x, y, z, .. } = link {
                for t in [x, y, z] {
                    self.place(t)?;
                }
            }
        }
        for link in &self.printed.links {
            for id in [Some(&link.a), link.b.as_ref(), link.c.as_ref()]
                .into_iter()
                .flatten()
            {
                known(id)?;
            }
        }
        Ok(())
    }

    /// The blind statement for a row.
    pub fn blind_row(&self, id: &str) -> Result<&BlindRow, ChainError> {
        self.blind
            .rows
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| ChainError::NoBlindRow(id.to_string()))
    }

    /// The place of a blind term, by `places.json`.
    pub fn place(&self, term: &str) -> Result<Place, ChainError> {
        self.places
            .get(term)
            .map(|p| p.place)
            .ok_or_else(|| ChainError::Unplaced(term.to_string()))
    }

    /// The terms a link uses, each with its place.
    fn terms(&self, link: &Link) -> Vec<(String, Place)> {
        let mut names: Vec<String> = Vec::new();
        match link {
            Link::Chain { x, y, z, .. } => names.extend([x.clone(), y.clone(), z.clone()]),
            _ => {
                for id in link.rows() {
                    if let Ok(row) = self.blind_row(id) {
                        for t in &row.terms {
                            if !names.contains(t) {
                                names.push(t.clone());
                            }
                        }
                    }
                }
            }
        }
        names
            .into_iter()
            .map(|t| {
                let p = self.place(&t).unwrap_or(Place::NotPlaced);
                (t, p)
            })
            .collect()
    }

    /// Whether the link's route passes through the centre (`docs/chain-check-plan.md`).
    #[must_use]
    pub fn through_centre(&self, link: &Link) -> bool {
        match link {
            Link::Same { .. } => self.terms(link).iter().any(|(_, p)| *p == Place::Centre),
            Link::Chain { shared, .. } => self.place(shared).ok() == Some(Place::Centre),
            Link::Adds { extra, .. } => sort_extra(extra) == Extra::Centre,
        }
    }

    /// Why a link is not counted; empty when it is counted. Independent of the answers' values.
    #[must_use]
    pub fn exclusions(&self, link: &Link) -> Vec<String> {
        let mut why = Vec::new();
        for id in link.rows() {
            if let Ok(row) = self.blind_row(id) {
                if row.form != "monotone" {
                    why.push(format!(
                        "not chainable as stated: {id} is {} ({})",
                        row.form, row.form_note
                    ));
                }
            }
        }
        for (t, p) in self.terms(link) {
            if p == Place::NotPlaced {
                why.push(format!("{t}: not placed in print"));
            }
        }
        for id in link.rows() {
            if !self.answers.contains_key(id) {
                why.push(format!("{id}: no printed answer"));
            }
        }
        why
    }

    /// Printed reasons for a pair of rows, either way round.
    #[must_use]
    pub fn reasons(&self, a: &str, c: &str) -> Vec<&Reason> {
        self.printed
            .reasons
            .iter()
            .filter(|r| (r.a == a && r.c == c) || (r.a == c && r.c == a))
            .collect()
    }
}

/// What a counted link shows under a set of answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Same or chain: the law holds.
    Holds,
    /// Same or chain: the law fails.
    Fork,
    /// Adds: C's answer differs from A's.
    Changed(Extra),
    /// Adds: C's answer equals A's.
    Stayed(Extra),
}

/// Judge one link under the given answers. `None` when a row it needs has no answer.
#[must_use]
pub fn judge(
    link: &Link,
    answers: &BTreeMap<String, Answer>,
    verdicts: &BTreeMap<String, Verdict>,
) -> Option<Outcome> {
    let get = |id: &String| answers.get(id).copied();
    Some(match link {
        Link::Same { a, b, .. } => {
            let answers_agree = get(a)? == get(b)?;
            let verdicts_agree = match (verdicts.get(a), verdicts.get(b)) {
                (Some(x), Some(y)) => x == y,
                _ => true,
            };
            if answers_agree && verdicts_agree {
                Outcome::Holds
            } else {
                Outcome::Fork
            }
        }
        Link::Chain { a, b, c, .. } => {
            if get(a)?.compose(get(b)?) == get(c)? {
                Outcome::Holds
            } else {
                Outcome::Fork
            }
        }
        Link::Adds { a, c, extra, .. } => {
            let e = sort_extra(extra);
            if get(a)? == get(c)? {
                Outcome::Stayed(e)
            } else {
                Outcome::Changed(e)
            }
        }
    })
}

/// The counts the report gives, over counted links only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub same_holds: usize,
    pub same_forks: usize,
    pub chain_holds: usize,
    pub chain_forks: usize,
    pub changed_mass_or_distance: usize,
    pub changed_other: usize,
    pub stayed_mass_or_distance: usize,
    pub stayed_other: usize,
}

impl Counts {
    /// Same and chain links that hold, plus adds links that changed with mass or distance or
    /// stayed without them: the comparison the plan fixes for the control.
    #[must_use]
    pub fn holds(&self) -> usize {
        self.same_holds + self.chain_holds + self.changed_mass_or_distance + self.stayed_other
    }

    fn fields(&self) -> [(&'static str, usize); 9] {
        [
            ("same links that hold", self.same_holds),
            ("same links that fork", self.same_forks),
            ("chain links that hold", self.chain_holds),
            ("chain links that fork", self.chain_forks),
            (
                "adds: changed, extra mass or distance",
                self.changed_mass_or_distance,
            ),
            ("adds: changed, extra not", self.changed_other),
            (
                "adds: stayed, extra mass or distance",
                self.stayed_mass_or_distance,
            ),
            ("adds: stayed, extra not", self.stayed_other),
            ("holds (the control's comparison)", self.holds()),
        ]
    }
}

/// Count the given links under the given answers.
#[must_use]
pub fn count(
    links: &[&Link],
    answers: &BTreeMap<String, Answer>,
    verdicts: &BTreeMap<String, Verdict>,
) -> Counts {
    let mut n = Counts::default();
    for link in links {
        match (link, judge(link, answers, verdicts)) {
            (Link::Same { .. }, Some(Outcome::Holds)) => n.same_holds += 1,
            (Link::Same { .. }, Some(Outcome::Fork)) => n.same_forks += 1,
            (Link::Chain { .. }, Some(Outcome::Holds)) => n.chain_holds += 1,
            (Link::Chain { .. }, Some(Outcome::Fork)) => n.chain_forks += 1,
            (_, Some(Outcome::Changed(e))) if e.mass_or_distance() => {
                n.changed_mass_or_distance += 1;
            }
            (_, Some(Outcome::Changed(_))) => n.changed_other += 1,
            (_, Some(Outcome::Stayed(e))) if e.mass_or_distance() => {
                n.stayed_mass_or_distance += 1;
            }
            (_, Some(Outcome::Stayed(_))) => n.stayed_other += 1,
            _ => {}
        }
    }
    n
}

/// Same and chain links, as equations mod 2 over the rows with printed answers fixed. Returns
/// each set of links that cannot all hold (by index into `links`). Rows with no printed answer
/// are unknowns; none is filled in.
#[must_use]
pub fn inconsistent_sets(links: &[&Link], answers: &BTreeMap<String, Answer>) -> Vec<Vec<usize>> {
    // Unknowns: rows with no printed answer.
    let mut unknowns: Vec<String> = Vec::new();
    let mut eqs: Vec<(Vec<bool>, bool, Vec<bool>)> = Vec::new();
    let rows_of = |link: &Link| -> Vec<String> {
        match link {
            Link::Same { a, b, .. } => vec![a.clone(), b.clone()],
            Link::Chain { a, b, c, .. } => vec![a.clone(), b.clone(), c.clone()],
            Link::Adds { .. } => vec![],
        }
    };
    for link in links {
        for id in rows_of(link) {
            if !answers.contains_key(&id) && !unknowns.contains(&id) {
                unknowns.push(id);
            }
        }
    }
    for (i, link) in links.iter().enumerate() {
        let ids = rows_of(link);
        if ids.is_empty() {
            continue;
        }
        let mut vars = vec![false; unknowns.len()];
        let mut rhs = false;
        for id in &ids {
            match answers.get(id) {
                Some(a) => rhs ^= a.bit(),
                None => {
                    if let Some(k) = unknowns.iter().position(|u| u == id) {
                        vars[k] ^= true;
                    }
                }
            }
        }
        let mut origin = vec![false; links.len()];
        origin[i] = true;
        eqs.push((vars, rhs, origin));
    }
    // Gaussian elimination mod 2, carrying which links each equation came from.
    let mut pivot_row = 0;
    for col in 0..unknowns.len() {
        let Some(p) = (pivot_row..eqs.len()).find(|&r| eqs[r].0[col]) else {
            continue;
        };
        eqs.swap(pivot_row, p);
        let pivot = eqs[pivot_row].clone();
        for (r, eq) in eqs.iter_mut().enumerate() {
            if r != pivot_row && eq.0[col] {
                for k in 0..eq.0.len() {
                    eq.0[k] ^= pivot.0[k];
                }
                eq.1 ^= pivot.1;
                for k in 0..eq.2.len() {
                    eq.2[k] ^= pivot.2[k];
                }
            }
        }
        pivot_row += 1;
    }
    let mut sets: Vec<Vec<usize>> = eqs
        .into_iter()
        .filter(|(vars, rhs, _)| *rhs && vars.iter().all(|v| !v))
        .map(|(_, _, origin)| {
            origin
                .iter()
                .enumerate()
                .filter(|(_, o)| **o)
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    sets.sort();
    sets.dedup();
    sets
}

/// SplitMix64: a small, fixed generator so the control is reproducible without a dependency.
#[derive(Clone, Debug)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    #[must_use]
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Fisher-Yates shuffle (the modulo bias is below 2^-50 for these sizes).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = usize::try_from(self.next_u64() % (i as u64 + 1)).unwrap_or(0);
            items.swap(i, j);
        }
    }
}

/// `n` shuffles of the printed answers among the rows that have one, in a fixed order.
#[must_use]
pub fn shuffled_answers(
    answers: &BTreeMap<String, Answer>,
    seed: u64,
    n: usize,
) -> Vec<BTreeMap<String, Answer>> {
    let ids: Vec<&String> = answers.keys().collect();
    let mut values: Vec<Answer> = answers.values().copied().collect();
    let mut rng = SplitMix64::new(seed);
    (0..n)
        .map(|_| {
            rng.shuffle(&mut values);
            ids.iter()
                .map(|id| (*id).clone())
                .zip(values.iter().copied())
                .collect()
        })
        .collect()
}

/// The counts under each of `n` shuffles of the printed answers among the rows that have one.
#[must_use]
pub fn shuffled_counts(
    links: &[&Link],
    answers: &BTreeMap<String, Answer>,
    verdicts: &BTreeMap<String, Verdict>,
    seed: u64,
    n: usize,
) -> Vec<Counts> {
    shuffled_answers(answers, seed, n)
        .iter()
        .map(|shuffled| count(links, shuffled, verdicts))
        .collect()
}

/// One line: a real count beside the average, lowest and highest over the shuffles.
#[must_use]
pub fn beside(name: &str, real: usize, shuffled: &[usize]) -> String {
    let lo = shuffled.iter().min().copied().unwrap_or(0);
    let hi = shuffled.iter().max().copied().unwrap_or(0);
    #[allow(clippy::cast_precision_loss)]
    let mean = shuffled.iter().sum::<usize>() as f64 / shuffled.len().max(1) as f64;
    format!("{name}: real {real}; shuffles average {mean:.3}, lowest {lo}, highest {hi}")
}

fn binomial(n: usize, k: usize) -> u128 {
    let k = k.min(n - k);
    (0..k).fold(1u128, |acc, i| acc * (n - i) as u128 / (i + 1) as u128)
}

/// The whole report, as plain text.
#[must_use]
pub fn report(data: &ChainData, canon: &Canon) -> String {
    let mut out = String::new();
    let links: Vec<&Link> = data.blind.links.iter().collect();
    let counted: Vec<&Link> = links
        .iter()
        .copied()
        .filter(|l| data.exclusions(l).is_empty())
        .collect();

    let _ = writeln!(
        out,
        "Chain check: one law (printed keeps and turns respect composition) over a small set of links."
    );
    let _ = writeln!(out, "\nCoverage");
    let _ = writeln!(out, "  canon rows: {}", canon.rows.len());
    let _ = writeln!(
        out,
        "  rows with a physics statement (given to the blind sub-agent): {}",
        data.blind.rows.len()
    );
    let monotone: Vec<&str> = data
        .blind
        .rows
        .iter()
        .filter(|r| r.form == "monotone")
        .map(|r| r.id.as_str())
        .collect();
    let _ = writeln!(
        out,
        "  of those, \"more of this gives more or less of that\": {} ({})",
        monotone.len(),
        monotone.join(", ")
    );
    let _ = writeln!(
        out,
        "  rows with a printed keeps or turns: {} ({} keeps, {} turns)",
        data.answers.len(),
        data.answers
            .values()
            .filter(|a| **a == Answer::Keeps)
            .count(),
        data.answers
            .values()
            .filter(|a| **a == Answer::Turns)
            .count()
    );
    let kinds = ["same", "chain", "adds"].map(|k| {
        (
            k,
            links.iter().filter(|l| l.kind() == k).count(),
            counted.iter().filter(|l| l.kind() == k).count(),
        )
    });
    for (k, all, c) in kinds {
        let _ = writeln!(out, "  {k} links: {all} written, {c} counted");
    }
    let touched: BTreeSet<&str> = links.iter().flat_map(|l| l.rows()).collect();
    let touched_counted: BTreeSet<&str> = counted.iter().flat_map(|l| l.rows()).collect();
    let _ = writeln!(
        out,
        "  rows touched by a link: {} ({}); by a counted link: {} ({})",
        touched.len(),
        touched.iter().copied().collect::<Vec<_>>().join(", "),
        touched_counted.len(),
        touched_counted
            .iter()
            .copied()
            .collect::<Vec<_>>()
            .join(", ")
    );

    let _ = writeln!(out, "\nBlind links, one by one");
    for link in &links {
        let excl = data.exclusions(link);
        let _ = writeln!(out, "- {}", link.label());
        for id in link.rows() {
            let ans = data
                .answers
                .get(id)
                .map_or("no printed answer", |a| a.word());
            let _ = writeln!(out, "    {id}: {ans}");
        }
        let terms: Vec<String> = data
            .terms(link)
            .into_iter()
            .map(|(t, p)| format!("{t} [{}]", p.word()))
            .collect();
        let _ = writeln!(out, "    terms: {}", terms.join("; "));
        match link {
            Link::Adds { extra, .. } => {
                let _ = writeln!(out, "    extra: {extra} [{}]", sort_extra(extra).word());
            }
            Link::Chain { shared, .. } => {
                let _ = writeln!(out, "    shared term: {shared}");
            }
            Link::Same { .. } => {}
        }
        let _ = writeln!(
            out,
            "    through the centre: {}",
            if data.through_centre(link) {
                "yes"
            } else {
                "no"
            }
        );
        let result = judge(link, &data.answers, &data.verdicts);
        let shown = match result {
            None => "no printed answer".to_string(),
            Some(Outcome::Holds) => "holds".to_string(),
            Some(Outcome::Fork) => "FORK".to_string(),
            Some(Outcome::Changed(e)) => format!("changed, extra {}", e.word()),
            Some(Outcome::Stayed(e)) => format!("stayed, extra {}", e.word()),
        };
        if excl.is_empty() {
            let _ = writeln!(out, "    counted: {shown}");
        } else {
            let _ = writeln!(
                out,
                "    not counted (printed answers would give: {shown}):"
            );
            for w in excl {
                let _ = writeln!(out, "      {w}");
            }
        }
        let (a, c) = match link {
            Link::Same { a, b, .. } => (a, b),
            Link::Chain { a, c, .. } | Link::Adds { a, c, .. } => (a, c),
        };
        let reasons = data.reasons(a, c);
        if reasons.is_empty() {
            let _ = writeln!(out, "    printed reason: none found");
        }
        for r in reasons {
            let _ = writeln!(
                out,
                "    printed reason (Book {}, {}): \"{}\"",
                r.book, r.page, r.quote
            );
        }
    }

    let sets = inconsistent_sets(&links, &data.answers);
    let _ = writeln!(out, "\nLonger routes (every same and chain link, mod 2)");
    if sets.is_empty() {
        let _ = writeln!(out, "  no set of same and chain links that cannot all hold");
    }
    for s in sets {
        let names: Vec<String> = s.iter().map(|i| links[*i].label()).collect();
        let _ = writeln!(out, "  cannot all hold: {}", names.join("; "));
    }

    let real = count(&counted, &data.answers, &data.verdicts);
    let shuffles = shuffled_counts(&counted, &data.answers, &data.verdicts, SEED, SHUFFLES);
    let turns = data
        .answers
        .values()
        .filter(|a| **a == Answer::Turns)
        .count();
    let _ = writeln!(
        out,
        "\nCounts, real beside {SHUFFLES} shuffles (seed {SEED}; {} rows with an answer, {} distinct assignments)",
        data.answers.len(),
        binomial(data.answers.len(), turns)
    );
    if counted.len() < 5 {
        let _ = writeln!(
            out,
            "  Only {} link(s) counted: a control on so few links cannot separate the table from chance.",
            counted.len()
        );
    }
    for (k, (name, value)) in real.fields().iter().enumerate() {
        let column: Vec<usize> = shuffles.iter().map(|c| c.fields()[k].1).collect();
        let _ = writeln!(out, "  {}", beside(name, *value, &column));
    }
    let above = shuffles.iter().filter(|c| real.holds() > c.holds()).count();
    let below = shuffles.iter().filter(|c| real.holds() < c.holds()).count();
    let _ = writeln!(
        out,
        "  real holds above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {}",
        SHUFFLES - above - below
    );
    let verdict = if above >= 950 {
        "On these links, the printed answers respect composition more often than shuffled answers do. This tests one law over a small set of links. It does not show any single answer is right."
    } else if below >= 950 {
        "On these links, shuffled answers respect composition more often than the printed answers do. The forks below are where that happens. The check does not decide them."
    } else {
        "On these links, the printed answers respect composition about as often as shuffled answers do. The law does not separate the printed table from a shuffle here, so the check gives no support either way beyond the list of forks."
    };
    let _ = writeln!(out, "  {verdict}");

    let forks: Vec<String> = counted
        .iter()
        .filter(|l| judge(l, &data.answers, &data.verdicts) == Some(Outcome::Fork))
        .map(|l| l.label())
        .collect();
    let _ = writeln!(out, "\nForks among counted links: {}", forks.len());
    for f in forks {
        let _ = writeln!(out, "  {f}");
    }

    let _ = writeln!(
        out,
        "\nPrinted links (a separate set, not added to the counts above)"
    );
    for p in &data.printed.links {
        let other = p.b.as_ref().or(p.c.as_ref()).cloned().unwrap_or_default();
        let a_ans = data
            .answers
            .get(&p.a)
            .map_or("no printed answer", |a| a.word());
        let o_ans = data
            .answers
            .get(&other)
            .map_or("no printed answer", |a| a.word());
        let shown = match (
            p.kind.as_str(),
            data.answers.get(&p.a),
            data.answers.get(&other),
        ) {
            (_, None, _) | (_, _, None) => "no printed answer".to_string(),
            ("same", Some(x), Some(y)) => {
                let v = match (data.verdicts.get(&p.a), data.verdicts.get(&other)) {
                    (Some(u), Some(w)) => u == w,
                    _ => true,
                };
                if x == y && v { "holds" } else { "FORK" }.to_string()
            }
            (_, Some(x), Some(y)) => {
                let e = sort_extra(p.extra.as_deref().unwrap_or(""));
                let moved = if x == y { "stayed" } else { "changed" };
                format!("{moved}, extra {}", e.word())
            }
        };
        let extra = p
            .extra
            .as_ref()
            .map(|e| format!(", extra \"{e}\""))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "- {} {} ({a_ans}) and {other} ({o_ans}){extra}: {shown}",
            p.kind, p.a
        );
        let _ = writeln!(out, "    Book {}, {}: \"{}\"", p.book, p.page, p.quote);
    }
    out
}
