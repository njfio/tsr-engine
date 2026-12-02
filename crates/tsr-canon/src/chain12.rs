//! # Round 12: thirty new statements, and stops as a forgetting step
//!
//! The checks of [`crate::chain`] and [`crate::functor`] (a composition, b identities and
//! definitions keep, c one sign for each term, d parity against sticky) run on thirty statements
//! no book rules on, against the owner's answers in `data/chain12/author-key.json`. With no key,
//! only what needs no key is printed. The links and quantities come from `data/chain12/blind.json`,
//! written blind from textbook physics and committed before this code.
//!
//! Stops as a forgetting step: before the functor acts, a step forgets units and numbers
//! (version A), or that and separation (version B). A statement with nothing left has no arrow to
//! carry, so it stops. Both versions are tested against the printed crosses and stops; neither is
//! picked. The rules and the report's wording were fixed in `docs/chain-check-plan.md` (Round 12,
//! and Stops as a forgetting step) before the run. Nothing here changes an answer.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::chain::{
    beside, judge, shuffled_answers, Answer, ChainData, Counts, Extra, Link, Outcome, SplitMix64,
    SEED, SHUFFLES,
};
use crate::functor::{loops, pieces, sign_edges, signs, smallest_left_out, BlindKinds, Edge, Law};
use crate::{Canon, Mirror, Verdict};

/// The stripped statements: id and text only.
pub const STATEMENTS_JSON: &str = include_str!("../data/chain12/statements.json");
/// The blind file, committed before this code.
pub const BLIND_JSON: &str = include_str!("../data/chain12/blind.json");
/// Where the owner's answers go. Read at run time; it may not exist.
pub const KEY_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/chain12/author-key.json");

#[derive(Clone, Debug, Deserialize)]
pub struct Statement {
    pub id: String,
    pub statement: String,
}

/// How the blind file sorts a quantity, or an adds link's extra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Mass,
    Distance,
    Neither,
}

impl Sort {
    fn extra(self) -> Extra {
        match self {
            Sort::Mass => Extra::Mass,
            Sort::Distance => Extra::Distance,
            Sort::Neither => Extra::None,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Quantity {
    pub name: String,
    pub sort: Sort,
    pub meaning: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementKind {
    Direct,
    Inverse,
    IdentityOrDefinition,
    Other,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BlindStatement {
    pub id: String,
    pub relationship: bool,
    pub quantities: Vec<String>,
    pub kind: StatementKind,
    pub kind_note: String,
    pub two_more_or_less: bool,
    pub reference: String,
}

/// A blind link; an adds link also carries the sort of its extra.
#[derive(Clone, Debug, Deserialize)]
pub struct Link12 {
    #[serde(flatten)]
    pub link: Link,
    #[serde(default)]
    pub extra_sort: Option<Sort>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Left {
    Something,
    Nothing,
}

/// The two forgetting questions for one statement.
#[derive(Clone, Debug, Deserialize)]
pub struct Forgetting {
    pub id: String,
    /// (i) Anything left once every unit and number value is forgotten.
    pub left_after_forgetting: Left,
    pub what_is_left: String,
    /// (ii) Cannot be stated without two separate places.
    pub needs_two_places: bool,
    pub note: String,
    pub reference: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Withdrawn {
    pub id: String,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Blind {
    pub note: String,
    pub quantities: Vec<Quantity>,
    pub statements: Vec<BlindStatement>,
    pub links: Vec<Link12>,
    pub cross_links: Vec<Link12>,
    pub forgetting: Vec<Forgetting>,
    pub withdrawn: Vec<Withdrawn>,
}

/// One of the owner's marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Keeps,
    Turns,
    NoPartner,
    Skip,
}

impl Mark {
    fn word(self) -> &'static str {
        match self {
            Mark::Keeps => "keeps",
            Mark::Turns => "turns",
            Mark::NoPartner => "no partner",
            Mark::Skip => "skip",
        }
    }
}

/// The owner's answers, by statement id.
pub type Key = BTreeMap<String, Mark>;

#[derive(Debug, thiserror::Error)]
pub enum Chain12Error {
    #[error("round 12 data does not parse: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("round 12 key cannot be read: {0}")]
    Read(#[from] std::io::Error),
    #[error("round 12 data is not consistent: {0}")]
    Invalid(String),
}

/// Everything round 12 reads, apart from the key.
#[derive(Clone, Debug)]
pub struct Data12 {
    pub statements: Vec<Statement>,
    pub blind: Blind,
}

fn invalid(msg: String) -> Chain12Error {
    Chain12Error::Invalid(msg)
}

impl Data12 {
    /// Parse and check every id and name resolves. `old` is the ids of the 22 statements.
    pub fn load(
        statements: &str,
        blind: &str,
        old: &BTreeSet<String>,
    ) -> Result<Data12, Chain12Error> {
        let data = Data12 {
            statements: serde_json::from_str(statements)?,
            blind: serde_json::from_str(blind)?,
        };
        data.validate(old)?;
        Ok(data)
    }

    /// The embedded files, checked against the first round's statements.
    pub fn embedded(chain: &ChainData) -> Result<Data12, Chain12Error> {
        let old: BTreeSet<String> = chain.blind.rows.iter().map(|r| r.id.clone()).collect();
        Data12::load(STATEMENTS_JSON, BLIND_JSON, &old)
    }

    fn new_ids(&self) -> BTreeSet<String> {
        self.statements.iter().map(|s| s.id.clone()).collect()
    }

    fn validate(&self, old: &BTreeSet<String>) -> Result<(), Chain12Error> {
        let new = self.new_ids();
        let ids: Vec<&str> = self.statements.iter().map(|s| s.id.as_str()).collect();
        let blind_ids: Vec<&str> = self
            .blind
            .statements
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        if ids != blind_ids {
            return Err(invalid(
                "blind statements do not match the stripped file".into(),
            ));
        }
        let mut names = BTreeSet::new();
        for q in &self.blind.quantities {
            if !names.insert(q.name.as_str()) {
                return Err(invalid(format!("quantity {:?} listed twice", q.name)));
            }
        }
        for s in &self.blind.statements {
            if let Some(q) = s.quantities.iter().find(|q| !names.contains(q.as_str())) {
                return Err(invalid(format!("{}: quantity {q:?} is not listed", s.id)));
            }
            if s.two_more_or_less
                && (s.quantities.len() != 2
                    || !matches!(s.kind, StatementKind::Direct | StatementKind::Inverse))
            {
                return Err(invalid(format!(
                    "{}: two_more_or_less without two quantities, direct or inverse",
                    s.id
                )));
            }
        }
        for (set, cross) in [(&self.blind.links, false), (&self.blind.cross_links, true)] {
            for l in set {
                let rows = l.link.rows();
                for id in &rows {
                    let known = new.contains(*id) || (cross && old.contains(*id));
                    if !known {
                        return Err(invalid(format!("link names unknown statement {id:?}")));
                    }
                }
                if cross
                    && (!rows.iter().any(|r| new.contains(*r))
                        || !rows.iter().any(|r| old.contains(*r)))
                {
                    return Err(invalid(format!(
                        "cross link {} is not across",
                        l.link.label()
                    )));
                }
                if matches!(l.link, Link::Adds { .. }) && l.extra_sort.is_none() {
                    return Err(invalid(format!(
                        "adds link {} has no extra_sort",
                        l.link.label()
                    )));
                }
            }
        }
        let all: BTreeSet<&String> = new.iter().chain(old.iter()).collect();
        let mut seen = BTreeSet::new();
        for f in &self.blind.forgetting {
            if !all.contains(&f.id) || !seen.insert(&f.id) {
                return Err(invalid(format!(
                    "forgetting entry {:?} unknown or twice",
                    f.id
                )));
            }
        }
        if seen.len() != all.len() {
            return Err(invalid("forgetting does not cover every statement".into()));
        }
        if let Some(w) = self.blind.withdrawn.iter().find(|w| !all.contains(&w.id)) {
            return Err(invalid(format!("withdrawn entry names unknown {:?}", w.id)));
        }
        Ok(())
    }

    fn withdrawn(&self, id: &str) -> Option<&str> {
        self.blind
            .withdrawn
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.reason.as_str())
    }

    fn statement(&self, id: &str) -> Option<&BlindStatement> {
        self.blind.statements.iter().find(|s| s.id == id)
    }

    /// The forgetting answers for a statement.
    #[must_use]
    pub fn forgetting(&self, id: &str) -> Option<&Forgetting> {
        self.blind.forgetting.iter().find(|f| f.id == id)
    }

    /// Whether the statement joins exactly two quantities in a more-or-less way: from this blind
    /// file for the thirty, from the first round's blind file for the 22.
    #[must_use]
    pub fn two_way(&self, chain: &ChainData, id: &str) -> bool {
        match self.statement(id) {
            Some(s) => s.two_more_or_less,
            None => chain.blind_row(id).is_ok_and(|r| r.form == "monotone"),
        }
    }

    /// Why a link is not counted, not looking at answers; empty when it can be counted once
    /// every statement in it has a keeps or turns answer.
    #[must_use]
    pub fn eligibility(&self, chain: &ChainData, link: &Link) -> Vec<String> {
        let mut why = Vec::new();
        for id in link.rows() {
            if let Some(r) = self.withdrawn(id) {
                why.push(format!("{id} is withdrawn: {r}"));
            } else if !self.two_way(chain, id) {
                why.push(format!(
                    "{id} does not join exactly two quantities in a more-or-less way"
                ));
            }
        }
        why
    }

    /// Why a link is not counted under these answers; empty when it is counted.
    #[must_use]
    pub fn exclusions(
        &self,
        chain: &ChainData,
        link: &Link,
        answers: &BTreeMap<String, Answer>,
    ) -> Vec<String> {
        let mut why = self.eligibility(chain, link);
        for id in link.rows() {
            if !answers.contains_key(id) {
                why.push(format!("{id} has no keeps or turns answer"));
            }
        }
        why
    }

    /// The thirty's sign-test edges; with `answers`, only those answered keeps or turns.
    #[must_use]
    pub fn new_edges(&self, answers: Option<&BTreeMap<String, Answer>>) -> Vec<Edge> {
        self.blind
            .statements
            .iter()
            .filter(|s| s.two_more_or_less && self.withdrawn(&s.id).is_none())
            .filter_map(|s| {
                let answer = match answers {
                    Some(a) => *a.get(&s.id)?,
                    None => Answer::Keeps,
                };
                Some(Edge {
                    row: s.id.clone(),
                    u: s.quantities[0].to_lowercase(),
                    v: s.quantities[1].to_lowercase(),
                    answer,
                })
            })
            .collect()
    }

    /// Statements marked identity or definition (not withdrawn).
    #[must_use]
    pub fn marked(&self) -> Vec<&str> {
        self.blind
            .statements
            .iter()
            .filter(|s| s.kind == StatementKind::IdentityOrDefinition)
            .filter(|s| self.withdrawn(&s.id).is_none())
            .map(|s| s.id.as_str())
            .collect()
    }
}

/// Read the key if it is there; `None` when the file does not exist.
pub fn load_key(path: &Path, data: &Data12) -> Result<Option<Key>, Chain12Error> {
    if !path.exists() {
        return Ok(None);
    }
    let key: Key = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let ids = data.new_ids();
    if let Some(id) = key.keys().find(|k| !ids.contains(*k)) {
        return Err(invalid(format!("key names unknown statement {id:?}")));
    }
    Ok(Some(key))
}

/// The owner's keeps and turns answers only.
#[must_use]
pub fn key_answers(key: &Key) -> BTreeMap<String, Answer> {
    key.iter()
        .filter_map(|(id, m)| match m {
            Mark::Keeps => Some((id.clone(), Answer::Keeps)),
            Mark::Turns => Some((id.clone(), Answer::Turns)),
            Mark::NoPartner | Mark::Skip => None,
        })
        .collect()
}

// ---- a. Composition, with the extra sorted by the blind file ----

/// Judge one link; an adds link's extra is sorted by the blind file.
#[must_use]
pub fn judge12(link: &Link12, answers: &BTreeMap<String, Answer>) -> Option<Outcome> {
    match &link.link {
        Link::Adds { a, c, .. } => {
            let e = link.extra_sort.unwrap_or(Sort::Neither).extra();
            Some(if answers.get(a)? == answers.get(c)? {
                Outcome::Stayed(e)
            } else {
                Outcome::Changed(e)
            })
        }
        other => judge(other, answers, &BTreeMap::new()),
    }
}

/// Counts over the given links.
#[must_use]
pub fn count12(links: &[&Link12], answers: &BTreeMap<String, Answer>) -> Counts {
    let mut n = Counts::default();
    for l in links {
        match (&l.link, judge12(l, answers)) {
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

// ---- d. Two laws, with the extra sorted by the blind file ----

/// What a law predicts for the link's last statement.
#[must_use]
pub fn predict12(law: Law, link: &Link12, answers: &BTreeMap<String, Answer>) -> Option<Answer> {
    match &link.link {
        Link::Same { .. } => None,
        Link::Chain { a, b, .. } => Some(law.combine(*answers.get(a)?, *answers.get(b)?)),
        Link::Adds { a, .. } => {
            let step = if link
                .extra_sort
                .unwrap_or(Sort::Neither)
                .extra()
                .mass_or_distance()
            {
                Answer::Turns
            } else {
                Answer::Keeps
            };
            Some(law.combine(*answers.get(a)?, step))
        }
    }
}

fn last(link: &Link) -> &str {
    match link {
        Link::Same { b, .. } => b,
        Link::Chain { c, .. } | Link::Adds { c, .. } => c,
    }
}

/// Chain and adds links whose last statement is answered as the law predicts.
#[must_use]
pub fn holds12(law: Law, links: &[&Link12], answers: &BTreeMap<String, Answer>) -> usize {
    links
        .iter()
        .filter(|l| {
            let p = predict12(law, l, answers);
            p.is_some() && p == answers.get(last(&l.link)).copied()
        })
        .count()
}

// ---- Stops as a forgetting step ----

/// The two declared versions of the forgetting step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    /// Stops when nothing is left once units and numbers are forgotten.
    A,
    /// Stops when A holds or it cannot be stated without two separate places.
    B,
}

impl Version {
    #[must_use]
    pub fn stops(self, f: &Forgetting) -> bool {
        let a = f.left_after_forgetting == Left::Nothing;
        match self {
            Version::A => a,
            Version::B => a || f.needs_two_places,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Version::A => "A",
            Version::B => "B",
        }
    }
}

fn says(stops: bool) -> &'static str {
    if stops {
        "stops"
    } else {
        "crosses"
    }
}

/// How many rows the model calls as print does. `printed` is (id, prints stops).
#[must_use]
pub fn agreement(version: Version, printed: &[(String, bool)], data: &Data12) -> usize {
    printed
        .iter()
        .filter(|(id, stops)| {
            data.forgetting(id)
                .is_some_and(|f| version.stops(f) == *stops)
        })
        .count()
}

/// The agreement under `n` shuffles of the printed crosses and stops among the rows.
#[must_use]
pub fn shuffled_agreement(
    version: Version,
    printed: &[(String, bool)],
    data: &Data12,
    seed: u64,
    n: usize,
) -> Vec<usize> {
    let ids: Vec<String> = printed.iter().map(|(id, _)| id.clone()).collect();
    let mut values: Vec<bool> = printed.iter().map(|(_, s)| *s).collect();
    let mut rng = SplitMix64::new(seed);
    (0..n)
        .map(|_| {
            rng.shuffle(&mut values);
            let shuffled: Vec<(String, bool)> =
                ids.iter().cloned().zip(values.iter().copied()).collect();
            agreement(version, &shuffled, data)
        })
        .collect()
}

/// Rows that print stops and also print keeps or turns.
#[must_use]
pub fn stops_with_answer(canon: &Canon) -> Vec<String> {
    canon
        .rows
        .iter()
        .filter(|r| r.verdict == Verdict::Stops && matches!(r.mirror, Mirror::Printed { .. }))
        .map(|r| r.id.clone())
        .collect()
}

// ---- The report ----

/// (real above, below, equal) over the shuffles.
fn place(real: usize, shuffled: &[usize]) -> (usize, usize, usize) {
    let above = shuffled.iter().filter(|s| real > **s).count();
    let below = shuffled.iter().filter(|s| real < **s).count();
    (above, below, shuffled.len() - above - below)
}

fn verdict_line(above: usize, below: usize, more: &str, less: &str, same: &str) -> String {
    if above >= 950 {
        more.to_string()
    } else if below >= 950 {
        less.to_string()
    } else {
        same.to_string()
    }
}

fn printed_reason(canon: &Canon, id: &str) -> String {
    match canon.rows.iter().find(|r| r.id == id) {
        Some(r) => {
            let reason = r
                .reason
                .as_deref()
                .map_or("none found".to_string(), |s| format!("\"{s}\""));
            format!(
                "reason {reason}; source Book {} ({}), {}, {}",
                r.source.book, r.source.title, r.source.chapter, r.source.location
            )
        }
        None => "none found".to_string(),
    }
}

/// The whole round 12 and stops report, as plain text. `key` is `None` when no key exists.
#[must_use]
pub fn report(
    data: &Data12,
    chain: &ChainData,
    kinds: &BlindKinds,
    canon: &Canon,
    key: Option<&Key>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "\n== Round 12: thirty new statements ==");
    let _ = writeln!(
        out,
        "{} statements; {} quantities in the blind file; {} withdrawn entries.",
        data.statements.len(),
        data.blind.quantities.len(),
        data.blind.withdrawn.len()
    );
    let unplaced: Vec<&str> = data
        .blind
        .quantities
        .iter()
        .filter(|q| !chain.places.contains_key(&q.name))
        .map(|q| q.name.as_str())
        .collect();
    let _ = writeln!(
        out,
        "Quantities with no printed place in places.json, matched by exact name; the place \
         requirement is not used ({}): {}",
        unplaced.len(),
        unplaced.join("; ")
    );
    match key {
        None => no_key(&mut out, data, chain, kinds),
        Some(key) => with_key(&mut out, data, chain, kinds, key),
    }
    stops(&mut out, data, chain, canon, key);
    out
}

fn link_list(out: &mut String, title: &str, data: &Data12, chain: &ChainData, set: &[Link12]) {
    let _ = writeln!(out, "{title}: {} links", set.len());
    for kind in ["same", "chain", "adds"] {
        let n = set
            .iter()
            .filter(|l| match l.link {
                Link::Same { .. } => kind == "same",
                Link::Chain { .. } => kind == "chain",
                Link::Adds { .. } => kind == "adds",
            })
            .count();
        let _ = writeln!(out, "  {kind}: {n}");
    }
    for l in set {
        let why = data.eligibility(chain, &l.link);
        let extra = l.extra_sort.map_or(String::new(), |s| {
            format!(", extra sorted {:?}", s).to_lowercase()
        });
        if why.is_empty() {
            let _ = writeln!(
                out,
                "  {}{extra}: can be counted once each statement in it is answered keeps or turns",
                l.link.label()
            );
        } else {
            let _ = writeln!(
                out,
                "  {}{extra}: cannot be counted: {}",
                l.link.label(),
                why.join("; ")
            );
        }
    }
}

fn sign_shape(out: &mut String, label: &str, edges: &[Edge]) {
    let refs: Vec<&Edge> = edges.iter().collect();
    let terms: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    let _ = writeln!(
        out,
        "  {label}: {} relationships, {} terms, {} pieces, {} independent loops",
        edges.len(),
        terms.len(),
        pieces(&refs).len(),
        loops(&refs)
    );
}

fn no_key(out: &mut String, data: &Data12, chain: &ChainData, kinds: &BlindKinds) {
    let _ = writeln!(
        out,
        "\nThe owner's key, data/chain12/author-key.json, is not there. Only what needs no key \
         follows: no check is run and no count of answers is given."
    );
    let _ = writeln!(out, "\na and d. Links");
    link_list(out, "Among the thirty", data, chain, &data.blind.links);
    link_list(
        out,
        "Between the thirty and the 22",
        data,
        chain,
        &data.blind.cross_links,
    );
    let marked = data.marked();
    let _ = writeln!(
        out,
        "\nb. Statements marked identity or definition: {} ({})",
        marked.len(),
        marked.join(", ")
    );
    let new = data.new_edges(None);
    let (old, _) = sign_edges(kinds, &chain.answers);
    let both: Vec<Edge> = new.iter().cloned().chain(old.iter().cloned()).collect();
    let _ = writeln!(
        out,
        "\nc. Sign test, before any statement is left out by its answer (answers can only remove \
         relationships, so these loop counts are the most the test can have):"
    );
    sign_shape(out, "the thirty alone", &new);
    sign_shape(
        out,
        "the thirty with the 22 (the 22 with their printed answers)",
        &both,
    );
    for e in &new {
        let _ = writeln!(out, "    {}: {} and {}", e.row, e.u, e.v);
    }
    for e in &old {
        let _ = writeln!(
            out,
            "    {}: {} and {} (printed {})",
            e.row,
            e.u,
            e.v,
            e.answer.word()
        );
    }
}

fn shuffled_merge(
    owner: &BTreeMap<String, Answer>,
    printed: &BTreeMap<String, Answer>,
) -> Vec<BTreeMap<String, Answer>> {
    shuffled_answers(owner, SEED, SHUFFLES)
        .into_iter()
        .map(|mut s| {
            s.extend(printed.iter().map(|(k, v)| (k.clone(), *v)));
            s
        })
        .collect()
}

/// A named count drawn from [`Counts`].
type Field = (&'static str, fn(&Counts) -> usize);

fn composition(
    out: &mut String,
    title: &str,
    data: &Data12,
    chain: &ChainData,
    set: &[Link12],
    all: &BTreeMap<String, Answer>,
    shuffles: &[BTreeMap<String, Answer>],
) {
    let _ = writeln!(out, "\n{title}");
    let counted: Vec<&Link12> = set
        .iter()
        .filter(|l| data.exclusions(chain, &l.link, all).is_empty())
        .collect();
    for l in set {
        let why = data.exclusions(chain, &l.link, all);
        if !why.is_empty() {
            let _ = writeln!(out, "  not counted: {}: {}", l.link.label(), why.join("; "));
        }
    }
    if counted.is_empty() {
        let _ = writeln!(
            out,
            "  Nothing to test: no link among these statements could be counted."
        );
        return;
    }
    let real = count12(&counted, all);
    let sh: Vec<Counts> = shuffles.iter().map(|s| count12(&counted, s)).collect();
    let fields: [Field; 9] = [
        ("same links that hold", |c| c.same_holds),
        ("same links that fork", |c| c.same_forks),
        ("chain links that hold", |c| c.chain_holds),
        ("chain links that fork", |c| c.chain_forks),
        ("adds: changed, extra mass or distance", |c| {
            c.changed_mass_or_distance
        }),
        ("adds: changed, extra not", |c| c.changed_other),
        ("adds: stayed, extra mass or distance", |c| {
            c.stayed_mass_or_distance
        }),
        ("adds: stayed, extra not", |c| c.stayed_other),
        ("holds (the control's comparison)", Counts::holds),
    ];
    for (name, f) in fields {
        let s: Vec<usize> = sh.iter().map(f).collect();
        let _ = writeln!(out, "  {}", beside(name, f(&real), &s));
    }
    let s: Vec<usize> = sh.iter().map(Counts::holds).collect();
    let (above, below, equal) = place(real.holds(), &s);
    let _ = writeln!(
        out,
        "  Real holds above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
    );
    if counted.len() < 5 {
        let _ = writeln!(
            out,
            "  Too few links for the control to separate the answers from chance."
        );
    } else {
        let _ = writeln!(
            out,
            "  {}",
            verdict_line(
                above,
                below,
                "The answers respect composition more often than shuffled answers do.",
                "The answers respect composition less often than shuffled answers do.",
                "The answers respect composition about as often as shuffled answers do; the check \
                 gives no support either way beyond the list of forks.",
            )
        );
    }
    for l in &counted {
        if judge12(l, all) == Some(Outcome::Fork) {
            let rows: Vec<String> = l
                .link
                .rows()
                .iter()
                .map(|r| format!("{r} {}", all.get(*r).map_or("-", |a| a.word())))
                .collect();
            let why = match &l.link {
                Link::Same { why, .. } | Link::Chain { why, .. } | Link::Adds { why, .. } => why,
            };
            let _ = writeln!(
                out,
                "  fork: {} ({}); blind reason: {why}",
                l.link.label(),
                rows.join(", ")
            );
        }
    }
    let _ = writeln!(out, "  d. Two laws on these counted links:");
    for law in [Law::Parity, Law::Sticky] {
        let s: Vec<usize> = shuffles.iter().map(|x| holds12(law, &counted, x)).collect();
        let name = match law {
            Law::Parity => "holds under parity",
            Law::Sticky => "holds under sticky",
        };
        let _ = writeln!(out, "    {}", beside(name, holds12(law, &counted, all), &s));
    }
    let differ: Vec<&&Link12> = counted
        .iter()
        .filter(|l| predict12(Law::Parity, l, all) != predict12(Law::Sticky, l, all))
        .collect();
    if differ.is_empty() {
        let _ = writeln!(out, "    The two laws predict the same on every link here.");
    }
    for l in differ {
        let _ = writeln!(
            out,
            "    the laws differ: {}; parity {}, sticky {}, answered {}",
            l.link.label(),
            predict12(Law::Parity, l, all).map_or("-", Answer::word),
            predict12(Law::Sticky, l, all).map_or("-", Answer::word),
            all.get(last(&l.link)).map_or("-", |a| a.word())
        );
    }
}

fn with_key(out: &mut String, data: &Data12, chain: &ChainData, kinds: &BlindKinds, key: &Key) {
    let owner = key_answers(key);
    let _ = writeln!(
        out,
        "\nThe owner's key is there: {} marks, {} keeps or turns.",
        key.len(),
        owner.len()
    );
    for s in &data.statements {
        match key.get(&s.id) {
            Some(m @ (Mark::NoPartner | Mark::Skip)) => {
                let _ = writeln!(out, "  left out: {} ({})", s.id, m.word());
            }
            None => {
                let _ = writeln!(out, "  left out: {} (no mark in the key)", s.id);
            }
            _ => {}
        }
    }
    let mut all = owner.clone();
    all.extend(chain.answers.iter().map(|(k, v)| (k.clone(), *v)));
    let shuffles = shuffled_merge(&owner, &chain.answers);
    let _ = writeln!(
        out,
        "Control: {SHUFFLES} shuffles of the owner's keeps and turns among the {} statements \
         answered so, seed {SEED}. Printed answers are not shuffled.",
        owner.len()
    );

    composition(
        out,
        "a. Composition, links among the thirty",
        data,
        chain,
        &data.blind.links,
        &all,
        &shuffles,
    );
    composition(
        out,
        "a. Composition, links between the thirty and the 22",
        data,
        chain,
        &data.blind.cross_links,
        &all,
        &shuffles,
    );

    // b.
    let _ = writeln!(out, "\nb. Identities and definitions keep");
    let marked = data.marked();
    let answered: Vec<&str> = marked
        .iter()
        .copied()
        .filter(|m| owner.contains_key(*m))
        .collect();
    let unmarked: Vec<&str> = owner
        .keys()
        .map(String::as_str)
        .filter(|id| !marked.contains(id))
        .collect();
    let keeps = |ans: &BTreeMap<String, Answer>, ids: &[&str]| {
        ids.iter()
            .filter(|id| ans.get(**id) == Some(&Answer::Keeps))
            .count()
    };
    if answered.is_empty() {
        let _ = writeln!(
            out,
            "  Nothing to test: no marked statement has a keeps or turns answer."
        );
    } else {
        let s_mk: Vec<usize> = shuffles.iter().map(|s| keeps(s, &answered)).collect();
        let s_f: Vec<usize> = s_mk.iter().map(|k| answered.len() - k).collect();
        let real = keeps(&all, &answered);
        let _ = writeln!(
            out,
            "  {}",
            beside(
                &format!("marked statements answered keeps (of {})", answered.len()),
                real,
                &s_mk
            )
        );
        let _ = writeln!(
            out,
            "  {}",
            beside(
                "marked statements answered turns: forks",
                answered.len() - real,
                &s_f
            )
        );
        let s_um: Vec<usize> = shuffles.iter().map(|s| keeps(s, &unmarked)).collect();
        let _ = writeln!(
            out,
            "  {}",
            beside(
                &format!("unmarked statements answered keeps (of {})", unmarked.len()),
                keeps(&all, &unmarked),
                &s_um
            )
        );
        let (above, below, equal) = place(real, &s_mk);
        let _ = writeln!(
            out,
            "  Real marked keeps above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
        );
        if answered.len() < 5 {
            let _ = writeln!(
                out,
                "  Too few statements for the control to separate the answers from chance."
            );
        } else {
            let _ = writeln!(
                out,
                "  {}",
                verdict_line(
                    above,
                    below,
                    "Marked statements are answered keeps more often than under shuffled answers.",
                    "Marked statements are answered keeps less often than under shuffled answers.",
                    "Marked statements are answered keeps about as often as under shuffled \
                     answers; the check gives no support either way beyond the list of forks.",
                )
            );
        }
        for id in &answered {
            if all.get(*id) == Some(&Answer::Turns) {
                let _ = writeln!(
                    out,
                    "  fork: {id} is marked identity or definition and answered turns"
                );
            }
        }
    }

    // c.
    let _ = writeln!(out, "\nc. One sign for each term");
    let (old, _) = sign_edges(kinds, &chain.answers);
    sign_run(out, "the thirty alone", data, &owner, &[], &shuffles);
    sign_run(out, "the thirty with the 22", data, &owner, &old, &shuffles);
}

fn sign_run(
    out: &mut String,
    label: &str,
    data: &Data12,
    owner: &BTreeMap<String, Answer>,
    old: &[Edge],
    shuffles: &[BTreeMap<String, Answer>],
) {
    let edges: Vec<Edge> = data
        .new_edges(Some(owner))
        .into_iter()
        .chain(old.iter().cloned())
        .collect();
    sign_shape(out, label, &edges);
    let refs: Vec<&Edge> = edges.iter().collect();
    let left = |es: &[&Edge]| smallest_left_out(es).map(|v| v.len());
    let s: Vec<usize> = shuffles
        .iter()
        .filter_map(|sh| {
            let e: Vec<Edge> = data
                .new_edges(Some(sh))
                .into_iter()
                .chain(old.iter().cloned())
                .collect();
            left(&e.iter().collect::<Vec<_>>())
        })
        .collect();
    if loops(&refs) == 0 {
        let _ = writeln!(
            out,
            "    Signs always exist with no loops, so the test had nothing to test."
        );
        return;
    }
    match signs(&refs) {
        Some(sign) => {
            let _ = writeln!(out, "    Signs exist.");
            for piece in pieces(&refs) {
                let (plus, minus): (Vec<&String>, Vec<&String>) =
                    piece.iter().partition(|t| !sign[*t]);
                let smaller = if plus.len() <= minus.len() {
                    &plus
                } else {
                    &minus
                };
                let _ = writeln!(
                    out,
                    "    groups {plus:?} and {minus:?}; the smaller {smaller:?}"
                );
            }
            let _ = writeln!(out, "    {}", beside("smallest number to leave out", 0, &s));
        }
        None => match smallest_left_out(&refs) {
            Some(set) => {
                let _ = writeln!(
                    out,
                    "    {}",
                    beside("smallest number to leave out", set.len(), &s)
                );
                for i in set {
                    let _ = writeln!(
                        out,
                        "    fork: {} ({} and {})",
                        refs[i].row, refs[i].u, refs[i].v
                    );
                }
            }
            None => {
                let _ = writeln!(
                    out,
                    "    Too many relationships for the search; could not be tested."
                );
            }
        },
    }
}

fn stops(out: &mut String, data: &Data12, chain: &ChainData, canon: &Canon, key: Option<&Key>) {
    let _ = writeln!(out, "\n== Stops as a forgetting step ==");
    let printed: Vec<(String, bool)> = chain
        .blind
        .rows
        .iter()
        .filter_map(|r| match chain.verdicts.get(&r.id) {
            Some(Verdict::Stops) => Some((r.id.clone(), true)),
            Some(Verdict::Crosses) => Some((r.id.clone(), false)),
            _ => None,
        })
        .collect();
    let n_stop = printed.iter().filter(|(_, s)| *s).count();
    let _ = writeln!(
        out,
        "{} rows with a physics statement and a printed crosses or stops ({} cross, {n_stop} stop). \
         Control: {SHUFFLES} shuffles of those printed answers among them, seed {SEED}.",
        printed.len(),
        printed.len() - n_stop
    );
    for v in [Version::A, Version::B] {
        let real = agreement(v, &printed, data);
        let s = shuffled_agreement(v, &printed, data, SEED, SHUFFLES);
        let _ = writeln!(
            out,
            "\nVersion {}: {}",
            v.word(),
            beside(
                &format!("rows called as print does (of {})", printed.len()),
                real,
                &s
            )
        );
        let (above, below, equal) = place(real, &s);
        let _ = writeln!(
            out,
            "  Real above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
        );
        let _ = writeln!(
            out,
            "  {}",
            verdict_line(
                above,
                below,
                &format!(
                    "Version {} calls more rows as print does than shuffled answers do.",
                    v.word()
                ),
                &format!(
                    "Version {} calls fewer rows as print does than shuffled answers do.",
                    v.word()
                ),
                &format!(
                    "Version {} calls about as many rows as print does as shuffled answers do; the \
                     test gives no support either way beyond the list of differences.",
                    v.word()
                ),
            )
        );
        for (id, stops) in &printed {
            let Some(f) = data.forgetting(id) else {
                continue;
            };
            if v.stops(f) != *stops {
                let _ = writeln!(
                    out,
                    "  differs: {id}: print {}, model {}; {}",
                    says(*stops),
                    says(v.stops(f)),
                    printed_reason(canon, id)
                );
            }
        }
    }
    let both = stops_with_answer(canon);
    let _ = writeln!(
        out,
        "\nRows that print stops and also print keeps or turns: {}{}",
        both.len(),
        if both.is_empty() {
            String::new()
        } else {
            format!(" ({})", both.join(", "))
        }
    );
    let _ = writeln!(
        out,
        "\nRows with a statement and no printed crosses or stops:"
    );
    for r in &chain.blind.rows {
        if chain.verdicts.contains_key(&r.id) {
            continue;
        }
        if let Some(f) = data.forgetting(&r.id) {
            let _ = writeln!(
                out,
                "  {}: A {}, B {}",
                r.id,
                says(Version::A.stops(f)),
                says(Version::B.stops(f))
            );
        }
    }
    let _ = writeln!(
        out,
        "\nThe thirty new statements, what each version says (stored to set beside the owner's \
         no partner marks; no agreement is reported):"
    );
    for s in &data.statements {
        if let Some(f) = data.forgetting(&s.id) {
            let mark = key
                .and_then(|k| k.get(&s.id))
                .map_or(String::new(), |m| format!(", owner {}", m.word()));
            let _ = writeln!(
                out,
                "  {}: A {}, B {}{mark}",
                s.id,
                says(Version::A.stops(f)),
                says(Version::B.stops(f))
            );
        }
    }
}
