//! Merges compiler-generated helpers into their owners. Reference: `docs/format.md`, "Folding".

use crate::jsonl::{Kind, RawDecl};
use crate::names;
use serde_json::value::RawValue;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Decl {
    /// Raw Lean name, private prefix included.
    pub name: String,
    pub display: String,
    pub kind: Kind,
    /// Empty when unknown.
    pub module: String,
    pub external: bool,
    pub line: Option<u32>,
    pub end_line: Option<u32>,
    pub tag: Option<String>,
    pub stmt: Option<String>,
    pub value: Option<String>,
    pub doc: Option<String>,
    pub hash: Option<String>,
    pub twin: Option<String>,
    pub tree: Option<Box<RawValue>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dep {
    pub src: usize,
    pub dst: usize,
    pub in_statement: bool,
}

#[derive(Debug, Default)]
pub struct Folded {
    pub decls: Vec<Decl>,
    /// Sorted by source, then target. No duplicate, no self reference.
    pub deps: Vec<Dep>,
    /// Lines merged into another declaration.
    pub merged: usize,
    /// Declarations known only through their helpers.
    pub orphans: usize,
    /// References to names absent from the file. Dropped.
    pub missing_refs: usize,
    /// User of a shared helper, declaration that gave it its name. Not a dependency.
    pub lent: Vec<(usize, usize)>,
}

impl Folded {
    pub fn index(&self) -> HashMap<&str, usize> {
        self.decls
            .iter()
            .enumerate()
            .map(|(i, d)| (d.name.as_str(), i))
            .collect()
    }

    /// Leaves out the declarations that serve the roots by a shared helper alone, and what only
    /// they use. The roots stay. Returns how many are left out.
    ///
    /// The extractor writes the owner of each helper it meets. What the file holds for another
    /// reason stays, used or not.
    pub fn drop_lenders(&mut self, roots: &mut [usize]) -> usize {
        let mut uses: Vec<Vec<usize>> = vec![Vec::new(); self.decls.len()];
        self.deps.iter().for_each(|d| uses[d.src].push(d.dst));
        let mut kept = vec![false; self.decls.len()];
        reach(&uses, roots.to_vec(), &mut kept);
        for &(user, owner) in &self.lent {
            uses[user].push(owner);
        }
        let mut before = vec![false; self.decls.len()];
        reach(&uses, roots.to_vec(), &mut before);
        // Used by a declaration that no root needs: not left out either.
        let others = (0..kept.len()).filter(|&i| !before[i]).collect();
        reach(&uses, others, &mut kept);

        let mut next = 0;
        let place: Vec<Option<usize>> = kept
            .iter()
            .map(|&kept| {
                kept.then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        let dropped = kept.len() - next;
        if dropped == 0 {
            return 0;
        }
        let mut stays = kept.iter();
        self.decls.retain(|_| *stays.next().unwrap());
        self.deps = std::mem::take(&mut self.deps)
            .into_iter()
            .filter_map(|d| {
                Some(Dep {
                    src: place[d.src]?,
                    dst: place[d.dst]?,
                    ..d
                })
            })
            .collect();
        self.lent = std::mem::take(&mut self.lent)
            .into_iter()
            .filter_map(|(user, owner)| Some((place[user]?, place[owner]?)))
            .collect();
        for root in roots {
            *root = place[*root].expect("a root is kept");
        }
        dropped
    }
}

/// Marks all that `from` uses, directly or not, itself included.
fn reach(uses: &[Vec<usize>], mut from: Vec<usize>, seen: &mut [bool]) {
    while let Some(i) = from.pop() {
        if !std::mem::replace(&mut seen[i], true) {
            from.extend(&uses[i]);
        }
    }
}

/// Folds with the rule of `docs/format.md`.
///
/// `complete`: the file has a header. It then holds the line of every owner that exists: without
/// that line, `Lean.Grind` of `Lean.Grind._simp_1` is a prefix, not a declaration.
pub fn fold(raw: Vec<RawDecl>, complete: bool) -> Folded {
    let owner = |decl: &RawDecl, exists: &dyn Fn(&str) -> bool| {
        let owner = names::owner(&decl.name, decl.aux, exists);
        let missing = complete && !exists(owner);
        if missing { &decl.name } else { owner }.to_owned()
    };
    fold_with(raw, owner, |decl| names::is_shared(&decl.name, decl.aux))
}

/// Folds with other rules.
///
/// - `owner` receives a declaration and a test for known names. It returns the raw name of the
///   owner, which may be absent from the file.
/// - `shared`: this helper serves other declarations than its owner.
pub fn fold_with(
    raw: Vec<RawDecl>,
    owner: impl Fn(&RawDecl, &dyn Fn(&str) -> bool) -> String,
    shared: impl Fn(&RawDecl) -> bool,
) -> Folded {
    let by_name: HashMap<&str, usize> = raw
        .iter()
        .enumerate()
        .map(|(i, d)| (d.name.as_str(), i))
        .collect();
    let exists = |name: &str| by_name.contains_key(name);

    // Owner of each raw line, as an index in `decls`.
    let mut out = Folded::default();
    let mut slot_of_raw: Vec<Option<usize>> = vec![None; raw.len()];
    let mut slot_of_orphan: HashMap<String, usize> = HashMap::new();
    // Raw line that gives its fields to the declaration; `None` for an orphan.
    let mut origin: Vec<Option<usize>> = Vec::new();
    let mut slot_of_line: Vec<usize> = Vec::with_capacity(raw.len());

    for decl in &raw {
        let name = owner(decl, &exists);
        let slot = if let Some(&at) = by_name.get(name.as_str()) {
            *slot_of_raw[at].get_or_insert_with(|| {
                out.decls.push(own_line(&raw[at]));
                origin.push(Some(at));
                out.decls.len() - 1
            })
        } else {
            *slot_of_orphan.entry(name).or_insert_with_key(|name| {
                out.decls.push(orphan(name, decl));
                origin.push(None);
                out.orphans += 1;
                out.decls.len() - 1
            })
        };
        if origin[slot].is_none_or(|at| raw[at].name != decl.name) {
            out.merged += 1;
        }
        let owner = &mut out.decls[slot];
        if origin[slot].is_none()
            && owner.module.is_empty()
            && (!owner.external || decl.external && is_made_with(&owner.name, decl))
        {
            owner.module.clone_from(&decl.module);
        }
        slot_of_line.push(slot);
    }

    // A library helper has no references here. Without the line of its owner, a helper is all that
    // the file says of it.
    let shared: Vec<bool> = raw
        .iter()
        .zip(&slot_of_line)
        .enumerate()
        .map(|(line, (decl, &slot))| {
            !decl.external && origin[slot].is_some_and(|at| at != line) && shared(decl)
        })
        .collect();

    for (line, decl) in raw.iter().enumerate() {
        let src = slot_of_line[line];
        // External declarations are leaves, also when a helper generated in the project
        // was merged into them.
        if out.decls[src].external {
            continue;
        }
        let own = origin[src] == Some(line);
        // Helpers of other declarations that this line uses.
        let mut borrowed: Vec<usize> = Vec::new();
        let mut add = |names: &[String], in_statement: bool| {
            for name in names {
                match by_name.get(name.as_str()) {
                    None => out.missing_refs += 1,
                    Some(&target) => {
                        let dst = slot_of_line[target];
                        if dst != src && shared[target] {
                            out.lent.push((src, dst));
                            borrowed.push(target);
                        } else if dst != src {
                            out.deps.push(Dep {
                                src,
                                dst,
                                in_statement,
                            });
                        }
                    }
                }
            }
        };
        add(&decl.refs, false);
        if own {
            add(&decl.srefs, true);
        }
        // As if Lean had made them again, under the name of `src`.
        let mut at = 0;
        while let Some(&helper) = borrowed.get(at) {
            at += 1;
            for name in &raw[helper].refs {
                let Some(&target) = by_name.get(name.as_str()) else {
                    continue;
                };
                let dst = slot_of_line[target];
                if dst == src {
                    continue;
                }
                if !shared[target] {
                    out.deps.push(Dep {
                        src,
                        dst,
                        in_statement: false,
                    });
                } else if !borrowed.contains(&target) {
                    out.lent.push((src, dst));
                    borrowed.push(target);
                }
            }
        }
    }

    // `true` first, so that `dedup` keeps it.
    out.deps
        .sort_unstable_by_key(|d| (d.src, d.dst, !d.in_statement));
    out.deps.dedup_by_key(|d| (d.src, d.dst));
    out.lent.sort_unstable();
    out.lent.dedup();
    out
}

fn own_line(raw: &RawDecl) -> Decl {
    let known = |line: u32| (line > 0).then_some(line);
    Decl {
        display: names::display(&raw.name).to_owned(),
        name: raw.name.clone(),
        kind: raw.kind,
        module: raw.module.clone(),
        external: raw.external,
        line: known(raw.line),
        end_line: known(raw.end_line),
        tag: raw.tag.clone(),
        stmt: raw.stmt.clone(),
        value: raw.value.clone(),
        doc: raw.doc.clone(),
        hash: raw.hash.clone(),
        twin: raw.twin.clone(),
        tree: raw.tree.clone(),
    }
}

/// What the name of `helper` adds to the name of its owner.
fn suffix<'a>(owner: &str, helper: &'a RawDecl) -> &'a str {
    helper.name.get(owner.len() + 1..).unwrap_or_default()
}

/// The helper is in the module of its owner. `_simp_1`, `eq_1`, `congr_simp` or `match_1.splitter`
/// can be made later, in a module that uses the owner: `attribute [push] not_or` in
/// `Mathlib.Tactic.Push`.
fn is_made_with(owner: &str, helper: &RawDecl) -> bool {
    let suffix = suffix(owner, helper);
    suffix == "_autoParam"
        || !suffix.contains('.') && ["_proof_", "match_"].iter().any(|p| suffix.starts_with(p))
}

/// The owner has no line of its own: its name comes from the helper, its module too when the two
/// were made together.
///
/// The kind is a guess, from the form of the helper's name.
/// Helpers whose owner is known, in the Riemann graph, the four samples and the extractor's fixture:
///
/// - `_proof_1`: definition 8,137 times, theorem 188 times.
/// - `match_1`: definition 140 times, theorem 39 times.
/// - `_proof_1_4`, `match_1_4`: theorem 4,831 times, never a definition.
/// - `eq_1`: always a definition. `congr_simp`: never a theorem.
/// - `_autoParam`: always a theorem, the law of a structure it proves by default.
fn orphan(name: &str, helper: &RawDecl) -> Decl {
    let first = suffix(name, helper).split('.').next().unwrap_or_default();
    let numbers = |prefix: &str| Some(first.strip_prefix(prefix)?.split('_').count());
    let kind = match numbers("_proof_").or_else(|| numbers("match_")) {
        Some(1) => Kind::Def,
        Some(_) => Kind::Theorem,
        None if first.starts_with("eq_") || first == "congr_simp" => Kind::Def,
        None if first == "_autoParam" => Kind::Theorem,
        None => helper.kind,
    };
    Decl {
        name: name.to_owned(),
        display: names::display(name).to_owned(),
        kind,
        module: String::new(),
        external: helper.external,
        line: None,
        end_line: None,
        tag: None,
        stmt: None,
        value: None,
        doc: None,
        hash: None,
        twin: None,
        tree: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jsonl::Graph;

    fn fold_text(lines: &[&str]) -> Folded {
        let graph = Graph::read(lines.join("\n").as_bytes()).unwrap();
        fold(graph.decls, graph.header.is_some())
    }

    /// `src>dst`, `*` when the statement mentions the target.
    fn edges(f: &Folded) -> Vec<String> {
        f.deps
            .iter()
            .map(|d| {
                let star = if d.in_statement { "*" } else { "" };
                format!("{}>{}{star}", f.decls[d.src].name, f.decls[d.dst].name)
            })
            .collect()
    }

    fn names(f: &Folded) -> Vec<&str> {
        f.decls.iter().map(|d| d.name.as_str()).collect()
    }

    #[test]
    fn helpers_give_their_references_to_the_owner() {
        let f = fold_text(&[
            r#"{"n":"t","m":"M","k":"theorem","line":4,"refs":["t._proof_1","d"],"srefs":["d"]}"#,
            r#"{"n":"t._proof_1","m":"M","k":"theorem","aux":true,"refs":["t","d","l","d.eq_1"],"srefs":["l"]}"#,
            r#"{"n":"d","m":"M","k":"def","refs":[]}"#,
            r#"{"n":"d.eq_1","m":"M","k":"theorem","aux":true,"refs":["d","l"],"srefs":["d"]}"#,
            r#"{"n":"l","m":"L","k":"theorem","ext":true}"#,
        ]);
        assert_eq!(names(&f), ["t", "d", "l"]);
        // `l` is in the statement of the helper, not in the statement of `t`.
        assert_eq!(edges(&f), ["t>d*", "t>l", "d>l"]);
        assert_eq!((f.merged, f.orphans, f.missing_refs), (2, 0, 0));
        assert_eq!(f.decls[0].line, Some(4));
        assert_eq!(f.decls[1].line, None);
    }

    /// `H := √2` needs a proof that 2 is at least 2. Lean keeps it for all that comes after.
    #[test]
    fn a_shared_helper_does_not_link_to_its_owner() {
        let f = fold_text(&[
            r#"{"n":"H","m":"M","k":"def","refs":["H._proof_1","sqrt"]}"#,
            r#"{"n":"H._proof_1","m":"M","k":"theorem","aux":true,"refs":["two","g.match_1"]}"#,
            r#"{"n":"p","m":"M","k":"def","refs":["H._proof_1","H._simp_1"],"srefs":["H._proof_1"]}"#,
            r#"{"n":"g","m":"M","k":"def","refs":["g.match_1","g.eq_1"]}"#,
            // Shared too, and used by a shared one.
            r#"{"n":"g.match_1","m":"M","k":"def","aux":true,"refs":["T","H._proof_1"]}"#,
            r#"{"n":"_private.M.0.g.match_1.splitter","m":"M","k":"def","aux":true,"refs":["g.match_1","u"]}"#,
            // About the owner itself.
            r#"{"n":"g.eq_1","m":"M","k":"theorem","aux":true,"refs":["g"]}"#,
            r#"{"n":"q","m":"M","k":"theorem","refs":["g.eq_1","_private.M.0.g.match_1.splitter"],"srefs":["g.eq_1"]}"#,
            r#"{"n":"sqrt","m":"L","k":"def","ext":true}"#,
            r#"{"n":"two","m":"L","k":"theorem","ext":true}"#,
            r#"{"n":"T","m":"M","k":"inductive","refs":[]}"#,
            r#"{"n":"u","m":"M","k":"def","refs":[]}"#,
            r#"{"n":"H._simp_1","m":"M","k":"theorem","aux":true,"refs":["H"]}"#,
        ]);
        let edges = edges(&f);
        let of = |user: &str| -> Vec<&str> {
            let own = edges.iter().filter_map(|e| e.strip_prefix(user));
            let mut own: Vec<&str> = own.collect();
            own.sort_unstable();
            own
        };
        // The proof of `H` uses a matcher named after `g`: `H` does not use `g`.
        assert_eq!(of("H>"), ["T", "sqrt", "two"]);
        assert_eq!(of("p>"), ["H", "T", "two"], "by the restatement alone");
        assert_eq!(of("g>"), ["T", "two", "u"]);
        assert_eq!(of("q>"), ["T", "g*", "two", "u"]);
        assert_eq!((f.merged, f.orphans, f.missing_refs), (5, 0, 0));
    }

    /// `a` lends a proof to the root. `a` and what it alone uses are not part of the root.
    #[test]
    fn declarations_that_only_lend_a_helper_are_left_out() {
        let lines = [
            r#"{"n":"a","m":"M","k":"def","refs":["a._proof_1","b","l","both"]}"#,
            r#"{"n":"a._proof_1","m":"M","k":"theorem","aux":true,"refs":["two"]}"#,
            // `b` and `c` use each other.
            r#"{"n":"b","m":"M","k":"inductive","refs":["c"]}"#,
            r#"{"n":"c","m":"M","k":"ctor","refs":["b","d"]}"#,
            r#"{"n":"l","m":"L","k":"def","ext":true}"#,
            r#"{"n":"t","m":"M","k":"theorem","refs":["a._proof_1","both"],"srefs":["both"]}"#,
            r#"{"n":"both","m":"M","k":"def","refs":[]}"#,
            r#"{"n":"two","m":"L","k":"theorem","ext":true}"#,
            // No root needs them, helper or not.
            r#"{"n":"alone","m":"M","k":"def","refs":["d"]}"#,
            r#"{"n":"d","m":"M","k":"def","refs":[]}"#,
        ];
        let mut f = fold_text(&lines);
        let mut roots = [f.index()["t"]];
        assert_eq!(f.drop_lenders(&mut roots), 4);
        assert_eq!(names(&f), ["t", "both", "two", "alone", "d"]);
        assert_eq!(roots, [0]);
        assert_eq!(edges(&f), ["t>both*", "t>two", "alone>d"]);
        assert_eq!(f.drop_lenders(&mut roots), 0);

        // The same declaration is a root.
        let mut f = fold_text(&lines);
        let mut roots = [f.index()["t"], f.index()["a"]];
        assert_eq!(f.drop_lenders(&mut roots), 0);
        assert_eq!(f.decls.len(), 9);
    }

    #[test]
    fn private_names_stay_distinct() {
        let f = fold_text(&[
            r#"{"n":"_private.A.0.foo","m":"A","k":"theorem","aux":true,"refs":["_private.A.0.foo._simp_1"]}"#,
            r#"{"n":"_private.B.0.foo","m":"B","k":"def","aux":true,"refs":["_private.B.0.foo._proof_1"]}"#,
            r#"{"n":"_private.A.0.foo._simp_1","m":"A","k":"theorem","aux":true,"refs":["_private.B.0.foo"]}"#,
            r#"{"n":"_private.B.0.foo._proof_1","m":"B","k":"theorem","aux":true,"refs":["x"]}"#,
            r#"{"n":"x","m":"X","k":"def","refs":[]}"#,
            // The private owner is missing. The `foo` of A and B are other declarations.
            r#"{"n":"_private.C.0.foo._proof_1","m":"C","k":"theorem","aux":true,"refs":["x"]}"#,
        ]);
        assert_eq!(
            names(&f),
            [
                "_private.A.0.foo",
                "_private.B.0.foo",
                "x",
                "_private.C.0.foo"
            ]
        );
        assert!([0, 1, 3].iter().all(|&i| f.decls[i].display == "foo"));
        assert_eq!(
            edges(&f),
            [
                "_private.A.0.foo>_private.B.0.foo",
                "_private.B.0.foo>x",
                "_private.C.0.foo>x"
            ]
        );
        assert_eq!(f.orphans, 1);
    }

    #[test]
    fn private_helper_of_a_public_declaration() {
        let f = fold_text(&[
            r#"{"n":"foo","m":"A","k":"def","refs":["_private.A.0.foo.match_1_1.splitter"]}"#,
            r#"{"n":"_private.A.0.foo.match_1_1.splitter","m":"A","k":"def","aux":true,"refs":["x"]}"#,
            r#"{"n":"x","m":"X","k":"def","refs":[]}"#,
        ]);
        assert_eq!(names(&f), ["foo", "x"]);
        assert_eq!(edges(&f), ["foo>x"]);
    }

    #[test]
    fn helper_of_an_external_declaration() {
        let f = fold_text(&[
            r#"{"n":"t","m":"M","k":"theorem","refs":["Lib.f.eq_1","Lib.g._proof_1","Lib.h._simp_1","Lib.i._autoParam","Lib.j.match_1_4"]}"#,
            r#"{"n":"Lib.f","m":"L","k":"def","ext":true}"#,
            // Generated in the project for a library definition: users point to the definition.
            r#"{"n":"Lib.f.eq_1","m":"M","k":"theorem","aux":true,"refs":["Lib.f","u"]}"#,
            r#"{"n":"u","m":"M","k":"def","refs":[]}"#,
            r#"{"n":"Lib.g._proof_1","m":"L","k":"theorem","ext":true}"#,
            r#"{"n":"Lib.h._simp_1","m":"L","k":"theorem","ext":true}"#,
            r#"{"n":"Lib.i._autoParam","m":"L","k":"def","ext":true}"#,
            r#"{"n":"Lib.j.match_1_4","m":"L","k":"def","aux":true,"ext":true}"#,
        ]);
        assert_eq!(
            names(&f),
            ["t", "Lib.f", "u", "Lib.g", "Lib.h", "Lib.i", "Lib.j"]
        );
        assert_eq!(
            edges(&f),
            ["t>Lib.f", "t>Lib.g", "t>Lib.h", "t>Lib.i", "t>Lib.j"]
        );
        assert_eq!(f.decls[3].kind, Kind::Def);
        assert_eq!(f.decls[4].kind, Kind::Theorem);
        assert_eq!(f.decls[5].kind, Kind::Theorem);
        assert_eq!(f.decls[6].kind, Kind::Theorem);
        assert!(f.decls[4].external);
    }

    /// `not_or._simp_2` is made by an attribute in `Mathlib.Tactic.Push`, `not_or` is in Lean core.
    #[test]
    fn module_of_an_owner_without_a_line() {
        let f = fold_text(&[
            r#"{"n":"not_or._simp_2","m":"Mathlib.Tactic.Push","k":"theorem","ext":true}"#,
            r#"{"n":"g.eq_1","m":"L","k":"theorem","ext":true}"#,
            r#"{"n":"h.match_1.splitter","m":"L","k":"def","aux":true,"ext":true}"#,
            r#"{"n":"i._proof_1","m":"L","k":"theorem","ext":true}"#,
            r#"{"n":"j._autoParam","m":"L","k":"def","ext":true}"#,
            // The second helper tells it.
            r#"{"n":"k.congr_simp","m":"Other","k":"theorem","ext":true}"#,
            r#"{"n":"k.match_1","m":"L","k":"def","ext":true}"#,
            // Not external: the modules of the project are deduced from its declarations.
            r#"{"n":"p.eq_1","m":"M","k":"theorem","aux":true,"refs":[]}"#,
        ]);
        let modules: Vec<(&str, &str)> = f
            .decls
            .iter()
            .map(|d| (d.name.as_str(), d.module.as_str()))
            .collect();
        assert_eq!(
            modules,
            [
                ("not_or", ""),
                ("g", ""),
                ("h", ""),
                ("i", "L"),
                ("j", "L"),
                ("k", "L"),
                ("p", "M")
            ]
        );
    }

    /// The header promises the line of every owner that exists.
    #[test]
    fn helper_whose_owner_does_not_exist() {
        let lines = [
            r#"{"n":"t","m":"M","k":"theorem","refs":["Lean.Grind._simp_1","Lib.f._proof_1"]}"#,
            r#"{"n":"Lean.Grind._simp_1","m":"Init.Grind.Norm","k":"theorem","aux":true,"ext":true}"#,
            r#"{"n":"Lib.f","m":"L","k":"def","ext":true}"#,
            r#"{"n":"Lib.f._proof_1","m":"L","k":"theorem","aux":true,"ext":true}"#,
            r#"{"n":"_private.M.0.gone.match_1","m":"M","k":"def","aux":true,"refs":["t"],"srefs":["t"]}"#,
        ];
        let f = fold_text(&[&[r#"{"foldout":1}"#], &lines[..]].concat());
        assert_eq!(
            names(&f),
            [
                "t",
                "Lean.Grind._simp_1",
                "Lib.f",
                "_private.M.0.gone.match_1"
            ]
        );
        assert_eq!(f.decls[1].module, "Init.Grind.Norm");
        assert_eq!(f.decls[3].display, "gone.match_1");
        assert_eq!(
            edges(&f),
            [
                "t>Lean.Grind._simp_1",
                "t>Lib.f",
                "_private.M.0.gone.match_1>t*"
            ]
        );
        assert_eq!((f.merged, f.orphans), (1, 0));
        // An Atlas file promises nothing.
        let f = fold_text(&lines);
        assert_eq!(names(&f), ["t", "Lean.Grind", "Lib.f", "_private.M.0.gone"]);
        assert_eq!((f.merged, f.orphans), (3, 2));
    }

    #[test]
    fn missing_reference_is_counted() {
        let f = fold_text(&[r#"{"n":"t","m":"M","k":"theorem","refs":["gone"]}"#]);
        assert_eq!((f.deps.len(), f.missing_refs), (0, 1));
    }
}
