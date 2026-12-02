//! # The mirror as a functor, across the three parts
//!
//! Terms are objects, each in one of three places (the physical side, the nonphysical side, the
//! centre). Relationships are arrows with a kind: direct, inverse, or identity or definition.
//! Kinds compose by sign (a category graded by the two-element group). The mirror is a functor
//! from the physical side to the nonphysical side that leaves the centre fixed: keeps carries an
//! arrow with its kind, turns carries it with the opposite kind.
//!
//! The checks here are the functor laws, as counts from printed answers only, each beside the
//! shuffle control: identities and definitions keep (b), one sign for each term (c), and
//! composition under two declared laws (d). They were declared after the first run of
//! [`crate::chain`] (`docs/chain-check-plan.md`, addendum). Nothing here changes an answer or
//! decides a fork.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use serde::Deserialize;

use crate::chain::{
    beside, shuffled_answers, sort_extra, Answer, ChainData, Link, Place, SEED, SHUFFLES,
};
use crate::{Canon, Mirror};

/// The blind kinds file, committed before use.
pub const BLIND_KINDS_JSON: &str = include_str!("../data/chain/blind-kinds.json");
/// The centre objects Book 1 prints.
pub const CENTRE_JSON: &str = include_str!("../data/chain/centre.json");

/// The most relationships the sign test searches exhaustively for the smallest set to leave out.
pub const SIGN_SEARCH_LIMIT: usize = 20;

/// The kind of an arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// More of one gives more of the other.
    Direct,
    /// More of one gives less of the other.
    Inverse,
    /// Two names for one thing, or one term defined from others.
    Identity,
}

impl Kind {
    /// Kinds compose by sign; an identity changes nothing.
    #[must_use]
    pub fn compose(self, other: Kind) -> Kind {
        match (self, other) {
            (Kind::Identity, k) | (k, Kind::Identity) => k,
            (a, b) if a == b => Kind::Direct,
            _ => Kind::Inverse,
        }
    }

    /// What the mirror carries an arrow of this kind to, under a printed answer. A functor
    /// carries an isomorphism to an isomorphism, so an identity has nothing to turn.
    #[must_use]
    pub fn reflect(self, answer: Answer) -> Kind {
        match (self, answer) {
            (Kind::Identity, _) => Kind::Identity,
            (k, Answer::Keeps) => k,
            (Kind::Direct, Answer::Turns) => Kind::Inverse,
            (Kind::Inverse, Answer::Turns) => Kind::Direct,
        }
    }

    /// A printed answer the functor cannot carry out: turns, where turning changes nothing.
    #[must_use]
    pub fn cannot_carry(self, answer: Answer) -> bool {
        answer == Answer::Turns && self.reflect(Answer::Turns) == self.reflect(Answer::Keeps)
    }
}

/// One row as the blind kinds sub-agent read it.
#[derive(Clone, Debug, Deserialize)]
pub struct KindRow {
    pub id: String,
    pub relationship: bool,
    pub identity_or_definition: bool,
    pub identity_reference: Option<String>,
    /// `two`, `more`, or absent for a non-relationship.
    pub arity: Option<String>,
    pub quantities: Vec<String>,
    /// `direct` or `inverse` for a two-quantity row, else absent.
    pub kind: Option<String>,
    pub kind_note: Option<String>,
    pub reference: Option<String>,
}

impl KindRow {
    /// The arrow's kind, from the blind fields only.
    #[must_use]
    pub fn arrow_kind(&self) -> Option<Kind> {
        if !self.relationship {
            return None;
        }
        if self.identity_or_definition {
            return Some(Kind::Identity);
        }
        match self.kind.as_deref() {
            Some("direct") => Some(Kind::Direct),
            Some("inverse") => Some(Kind::Inverse),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct BlindKinds {
    pub note: String,
    pub rows: Vec<KindRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Quote {
    #[serde(rename = "where")]
    pub page: String,
    pub quote: String,
}

/// A centre object with one foot on each side.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CentreObject {
    pub object: String,
    pub nonphysical: String,
    pub physical: String,
    pub quotes: Vec<Quote>,
}

impl CentreObject {
    /// The mirror exchanges the two feet and leaves the centre object where it is.
    #[must_use]
    pub fn mirror(&self) -> CentreObject {
        CentreObject {
            object: self.object.clone(),
            nonphysical: self.physical.clone(),
            physical: self.nonphysical.clone(),
            quotes: self.quotes.clone(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Centre {
    pub note: String,
    pub objects: Vec<CentreObject>,
}

/// The embedded blind kinds and centre data.
///
/// # Errors
/// When either file does not parse.
pub fn embedded() -> Result<(BlindKinds, Centre), serde_json::Error> {
    Ok((
        serde_json::from_str(BLIND_KINDS_JSON)?,
        serde_json::from_str(CENTRE_JSON)?,
    ))
}

// ---- b. Identities and definitions ----

/// The identity check's counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdentityCounts {
    /// Rows marked identity or definition that have a printed answer.
    pub marked: Vec<String>,
    pub marked_keeps: usize,
    /// Marked rows whose printed answer the functor cannot carry out.
    pub forks: Vec<String>,
    /// Rows not so marked that have a printed answer.
    pub unmarked: Vec<String>,
    pub unmarked_keeps: usize,
}

#[must_use]
pub fn identities(kinds: &BlindKinds, answers: &BTreeMap<String, Answer>) -> IdentityCounts {
    let mut n = IdentityCounts::default();
    for row in &kinds.rows {
        let Some(answer) = answers.get(&row.id).copied() else {
            continue;
        };
        if row.arrow_kind() == Some(Kind::Identity) {
            n.marked.push(row.id.clone());
            if answer == Answer::Keeps {
                n.marked_keeps += 1;
            }
            if Kind::Identity.cannot_carry(answer) {
                n.forks.push(row.id.clone());
            }
        } else {
            n.unmarked.push(row.id.clone());
            if answer == Answer::Keeps {
                n.unmarked_keeps += 1;
            }
        }
    }
    n
}

// ---- c. One sign for each term ----

/// A relationship joining exactly two terms, more or less, with a printed answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub row: String,
    pub u: String,
    pub v: String,
    pub answer: Answer,
}

/// The relationships the sign test uses, and every other row with why it is not used.
#[must_use]
pub fn sign_edges(
    kinds: &BlindKinds,
    answers: &BTreeMap<String, Answer>,
) -> (Vec<Edge>, Vec<(String, String)>) {
    let mut used = Vec::new();
    let mut not_used = Vec::new();
    for row in &kinds.rows {
        let why = if !row.relationship {
            Some("not a relationship".to_string())
        } else if row.arity.as_deref() != Some("two") || row.quantities.len() != 2 {
            Some(format!(
                "joins {} quantities ({})",
                row.quantities.len(),
                row.quantities.join(", ")
            ))
        } else if !matches!(row.kind.as_deref(), Some("direct" | "inverse")) {
            Some("not more-or-less".to_string())
        } else if !answers.contains_key(&row.id) {
            Some("no printed answer".to_string())
        } else {
            None
        };
        match why {
            Some(w) => not_used.push((row.id.clone(), w)),
            None => used.push(Edge {
                row: row.id.clone(),
                u: row.quantities[0].to_lowercase(),
                v: row.quantities[1].to_lowercase(),
                answer: answers[&row.id],
            }),
        }
    }
    (used, not_used)
}

/// The connected pieces of the terms the edges join.
#[must_use]
pub fn pieces(edges: &[&Edge]) -> Vec<BTreeSet<String>> {
    let mut next: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in edges {
        next.entry(&e.u).or_default().push(&e.v);
        next.entry(&e.v).or_default().push(&e.u);
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for start in next.keys().copied().collect::<Vec<_>>() {
        if !seen.insert(start) {
            continue;
        }
        let mut piece = BTreeSet::from([start.to_string()]);
        let mut queue = VecDeque::from([start]);
        while let Some(t) = queue.pop_front() {
            for &n in &next[t] {
                if seen.insert(n) {
                    piece.insert(n.to_string());
                    queue.push_back(n);
                }
            }
        }
        out.push(piece);
    }
    out
}

/// Independent loops: relationships minus terms plus connected pieces.
#[must_use]
pub fn loops(edges: &[&Edge]) -> usize {
    let terms: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    (edges.len() + pieces(edges).len()).saturating_sub(terms.len())
}

/// A sign for every term (false is plus) so each edge turns exactly when its terms differ, with
/// the first term of each piece set to plus; `None` when no such signs exist.
#[must_use]
pub fn signs(edges: &[&Edge]) -> Option<BTreeMap<String, bool>> {
    let mut sign: BTreeMap<String, bool> = BTreeMap::new();
    for piece in pieces(edges) {
        let start = piece.iter().next()?.clone();
        sign.insert(start.clone(), false);
        let mut queue = VecDeque::from([start]);
        while let Some(t) = queue.pop_front() {
            for e in edges.iter().filter(|e| e.u == t || e.v == t) {
                let other = if e.u == t { &e.v } else { &e.u };
                let want = sign[&t] ^ e.answer.bit();
                match sign.get(other) {
                    Some(s) if *s != want => return None,
                    Some(_) => {}
                    None => {
                        sign.insert(other.clone(), want);
                        queue.push_back(other.clone());
                    }
                }
            }
        }
    }
    Some(sign)
}

/// The smallest set of edges (by index) whose removal lets signs exist, smallest size first and
/// then in index order; `None` when there are more edges than [`SIGN_SEARCH_LIMIT`].
#[must_use]
pub fn smallest_left_out(edges: &[&Edge]) -> Option<Vec<usize>> {
    let n = edges.len();
    if n > SIGN_SEARCH_LIMIT {
        return None;
    }
    let mut masks: Vec<u32> = (0..(1u32 << n)).collect();
    masks.sort_by_key(|m| (m.count_ones(), *m));
    for mask in masks {
        let kept: Vec<&Edge> = (0..n)
            .filter(|i| mask & (1 << i) == 0)
            .map(|i| edges[i])
            .collect();
        if signs(&kept).is_some() {
            return Some((0..n).filter(|i| mask & (1 << i) != 0).collect());
        }
    }
    None
}

// ---- d. Two composition laws ----

/// How two answers compose along a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Law {
    /// Two turns make a keep.
    Parity,
    /// A route through mass or separation turns, however many times: a turn absorbs.
    Sticky,
}

impl Law {
    #[must_use]
    pub fn combine(self, x: Answer, y: Answer) -> Answer {
        match self {
            Law::Parity => x.compose(y),
            Law::Sticky if x == Answer::Turns || y == Answer::Turns => Answer::Turns,
            Law::Sticky => Answer::Keeps,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Law::Parity => "parity",
            Law::Sticky => "sticky",
        }
    }
}

/// The answer a law predicts for a link's last row; `None` for a same link or a missing answer.
#[must_use]
pub fn predict(law: Law, link: &Link, answers: &BTreeMap<String, Answer>) -> Option<Answer> {
    match link {
        Link::Same { .. } => None,
        Link::Chain { a, b, .. } => Some(law.combine(*answers.get(a)?, *answers.get(b)?)),
        Link::Adds { a, extra, .. } => {
            let step = if sort_extra(extra).mass_or_distance() {
                Answer::Turns
            } else {
                Answer::Keeps
            };
            Some(law.combine(*answers.get(a)?, step))
        }
    }
}

fn last_row(link: &Link) -> &str {
    match link {
        Link::Same { b, .. } => b,
        Link::Chain { c, .. } | Link::Adds { c, .. } => c,
    }
}

/// Chain and adds links whose last row prints what the law predicts.
#[must_use]
pub fn holds_under(law: Law, links: &[&Link], answers: &BTreeMap<String, Answer>) -> usize {
    links
        .iter()
        .filter(|l| {
            let p = predict(law, l, answers);
            p.is_some() && p == answers.get(last_row(l)).copied()
        })
        .count()
}

/// The printed adds links, as links.
#[must_use]
pub fn printed_adds(chain: &ChainData) -> Vec<Link> {
    chain
        .printed
        .links
        .iter()
        .filter(|p| p.kind == "adds")
        .filter_map(|p| {
            Some(Link::Adds {
                a: p.a.clone(),
                c: p.c.clone()?,
                extra: p.extra.clone()?,
                why: String::new(),
                reference: format!("Book {}, {}", p.book, p.page),
            })
        })
        .collect()
}

// ---- The centre ----

/// Rows with a printed answer whose blind terms include a term placed at the centre.
#[must_use]
pub fn centre_rows(chain: &ChainData, answers: &BTreeMap<String, Answer>) -> Vec<String> {
    chain
        .blind
        .rows
        .iter()
        .filter(|r| answers.contains_key(&r.id))
        .filter(|r| {
            r.terms
                .iter()
                .any(|t| chain.place(t).ok() == Some(Place::Centre))
        })
        .map(|r| r.id.clone())
        .collect()
}

// ---- The report ----

fn column<F: Fn(&BTreeMap<String, Answer>) -> usize>(
    shuffles: &[BTreeMap<String, Answer>],
    f: F,
) -> Vec<usize> {
    shuffles.iter().map(f).collect()
}

fn answer_quote(canon: &Canon, id: &str) -> String {
    canon
        .rows
        .iter()
        .find(|r| r.id == id)
        .and_then(|r| match &r.mirror {
            Mirror::Printed {
                book,
                location,
                quote,
                ..
            } => Some(format!("Book {book}, {location}: \"{quote}\"")),
            Mirror::NotPrinted => None,
        })
        .unwrap_or_default()
}

/// The functor checks, as plain text. Every check is labelled as declared after the first run.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn report(chain: &ChainData, canon: &Canon, kinds: &BlindKinds, centre: &Centre) -> String {
    let mut out = String::new();
    let answers = &chain.answers;
    let shuffles = shuffled_answers(answers, SEED, SHUFFLES);
    let tag = "(declared after the first run)";
    let _ = writeln!(
        out,
        "\nThe mirror as a functor: checks b, c, d and the centre {tag}"
    );
    let _ = writeln!(
        out,
        "Every count is beside {SHUFFLES} shuffles of the printed answers (seed {SEED})."
    );

    // b
    let id = identities(kinds, answers);
    let _ = writeln!(out, "\nb. Identities and definitions keep {tag}");
    let _ = writeln!(
        out,
        "  rows the blind file marks identity or definition, with a printed answer: {} ({})",
        id.marked.len(),
        id.marked.join(", ")
    );
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "of those, printing keeps",
            id.marked_keeps,
            &column(&shuffles, |s| identities(kinds, s).marked_keeps)
        )
    );
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "of those, printing turns (forks)",
            id.forks.len(),
            &column(&shuffles, |s| identities(kinds, s).forks.len())
        )
    );
    for f in &id.forks {
        let _ = writeln!(
            out,
            "    fork {f}: {}; printed reason: none found",
            answer_quote(canon, f)
        );
    }
    let _ = writeln!(
        out,
        "  rows not so marked, with a printed answer: {} ({})",
        id.unmarked.len(),
        id.unmarked.join(", ")
    );
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "of those, printing keeps",
            id.unmarked_keeps,
            &column(&shuffles, |s| identities(kinds, s).unmarked_keeps)
        )
    );
    let in_file: BTreeSet<&str> = kinds.rows.iter().map(|r| r.id.as_str()).collect();
    let outside: Vec<&str> = answers
        .keys()
        .map(String::as_str)
        .filter(|k| !in_file.contains(k))
        .collect();
    let _ = writeln!(
        out,
        "  rows with a printed answer but no physics statement, not in this check: {}",
        if outside.is_empty() {
            "none".to_string()
        } else {
            outside.join(", ")
        }
    );

    // c
    let (edges, not_used) = sign_edges(kinds, answers);
    let refs: Vec<&Edge> = edges.iter().collect();
    let _ = writeln!(out, "\nc. One sign for each term {tag}");
    let _ = writeln!(
        out,
        "  relationships used (two quantities, more or less, printed answer): {}",
        edges.len()
    );
    for e in &edges {
        let _ = writeln!(
            out,
            "    {}: {} and {}, prints {}",
            e.row,
            e.u,
            e.v,
            e.answer.word()
        );
    }
    let _ = writeln!(out, "  not used in the sign test: {}", not_used.len());
    for (row, why) in &not_used {
        let _ = writeln!(out, "    {row}: {why}");
    }
    let terms: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.u.as_str(), e.v.as_str()])
        .collect();
    let n_loops = loops(&refs);
    let _ = writeln!(
        out,
        "  terms: {}; connected pieces: {}; independent loops: {n_loops}",
        terms.len(),
        pieces(&refs).len()
    );
    if n_loops == 0 {
        let _ = writeln!(
            out,
            "  With no loops, signs always exist: the test had nothing to test on these relationships."
        );
    }
    match signs(&refs) {
        Some(sign) => {
            let _ = writeln!(out, "  signs exist that fit every printed answer used");
            for piece in pieces(&refs) {
                let (plus, minus): (Vec<&String>, Vec<&String>) =
                    piece.iter().partition(|t| !sign[*t]);
                let show = |g: &[&String]| {
                    g.iter()
                        .map(|t| format!("{t} [{}]", sort_extra(t).word()))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let smaller = match plus.len().cmp(&minus.len()) {
                    std::cmp::Ordering::Less => "first",
                    std::cmp::Ordering::Greater => "second",
                    std::cmp::Ordering::Equal => "neither (equal size)",
                };
                let _ = writeln!(
                    out,
                    "    piece: one group {{{}}}, other group {{{}}}; smaller group: {smaller}",
                    show(&plus),
                    show(&minus)
                );
                let md_side = |g: &[&String]| g.iter().any(|t| sort_extra(t).mass_or_distance());
                let _ = writeln!(
                    out,
                    "      mass or distance terms in the first group: {}; in the second: {}",
                    if md_side(&plus) { "yes" } else { "no" },
                    if md_side(&minus) { "yes" } else { "no" }
                );
            }
            let _ = writeln!(
                out,
                "    signs are fixed only up to swapping a whole piece."
            );
        }
        None => {
            let _ = writeln!(out, "  no signs fit every printed answer used");
            match smallest_left_out(&refs) {
                Some(left) => {
                    for i in left {
                        let e = &edges[i];
                        let _ = writeln!(
                            out,
                            "    fork {}: {} and {}, prints {}; printed reason: none found",
                            e.row,
                            e.u,
                            e.v,
                            e.answer.word()
                        );
                    }
                }
                None => {
                    let _ = writeln!(
                        out,
                        "    could not be tested: more than {SIGN_SEARCH_LIMIT} relationships to search"
                    );
                }
            }
        }
    }
    let frustration = |s: &BTreeMap<String, Answer>| {
        let (e, _) = sign_edges(kinds, s);
        let r: Vec<&Edge> = e.iter().collect();
        smallest_left_out(&r).map_or(0, |v| v.len())
    };
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "smallest number of relationships to leave out",
            frustration(answers),
            &column(&shuffles, frustration)
        )
    );

    // d
    let links: Vec<&Link> = chain.blind.links.iter().collect();
    let counted: Vec<&Link> = links
        .iter()
        .copied()
        .filter(|l| chain.exclusions(l).is_empty() && !matches!(l, Link::Same { .. }))
        .collect();
    let printed = printed_adds(chain);
    let printed_refs: Vec<&Link> = printed.iter().collect();
    let _ = writeln!(out, "\nd. Two composition laws {tag}");
    let _ = writeln!(
        out,
        "  parity: two turns make a keep. sticky: a route through mass or separation turns, however many times."
    );
    for (set, name) in [
        (&counted, "counted blind chain and adds links"),
        (&printed_refs, "printed adds links (separate set)"),
    ] {
        let _ = writeln!(out, "  {name}: {}", set.len());
        for law in [Law::Parity, Law::Sticky] {
            let _ = writeln!(
                out,
                "    {}",
                beside(
                    &format!("hold under {}", law.word()),
                    holds_under(law, set, answers),
                    &column(&shuffles, |s| holds_under(law, set, s))
                )
            );
        }
        let differ: Vec<&&Link> = set
            .iter()
            .filter(|l| predict(Law::Parity, l, answers) != predict(Law::Sticky, l, answers))
            .collect();
        let _ = writeln!(
            out,
            "    links where the two laws predict differently: {}",
            differ.len()
        );
        for l in differ {
            let show = |a: Option<Answer>| a.map_or("no printed answer", Answer::word);
            let _ = writeln!(
                out,
                "      {}: parity predicts {}, sticky predicts {}, printed {}",
                l.label(),
                show(predict(Law::Parity, l, answers)),
                show(predict(Law::Sticky, l, answers)),
                show(answers.get(last_row(l)).copied())
            );
        }
    }

    // The centre
    let _ = writeln!(out, "\nThe centre {tag}");
    for o in &centre.objects {
        let m = o.mirror();
        let quotes: Vec<String> = o
            .quotes
            .iter()
            .map(|q| format!("{}: \"{}\"", q.page, q.quote))
            .collect();
        let _ = writeln!(
            out,
            "  {}: {} and {} into it; the mirror gives {} and {}, centre {}. {}",
            o.object,
            o.nonphysical,
            o.physical,
            m.nonphysical,
            m.physical,
            m.object,
            quotes.join("; ")
        );
    }
    let rows = centre_rows(chain, answers);
    let keeps = |s: &BTreeMap<String, Answer>| {
        centre_rows(chain, s)
            .iter()
            .filter(|r| s.get(*r) == Some(&Answer::Keeps))
            .count()
    };
    let _ = writeln!(
        out,
        "  rows with a printed answer and a term at the centre: {} ({})",
        rows.len(),
        rows.join(", ")
    );
    let _ = writeln!(
        out,
        "  {}",
        beside(
            "of those, printing keeps",
            keeps(answers),
            &column(&shuffles, keeps)
        )
    );
    let _ = writeln!(
        out,
        "  p. 117: \"there’s one energy, at the center, shared by both sides\". The p. 172 Physical column prints \"Physical energy (rest and kinetic)\"; that tension stays recorded and unresolved."
    );
    out
}
