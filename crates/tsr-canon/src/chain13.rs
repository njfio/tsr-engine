//! # Round 13: chain-built statements
//!
//! Twenty-four statements over ten quantities, built so that checks a to d have links and loops
//! to test. The blind reading is in `data/chain13/blind.json`, written from textbook physics and
//! committed before this code. The owner's answers go in `data/chain13/author-key.json`. With no
//! key, only what needs no key is printed, in two quantity-name versions: the ten names as given,
//! and names split wherever the blind file records a different sense. The rules and the report's
//! wording were fixed in `docs/chain-check-plan.md` (Round 13) before the run.
//!
//! Every count can sit beside the exact number of keeps-or-turns markings that would fit. That is
//! a count of patterns, not a prediction of any answer. Nothing here changes an answer.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::chain::{beside, shuffled_answers, Answer, ChainData, Counts, Link, SEED, SHUFFLES};
use crate::chain12::{
    count12, holds12, key_answers, predict12, Key, Link12, Mark, Statement, StatementKind,
    Withdrawn,
};
use crate::functor::{loops, pieces, sign_edges, signs, BlindKinds, Edge, Law};

/// The stripped statements: id and text only.
pub const STATEMENTS_JSON: &str = include_str!("../data/chain13/statements.json");
/// The blind file, committed before this code.
pub const BLIND_JSON: &str = include_str!("../data/chain13/blind.json");
/// Where the owner's answers go. Read at run time; it may not exist.
pub const KEY_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/chain13/author-key.json");

/// The controlled vocabulary the blind reader was given.
pub const VOCABULARY: [&str; 10] = [
    "mass",
    "density",
    "volume",
    "distance",
    "time",
    "velocity",
    "acceleration",
    "force",
    "energy",
    "momentum",
];

/// Most statements a pattern count by enumeration will take.
pub const ENUMERATION_LIMIT: usize = 20;

/// One use of a quantity in a statement.
#[derive(Clone, Debug, Deserialize)]
pub struct Use {
    pub name: String,
    /// A narrower or different sense, by label; `None` for the ordinary sense.
    pub sense: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SenseLabel {
    pub name: String,
    pub sense: String,
    pub meaning: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BlindStatement {
    pub id: String,
    pub relationship: bool,
    pub quantities: Vec<Use>,
    pub kind: StatementKind,
    pub kind_note: String,
    pub two_more_or_less: bool,
    pub held_fixed: String,
    pub reference: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Blind {
    pub note: String,
    pub vocabulary: Vec<String>,
    pub sense_labels: Vec<SenseLabel>,
    pub statements: Vec<BlindStatement>,
    pub links: Vec<Link12>,
    pub cross_links: Vec<Link12>,
    pub withdrawn: Vec<Withdrawn>,
}

/// The two quantity-name versions, both declared before the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Names {
    /// Each quantity is its vocabulary name.
    AsGiven,
    /// A use with a sense label is its own quantity, "name [sense]".
    Split,
}

impl Names {
    #[must_use]
    pub fn of(self, u: &Use) -> String {
        match (self, &u.sense) {
            (Names::Split, Some(s)) => format!("{} [{s}]", u.name),
            _ => u.name.clone(),
        }
    }

    fn title(self) -> &'static str {
        match self {
            Names::AsGiven => "Names as given",
            Names::Split => "Names split by sense",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Chain13Error {
    #[error("round 13 data does not parse: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("round 13 key cannot be read: {0}")]
    Read(#[from] std::io::Error),
    #[error("round 13 data is not consistent: {0}")]
    Invalid(String),
}

fn invalid(msg: String) -> Chain13Error {
    Chain13Error::Invalid(msg)
}

/// Everything round 13 reads, apart from the key.
#[derive(Clone, Debug)]
pub struct Data13 {
    pub statements: Vec<Statement>,
    pub blind: Blind,
}

impl Data13 {
    /// Parse and check every id, name and label resolves. `old` is the ids of the 22.
    pub fn load(
        statements: &str,
        blind: &str,
        old: &BTreeSet<String>,
    ) -> Result<Data13, Chain13Error> {
        let data = Data13 {
            statements: serde_json::from_str(statements)?,
            blind: serde_json::from_str(blind)?,
        };
        data.validate(old)?;
        Ok(data)
    }

    /// The embedded files, checked against the first round's statements.
    pub fn embedded(chain: &ChainData) -> Result<Data13, Chain13Error> {
        let old: BTreeSet<String> = chain.blind.rows.iter().map(|r| r.id.clone()).collect();
        Data13::load(STATEMENTS_JSON, BLIND_JSON, &old)
    }

    fn new_ids(&self) -> BTreeSet<String> {
        self.statements.iter().map(|s| s.id.clone()).collect()
    }

    fn validate(&self, old: &BTreeSet<String>) -> Result<(), Chain13Error> {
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
        if self.blind.vocabulary != VOCABULARY {
            return Err(invalid("vocabulary is not the ten names given".into()));
        }
        let mut labels = BTreeSet::new();
        for l in &self.blind.sense_labels {
            if !VOCABULARY.contains(&l.name.as_str()) || !labels.insert((&l.name, &l.sense)) {
                return Err(invalid(format!(
                    "sense label {:?} unknown name or twice",
                    l.sense
                )));
            }
        }
        for s in &self.blind.statements {
            for u in &s.quantities {
                if !VOCABULARY.contains(&u.name.as_str()) {
                    return Err(invalid(format!(
                        "{}: {:?} is not in the vocabulary",
                        s.id, u.name
                    )));
                }
                if let Some(sense) = &u.sense {
                    if !labels.contains(&(&u.name, sense)) {
                        return Err(invalid(format!("{}: sense {sense:?} is not defined", s.id)));
                    }
                }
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
        if let Some(w) = self.blind.withdrawn.iter().find(|w| !new.contains(&w.id)) {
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

    /// Statements that join exactly two quantities more or less and are not withdrawn.
    #[must_use]
    pub fn qualifying(&self) -> Vec<&BlindStatement> {
        self.blind
            .statements
            .iter()
            .filter(|s| s.two_more_or_less && self.withdrawn(&s.id).is_none())
            .collect()
    }

    /// The sign-test edges of the 24; with `answers`, only those answered keeps or turns.
    #[must_use]
    pub fn edges(&self, names: Names, answers: Option<&BTreeMap<String, Answer>>) -> Vec<Edge> {
        self.qualifying()
            .into_iter()
            .filter_map(|s| {
                let answer = match answers {
                    Some(a) => *a.get(&s.id)?,
                    None => Answer::Keeps,
                };
                Some(Edge {
                    row: s.id.clone(),
                    u: names.of(&s.quantities[0]),
                    v: names.of(&s.quantities[1]),
                    answer,
                })
            })
            .collect()
    }

    /// The two quantities a statement joins in this version, for the 24 or a printed edge.
    fn pair(&self, names: Names, printed: &[Edge], id: &str) -> Option<(String, String)> {
        if let Some(s) = self.statement(id) {
            if s.two_more_or_less && self.withdrawn(id).is_none() {
                return Some((names.of(&s.quantities[0]), names.of(&s.quantities[1])));
            }
            return None;
        }
        printed
            .iter()
            .find(|e| e.row == id)
            .map(|e| (e.u.clone(), e.v.clone()))
    }

    /// Why a link is not counted in this version; empty when it can be counted once every
    /// statement in it is answered keeps or turns. `printed` are the printed edges allowed in.
    #[must_use]
    pub fn eligibility(&self, names: Names, printed: &[Edge], link: &Link) -> Vec<String> {
        let mut why = Vec::new();
        let mut pairs = Vec::new();
        for id in link.rows() {
            if let Some(r) = self.withdrawn(id) {
                why.push(format!("{id} is withdrawn: {r}"));
            }
            match self.pair(names, printed, id) {
                Some(p) => pairs.push(p),
                None => why.push(format!(
                    "{id} does not join exactly two quantities in a more-or-less way"
                )),
            }
        }
        if why.is_empty() {
            if let (Link::Chain { .. }, [a, b, c]) = (link, pairs.as_slice()) {
                if !closes(a, b, c) {
                    why.push(format!(
                        "the quantities do not close: {} and {}, {} and {}, {} and {}",
                        a.0, a.1, b.0, b.1, c.0, c.1
                    ));
                }
            }
        }
        why
    }

    /// Pairs of quantities joined by more than one of the 24, with the statements.
    #[must_use]
    pub fn shared_pairs(&self, names: Names) -> Vec<((String, String), Vec<String>)> {
        let mut by: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for e in self.edges(names, None) {
            let key = if e.u <= e.v { (e.u, e.v) } else { (e.v, e.u) };
            by.entry(key).or_default().push(e.row);
        }
        by.into_iter().filter(|(_, v)| v.len() > 1).collect()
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

/// A relates x to y, B relates y to z, C relates x to z: A and B share exactly one quantity and
/// C joins the other two.
#[must_use]
pub fn closes(a: &(String, String), b: &(String, String), c: &(String, String)) -> bool {
    let set = |p: &(String, String)| BTreeSet::from([p.0.clone(), p.1.clone()]);
    let (sa, sb, sc) = (set(a), set(b), set(c));
    if sa.len() != 2 || sb.len() != 2 || sc.len() != 2 {
        return false;
    }
    let shared: BTreeSet<String> = sa.intersection(&sb).cloned().collect();
    let ends: BTreeSet<String> = sa.symmetric_difference(&sb).cloned().collect();
    shared.len() == 1 && ends == sc
}

/// Read the key if it is there; `None` when the file does not exist.
pub fn load_key(path: &Path, data: &Data13) -> Result<Option<Key>, Chain13Error> {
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

// ---- Patterns that fit ----

/// Of all keeps-or-turns markings of `free`, with `fixed` held as given, the base-2 log of how
/// many allow one sign per term; `None` when none do.
#[must_use]
pub fn sign_fits(free: &[Edge], fixed: &[Edge]) -> Option<u32> {
    let fixed_refs: Vec<&Edge> = fixed.iter().collect();
    signs(&fixed_refs)?;
    let all: Vec<&Edge> = free.iter().chain(fixed.iter()).collect();
    let constraints = loops(&all) - loops(&fixed_refs);
    u32::try_from(free.len() - constraints).ok()
}

/// One equation over GF(2): the XOR of the named statements' turns bits equals `value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Equation {
    pub ids: Vec<String>,
    pub value: bool,
}

/// Of all markings of `vars`, with `fixed` held as given, the base-2 log of how many satisfy
/// every equation; `None` when none do.
#[must_use]
pub fn affine_fits(
    vars: &[String],
    equations: &[Equation],
    fixed: &BTreeMap<String, Answer>,
) -> Option<u32> {
    let index: BTreeMap<&str, usize> = vars
        .iter()
        .enumerate()
        .map(|(i, v)| (v.as_str(), i))
        .collect();
    let mut rows: Vec<(Vec<bool>, bool)> = Vec::new();
    for eq in equations {
        let mut row = vec![false; vars.len()];
        let mut value = eq.value;
        for id in &eq.ids {
            match index.get(id.as_str()) {
                Some(i) => row[*i] ^= true,
                None => value ^= fixed.get(id).is_some_and(|a| a.bit()),
            }
        }
        rows.push((row, value));
    }
    let mut rank = 0;
    for col in 0..vars.len() {
        let Some(p) = (rank..rows.len()).find(|r| rows[*r].0[col]) else {
            continue;
        };
        rows.swap(rank, p);
        let pivot = rows[rank].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            if r != rank && row.0[col] {
                for (x, y) in row.0.iter_mut().zip(&pivot.0) {
                    *x ^= *y;
                }
                row.1 ^= pivot.1;
            }
        }
        rank += 1;
    }
    if rows[rank..].iter().any(|(_, v)| *v) {
        return None;
    }
    u32::try_from(vars.len() - rank).ok()
}

/// The equations that make every counted link hold (check a).
#[must_use]
pub fn link_equations(links: &[&Link12]) -> Vec<Equation> {
    links
        .iter()
        .map(|l| match &l.link {
            Link::Same { a, b, .. } => Equation {
                ids: vec![a.clone(), b.clone()],
                value: false,
            },
            Link::Chain { a, b, c, .. } => Equation {
                ids: vec![a.clone(), b.clone(), c.clone()],
                value: false,
            },
            Link::Adds { a, c, .. } => Equation {
                ids: vec![a.clone(), c.clone()],
                value: l
                    .extra_sort
                    .is_some_and(|s| s != crate::chain12::Sort::Neither),
            },
        })
        .collect()
}

/// Of all markings of `vars` (with `fixed` held), how many make every chain and adds link hold
/// under `law`; `None` when there are more than [`ENUMERATION_LIMIT`] statements.
#[must_use]
pub fn law_fits(
    law: Law,
    links: &[&Link12],
    vars: &[String],
    fixed: &BTreeMap<String, Answer>,
) -> Option<u64> {
    if vars.len() > ENUMERATION_LIMIT {
        return None;
    }
    let need = links
        .iter()
        .filter(|l| !matches!(l.link, Link::Same { .. }))
        .count();
    let mut n = 0;
    for mask in 0u32..(1 << vars.len()) {
        let mut m = fixed.clone();
        for (i, v) in vars.iter().enumerate() {
            let a = if mask & (1 << i) == 0 {
                Answer::Keeps
            } else {
                Answer::Turns
            };
            m.insert(v.clone(), a);
        }
        if holds12(law, links, &m) == need {
            n += 1;
        }
    }
    Some(n)
}

/// The fewest relationships to leave out so one sign per term exists, and one such set (the
/// first found over term signings in order).
#[must_use]
pub fn fewest_left_out(edges: &[&Edge]) -> (usize, Vec<usize>) {
    let terms: Vec<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index: BTreeMap<&str, usize> = terms.iter().enumerate().map(|(i, t)| (*t, i)).collect();
    let mut best: Option<Vec<usize>> = None;
    for mask in 0u64..(1u64 << terms.len()) {
        let bit = |t: &str| mask & (1 << index[t]) != 0;
        let bad: Vec<usize> = edges
            .iter()
            .enumerate()
            .filter(|(_, e)| (bit(&e.u) ^ bit(&e.v)) != e.answer.bit())
            .map(|(i, _)| i)
            .collect();
        if best.as_ref().is_none_or(|b| bad.len() < b.len()) {
            best = Some(bad);
        }
    }
    let best = best.unwrap_or_default();
    (best.len(), best)
}

// ---- The report ----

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

fn share(log2_fit: Option<u32>, n: usize) -> String {
    match log2_fit {
        None => format!("0 of {} markings (0 of 2^{n})", 1u128 << n),
        Some(k) => format!("{} of {} markings (2^{k} of 2^{n})", 1u128 << k, 1u128 << n),
    }
}

fn shape(edges: &[&Edge]) -> (usize, usize, usize, usize) {
    let terms: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    (edges.len(), terms.len(), pieces(edges).len(), loops(edges))
}

fn shape_line(edges: &[&Edge]) -> String {
    let (e, t, p, l) = shape(edges);
    format!(
        "{e} statements over {t} quantities, in {p} piece(s), {l} independent loops \
         ({e} - {t} + {p})"
    )
}

/// The whole round 13 report, as plain text. `key` is `None` when no key exists.
#[must_use]
pub fn report(data: &Data13, chain: &ChainData, kinds: &BlindKinds, key: Option<&Key>) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "\n== Round 13: chain-built statements ==");
    let _ = writeln!(
        out,
        "{} statements; {} sense labels in the blind file; {} withdrawn entries.",
        data.statements.len(),
        data.blind.sense_labels.len(),
        data.blind.withdrawn.len()
    );
    for l in &data.blind.sense_labels {
        let _ = writeln!(out, "  sense: {} [{}]: {}", l.name, l.sense, l.meaning);
    }
    let (printed, _) = sign_edges(kinds, &chain.answers);
    let _ = writeln!(
        out,
        "Printed relationships that may be added: {}",
        printed
            .iter()
            .map(|e| format!(
                "{} ({} and {}, printed {})",
                e.row,
                e.u,
                e.v,
                e.answer.word()
            ))
            .collect::<Vec<_>>()
            .join("; ")
    );
    match key {
        None => {
            let _ = writeln!(
                out,
                "\nThe owner's key, data/chain13/author-key.json, is not there. Only what needs no \
                 key follows: no check is run and no count of answers is given."
            );
            let marked = data.marked();
            let _ = writeln!(
                out,
                "b. Statements marked identity or definition: {} ({})",
                marked.len(),
                marked.join(", ")
            );
            for names in [Names::AsGiven, Names::Split] {
                no_key(&mut out, data, &printed, names);
            }
        }
        Some(key) => with_key(&mut out, data, chain, &printed, key),
    }
    out
}

fn link_kinds(set: &[Link12]) -> String {
    let n = |k: &str| {
        set.iter()
            .filter(|l| match l.link {
                Link::Same { .. } => k == "same",
                Link::Chain { .. } => k == "chain",
                Link::Adds { .. } => k == "adds",
            })
            .count()
    };
    format!(
        "same {}, chain {}, adds {}",
        n("same"),
        n("chain"),
        n("adds")
    )
}

fn chains(set: &[Link12]) -> impl Iterator<Item = &Link12> {
    set.iter().filter(|l| matches!(l.link, Link::Chain { .. }))
}

fn no_key(out: &mut String, data: &Data13, printed: &[Edge], names: Names) {
    let _ = writeln!(out, "\n-- {} --", names.title());
    let edges = data.edges(names, None);
    let refs: Vec<&Edge> = edges.iter().collect();
    let _ = writeln!(out, "c. Sign check, the 24: {}", shape_line(&refs));
    let _ = writeln!(
        out,
        "   Of all keeps-or-turns markings of these statements, {} allow one sign per term (a \
         count of patterns, not a prediction).",
        share(sign_fits(&edges, &[]), edges.len())
    );
    let _ = writeln!(
        out,
        "a. Links among the 24: {}; across to the 22: {}",
        link_kinds(&data.blind.links),
        link_kinds(&data.blind.cross_links)
    );
    let mut n = 0;
    for l in chains(&data.blind.links) {
        let why = data.eligibility(names, &[], &l.link);
        if why.is_empty() {
            n += 1;
            let _ = writeln!(out, "   qualifies: {}", l.link.label());
        } else {
            let _ = writeln!(
                out,
                "   does not qualify: {}: {}",
                l.link.label(),
                why.join("; ")
            );
        }
    }
    let _ = writeln!(out, "   Chain triples that qualify, the 24: {n}");
    let pairs = data.shared_pairs(names);
    let _ = writeln!(
        out,
        "   Pairs of quantities joined by more than one statement: {}",
        pairs.len()
    );
    for ((u, v), ids) in &pairs {
        let _ = writeln!(out, "     {u} and {v}: {}", ids.join(", "));
    }
    let both: Vec<&Edge> = edges.iter().chain(printed.iter()).collect();
    let _ = writeln!(
        out,
        "With the printed relationships added: sign check {}",
        shape_line(&both)
    );
    let _ = writeln!(
        out,
        "   Of all markings of the 24, with the printed answers held, {} allow one sign per term.",
        share(sign_fits(&edges, printed), edges.len())
    );
    let mut cross = 0;
    for l in chains(&data.blind.cross_links) {
        let why = data.eligibility(names, printed, &l.link);
        if why.is_empty() {
            cross += 1;
            let _ = writeln!(out, "   qualifies: {}", l.link.label());
        } else {
            let _ = writeln!(
                out,
                "   does not qualify: {}: {}",
                l.link.label(),
                why.join("; ")
            );
        }
    }
    let _ = writeln!(
        out,
        "   Chain triples that qualify with the printed relationships added: {} ({n} among the \
         24, {cross} across)",
        n + cross
    );
}

fn with_key(out: &mut String, data: &Data13, chain: &ChainData, printed: &[Edge], key: &Key) {
    let owner = key_answers(key);
    let _ = writeln!(
        out,
        "\nThe owner's key is there: {} marks, {} keeps or turns.",
        key.len(),
        owner.len()
    );
    for s in &data.statements {
        match key.get(&s.id) {
            Some(Mark::NoPartner) => {
                let _ = writeln!(out, "  left out: {} (no partner)", s.id);
            }
            Some(Mark::Skip) => {
                let _ = writeln!(out, "  left out: {} (skip)", s.id);
            }
            None => {
                let _ = writeln!(out, "  left out: {} (no mark in the key)", s.id);
            }
            _ => {}
        }
    }
    let mut all = owner.clone();
    all.extend(chain.answers.iter().map(|(k, v)| (k.clone(), *v)));
    let shuffles: Vec<BTreeMap<String, Answer>> = shuffled_answers(&owner, SEED, SHUFFLES)
        .into_iter()
        .map(|mut s| {
            s.extend(chain.answers.iter().map(|(k, v)| (k.clone(), *v)));
            s
        })
        .collect();
    let _ = writeln!(
        out,
        "Control: {SHUFFLES} shuffles of the owner's keeps and turns among the {} statements \
         answered so, seed {SEED}. Printed answers are not shuffled.",
        owner.len()
    );
    check_b(out, data, &owner, &all, &shuffles);
    for names in [Names::AsGiven, Names::Split] {
        let _ = writeln!(out, "\n-- {} --", names.title());
        composition(
            out,
            "a. Composition, links among the 24",
            data,
            names,
            &[],
            &data.blind.links,
            &owner,
            &all,
            &shuffles,
        );
        composition(
            out,
            "a. Composition, links between the 24 and the 22",
            data,
            names,
            printed,
            &data.blind.cross_links,
            &owner,
            &all,
            &shuffles,
        );
        sign_run(
            out,
            "c. One sign for each term, the 24",
            data,
            names,
            &owner,
            &[],
            &shuffles,
        );
        sign_run(
            out,
            "c. One sign for each term, with the printed relationships added",
            data,
            names,
            &owner,
            printed,
            &shuffles,
        );
    }
}

fn check_b(
    out: &mut String,
    data: &Data13,
    owner: &BTreeMap<String, Answer>,
    all: &BTreeMap<String, Answer>,
    shuffles: &[BTreeMap<String, Answer>],
) {
    let _ = writeln!(
        out,
        "\nb. Identities and definitions keep (the same in both name versions)"
    );
    let marked = data.marked();
    let answered: Vec<&str> = marked
        .iter()
        .copied()
        .filter(|m| owner.contains_key(*m))
        .collect();
    if answered.is_empty() {
        let _ = writeln!(
            out,
            "  Nothing to test: no marked statement has a keeps or turns answer."
        );
        return;
    }
    let keeps = |ans: &BTreeMap<String, Answer>| {
        answered
            .iter()
            .filter(|id| ans.get(**id) == Some(&Answer::Keeps))
            .count()
    };
    let s: Vec<usize> = shuffles.iter().map(keeps).collect();
    let real = keeps(all);
    let _ = writeln!(
        out,
        "  {}; {} answered keeps in every marked statement",
        beside(
            &format!("marked statements answered keeps (of {})", answered.len()),
            real,
            &s
        ),
        share(Some(0), answered.len())
    );
    let (above, below, equal) = place(real, &s);
    let _ = writeln!(
        out,
        "  Real above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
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
                "The answers fit identities keeping more often than shuffled answers do.",
                "The answers fit identities keeping less often than shuffled answers do.",
                "The answers fit identities keeping about as often as shuffled answers do; the \
                 check gives no support either way beyond the list of mismatches.",
            )
        );
    }
    for id in &answered {
        if all.get(*id) == Some(&Answer::Turns) {
            let _ = writeln!(
                out,
                "  mismatch with the model as built: {id} is marked identity or definition and answered turns"
            );
        }
    }
}

/// A named count drawn from [`Counts`].
type Field = (&'static str, fn(&Counts) -> usize);

#[allow(clippy::too_many_arguments)]
fn composition(
    out: &mut String,
    title: &str,
    data: &Data13,
    names: Names,
    printed: &[Edge],
    set: &[Link12],
    owner: &BTreeMap<String, Answer>,
    all: &BTreeMap<String, Answer>,
    shuffles: &[BTreeMap<String, Answer>],
) {
    let _ = writeln!(out, "\n{title}");
    let mut counted: Vec<&Link12> = Vec::new();
    for l in set {
        let mut why = data.eligibility(names, printed, &l.link);
        for id in l.link.rows() {
            if !all.contains_key(id) {
                why.push(format!("{id} has no keeps or turns answer"));
            }
        }
        if why.is_empty() {
            counted.push(l);
        } else {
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
    let vars: Vec<String> = counted
        .iter()
        .flat_map(|l| l.link.rows())
        .filter(|id| owner.contains_key(*id))
        .map(String::from)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let fixed: BTreeMap<String, Answer> = all
        .iter()
        .filter(|(k, _)| !owner.contains_key(*k))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let _ = writeln!(
        out,
        "  Of all markings of the {} answered statements in these links (printed held), every \
         link holds in {}",
        vars.len(),
        share(
            affine_fits(&vars, &link_equations(&counted), &fixed),
            vars.len()
        )
    );
    let real = count12(&counted, all);
    let sh: Vec<Counts> = shuffles.iter().map(|s| count12(&counted, s)).collect();
    let fields: [Field; 9] = [
        ("same links that hold", |c| c.same_holds),
        ("same links that do not", |c| c.same_forks),
        ("chain links that hold", |c| c.chain_holds),
        ("chain links that do not", |c| c.chain_forks),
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
                "The answers fit composition more often than shuffled answers do.",
                "The answers fit composition less often than shuffled answers do.",
                "The answers fit composition about as often as shuffled answers do; the check \
                 gives no support either way beyond the list of mismatches.",
            )
        );
    }
    for l in &counted {
        let holds = link_equations(&[*l])
            .first()
            .is_some_and(|eq| eq.ids.iter().fold(false, |x, id| x ^ all[id].bit()) == eq.value);
        if !holds {
            let rows: Vec<String> = l
                .link
                .rows()
                .iter()
                .map(|r| format!("{r} {}", all[*r].word()))
                .collect();
            let why = match &l.link {
                Link::Same { why, .. } | Link::Chain { why, .. } | Link::Adds { why, .. } => why,
            };
            let _ = writeln!(
                out,
                "  mismatch between the answers and composition as built: {} ({}); blind reason: {why}",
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
        let fits = law_fits(law, &counted, &vars, &fixed).map_or(
            format!("not computed: more than {ENUMERATION_LIMIT} statements"),
            |n| format!("{n} of {} markings fit", 1u64 << vars.len()),
        );
        let _ = writeln!(
            out,
            "    {}; {fits}",
            beside(name, holds12(law, &counted, all), &s)
        );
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
            "    the laws differ: {}; parity {}, sticky {}",
            l.link.label(),
            predict12(Law::Parity, l, all).map_or("-", Answer::word),
            predict12(Law::Sticky, l, all).map_or("-", Answer::word),
        );
    }
}

fn sign_run(
    out: &mut String,
    title: &str,
    data: &Data13,
    names: Names,
    owner: &BTreeMap<String, Answer>,
    printed: &[Edge],
    shuffles: &[BTreeMap<String, Answer>],
) {
    let _ = writeln!(out, "\n{title}");
    let free = data.edges(names, Some(owner));
    let edges: Vec<Edge> = free
        .iter()
        .cloned()
        .chain(printed.iter().cloned())
        .collect();
    let refs: Vec<&Edge> = edges.iter().collect();
    let _ = writeln!(out, "  {}", shape_line(&refs));
    let _ = writeln!(
        out,
        "  Of all markings of the {} answered statements (printed held), {} allow one sign per term.",
        free.len(),
        share(sign_fits(&free, printed), free.len())
    );
    if loops(&refs) == 0 {
        let _ = writeln!(
            out,
            "  Signs always exist with no loops, so the test had nothing to test."
        );
        return;
    }
    let s: Vec<usize> = shuffles
        .iter()
        .map(|sh| {
            let e: Vec<Edge> = data
                .edges(names, Some(sh))
                .into_iter()
                .chain(printed.iter().cloned())
                .collect();
            fewest_left_out(&e.iter().collect::<Vec<_>>()).0
        })
        .collect();
    let (n, set) = fewest_left_out(&refs);
    if let Some(sign) = signs(&refs) {
        let _ = writeln!(out, "  The answers fit one sign per term.");
        for piece in pieces(&refs) {
            let (plus, minus): (Vec<&String>, Vec<&String>) = piece.iter().partition(|t| !sign[*t]);
            let smaller = if plus.len() <= minus.len() {
                &plus
            } else {
                &minus
            };
            let _ = writeln!(
                out,
                "  groups {plus:?} and {minus:?}; the smaller {smaller:?}"
            );
        }
    } else {
        let _ = writeln!(out, "  The answers do not fit one sign per term as built.");
        for i in &set {
            let _ = writeln!(
                out,
                "  mismatch with one sign per term as built: {} ({} and {}, answered {})",
                refs[*i].row,
                refs[*i].u,
                refs[*i].v,
                refs[*i].answer.word()
            );
        }
    }
    let _ = writeln!(out, "  {}", beside("fewest to leave out", n, &s));
    let (above, below, equal) = place(n, &s);
    let _ = writeln!(
        out,
        "  Real fewest above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
    );
}
