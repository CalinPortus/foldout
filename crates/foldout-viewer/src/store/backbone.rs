//! Theorems of the proof, without the definitions: a list to sort and to filter.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use super::{Kind, OpenError, Store, binders_of, fields_of, optional_text, unsigned};
use crate::model::DeclId;
use crate::names;

/// Theorems to keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Part {
    #[default]
    All,
    /// "If A, then B", where A and B are statements known by their names.
    Links,
    /// They rest on no other theorem of the proof.
    Bricks,
}

/// Largest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    /// Steps that serve the theorem alone.
    Own,
    /// Steps that rest on it.
    Serves,
    /// Steps that it rests on.
    Rests,
}

#[derive(Clone, Copy, Debug)]
struct Theorem {
    id: DeclId,
    own: u64,
    serves: u64,
    rests: u64,
    links: bool,
    brick: bool,
    /// The author calls it a lemma, and it is not the main theorem.
    lemma: bool,
    /// The same for the names with the same last component.
    end: usize,
}

impl Theorem {
    fn count(&self, order: Order) -> u64 {
        match order {
            Order::Own => self.own,
            Order::Serves => self.serves,
            Order::Rests => self.rests,
        }
    }
}

/// Entry of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: DeclId,
    /// Another entry has the same last component.
    pub alike: bool,
}

/// A theorem that the definition of a structure requires is left out: it is read there, and nothing
/// is proved.
#[derive(Clone, Debug, Default)]
pub struct Backbone {
    theorems: Vec<Theorem>,
    /// The file holds the tree of a statement at least. Without any, no part of a statement is
    /// known: neither its hypotheses nor the conditions of a structure.
    pub has_trees: bool,
}

/// What the list leaves out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Limits {
    /// Least count, the one that sorts the list.
    pub least: u64,
    /// Most steps under a theorem: how much there is to read.
    pub most: Option<u64>,
    /// Without the lemmas.
    pub no_lemma: bool,
}

impl Backbone {
    /// On a connection of its own, for a background thread. Reads every row of `decl`.
    /// A file that cannot be read is an error, never an empty list.
    pub fn read(path: &Path) -> Result<Self, OpenError> {
        let store = Store::open(path)?;
        // Sets the namespace of the names on screen.
        store.meta();
        let backbone = store.backbone();
        store.take_fault().map_or(Ok(backbone), Err)
    }

    /// Without any, a choice about lemmas is of no use.
    pub fn has_lemmas(&self) -> bool {
        self.theorems.iter().any(|theorem| theorem.lemma)
    }

    pub fn list(&self, part: Part, order: Order, limits: Limits) -> Vec<Entry> {
        let Limits {
            least,
            most,
            no_lemma,
        } = limits;
        let kept = |theorem: &&Theorem| {
            let part = match part {
                Part::All => true,
                Part::Links => theorem.links,
                Part::Bricks => theorem.brick,
            };
            part && theorem.count(order) >= least
                && most.is_none_or(|most| theorem.rests <= most)
                && !(no_lemma && theorem.lemma)
        };
        let mut list: Vec<&Theorem> = self.theorems.iter().filter(kept).collect();
        list.sort_by_key(|t| {
            let counts = [t.count(order), t.own, t.serves].map(std::cmp::Reverse);
            (counts, t.id)
        });
        let mut ends: HashMap<usize, usize> = HashMap::new();
        for theorem in &list {
            *ends.entry(theorem.end).or_default() += 1;
        }
        let entry = |theorem: &&Theorem| Entry {
            id: theorem.id,
            alike: ends[&theorem.end] > 1,
        };
        list.iter().map(entry).collect()
    }
}

/// Row of `decl`, as read.
struct Read {
    theorem: Theorem,
    display: String,
    /// See [`may_link`].
    linking: Option<Vec<String>>,
}

impl Store {
    fn backbone(&self) -> Backbone {
        let mut has_trees = false;
        // Number of arguments of each.
        let mut structures: HashMap<String, usize> = HashMap::new();
        let mut constructors: Vec<(String, Value)> = Vec::new();
        let mut found: Vec<Read> = Vec::new();
        let mut ends: HashMap<String, usize> = HashMap::new();
        let sql = "SELECT d.id, d.display, d.kind, d.tag, m.dom_size, m.downstream_count,
                          m.upstream_count,
                          CASE WHEN d.kind IN ('theorem', 'ctor', 'inductive')
                               THEN d.statement_json END,
                          CASE WHEN d.kind = 'theorem' AND NOT d.is_root
                               AND instr(d.source, 'lemma') THEN d.source END
                   FROM decl d JOIN metric m ON m.decl_id = d.id";
        self.or_note(self.conn.prepare(sql).and_then(|mut s| {
            let mut rows = s.query([])?;
            while let Some(r) = rows.next()? {
                let display = optional_text(r, 1)?.unwrap_or_default();
                let kind = optional_text(r, 2)?.unwrap_or_default();
                let tag = optional_text(r, 3)?;
                let json = optional_text(r, 7)?;
                has_trees |= json.is_some();
                let tree = || -> Value {
                    let parsed = json.as_deref().map(serde_json::from_str);
                    parsed.and_then(Result::ok).unwrap_or_default()
                };
                let source = optional_text(r, 8)?;
                match Kind::new(&kind, tag.as_deref()).written(source.as_deref(), &display) {
                    Kind::Structure | Kind::Class => {
                        structures.insert(display, binders_of(&tree()).len());
                    }
                    Kind::Constructor => constructors.push((display, tree())),
                    // An instance may be a proved property.
                    word if kind == "theorem" => {
                        let next = ends.len();
                        let end = names::last_component(&display).to_owned();
                        found.push(Read {
                            theorem: Theorem {
                                id: r.get(0)?,
                                own: unsigned(r, 4)?,
                                serves: unsigned(r, 5)?,
                                rests: unsigned(r, 6)?,
                                links: false,
                                brick: false,
                                lemma: word == Kind::Lemma,
                                end: *ends.entry(end).or_insert(next),
                            },
                            linking: may_link(&tree()),
                            display,
                        });
                    }
                    _ => {}
                }
            }
            Ok(())
        }));
        let required = constructors.iter().filter_map(|(display, tree)| {
            let shared = structures.get(names::namespace(display))?;
            Some(fields_of(display, tree, *shared))
        });
        let required: HashSet<String> = required.flatten().collect();
        found.retain(|read| !required.contains(&read.display));
        let resting = self.resting_on(found.iter().map(|read| read.theorem.id).collect());
        let finish = |read: Read| Theorem {
            links: read
                .linking
                .is_some_and(|names| self.names_statements(read.theorem.id, &names)),
            brick: !resting.contains(&read.theorem.id),
            ..read.theorem
        };
        Backbone {
            theorems: found.into_iter().map(finish).collect(),
            has_trees,
        }
    }

    /// The first name and one of the others are declarations of the proof.
    fn names_statements(&self, id: DeclId, names: &[String]) -> bool {
        let mentions = self.mentions(id, true, None);
        let known = |name: &String| mentions.sole(name).is_some_and(|m| !m.external);
        names.split_first().is_some_and(|(conclusion, hypotheses)| {
            known(conclusion) && hypotheses.iter().any(known)
        })
    }

    /// Declarations that use one of `next`, directly or not. A type and its constructors use each
    /// other: no order of the graph is assumed.
    fn resting_on(&self, mut next: Vec<DeclId>) -> HashSet<DeclId> {
        let mut users: HashMap<DeclId, Vec<DeclId>> = HashMap::new();
        let sql = "SELECT p.src_id, p.dst_id FROM dep p JOIN metric m ON m.decl_id = p.dst_id";
        self.or_note(self.conn.prepare(sql).and_then(|mut s| {
            let mut rows = s.query([])?;
            while let Some(r) = rows.next()? {
                users.entry(r.get(1)?).or_default().push(r.get(0)?);
            }
            Ok(())
        }));
        let mut seen = HashSet::new();
        while let Some(id) = next.pop() {
            let users = users.get(&id).into_iter().flatten();
            next.extend(users.filter(|user| seen.insert(**user)));
        }
        seen
    }
}

/// Conclusion, then hypotheses, when the shape allows "if A, then B":
/// - hypotheses alone, without a variable;
/// - the conclusion is a name, one hypothesis at least too. The others may be spelled out.
fn may_link(tree: &Value) -> Option<Vec<String>> {
    let atom = |node: &Value| {
        let text = node.get("s")?.as_str()?;
        (node.get("t")? == "atom" && !text.contains(' ')).then(|| text.to_owned())
    };
    let conclusion = atom(tree.get("concl")?)?;
    let binders = tree.get("binders")?.as_array()?;
    if binders
        .iter()
        .any(|b| b.get("cls").is_none_or(|c| c != "prop"))
    {
        return None;
    }
    let hypotheses = binders.iter().filter_map(|b| atom(b.get("p")?));
    let names: Vec<String> = std::iter::once(conclusion).chain(hypotheses).collect();
    (names.len() > 1).then_some(names)
}
