//! Folding compared with the output of the Riemann Proof Atlas (`graph.py`) on its own graph.
//!
//! Needs `.local/atlas/depgraph.jsonl.gz` and `.local/atlas/declarations.json.gz`:
//! `cargo test --release -p foldout-core --test atlas_oracle -- --ignored --nocapture`

use flate2::read::GzDecoder;
use foldout_core::fold::{Folded, fold, fold_with};
use foldout_core::jsonl::{Graph, RawDecl};
use foldout_core::metrics::{Betweenness, betweenness_cost, compute};
use foldout_core::names;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Deserialize)]
struct Declaration {
    uses: Vec<String>,
}

type Oracle = BTreeMap<String, Declaration>;

fn load() -> Option<(Graph, Oracle)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/atlas");
    let (graph, oracle) = (
        dir.join("depgraph.jsonl.gz"),
        dir.join("declarations.json.gz"),
    );
    if !graph.exists() || !oracle.exists() {
        eprintln!("skipped: {} is absent", dir.display());
        return None;
    }
    let oracle = serde_json::from_reader(GzDecoder::new(File::open(oracle).unwrap())).unwrap();
    Some((Graph::read_file(&graph).unwrap(), oracle))
}

/// `owner` of `graph.py`, line by line. Written without the code under test.
fn graph_py_owner(name: &str, exists: &dyn Fn(&str) -> bool) -> String {
    let name = match name.strip_prefix("_private.") {
        Some(_) => name.split_once(".0.").map_or(name, |(_, rest)| rest),
        None => name,
    };
    let numbered = |s: &str| {
        ["match_", "proof_", "eq_"].iter().any(|p| {
            s.strip_prefix(p)
                .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
        })
    };
    let mut parts: Vec<&str> = name.split('.').collect();
    while parts.len() > 1 {
        let last = parts[parts.len() - 1];
        if !(last.starts_with('_')
            || numbered(last)
            || ["eq_def", "eq_unfold", "congr_simp"].contains(&last))
        {
            break;
        }
        parts.pop();
    }
    let base = parts.join(".");
    if exists(&base) { base } else { name.to_owned() }
}

/// Project part of the graph, by display name.
fn project(folded: &Folded) -> (BTreeSet<&str>, BTreeSet<(&str, &str)>) {
    let decls = folded
        .decls
        .iter()
        .filter(|d| !d.external)
        .map(|d| d.display.as_str())
        .collect();
    let edges = folded
        .deps
        .iter()
        .map(|d| (&folded.decls[d.src], &folded.decls[d.dst]))
        .filter(|(_, dst)| !dst.external)
        .map(|(src, dst)| (src.display.as_str(), dst.display.as_str()))
        .collect();
    (decls, edges)
}

fn oracle_sets(oracle: &Oracle) -> (BTreeSet<&str>, BTreeSet<(&str, &str)>) {
    let decls = oracle.keys().map(String::as_str).collect();
    let edges = oracle
        .iter()
        .flat_map(|(src, d)| d.uses.iter().map(move |dst| (src.as_str(), dst.as_str())))
        .collect();
    (decls, edges)
}

#[test]
#[ignore = "reads .local/atlas"]
fn same_rule_gives_the_same_graph() {
    let Some((graph, oracle)) = load() else {
        return;
    };
    assert_eq!(graph.decls.len(), 81_758);
    let folded = fold_with(
        graph.decls,
        |d, exists| graph_py_owner(&d.name, exists),
        |_| false,
    );
    let (decls, edges) = project(&folded);
    let (want_decls, want_edges) = oracle_sets(&oracle);
    assert_eq!((want_decls.len(), want_edges.len()), (28_161, 471_261));
    assert!(decls == want_decls, "declarations differ");
    assert!(edges == want_edges, "edges differ");
}

/// Why `docs/format.md` merges a declaration that `graph.py` keeps.
fn reason(raw: &RawDecl, by_name: &HashSet<&str>) -> &'static str {
    let public_part = names::display(&raw.name);
    let owner = names::owner(&raw.name, raw.aux, |n| by_name.contains(n));
    if !by_name.contains(owner) {
        "owner absent from the file: the helper takes its name"
    } else if names::strip_internal(&raw.name, false) == raw.name {
        "matcher or splitter: suffix unknown to graph.py, declaration marked aux"
    } else if public_part != raw.name && names::display(owner) != owner {
        "helper of a private declaration: graph.py looks for a public one"
    } else {
        "other"
    }
}

#[test]
#[ignore = "reads .local/atlas"]
fn contract_differs_only_by_named_merges() {
    let Some((graph, oracle)) = load() else {
        return;
    };
    let raw = graph.decls;
    let by_name: HashSet<&str> = raw.iter().map(|d| d.name.as_str()).collect();
    let external: HashSet<&str> = raw
        .iter()
        .filter(|d| d.external)
        .map(|d| d.name.as_str())
        .collect();
    let exists = |n: &str| by_name.contains(n);

    // Name in the oracle → name after the contract rule, read from the raw lines.
    let mut renamed: HashMap<String, &str> = HashMap::new();
    let mut gone: HashSet<String> = HashSet::new();
    let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
    for decl in raw.iter().filter(|d| !d.external) {
        let theirs = graph_py_owner(&decl.name, &exists);
        let ours = names::owner(&decl.name, decl.aux, exists);
        if external.contains(ours) {
            // Helper of a library definition, generated in the project: not a project declaration.
            if !external.contains(theirs.as_str()) {
                let why = "matcher or splitter of a library definition: leaves the project";
                *reasons.entry(why).or_default() += 1;
                gone.insert(theirs);
            }
            continue;
        }
        let ours = names::display(ours);
        if let Some(previous) = renamed.insert(theirs.clone(), ours) {
            assert_eq!(previous, ours, "{theirs} goes to two declarations");
        } else if theirs != ours {
            *reasons.entry(reason(decl, &by_name)).or_default() += 1;
        }
    }
    eprintln!("{reasons:#?}");
    assert!(!reasons.contains_key("other"));

    let collapsed_decls: BTreeSet<&str> = oracle
        .keys()
        .filter(|n| !gone.contains(*n))
        .map(|n| renamed[n])
        .collect();
    let collapsed_edges: BTreeSet<(&str, &str)> = oracle
        .iter()
        .flat_map(|(src, d)| d.uses.iter().map(move |dst| (src, dst)))
        .filter(|(src, dst)| !gone.contains(*src) && !gone.contains(*dst))
        .map(|(src, dst)| (renamed[src], renamed[dst]))
        .filter(|(src, dst)| src != dst)
        .collect();
    // Without the rule of the shared helpers, which `graph.py` does not have.
    let folded = fold_with(
        raw.clone(),
        |d, exists| names::owner(&d.name, d.aux, exists).to_owned(),
        |_| false,
    );
    let (decls, edges) = project(&folded);
    eprintln!("{} declarations, {} edges", decls.len(), edges.len());
    assert!(decls == collapsed_decls, "declarations differ");
    assert!(edges == collapsed_edges, "edges differ");
    let private = folded.decls.iter().filter(|d| !d.external).count();
    assert_eq!(
        private,
        decls.len(),
        "two project declarations share a display name"
    );
}

/// Prints the cost of the metrics on a real proof. `BETWEENNESS_LIMIT` comes from these figures.
#[test]
#[ignore = "reads .local/atlas"]
fn metrics_hold_on_a_real_proof() {
    let Some((graph, _)) = load() else { return };
    let folded = fold(graph.decls, false);
    let mut rank = HashMap::new();
    for (i, d) in folded.decls.iter().enumerate() {
        if !d.external {
            rank.insert(i, rank.len());
        }
    }
    let edges: Vec<(usize, usize)> = folded
        .deps
        .iter()
        .filter_map(|d| Some((*rank.get(&d.src)?, *rank.get(&d.dst)?)))
        .collect();
    let index = folded.index();
    let roots = [
        "riemannHypothesis",
        "riemannZeta_eq_zero_re",
        "LFunction_ne_zero_of_half_lt_re",
        "LFunction_eq_zero_re",
        "LFunction_eq_zero_re_of_isPrimitive",
    ]
    .map(|n| rank[&index[n]]);
    let start = Instant::now();
    let metrics = compute(rank.len(), &edges, &roots, Betweenness::Never);
    eprintln!(
        "{} nodes, {} edges: {:?} without betweenness",
        rank.len(),
        edges.len(),
        start.elapsed()
    );
    assert!(metrics.iter().all(|m| m.reachable));

    // Induced subgraphs, up to the size in FOLDOUT_BETWEENNESS (default 8000 nodes).
    let most = std::env::var("FOLDOUT_BETWEENNESS").map_or(8000, |v| v.parse().unwrap());
    let mut size = 2000;
    while size <= most.min(rank.len()) {
        let part: Vec<_> = edges
            .iter()
            .copied()
            .filter(|&(a, b)| a < size && b < size)
            .collect();
        let start = Instant::now();
        let metrics = compute(size, &part, &[0], Betweenness::Always);
        let elapsed = start.elapsed();
        let cost = betweenness_cost(&metrics);
        eprintln!(
            "{size} nodes, {} edges, cost {cost:.1e}: {elapsed:?}",
            part.len(),
            cost = cost as f64
        );
        size = if size < rank.len() {
            (size * 2).min(rank.len())
        } else {
            usize::MAX
        };
    }
}

/// Worst shape for the betweenness: each search reaches everything below it.
#[test]
#[ignore = "timing"]
fn betweenness_of_a_chain() {
    for n in [2000, 4000, 8000, 16000, 30000] {
        let edges: Vec<_> = (1..n).map(|i| (i - 1, i)).collect();
        let start = Instant::now();
        let metrics = compute(n, &edges, &[0], Betweenness::Always);
        let cost = betweenness_cost(&metrics) as f64;
        eprintln!("chain of {n}, cost {cost:.1e}: {:?}", start.elapsed());
    }
}
