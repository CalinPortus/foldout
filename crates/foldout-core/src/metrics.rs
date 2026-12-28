//! Structural importance of the project declarations. Reference: `docs/format.md`, "Metrics".
//!
//! No function here recurses: a dependency chain can be longer than the 1 MB stack that Windows
//! gives to the main thread.

use rustworkx_core::centrality::betweenness_centrality;
use rustworkx_core::petgraph::algo::{dominators, kosaraju_scc};
use rustworkx_core::petgraph::graph::{DiGraph, NodeIndex};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Metric {
    /// Immediate dominator. `None` under the virtual root, and when `reachable` is false.
    pub idom: Option<usize>,
    pub dom_size: usize,
    pub dom_depth: usize,
    pub betweenness: Option<f64>,
    pub used_by: usize,
    pub downstream_count: usize,
    pub uses: usize,
    pub upstream_count: usize,
    /// Some root theorem depends on this declaration, or it is a root.
    pub reachable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Betweenness {
    /// Computed up to [`BETWEENNESS_LIMIT`].
    #[default]
    Auto,
    Always,
    Never,
}

/// Largest [`betweenness_cost`] computed without being asked.
///
/// Measured on 16 cores with other work running, Linux:
/// - Riemann proof of the Atlas, 26,453 nodes, 459,981 edges, cost 1.4e9: 6 to 10 s;
/// - chain of 16,000 nodes, cost 1.3e9: 5 s;
/// - chain of 30,000 nodes, cost 4.5e9: 50 s.
pub const BETWEENNESS_LIMIT: u64 = 3_000_000_000;

/// Work of the betweenness, in arbitrary units.
///
/// The library runs one search from each node. Each search prepares a table of all nodes, then
/// visits the nodes and edges it reaches, about four times as expensive.
/// `nodes × edges` is no guide: the Riemann proof is far above a chain of 30,000 nodes by that
/// measure, and takes a fifth of the time.
pub fn betweenness_cost(metrics: &[Metric]) -> u64 {
    let visits: u64 = metrics
        .iter()
        .map(|m| (m.downstream_count as u64 + 1) * (m.uses as u64 + 1))
        .sum();
    (metrics.len() as u64).pow(2) + 4 * visits
}

/// `edges`: (user, used), without duplicates or self references, on nodes `0..n`.
pub fn compute(
    n: usize,
    edges: &[(usize, usize)],
    roots: &[usize],
    betweenness: Betweenness,
) -> Vec<Metric> {
    let mut graph: DiGraph<(), ()> = DiGraph::with_capacity(n + 1, edges.len() + roots.len());
    for _ in 0..n {
        graph.add_node(());
    }
    let mut metrics = vec![Metric::default(); n];
    for &(src, dst) in edges {
        graph.add_edge(node(src), node(dst), ());
        metrics[src].uses += 1;
        metrics[dst].used_by += 1;
    }

    let components: Vec<Vec<usize>> = kosaraju_scc(&graph)
        .into_iter()
        .map(|c| c.into_iter().map(NodeIndex::index).collect())
        .collect();
    let counts = transitive_counts(n, edges, &components);
    for (metric, (upstream, downstream)) in metrics.iter_mut().zip(counts) {
        metric.upstream_count = upstream;
        metric.downstream_count = downstream;
    }

    // Before the virtual root is added: it is not a declaration.
    let wanted = match betweenness {
        Betweenness::Always => true,
        Betweenness::Never => false,
        Betweenness::Auto => betweenness_cost(&metrics) <= BETWEENNESS_LIMIT,
    };
    if wanted {
        let scores = betweenness_centrality(&graph, false, true, 50);
        for (metric, score) in metrics.iter_mut().zip(scores) {
            metric.betweenness = Some(settled(score.unwrap_or(0.0)));
        }
    }

    dominator_tree(graph, roots, &mut metrics);
    metrics
}

/// Ten significant digits.
/// The threads add their shares in any order: the last digits change from one run to the next, and
/// would put equal scores in a random order.
fn settled(score: f64) -> f64 {
    format!("{score:.9e}").parse().unwrap_or(score)
}

fn node(i: usize) -> NodeIndex {
    NodeIndex::new(i)
}

fn dominator_tree(mut graph: DiGraph<(), ()>, roots: &[usize], metrics: &mut [Metric]) {
    let n = metrics.len();
    let top = graph.add_node(());
    for &root in roots {
        graph.update_edge(top, node(root), ());
    }
    let tree = dominators::simple_fast(&graph, top);
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
    for (i, metric) in metrics.iter_mut().enumerate() {
        if let Some(parent) = tree.immediate_dominator(node(i)) {
            metric.reachable = true;
            metric.idom = (parent != top).then_some(parent.index());
            children[parent.index()].push(i);
        }
    }
    // Parents come before their children in `order`.
    let mut order = children[n].clone();
    let mut next = 0;
    while next < order.len() {
        let parent = order[next];
        next += 1;
        for &child in &children[parent] {
            metrics[child].dom_depth = metrics[parent].dom_depth + 1;
            order.push(child);
        }
    }
    for &i in order.iter().rev() {
        if let Some(parent) = metrics[i].idom {
            metrics[parent].dom_size += metrics[i].dom_size + 1;
        }
    }
}

/// Targets handled in one sweep. Memory: `BLOCK` / 8 bytes per component, 15 MB for 30,000.
const BLOCK: usize = 4096;
const WORDS: usize = BLOCK / 64;

/// (transitive dependencies, transitive users) of each node, itself excluded.
///
/// `components`: strongly connected components, a component after all those it points to.
/// The members of a component reach each other, hence the same set of nodes.
fn transitive_counts(
    n: usize,
    edges: &[(usize, usize)],
    components: &[Vec<usize>],
) -> Vec<(usize, usize)> {
    let mut component_of = vec![0; n];
    for (c, members) in components.iter().enumerate() {
        for &i in members {
            component_of[i] = c;
        }
    }
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); components.len()];
    for &(src, dst) in edges {
        let (s, d) = (component_of[src], component_of[dst]);
        if s != d {
            debug_assert!(d < s, "components are not in reverse topological order");
            below[s].push(d);
        }
    }
    let mut above: Vec<Vec<usize>> = vec![Vec::new(); components.len()];
    for (c, targets) in below.iter_mut().enumerate() {
        targets.sort_unstable();
        targets.dedup();
        for &d in targets.iter() {
            above[d].push(c);
        }
    }
    let up = reach_counts(components, &component_of, &below, false);
    let down = reach_counts(components, &component_of, &above, true);
    (0..n)
        .map(|i| (up[component_of[i]] - 1, down[component_of[i]] - 1))
        .collect()
}

/// Nodes reached from each component through `next`, its own members included.
/// `backward`: visit the components from last to first.
fn reach_counts(
    components: &[Vec<usize>],
    component_of: &[usize],
    next: &[Vec<usize>],
    backward: bool,
) -> Vec<usize> {
    let mut counts = vec![0; components.len()];
    let mut sets = vec![[0u64; WORDS]; components.len()];
    let mut start = 0;
    while start < component_of.len() {
        let end = (start + BLOCK).min(component_of.len());
        sets.iter_mut().for_each(|s| *s = [0; WORDS]);
        for (bit, &c) in component_of[start..end].iter().enumerate() {
            sets[c][bit / 64] |= 1 << (bit % 64);
        }
        for step in 0..components.len() {
            let c = if backward {
                components.len() - 1 - step
            } else {
                step
            };
            let mut set = sets[c];
            for &d in &next[c] {
                for (word, other) in set.iter_mut().zip(&sets[d]) {
                    *word |= other;
                }
            }
            sets[c] = set;
            counts[c] += set.iter().map(|w| w.count_ones() as usize).sum::<usize>();
        }
        start = end;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(n: usize, edges: &[(usize, usize)], roots: &[usize]) -> Vec<Metric> {
        compute(n, edges, roots, Betweenness::Always)
    }

    #[test]
    fn scores_drop_the_noise_of_the_threads() {
        assert_eq!(settled(0.1 + 0.2), settled(0.3));
        assert_eq!(settled(0.0), 0.0);
        assert_eq!(settled(1.234_567_890_1e-7), 1.234_567_890e-7);
        assert_ne!(settled(0.010_35), settled(0.010_36));
    }

    #[test]
    fn diamond() {
        // 0 → 1, 2 → 3 → 4
        let m = run(5, &[(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)], &[0]);
        assert_eq!(
            m.iter().map(|m| m.idom).collect::<Vec<_>>(),
            [None, Some(0), Some(0), Some(0), Some(3)]
        );
        assert_eq!(
            m.iter().map(|m| m.dom_size).collect::<Vec<_>>(),
            [4, 0, 0, 1, 0]
        );
        assert_eq!(
            m.iter().map(|m| m.dom_depth).collect::<Vec<_>>(),
            [0, 1, 1, 1, 2]
        );
        assert_eq!(
            m.iter().map(|m| m.upstream_count).collect::<Vec<_>>(),
            [4, 2, 2, 1, 0]
        );
        assert_eq!(
            m.iter().map(|m| m.downstream_count).collect::<Vec<_>>(),
            [0, 1, 1, 3, 4]
        );
        assert_eq!((m[3].used_by, m[3].uses), (2, 1));
    }

    #[test]
    fn cycle_counts_exclude_the_node_itself() {
        // 0 → 1 ⇄ 2 → 3
        let m = run(4, &[(0, 1), (1, 2), (2, 1), (2, 3)], &[0]);
        assert_eq!((m[1].upstream_count, m[1].downstream_count), (2, 2));
        assert_eq!((m[2].upstream_count, m[2].downstream_count), (2, 2));
        assert_eq!((m[3].upstream_count, m[3].downstream_count), (0, 3));
        assert_eq!(m[3].idom, Some(2));
    }

    #[test]
    fn several_roots_share_a_lemma() {
        let m = run(3, &[(0, 2), (1, 2)], &[0, 1]);
        assert!(
            m.iter()
                .all(|m| m.idom.is_none() && m.dom_depth == 0 && m.reachable)
        );
    }

    #[test]
    fn unreachable_declaration() {
        let m = run(3, &[(0, 1), (2, 1)], &[0]);
        assert!(!m[2].reachable);
        assert_eq!((m[2].idom, m[2].dom_size, m[2].uses), (None, 0, 1));
        // The path from 2 does not start at a root.
        assert_eq!(m[1].idom, Some(0));
    }

    #[test]
    fn no_node_and_no_root() {
        assert!(run(0, &[], &[]).is_empty());
        assert!(!run(1, &[], &[])[0].reachable);
    }

    #[test]
    fn long_chain_on_a_small_stack() {
        let n = 30_000;
        let edges: Vec<_> = (1..n).map(|i| (i - 1, i)).collect();
        let m = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || compute(n, &edges, &[0], Betweenness::Never))
            .unwrap()
            .join()
            .unwrap();
        assert_eq!((m[0].dom_size, m[0].upstream_count), (n - 1, n - 1));
        assert_eq!(
            (m[n - 1].dom_depth, m[n - 1].downstream_count),
            (n - 1, n - 1)
        );
    }

    #[test]
    fn betweenness_skipped_above_the_limit() {
        assert!(run(3, &[(0, 1), (1, 2)], &[0])[1].betweenness == Some(0.5));
        assert!(
            compute(3, &[(0, 1)], &[0], Betweenness::Never)[1]
                .betweenness
                .is_none()
        );
    }
}
