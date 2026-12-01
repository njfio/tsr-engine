//! # Round 13: chain-built statements
//!
//! Twenty-four statements over ten quantities, built so that checks a to d have links and loops
//! to test. The blind reading is in `data/chain13/blind.json`, written from textbook physics and
//! committed before this code. There is no author key: answers come as answer files from blind
//! readers (`tsr-canon chain --answers <path>`), each checked on its own. With no file, only what
//! needs no answers is printed, in two quantity-name versions: the ten names as given, and names
//! split wherever the blind file records a different sense. The rules and the report's wording
//! were fixed in `docs/chain-check-plan.md` (Round 13 and its amendment) before the run.
//!
//! Every count can sit beside the exact number of keeps-or-turns markings that would fit. That is
//! a count of patterns, not a prediction of any answer. Nothing here changes an answer.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::chain::{beside, shuffled_answers, Answer, ChainData, Counts, Link, SEED, SHUFFLES};
use crate::chain12::{count12, holds12, predict12, Link12, Statement, StatementKind, Withdrawn};
use crate::functor::{loops, pieces, sign_edges, signs, BlindKinds, Edge, Law};

/// The stripped statements: id and text only.
pub const STATEMENTS_JSON: &str = include_str!("../data/chain13/statements.json");
/// The blind file, committed before this code.
pub const BLIND_JSON: &str = include_str!("../data/chain13/blind.json");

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
    #[error("round 13 answer file cannot be read: {0}")]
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

/// One reader's reply to one statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Keeps,
    Turns,
    None,
}

/// One answer file: statement id to reply. `none` and missing ids are left out.
pub type AnswerFile = BTreeMap<String, Reply>;

/// Read one answer file. Every id must be one of the 24.
pub fn load_answers(path: &Path, data: &Data13) -> Result<AnswerFile, Chain13Error> {
    let file: AnswerFile = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let ids = data.new_ids();
    if let Some(id) = file.keys().find(|k| !ids.contains(*k)) {
        return Err(invalid(format!(
            "answer file {} names unknown statement {id:?}",
            path.display()
        )));
    }
    Ok(file)
}

/// The keeps and turns in a file.
#[must_use]
pub fn file_answers(file: &AnswerFile) -> BTreeMap<String, Answer> {
    file.iter()
        .filter_map(|(k, r)| match r {
            Reply::Keeps => Some((k.clone(), Answer::Keeps)),
            Reply::Turns => Some((k.clone(), Answer::Turns)),
            Reply::None => None,
        })
        .collect()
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

/// The fewest relationships to leave out (or, the same number, answers to change) so one sign
/// per term exists, and one such set: the first found over term signings in order.
#[must_use]
pub fn fewest_left_out(edges: &[&Edge]) -> (usize, Vec<usize>) {
    let terms: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    let index: BTreeMap<&str, usize> = terms.iter().enumerate().map(|(i, t)| (*t, i)).collect();
    let pairs: Vec<(u64, u64, bool)> = edges
        .iter()
        .map(|e| {
            (
                1u64 << index[e.u.as_str()],
                1u64 << index[e.v.as_str()],
                e.answer.bit(),
            )
        })
        .collect();
    let bad = |mask: u64, a: u64, b: u64, t: bool| ((mask & a != 0) ^ (mask & b != 0)) != t;
    // Flipping every sign changes nothing, so the last term can stay plus.
    let span = terms.len().saturating_sub(1);
    let (mut best, mut best_mask) = (usize::MAX, 0u64);
    for mask in 0u64..(1u64 << span) {
        let mut n = 0;
        for &(a, b, t) in &pairs {
            if bad(mask, a, b, t) {
                n += 1;
                if n >= best {
                    break;
                }
            }
        }
        if n < best {
            (best, best_mask) = (n, mask);
            if n == 0 {
                break;
            }
        }
    }
    let set: Vec<usize> = pairs
        .iter()
        .enumerate()
        .filter(|(_, (a, b, t))| bad(best_mask, *a, *b, *t))
        .map(|(i, _)| i)
        .collect();
    (set.len(), set)
}

/// How many independent loops hold an odd number of turns. The loops are the fundamental loops of
/// a spanning tree grown breadth-first from each piece's alphabetically first term, taking edges
/// in order. The count depends on that choice; whether it is zero does not.
#[must_use]
pub fn odd_loops(edges: &[&Edge]) -> usize {
    let mut next: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        next.entry(e.u.as_str())
            .or_default()
            .push((i, e.v.as_str()));
        next.entry(e.v.as_str())
            .or_default()
            .push((i, e.u.as_str()));
    }
    let mut side: BTreeMap<&str, bool> = BTreeMap::new();
    let mut tree = vec![false; edges.len()];
    for start in next.keys() {
        if side.contains_key(start) {
            continue;
        }
        side.insert(start, false);
        let mut queue = VecDeque::from([*start]);
        while let Some(t) = queue.pop_front() {
            for &(i, o) in &next[t] {
                if !side.contains_key(o) {
                    side.insert(o, side[t] ^ edges[i].answer.bit());
                    tree[i] = true;
                    queue.push_back(o);
                }
            }
        }
    }
    edges
        .iter()
        .enumerate()
        .filter(|(i, e)| !tree[*i] && (side[e.u.as_str()] ^ side[e.v.as_str()] ^ e.answer.bit()))
        .count()
}

// ---- The report ----

pub fn place(real: usize, shuffled: &[usize]) -> (usize, usize, usize) {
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

pub fn share(log2_fit: Option<u32>, n: usize) -> String {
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

pub fn shape_line(edges: &[&Edge]) -> String {
    let (e, t, p, l) = shape(edges);
    format!(
        "{e} statements over {t} quantities, in {p} piece(s), {l} independent loops \
         ({e} - {t} + {p})"
    )
}

/// The whole round 13 report, as plain text: one section per answer file, labelled; with no
/// file, only what needs no answers.
#[must_use]
pub fn report(
    data: &Data13,
    chain: &ChainData,
    kinds: &BlindKinds,
    files: &[(String, AnswerFile)],
) -> String {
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
    if files.is_empty() {
        let _ = writeln!(
            out,
            "\nNo answer file was given (--answers), and there is no author key. Only what needs \
             no answers follows: no check is run and no count of answers is given."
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
    for (label, file) in files {
        with_file(&mut out, data, chain, &printed, label, file);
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

/// One file's answers with the printed ones added, its shuffles and the three fixed patterns.
struct Run<'a> {
    label: &'a str,
    own: BTreeMap<String, Answer>,
    all: BTreeMap<String, Answer>,
    shuffles: Vec<BTreeMap<String, Answer>>,
    patterns: Vec<(&'static str, BTreeMap<String, Answer>)>,
}

impl Run<'_> {
    /// Each fixed pattern's value, side by side.
    fn beside_patterns(&self, f: impl Fn(&BTreeMap<String, Answer>) -> usize) -> String {
        let parts: Vec<String> = self
            .patterns
            .iter()
            .map(|(name, p)| format!("{name}: {}", f(p)))
            .collect();
        format!("fixed patterns: {}", parts.join("; "))
    }

    /// The plan's sentence for every fixed pattern that also reaches the file's result.
    fn also(&self, out: &mut String, reaches: impl Fn(&BTreeMap<String, Answer>) -> bool) {
        for (name, p) in &self.patterns {
            if reaches(p) {
                let mut first = name.chars();
                let cap: String = first
                    .next()
                    .map(|c| c.to_uppercase().chain(first).collect())
                    .unwrap_or_default();
                let _ = writeln!(out, "  {cap} also fits; this fit says no more than that.");
            }
        }
    }
}

/// The three fixed patterns, from the blind file alone, over the statements `own` answers.
fn patterns(
    data: &Data13,
    own: &BTreeMap<String, Answer>,
) -> Vec<(&'static str, BTreeMap<String, Answer>)> {
    let make = |f: &dyn Fn(&str) -> Option<Answer>| -> BTreeMap<String, Answer> {
        own.keys()
            .filter_map(|k| f(k).map(|a| (k.clone(), a)))
            .collect()
    };
    let by_kind = |id: &str| match data.statement(id).map(|s| s.kind) {
        Some(StatementKind::Direct) => Some(Answer::Keeps),
        Some(StatementKind::Inverse) => Some(Answer::Turns),
        _ => None,
    };
    vec![
        ("keeps for everything", make(&|_| Some(Answer::Keeps))),
        ("turns for everything", make(&|_| Some(Answer::Turns))),
        ("direct keeps, inverse turns", make(&by_kind)),
    ]
}

fn with_file(
    out: &mut String,
    data: &Data13,
    chain: &ChainData,
    printed: &[Edge],
    label: &str,
    file: &AnswerFile,
) {
    let own = file_answers(file);
    let left: Vec<String> = data
        .statements
        .iter()
        .filter_map(|s| match file.get(&s.id) {
            Some(Reply::None) => Some(format!("{} (none)", s.id)),
            None => Some(format!("{} (missing)", s.id)),
            Some(_) => None,
        })
        .collect();
    let add_printed = |mut m: BTreeMap<String, Answer>| {
        m.extend(chain.answers.iter().map(|(k, v)| (k.clone(), *v)));
        m
    };
    let run = Run {
        label,
        all: add_printed(own.clone()),
        shuffles: shuffled_answers(&own, SEED, SHUFFLES)
            .into_iter()
            .map(add_printed)
            .collect(),
        patterns: patterns(data, &own)
            .into_iter()
            .map(|(n, p)| (n, add_printed(p)))
            .collect(),
        own,
    };
    let _ = writeln!(out, "\n=== Answer file {label} ===");
    let _ = writeln!(
        out,
        "{} keeps or turns; left out {}: {}",
        run.own.len(),
        left.len(),
        if left.is_empty() {
            "none".to_string()
        } else {
            left.join(", ")
        }
    );
    let _ = writeln!(
        out,
        "Control: {SHUFFLES} shuffles of this file's keeps and turns among its {} answered \
         statements, seed {SEED}. Printed answers are not shuffled. Fixed patterns, from the blind \
         file alone over the same statements: keeps for everything; turns for everything; direct \
         keeps, inverse turns.",
        run.own.len()
    );
    check_b(out, data, &run);
    for names in [Names::AsGiven, Names::Split] {
        let _ = writeln!(out, "\n-- {label}: {} --", names.title());
        let remain = data.edges(names, Some(&run.own));
        let _ = writeln!(
            out,
            "Independent loops that remain among the 24 with {} left out: {}",
            left.len(),
            loops(&remain.iter().collect::<Vec<_>>())
        );
        composition(
            out,
            "a. Composition, links among the 24",
            data,
            names,
            &[],
            &data.blind.links,
            &run,
        );
        composition(
            out,
            "a. Composition, links between the 24 and the 22",
            data,
            names,
            printed,
            &data.blind.cross_links,
            &run,
        );
        sign_run(
            out,
            "c. One sign for each term, the 24",
            data,
            names,
            &[],
            &run,
        );
        sign_run(
            out,
            "c. One sign for each term, with the printed relationships added",
            data,
            names,
            printed,
            &run,
        );
    }
}

fn check_b(out: &mut String, data: &Data13, run: &Run) {
    let _ = writeln!(
        out,
        "\nb. Identities and definitions keep (the same in both name versions)"
    );
    let marked = data.marked();
    let answered: Vec<&str> = marked
        .iter()
        .copied()
        .filter(|m| run.own.contains_key(*m))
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
    let s: Vec<usize> = run.shuffles.iter().map(keeps).collect();
    let real = keeps(&run.all);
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
    let _ = writeln!(out, "  {}", run.beside_patterns(keeps));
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
    run.also(out, |p| keeps(p) >= real);
    for id in &answered {
        if run.all.get(*id) == Some(&Answer::Turns) {
            let _ = writeln!(
                out,
                "  mismatch with the model as built: {id} is marked identity or definition and answered turns"
            );
        }
    }
}

/// A named count drawn from [`Counts`].
type Field = (&'static str, fn(&Counts) -> usize);

fn composition(
    out: &mut String,
    title: &str,
    data: &Data13,
    names: Names,
    printed: &[Edge],
    set: &[Link12],
    run: &Run,
) {
    let (own, all) = (&run.own, &run.all);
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
        .filter(|id| own.contains_key(*id))
        .map(String::from)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let fixed: BTreeMap<String, Answer> = all
        .iter()
        .filter(|(k, _)| !own.contains_key(*k))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let real = count12(&counted, all);
    let _ = writeln!(
        out,
        "  {}: {} of {} counted links hold as built.",
        run.label,
        real.holds(),
        counted.len()
    );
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
    let sh: Vec<Counts> = run.shuffles.iter().map(|s| count12(&counted, s)).collect();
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
    let pattern_holds = |p: &BTreeMap<String, Answer>| count12(&counted, p).holds();
    let _ = writeln!(out, "  holds, {}", run.beside_patterns(pattern_holds));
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
    run.also(out, |p| pattern_holds(p) >= real.holds());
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
        let s: Vec<usize> = run
            .shuffles
            .iter()
            .map(|x| holds12(law, &counted, x))
            .collect();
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
        let _ = writeln!(
            out,
            "    {}",
            run.beside_patterns(|p| holds12(law, &counted, p))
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
    printed: &[Edge],
    run: &Run,
) {
    let _ = writeln!(out, "\n{title}");
    let with = |answers: &BTreeMap<String, Answer>| -> Vec<Edge> {
        data.edges(names, Some(answers))
            .into_iter()
            .chain(printed.iter().cloned())
            .collect()
    };
    let free = data.edges(names, Some(&run.own));
    let edges = with(&run.own);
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
    let odd = |a: &BTreeMap<String, Answer>| odd_loops(&with(a).iter().collect::<Vec<_>>());
    let fewest =
        |a: &BTreeMap<String, Answer>| fewest_left_out(&with(a).iter().collect::<Vec<_>>()).0;
    let (n, set) = fewest_left_out(&refs);
    let fits = signs(&refs).is_some();
    if fits {
        let _ = writeln!(
            out,
            "  {}: the answers fit one sign per term as built.",
            run.label
        );
    } else {
        let _ = writeln!(
            out,
            "  {}: the answers do not fit one sign per term as built.",
            run.label
        );
    }
    let odd_s: Vec<usize> = run.shuffles.iter().map(odd).collect();
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "independent loops with an odd number of turns",
            odd(&run.all),
            &odd_s
        )
    );
    let _ = writeln!(out, "  {}", run.beside_patterns(odd));
    let s: Vec<usize> = run.shuffles.iter().map(fewest).collect();
    let _ = writeln!(out, "  {}", beside("fewest answers to change", n, &s));
    let _ = writeln!(out, "  {}", run.beside_patterns(fewest));
    let (above, below, equal) = place(n, &s);
    let _ = writeln!(
        out,
        "  Real fewest above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in {equal}."
    );
    if let Some(sign) = signs(&refs) {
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
        run.also(out, |p| fewest(p) == 0);
    } else {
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
}
