//! # Round 14: the model sorts relationships
//!
//! The law is `data/chain14/law14.txt`, copied byte for byte and never changed here. The
//! statements were written by a blind writer (`data/chain14/statements.json`) and marked by a
//! second blind reader (`data/chain14/blind.json`); `named-in-print.json` lists the statements that
//! are readings of the two definitions Book 1 p. 20 names. Everything below is computed by program
//! from those files.
//!
//! The model sorts each statement by Law 3, clauses (i) to (vi), and the chains (v) by Law 1. Where
//! two clauses give different sorts, the statement is a model conflict and no sort is claimed:
//! both sides are printed and nothing is settled by hand. Answer files come from readers
//! (`tsr-canon chain --answers <path>`, ids `c14-…`), each counted on its own. Nothing here
//! changes an answer, and nothing here forecasts one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::chain::{beside, shuffled_answers, Answer, SEED, SHUFFLES};
use crate::chain12::{Statement, Withdrawn};
use crate::chain13::{
    affine_fits, file_answers, odd_loops, place, shape_line, share, sign_fits, AnswerFile,
    Equation, Reply, ENUMERATION_LIMIT,
};
use crate::functor::{signs, Centre, Edge, Law, SIGN_SEARCH_LIMIT};

/// The writer's statements: id and text only.
pub const STATEMENTS_JSON: &str = include_str!("../data/chain14/statements.json");
/// The blind marker's file.
pub const BLIND_JSON: &str = include_str!("../data/chain14/blind.json");
/// The statements that are readings of a definition Book 1 p. 20 names.
pub const NAMED_JSON: &str = include_str!("../data/chain14/named-in-print.json");
/// Round 12's statements, for the word-for-word check.
const ROUND12_JSON: &str = include_str!("../data/chain12/statements.json");

/// Every round 14 statement id starts with this.
pub const ID_PREFIX: &str = "c14-";

/// The label the old law's figures carry in this round.
pub const ONE_SIDE_LABEL: &str = "stricter than the printed rule; not a law of this model";

#[derive(Debug, thiserror::Error)]
pub enum Chain14Error {
    #[error("round 14 data does not parse: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("round 14 answer file cannot be read: {0}")]
    Read(#[from] std::io::Error),
    #[error("round 14 data is not consistent: {0}")]
    Invalid(String),
}

fn invalid(msg: String) -> Chain14Error {
    Chain14Error::Invalid(msg)
}

/// The marker's class for a quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Mass,
    Separation,
    Energy,
    Other,
}

impl Class {
    /// A mass or a separation.
    #[must_use]
    pub fn mass_or_separation(self) -> bool {
        matches!(self, Class::Mass | Class::Separation)
    }

    fn word(self) -> &'static str {
        match self {
            Class::Mass => "mass",
            Class::Separation => "separation",
            Class::Energy => "energy",
            Class::Other => "other",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Quantity {
    pub name: String,
    pub sense: String,
    pub class: Class,
}

/// Direct: more goes with more. Inverse: more goes with less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Direct,
    Inverse,
}

/// The marker's call on the relation a statement reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RelationKind {
    Definition,
    Law,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BlindStatement {
    pub id: String,
    pub quantities: Vec<Quantity>,
    pub kind: Kind,
    pub relation: String,
    pub relation_kind: RelationKind,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Triangle {
    pub statements: Vec<String>,
    pub relation: String,
}

/// A chain: C follows from A then B.
#[derive(Clone, Debug, Deserialize)]
pub struct ChainLink {
    pub kind: String,
    pub a: String,
    pub b: String,
    pub c: String,
    pub shared: String,
}

impl ChainLink {
    fn label(&self) -> String {
        format!(
            "{}, {} -> {} (shared: {})",
            self.a, self.b, self.c, self.shared
        )
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Blind {
    pub note: String,
    pub statements: Vec<BlindStatement>,
    pub triangles: Vec<Triangle>,
    pub links: Vec<ChainLink>,
    pub withdrawn: Vec<Withdrawn>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Named {
    pub note: String,
    pub ids: Vec<String>,
}

/// Everything round 14 reads.
#[derive(Clone, Debug)]
pub struct Data14 {
    pub statements: Vec<Statement>,
    pub blind: Blind,
    pub named: BTreeSet<String>,
}

impl Data14 {
    /// Parse and check that every id resolves.
    ///
    /// # Errors
    /// When a file does not parse or an id, a triangle or a chain does not resolve.
    pub fn load(statements: &str, blind: &str, named: &str) -> Result<Data14, Chain14Error> {
        let statements: Vec<Statement> = serde_json::from_str(statements)?;
        let blind: Blind = serde_json::from_str(blind)?;
        let named: Named = serde_json::from_str(named)?;
        let ids: Vec<&str> = statements.iter().map(|s| s.id.as_str()).collect();
        let blind_ids: Vec<&str> = blind.statements.iter().map(|s| s.id.as_str()).collect();
        if ids != blind_ids {
            return Err(invalid(
                "the blind file's statements are not the statements, in order".to_string(),
            ));
        }
        let known: BTreeSet<&str> = ids.iter().copied().collect();
        if known.len() != ids.len() {
            return Err(invalid("a statement id is repeated".to_string()));
        }
        if let Some(s) = blind.statements.iter().find(|s| s.quantities.len() != 2) {
            return Err(invalid(format!("{} does not have two quantities", s.id)));
        }
        for t in &blind.triangles {
            let set: BTreeSet<&str> = t.statements.iter().map(String::as_str).collect();
            if t.statements.len() != 3 || set.len() != 3 || !set.is_subset(&known) {
                return Err(invalid(format!(
                    "triangle {:?} is not three known statements",
                    t.statements
                )));
            }
        }
        for l in &blind.links {
            if l.kind != "chain" {
                return Err(invalid(format!("link kind {:?} is not a chain", l.kind)));
            }
            if [&l.a, &l.b, &l.c]
                .iter()
                .any(|id| !known.contains(id.as_str()))
            {
                return Err(invalid(format!(
                    "chain {} names an unknown statement",
                    l.label()
                )));
            }
        }
        if let Some(id) = named
            .ids
            .iter()
            .chain(blind.withdrawn.iter().map(|w| &w.id))
            .find(|id| !known.contains(id.as_str()))
        {
            return Err(invalid(format!("unknown statement {id:?}")));
        }
        Ok(Data14 {
            statements,
            blind,
            named: named.ids.into_iter().collect(),
        })
    }

    /// The embedded round 14 data.
    ///
    /// # Errors
    /// As [`Data14::load`].
    pub fn embedded() -> Result<Data14, Chain14Error> {
        Data14::load(STATEMENTS_JSON, BLIND_JSON, NAMED_JSON)
    }

    fn withdrawn(&self, id: &str) -> bool {
        self.blind.withdrawn.iter().any(|w| w.id == id)
    }

    /// The statements not withdrawn, in order.
    #[must_use]
    pub fn live(&self) -> Vec<&BlindStatement> {
        self.blind
            .statements
            .iter()
            .filter(|s| !self.withdrawn(&s.id))
            .collect()
    }

    #[must_use]
    pub fn statement(&self, id: &str) -> Option<&BlindStatement> {
        self.blind.statements.iter().find(|s| s.id == id)
    }

    /// A definition for the model: named in print, or marked definition by the marker.
    #[must_use]
    pub fn definition(&self, id: &str) -> bool {
        self.named.contains(id)
            || self
                .statement(id)
                .is_some_and(|s| s.relation_kind == RelationKind::Definition)
    }

    /// The triangles with no member withdrawn.
    #[must_use]
    pub fn triangles(&self) -> Vec<&Triangle> {
        self.blind
            .triangles
            .iter()
            .filter(|t| !t.statements.iter().any(|id| self.withdrawn(id)))
            .collect()
    }

    /// The chains with no member withdrawn.
    #[must_use]
    pub fn chains(&self) -> Vec<&ChainLink> {
        self.blind
            .links
            .iter()
            .filter(|l| ![&l.a, &l.b, &l.c].iter().any(|id| self.withdrawn(id)))
            .collect()
    }

    /// The index of the triangle a statement is in, if any.
    #[must_use]
    pub fn triangle_of(&self, id: &str) -> Option<usize> {
        self.triangles()
            .iter()
            .position(|t| t.statements.iter().any(|s| s == id))
    }
}

/// Some quantity is energy.
#[must_use]
pub fn energy(s: &BlindStatement) -> bool {
    s.quantities.iter().any(|q| q.class == Class::Energy)
}

/// Rest energy and mass: one quantity a mass, the other an energy named rest energy.
#[must_use]
pub fn rest_energy(s: &BlindStatement) -> bool {
    s.quantities.iter().any(|q| q.class == Class::Mass)
        && s.quantities
            .iter()
            .any(|q| q.class == Class::Energy && q.name.contains("rest energy"))
}

fn any_ms(s: &BlindStatement) -> bool {
    s.quantities.iter().any(|q| q.class.mass_or_separation())
}

fn both_ms(s: &BlindStatement) -> bool {
    s.quantities.iter().all(|q| q.class.mass_or_separation())
}

// ---- The three laws ----

/// Law 1: C turns exactly when one of A and B turns.
#[must_use]
pub fn law1(a: Answer, b: Answer, c: Answer) -> bool {
    a.compose(b) == c
}

/// Law 2: of a triangle's three statements, none or two turn.
#[must_use]
pub fn law2(a: Answer, b: Answer, c: Answer) -> bool {
    !(a.bit() ^ b.bit() ^ c.bit())
}

/// A clause of Law 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clause {
    I,
    II,
    III,
    IV,
    V,
    VI,
}

impl Clause {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Clause::I => "(i)",
            Clause::II => "(ii)",
            Clause::III => "(iii)",
            Clause::IV => "(iv)",
            Clause::V => "(v)",
            Clause::VI => "(vi)",
        }
    }
}

fn upper(a: Answer) -> &'static str {
    match a {
        Answer::Keeps => "KEEPS",
        Answer::Turns => "TURNS",
    }
}

/// One statement as the model sorts it.
#[derive(Clone, Debug)]
pub struct Sorted {
    pub id: String,
    /// Every clause that applies, with the sort it gives.
    pub clauses: Vec<(Clause, Answer)>,
    /// The model's sort; `None` when the clauses disagree or the statement is listed as centre.
    pub sort: Option<Answer>,
    /// The rule read on the statement alone.
    pub rule: Answer,
    /// For an energy statement, the centre model's sort and where it comes from.
    pub centre: Option<(Answer, String)>,
    /// Listed as "centre": the centre model gives a sort that differs from (i) to (v).
    pub centre_listed: bool,
}

/// The model's sorts for the live statements, in order.
#[derive(Clone, Debug)]
pub struct Model {
    pub sorted: Vec<Sorted>,
}

fn agree(clauses: &[(Clause, Answer)]) -> Option<Answer> {
    let first = clauses.first()?.1;
    clauses.iter().all(|(_, a)| *a == first).then_some(first)
}

/// The clauses that apply to a statement on its own: all but (v).
#[must_use]
pub fn own_clauses(data: &Data14, s: &BlindStatement) -> Vec<(Clause, Answer)> {
    let mut v = Vec::new();
    if rest_energy(s) {
        v.push((Clause::VI, Answer::Keeps));
    }
    if data.definition(&s.id) {
        v.push((Clause::I, Answer::Keeps));
    } else if both_ms(s) && data.triangle_of(&s.id).is_some() {
        v.push((Clause::III, Answer::Keeps));
    } else if any_ms(s) {
        v.push((Clause::II, Answer::Turns));
    } else {
        v.push((Clause::IV, Answer::Keeps));
    }
    v
}

/// The rule read on the statement alone.
#[must_use]
pub fn rule_alone(data: &Data14, s: &BlindStatement) -> Answer {
    if data.definition(&s.id) {
        Answer::Keeps
    } else if any_ms(s) {
        Answer::Turns
    } else {
        Answer::Keeps
    }
}

/// The centre model as built (functor.rs and centre.json): the centre object E for rest energy and
/// mass, check b (identities and definitions keep) for a definition; nothing else.
#[must_use]
pub fn centre_sort(data: &Data14, s: &BlindStatement, centre: &Centre) -> Option<(Answer, String)> {
    if !energy(s) {
        return None;
    }
    if rest_energy(s) {
        if let Some(o) = centre.objects.iter().find(|o| o.object == "E") {
            return Some((
                Answer::Keeps,
                format!(
                    "centre object {}: {} = {} = {}",
                    o.object, o.nonphysical, o.object, o.physical
                ),
            ));
        }
    }
    if data.definition(&s.id) {
        return Some((
            Answer::Keeps,
            "check b: identities and definitions keep".to_string(),
        ));
    }
    None
}

/// A statement's clauses and the sort they give.
type Settled = BTreeMap<String, (Vec<(Clause, Answer)>, Option<Answer>)>;

/// Every clause, (v) included, settled to a fixpoint; `forced` claim no sort.
fn settle(
    data: &Data14,
    own: &BTreeMap<String, Vec<(Clause, Answer)>>,
    forced: &BTreeSet<String>,
) -> Settled {
    let mut out: Settled = own
        .iter()
        .map(|(id, v)| {
            let s = if forced.contains(id) { None } else { agree(v) };
            (id.clone(), (v.clone(), s))
        })
        .collect();
    for _ in 0..=own.len() {
        let mut changed = false;
        for id in own.keys() {
            let mut clauses = own[id].clone();
            for l in data.chains().into_iter().filter(|l| &l.c == id) {
                if let (Some(a), Some(b)) = (out[&l.a].1, out[&l.b].1) {
                    clauses.push((Clause::V, a.compose(b)));
                }
            }
            let sort = if forced.contains(id) {
                None
            } else {
                agree(&clauses)
            };
            let entry = out.get_mut(id).expect("every id has an entry");
            if entry.1 != sort || entry.0 != clauses {
                changed = true;
                *entry = (clauses, sort);
            }
        }
        if !changed {
            break;
        }
    }
    out
}

impl Model {
    /// Sort every live statement.
    #[must_use]
    pub fn build(data: &Data14, centre: &Centre) -> Model {
        let live = data.live();
        let own: BTreeMap<String, Vec<(Clause, Answer)>> = live
            .iter()
            .map(|s| (s.id.clone(), own_clauses(data, s)))
            .collect();
        let first = settle(data, &own, &BTreeSet::new());
        let listed: BTreeSet<String> = live
            .iter()
            .filter(|s| energy(s) && !rest_energy(s))
            .filter(|s| {
                centre_sort(data, s, centre).is_some_and(|(c, _)| first[&s.id].1 != Some(c))
            })
            .map(|s| s.id.clone())
            .collect();
        let settled = if listed.is_empty() {
            first
        } else {
            settle(data, &own, &listed)
        };
        let sorted = live
            .iter()
            .map(|s| Sorted {
                id: s.id.clone(),
                clauses: settled[&s.id].0.clone(),
                sort: settled[&s.id].1,
                rule: rule_alone(data, s),
                centre: centre_sort(data, s, centre),
                centre_listed: listed.contains(&s.id),
            })
            .collect();
        Model { sorted }
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Sorted> {
        self.sorted.iter().find(|s| s.id == id)
    }

    #[must_use]
    pub fn sort(&self, id: &str) -> Option<Answer> {
        self.get(id).and_then(|s| s.sort)
    }

    /// The model's sorts, where it claims one.
    #[must_use]
    pub fn sorts(&self) -> BTreeMap<String, Answer> {
        self.sorted
            .iter()
            .filter_map(|s| s.sort.map(|a| (s.id.clone(), a)))
            .collect()
    }

    /// The rule read on each statement alone.
    #[must_use]
    pub fn rules(&self) -> BTreeMap<String, Answer> {
        self.sorted.iter().map(|s| (s.id.clone(), s.rule)).collect()
    }

    /// Pull statements: the model's sort and the rule read alone differ.
    #[must_use]
    pub fn pulls(&self) -> Vec<&str> {
        self.sorted
            .iter()
            .filter(|s| s.sort.is_some_and(|a| a != s.rule))
            .map(|s| s.id.as_str())
            .collect()
    }

    fn sort_text(&self, id: &str) -> String {
        match self.get(id) {
            Some(s) => match s.sort {
                Some(a) => format!("{} by {}", upper(a), clause_words(&s.clauses)),
                None => "no sort claimed".to_string(),
            },
            None => "withdrawn".to_string(),
        }
    }

    /// Every model conflict, both sides printed: clauses that disagree, and the model's sorts
    /// breaking Law 1 on a chain or Law 2 on a triangle.
    #[must_use]
    pub fn conflicts(&self, data: &Data14) -> Vec<String> {
        let mut out = Vec::new();
        for s in &self.sorted {
            if !s.centre_listed && s.sort.is_none() {
                let sides: Vec<String> = s
                    .clauses
                    .iter()
                    .map(|(c, a)| format!("{} gives {}", c.word(), upper(*a)))
                    .collect();
                out.push(format!("{}: {}. No sort claimed.", s.id, sides.join("; ")));
            }
        }
        for l in data.chains() {
            if let (Some(a), Some(b), Some(c)) = (self.sort(&l.a), self.sort(&l.b), self.sort(&l.c))
            {
                if !law1(a, b, c) {
                    out.push(format!(
                        "chain {}: the model sorts {} {}, {} {}, {} {}; Law 1 needs {} {}.",
                        l.label(),
                        l.a,
                        self.sort_text(&l.a),
                        l.b,
                        self.sort_text(&l.b),
                        l.c,
                        self.sort_text(&l.c),
                        l.c,
                        upper(a.compose(b))
                    ));
                }
            }
        }
        for t in data.triangles() {
            let sorts: Vec<Option<Answer>> = t.statements.iter().map(|id| self.sort(id)).collect();
            if let [Some(a), Some(b), Some(c)] = sorts[..] {
                if !law2(a, b, c) {
                    let sides: Vec<String> = t
                        .statements
                        .iter()
                        .map(|id| format!("{id} {}", self.sort_text(id)))
                        .collect();
                    out.push(format!(
                        "triangle {}: the model sorts {}; Law 2 needs none or two turned.",
                        t.statements.join(", "),
                        sides.join(", ")
                    ));
                }
            }
        }
        out
    }
}

fn clause_words(clauses: &[(Clause, Answer)]) -> String {
    let set: BTreeSet<Clause> = clauses.iter().map(|(c, _)| *c).collect();
    set.iter().map(|c| c.word()).collect::<Vec<_>>().join(", ")
}

// ---- Counts over one marking ----

fn got(m: &BTreeMap<String, Answer>, id: &str) -> Option<Answer> {
    m.get(id).copied()
}

/// Chains that hold under `law` (a chain with an unanswered statement does not hold).
#[must_use]
pub fn chains_hold_under(law: Law, data: &Data14, m: &BTreeMap<String, Answer>) -> usize {
    data.chains()
        .iter()
        .filter(|l| {
            matches!(
                (got(m, &l.a), got(m, &l.b), got(m, &l.c)),
                (Some(a), Some(b), Some(c)) if law.combine(a, b) == c
            )
        })
        .count()
}

/// Law 1: chains that hold.
#[must_use]
pub fn chains_hold(data: &Data14, m: &BTreeMap<String, Answer>) -> usize {
    chains_hold_under(Law::Parity, data, m)
}

/// Law 1 on the chains whose two premises are both turned: (that hold, how many such chains).
#[must_use]
pub fn turned_chains(data: &Data14, m: &BTreeMap<String, Answer>) -> (usize, usize) {
    let both: Vec<&ChainLink> = data
        .chains()
        .into_iter()
        .filter(|l| got(m, &l.a) == Some(Answer::Turns) && got(m, &l.b) == Some(Answer::Turns))
        .collect();
    let hold = both
        .iter()
        .filter(|l| got(m, &l.c) == Some(Answer::Keeps))
        .count();
    (hold, both.len())
}

/// Law 2: triangles with none or two turned (a triangle with an unanswered statement does not pass).
#[must_use]
pub fn triangles_pass(data: &Data14, m: &BTreeMap<String, Answer>) -> usize {
    data.triangles()
        .iter()
        .filter(|t| {
            let v: Vec<Option<Answer>> = t.statements.iter().map(|id| got(m, id)).collect();
            matches!(v[..], [Some(a), Some(b), Some(c)] if law2(a, b, c))
        })
        .count()
}

/// Law 3: how many of `ids` are marked as the model sorts them.
#[must_use]
pub fn matches(
    ids: &[&str],
    model: &BTreeMap<String, Answer>,
    m: &BTreeMap<String, Answer>,
) -> usize {
    ids.iter()
        .filter(|id| model.get(**id).is_some_and(|a| got(m, id) == Some(*a)))
        .count()
}

/// The XOR equation every chain and triangle sets: its three bits add to zero.
fn equations<'a>(
    groups: impl Iterator<Item = [&'a str; 3]>,
    vars: &BTreeSet<&str>,
) -> Vec<Equation> {
    groups
        .filter(|g| g.iter().all(|id| vars.contains(id)))
        .map(|g| Equation {
            ids: g.iter().map(|s| (*s).to_string()).collect(),
            value: false,
        })
        .collect()
}

fn chain_groups(data: &Data14) -> Vec<[&str; 3]> {
    data.chains()
        .into_iter()
        .map(|l| [l.a.as_str(), l.b.as_str(), l.c.as_str()])
        .collect()
}

fn triangle_groups(data: &Data14) -> Vec<[&str; 3]> {
    data.triangles()
        .into_iter()
        .map(|t| {
            [
                t.statements[0].as_str(),
                t.statements[1].as_str(),
                t.statements[2].as_str(),
            ]
        })
        .collect()
}

/// The quantity-name edges ("one side for each quantity"), names as given.
#[must_use]
pub fn edges(data: &Data14, m: &BTreeMap<String, Answer>) -> Vec<Edge> {
    data.live()
        .iter()
        .filter_map(|s| {
            m.get(&s.id).map(|a| Edge {
                row: s.id.clone(),
                u: s.quantities[0].name.clone(),
                v: s.quantities[1].name.clone(),
                answer: *a,
            })
        })
        .collect()
}

// ---- THE STATEMENTS requirements ----

/// One requirement from THE STATEMENTS, with whether it is met and the number reached.
#[derive(Clone, Debug)]
pub struct Requirement {
    pub what: &'static str,
    pub met: bool,
    pub reached: String,
}

fn names_of<'a>(data: &'a Data14, t: &Triangle) -> Vec<&'a Quantity> {
    t.statements
        .iter()
        .filter_map(|id| data.statement(id))
        .flat_map(|s| s.quantities.iter())
        .collect()
}

/// Statements whose text is word for word one of rounds 12 or 13.
///
/// # Errors
/// When the round 12 or 13 statements do not parse.
pub fn copied(data: &Data14) -> Result<Vec<String>, Chain14Error> {
    let r12: Vec<Statement> = serde_json::from_str(ROUND12_JSON)?;
    let r13: Vec<Statement> = serde_json::from_str(crate::chain13::STATEMENTS_JSON)?;
    let old: BTreeSet<&str> = r12
        .iter()
        .chain(r13.iter())
        .map(|s| s.statement.trim())
        .collect();
    Ok(data
        .statements
        .iter()
        .filter(|s| !data.withdrawn(&s.id) && old.contains(s.statement.trim()))
        .map(|s| s.id.clone())
        .collect())
}

/// THE STATEMENTS requirements, each with the number reached.
///
/// # Errors
/// When the round 12 or 13 statements do not parse.
pub fn requirements(data: &Data14, model: &Model) -> Result<Vec<Requirement>, Chain14Error> {
    let live = data.live();
    let triangles = data.triangles();
    let defs: Vec<&&Triangle> = triangles
        .iter()
        .filter(|t| t.statements.iter().all(|id| data.definition(id)))
        .collect();
    let laws: Vec<&&Triangle> = triangles
        .iter()
        .filter(|t| t.statements.iter().all(|id| !data.definition(id)))
        .filter(|t| {
            t.statements
                .iter()
                .filter_map(|id| data.statement(id))
                .any(any_ms)
        })
        .collect();
    let fma = defs
        .iter()
        .filter(|t| {
            let q = names_of(data, t);
            ["force", "mass", "acceleration"]
                .iter()
                .all(|w| q.iter().any(|q| q.name.contains(w)))
        })
        .count();
    let motion = defs
        .iter()
        .filter(|t| {
            names_of(data, t)
                .iter()
                .any(|q| q.name.contains("kinetic energy") || q.sense.contains("energy of motion"))
        })
        .count();
    let gravitation = laws
        .iter()
        .filter(|t| {
            let q = names_of(data, t);
            t.relation.to_lowercase().contains("gravitation")
                && q.iter().any(|q| q.class == Class::Mass)
                && q.iter().any(|q| q.class == Class::Separation)
                && q.iter().any(|q| q.name.contains("force"))
        })
        .count();
    let two_ms = laws
        .iter()
        .filter(|t| {
            t.statements
                .iter()
                .filter_map(|id| data.statement(id))
                .any(both_ms)
        })
        .count();
    let across: Vec<&ChainLink> = data
        .chains()
        .into_iter()
        .filter(|l| match (data.triangle_of(&l.a), data.triangle_of(&l.b)) {
            (Some(x), Some(y)) => x != y,
            _ => l.a != l.b,
        })
        .collect();
    let turned = across
        .iter()
        .filter(|l| {
            model.sort(&l.a) == Some(Answer::Turns) && model.sort(&l.b) == Some(Answer::Turns)
        })
        .count();
    let energy_n = live.iter().filter(|s| energy(s)).count();
    let rest = live.iter().filter(|s| rest_energy(s)).count();
    let copies = copied(data)?;
    let r = |what, met, reached: String| Requirement { what, met, reached };
    Ok(vec![
        r(
            "30 to 36 statements",
            (30..=36).contains(&live.len()),
            format!("{} statements", live.len()),
        ),
        r(
            "at least 4 triangles from definitions",
            defs.len() >= 4,
            format!("{}", defs.len()),
        ),
        r(
            "  one is force, mass, acceleration",
            fma >= 1,
            format!("{fma}"),
        ),
        r(
            "  one has energy of motion in it",
            motion >= 1,
            format!("{motion}"),
        ),
        r(
            "at least 4 triangles from laws of nature with a mass or a separation in them",
            laws.len() >= 4,
            format!("{}", laws.len()),
        ),
        r(
            "  one is Newtonian gravitation with the force, one mass and the separation",
            gravitation >= 1,
            format!("{gravitation}"),
        ),
        r(
            "  at least 2 hold two quantities that are a mass or a separation",
            two_ms >= 2,
            format!("{two_ms}"),
        ),
        r(
            "at least 6 chains across different relations",
            across.len() >= 6,
            format!("{}", across.len()),
        ),
        r(
            "  in at least 3 of them, both premises are sorted TURNS by Law 3",
            turned >= 3,
            format!("{turned}"),
        ),
        r(
            "at least 4 statements with energy in them",
            energy_n >= 4,
            format!("{energy_n}"),
        ),
        r(
            "  one is rest energy and mass",
            rest >= 1,
            format!("{rest}"),
        ),
        r(
            "no statement taken word for word from rounds 12 or 13",
            copies.is_empty(),
            if copies.is_empty() {
                "0 taken".to_string()
            } else {
                format!("{} taken: {}", copies.len(), copies.join(", "))
            },
        ),
    ])
}

// ---- Answer files ----

/// Read one answer file if it is a round 14 file: non-empty, every id starting `c14-`. Any other
/// file, or one that does not read or parse, is `Ok(None)` and goes to round 13 as before.
///
/// # Errors
/// When a round 14 file names a statement that is not one of the statements.
pub fn round14_answers(path: &Path, data: &Data14) -> Result<Option<AnswerFile>, Chain14Error> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(None);
    };
    let Ok(file) = serde_json::from_str::<AnswerFile>(&text) else {
        return Ok(None);
    };
    if file.is_empty() || !file.keys().all(|k| k.starts_with(ID_PREFIX)) {
        return Ok(None);
    }
    if let Some(id) = file
        .keys()
        .find(|k| data.statement(k).is_none() || data.withdrawn(k))
    {
        return Err(invalid(format!(
            "answer file {} names unknown statement {id:?}",
            path.display()
        )));
    }
    Ok(Some(file))
}

// ---- The report ----

type Marking = BTreeMap<String, Answer>;

/// The five plain patterns over `over`.
#[must_use]
pub fn patterns(data: &Data14, model: &Model, over: &[&str]) -> Vec<(&'static str, Marking)> {
    let make = |f: &dyn Fn(&str) -> Option<Answer>| -> Marking {
        over.iter()
            .filter_map(|k| f(k).map(|a| ((*k).to_string(), a)))
            .collect()
    };
    let by_kind = |id: &str| {
        data.statement(id).map(|s| match s.kind {
            Kind::Direct => Answer::Keeps,
            Kind::Inverse => Answer::Turns,
        })
    };
    let rules = model.rules();
    let sorts = model.sorts();
    vec![
        ("keeps for everything", make(&|_| Some(Answer::Keeps))),
        ("turns for everything", make(&|_| Some(Answer::Turns))),
        ("direct keeps and inverse turns", make(&by_kind)),
        (
            "the rule read on each statement alone",
            make(&|id| rules.get(id).copied()),
        ),
        ("the model's own sort", make(&|id| sorts.get(id).copied())),
    ]
}

fn list(ids: &[&str]) -> String {
    if ids.is_empty() {
        "none".to_string()
    } else {
        ids.join(", ")
    }
}

fn pow2(k: usize) -> u128 {
    1u128 << k
}

/// The whole round 14 report: the set, or one section per answer file.
#[must_use]
pub fn report(data: &Data14, centre: &Centre, files: &[(String, AnswerFile)]) -> String {
    let model = Model::build(data, centre);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "\n== Round 14: the model sorts relationships (law14.txt) =="
    );
    if files.is_empty() {
        no_answers(&mut out, data, &model);
    }
    for (label, file) in files {
        with_file(&mut out, data, &model, label, file);
    }
    out
}

fn no_answers(out: &mut String, data: &Data14, model: &Model) {
    let live = data.live();
    let withdrawn: Vec<&str> = data.blind.withdrawn.iter().map(|w| w.id.as_str()).collect();
    let _ = writeln!(
        out,
        "No round 14 answer file was given (--answers). What follows needs no answers."
    );
    let _ = writeln!(
        out,
        "Statements: {}; withdrawn: {} ({})",
        live.len(),
        withdrawn.len(),
        list(&withdrawn)
    );
    let triangles = data.triangles();
    let _ = writeln!(out, "Triangles: {}", triangles.len());
    for t in &triangles {
        let _ = writeln!(out, "  {}: {}", t.statements.join(", "), t.relation);
    }
    let chains = data.chains();
    let _ = writeln!(out, "Chains: {}", chains.len());
    for l in &chains {
        let _ = writeln!(out, "  {}", l.label());
    }

    let _ = writeln!(
        out,
        "\nThe model's sort (Law 3, with the clause that gave it) and the rule read on the \
         statement alone, recorded before any reader runs:"
    );
    for s in &model.sorted {
        let b = data.statement(&s.id).expect("live statements resolve");
        let qs: Vec<String> = b
            .quantities
            .iter()
            .map(|q| format!("{} ({})", q.name, q.class.word()))
            .collect();
        let call = if data.named.contains(&s.id) {
            "definition (named in print)"
        } else if b.relation_kind == RelationKind::Definition {
            "definition (marker)"
        } else {
            "law of nature (marker)"
        };
        let sort = if s.centre_listed {
            "no sort claimed (listed as centre)".to_string()
        } else if s.sort.is_none() {
            "no sort claimed (model conflict)".to_string()
        } else {
            model.sort_text(&s.id)
        };
        let pull = if s.sort.is_some_and(|a| a != s.rule) {
            "; PULL"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  {}: {}; {}; model {}; rule alone {}{pull}",
            s.id,
            qs.join(", "),
            call,
            sort,
            upper(s.rule)
        );
    }

    let both_turns: Vec<&str> = chains
        .iter()
        .filter(|l| {
            model.sort(&l.a) == Some(Answer::Turns) && model.sort(&l.b) == Some(Answer::Turns)
        })
        .map(|l| l.c.as_str())
        .collect();
    let _ = writeln!(
        out,
        "\nChains whose two premises the model sorts TURNS: {} (conclusions {})",
        both_turns.len(),
        list(&both_turns)
    );

    let energy_s: Vec<&Sorted> = model
        .sorted
        .iter()
        .filter(|s| data.statement(&s.id).is_some_and(energy))
        .collect();
    let _ = writeln!(out, "Energy statements: {}", energy_s.len());
    for s in &energy_s {
        let col = match &s.centre {
            Some((a, from)) => format!("{} ({from})", upper(*a)),
            None => "no sort from the centre model".to_string(),
        };
        let _ = writeln!(
            out,
            "  {}: (i) to (vi) give {}; centre model: {col}",
            s.id,
            if s.clauses.is_empty() {
                "nothing".to_string()
            } else {
                s.clauses
                    .iter()
                    .map(|(c, a)| format!("{} {}", c.word(), upper(*a)))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        );
    }
    let listed: Vec<&str> = model
        .sorted
        .iter()
        .filter(|s| s.centre_listed)
        .map(|s| s.id.as_str())
        .collect();
    if listed.is_empty() {
        let _ = writeln!(
            out,
            "Listed as \"centre\": none. For no energy statement other than rest energy and mass \
             does the centre model give a sort that differs from (i) to (v)."
        );
    } else {
        let _ = writeln!(
            out,
            "Listed as \"centre\" (both sorts printed above, no sort claimed): {}",
            listed.join(", ")
        );
    }
    let no_sort: Vec<&str> = energy_s
        .iter()
        .filter(|s| s.centre.is_none())
        .map(|s| s.id.as_str())
        .collect();
    let _ = writeln!(
        out,
        "Energy statements for which the centre model gives no sort: {}. These are sorted by (i) \
         to (v) alone in this round.",
        list(&no_sort)
    );

    let pulls = model.pulls();
    let _ = writeln!(out, "\nPull statements: {} ({})", pulls.len(), list(&pulls));
    let conflicts = model.conflicts(data);
    let _ = writeln!(out, "Model conflicts: {}", conflicts.len());
    for c in &conflicts {
        let _ = writeln!(out, "  {c}");
    }

    let _ = writeln!(out, "\nTHE STATEMENTS requirements:");
    match requirements(data, model) {
        Ok(reqs) => {
            for r in &reqs {
                let _ = writeln!(
                    out,
                    "  {}: {} (reached: {})",
                    r.what,
                    if r.met { "met" } else { "not met" },
                    r.reached
                );
            }
        }
        Err(e) => {
            let _ = writeln!(out, "  cannot be counted: {e}");
        }
    }

    let ids: Vec<&str> = live.iter().map(|s| s.id.as_str()).collect();
    let sorts = model.sorts();
    let _ = writeln!(
        out,
        "\nThe five plain patterns through the three laws (over the {} statements):",
        ids.len()
    );
    for (name, p) in patterns(data, model, &ids) {
        let (th, tn) = turned_chains(data, &p);
        let _ = writeln!(
            out,
            "  {name}: Law 1 {} of {} chains hold ({th} of {tn} with both premises turned); \
             Law 2 {} of {} triangles; Law 3 {} of {} statements match the model's sort, {} of {} \
             pull statements",
            chains_hold(data, &p),
            chains.len(),
            triangles_pass(data, &p),
            triangles.len(),
            matches(&ids, &sorts, &p),
            ids.len(),
            matches(&pulls, &sorts, &p),
            pulls.len()
        );
    }
}

/// One file's own answers, its shuffles and the five patterns.
struct Run<'a> {
    own: Marking,
    shuffles: Vec<Marking>,
    patterns: Vec<(&'static str, Marking)>,
    label: &'a str,
}

impl Run<'_> {
    /// A count beside the shuffles, the patterns and where the real count places.
    fn count(&self, out: &mut String, name: &str, f: &dyn Fn(&Marking) -> usize) {
        let real = f(&self.own);
        let s: Vec<usize> = self.shuffles.iter().map(f).collect();
        let _ = writeln!(out, "  {}", beside(name, real, &s));
        let parts: Vec<String> = self
            .patterns
            .iter()
            .map(|(n, p)| format!("{n}: {}", f(p)))
            .collect();
        let _ = writeln!(out, "    fixed patterns: {}", parts.join("; "));
        let (above, below, equal) = place(real, &s);
        let _ = writeln!(
            out,
            "    Real above the shuffle's in {above} of {SHUFFLES}, below in {below}, equal in \
             {equal}."
        );
    }
}

fn with_file(out: &mut String, data: &Data14, model: &Model, label: &str, file: &AnswerFile) {
    let own = file_answers(file);
    let live = data.live();
    let left: Vec<String> = live
        .iter()
        .filter_map(|s| match file.get(&s.id) {
            Some(Reply::None) => Some(format!("{} (none)", s.id)),
            None => Some(format!("{} (missing)", s.id)),
            Some(_) => None,
        })
        .collect();
    let answered: Vec<&str> = own.keys().map(String::as_str).collect();
    let run = Run {
        shuffles: shuffled_answers(&own, SEED, SHUFFLES),
        patterns: patterns(data, model, &answered),
        own: own.clone(),
        label,
    };
    let n = own.len();
    let ids: Vec<&str> = live.iter().map(|s| s.id.as_str()).collect();
    let pulls = model.pulls();
    let sorts = model.sorts();
    let chains = data.chains();
    let triangles = data.triangles();

    let _ = writeln!(out, "\n=== Round 14 answer file {} ===", run.label);
    let _ = writeln!(
        out,
        "{n} keeps or turns; left out {}: {}",
        left.len(),
        if left.is_empty() {
            "none".to_string()
        } else {
            left.join(", ")
        }
    );
    let _ = writeln!(
        out,
        "Control: {SHUFFLES} shuffles of this file's keeps and turns among its {n} answered \
         statements, seed {SEED}. Fixed patterns over the same statements: keeps for everything; \
         turns for everything; direct keeps and inverse turns; the rule read on each statement \
         alone; the model's own sort."
    );
    let _ = writeln!(
        out,
        "Exact shares are counted, not sampled: of the 2^{n} keeps-or-turns markings of the {n} \
         answered statements, the number that pass is 2^(n - rank), where rank is the rank over \
         GF(2) of the equations the law sets (one per chain or triangle with all three answered)."
    );
    let vars: Vec<String> = own.keys().cloned().collect();
    let var_set: BTreeSet<&str> = answered.iter().copied().collect();
    let empty = BTreeMap::new();
    let chain_eqs = equations(chain_groups(data).into_iter(), &var_set);
    let tri_eqs = equations(triangle_groups(data).into_iter(), &var_set);
    let all_eqs: Vec<Equation> = chain_eqs.iter().chain(tri_eqs.iter()).cloned().collect();

    let _ = writeln!(out, "\nLaw 1, chains ({} chains)", chains.len());
    run.count(
        out,
        &format!("chains that hold, of {}", chains.len()),
        &|m| chains_hold(data, m),
    );
    let (th, tn) = turned_chains(data, &own);
    let _ = writeln!(
        out,
        "  chains whose two premises this file turned: {tn}; of those, hold: {th}"
    );
    run.count(
        out,
        "chains with both premises turned that hold (each marking's own such chains)",
        &|m| turned_chains(data, m).0,
    );
    let _ = writeln!(
        out,
        "    such chains in the fixed patterns: {}",
        run.patterns
            .iter()
            .map(|(name, p)| format!("{name}: {}", turned_chains(data, p).1))
            .collect::<Vec<_>>()
            .join("; ")
    );
    let _ = writeln!(
        out,
        "  Exact share: {} make every chain hold.",
        share(affine_fits(&vars, &chain_eqs, &empty), n)
    );

    let _ = writeln!(out, "  Parity against sticky on the chains:");
    run.count(
        out,
        &format!("chains that hold under sticky, of {}", chains.len()),
        &|m| chains_hold_under(Law::Sticky, data, m),
    );
    let chain_vars: Vec<&str> = answered
        .iter()
        .copied()
        .filter(|id| {
            chains.iter().any(|l| {
                [&l.a, &l.b, &l.c]
                    .iter()
                    .all(|x| var_set.contains(x.as_str()))
                    && [&l.a, &l.b, &l.c].iter().any(|x| x == id)
            })
        })
        .collect();
    if chain_vars.len() > ENUMERATION_LIMIT {
        let _ = writeln!(
            out,
            "    Exact share under sticky: not counted ({} statements in fully answered chains, \
             more than the {ENUMERATION_LIMIT} enumeration takes).",
            chain_vars.len()
        );
    } else {
        let fits = sticky_fits(data, &chain_vars);
        let _ = writeln!(
            out,
            "    Exact share under sticky, by enumeration: {} of {} markings make every chain hold.",
            fits * pow2(n - chain_vars.len()),
            pow2(n)
        );
    }
    let mut differ = 0;
    for l in &chains {
        if let (Some(a), Some(b)) = (got(&own, &l.a), got(&own, &l.b)) {
            let (p, s) = (Law::Parity.combine(a, b), Law::Sticky.combine(a, b));
            if p != s {
                differ += 1;
                let _ = writeln!(
                    out,
                    "    {}: parity gives {}, sticky gives {}; answered {}",
                    l.label(),
                    p.word(),
                    s.word(),
                    got(&own, &l.c).map_or("nothing", Answer::word)
                );
            }
        }
    }
    if differ == 0 {
        let _ = writeln!(out, "    No chain where the two laws differ on this file.");
    }

    let _ = writeln!(out, "\nLaw 2, triangles ({} triangles)", triangles.len());
    run.count(
        out,
        &format!("triangles with none or two turned, of {}", triangles.len()),
        &|m| triangles_pass(data, m),
    );
    let _ = writeln!(
        out,
        "  Exact share: {} pass every triangle.",
        share(affine_fits(&vars, &tri_eqs, &empty), n)
    );
    let _ = writeln!(
        out,
        "\nLaws 1 and 2 together: exact share {} make every chain hold and pass every triangle.",
        share(affine_fits(&vars, &all_eqs, &empty), n)
    );

    let sorted_answered = answered
        .iter()
        .filter(|id| sorts.contains_key(**id))
        .count();
    let pull_answered = answered.iter().filter(|id| pulls.contains(id)).count();
    let _ = writeln!(
        out,
        "\nLaw 3, the printed rule ({} statements, {} with a model sort; {} pull statements)",
        ids.len(),
        sorts.len(),
        pulls.len()
    );
    run.count(
        out,
        &format!(
            "answers that match the model's sort, of {} statements",
            ids.len()
        ),
        &|m| matches(&ids, &sorts, m),
    );
    let _ = writeln!(
        out,
        "  Exact share: {} match the model's sort on every answered statement it sorts.",
        share(
            Some(u32::try_from(n - sorted_answered).unwrap_or(u32::MAX)),
            n
        )
    );
    run.count(
        out,
        &format!(
            "answers that match the model's sort, of the {} pull statements",
            pulls.len()
        ),
        &|m| matches(&pulls, &sorts, m),
    );
    let _ = writeln!(
        out,
        "  Exact share: {} match the model's sort on every answered pull statement.",
        share(
            Some(u32::try_from(n - pull_answered).unwrap_or(u32::MAX)),
            n
        )
    );

    let _ = writeln!(
        out,
        "\nOne side for each quantity ({ONE_SIDE_LABEL}), quantity names as given"
    );
    let free = edges(data, &own);
    let refs: Vec<&Edge> = free.iter().collect();
    let _ = writeln!(out, "  {}", shape_line(&refs));
    let _ = writeln!(
        out,
        "  Of all markings of the {} answered statements, {} allow one side for each quantity.",
        free.len(),
        share(sign_fits(&free, &[]), free.len())
    );
    if signs(&refs).is_some() {
        let _ = writeln!(
            out,
            "  {label}: the answers fit one side for each quantity."
        );
    } else {
        let _ = writeln!(
            out,
            "  {label}: the answers do not fit one side for each quantity."
        );
    }
    run.count(out, "independent loops with an odd number of turns", &|m| {
        odd_loops(&edges(data, m).iter().collect::<Vec<_>>())
    });
    let terms: BTreeSet<&str> = refs
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    if terms.len() > SIGN_SEARCH_LIMIT {
        let _ = writeln!(
            out,
            "  Fewest answers to change: not counted ({} quantities, more than the \
             {SIGN_SEARCH_LIMIT} the exhaustive search takes).",
            terms.len()
        );
    } else {
        let (k, _) = crate::chain13::fewest_left_out(&refs);
        let _ = writeln!(out, "  Fewest answers to change: {k}.");
    }
}

/// Of all markings of `vars`, how many make every chain whose three statements are all in `vars`
/// hold under sticky.
#[must_use]
pub fn sticky_fits(data: &Data14, vars: &[&str]) -> u128 {
    let chains: Vec<&ChainLink> = data
        .chains()
        .into_iter()
        .filter(|l| {
            [&l.a, &l.b, &l.c]
                .iter()
                .all(|x| vars.contains(&x.as_str()))
        })
        .collect();
    let mut n = 0u128;
    for mask in 0u64..(1u64 << vars.len()) {
        let m: Marking = vars
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let a = if mask & (1 << i) == 0 {
                    Answer::Keeps
                } else {
                    Answer::Turns
                };
                ((*v).to_string(), a)
            })
            .collect();
        if chains
            .iter()
            .all(|l| Law::Sticky.combine(m[&l.a], m[&l.b]) == m[&l.c])
        {
            n += 1;
        }
    }
    n
}
