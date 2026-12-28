//! Metrics compared with their definitions, on small random graphs with cycles.

use foldout_core::metrics::{Betweenness, compute};
use std::collections::BTreeSet;

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn random_graph(random: &mut Random, n: usize, wanted: usize) -> Vec<(usize, usize)> {
    let mut edges = BTreeSet::new();
    for _ in 0..wanted {
        let (a, b) = (random.below(n), random.below(n));
        if a != b {
            edges.insert((a, b));
        }
    }
    edges.into_iter().collect()
}

fn neighbours(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); n];
    edges.iter().for_each(|&(a, b)| out[a].push(b));
    out
}

/// Nodes reached from `starts`, without entering `banned`.
fn reach(next: &[Vec<usize>], starts: &[usize], banned: Option<usize>) -> Vec<bool> {
    let mut seen = vec![false; next.len()];
    let mut stack: Vec<usize> = starts.to_vec();
    while let Some(i) = stack.pop() {
        if Some(i) != banned && !seen[i] {
            seen[i] = true;
            stack.extend(&next[i]);
        }
    }
    seen
}

/// Distance and number of shortest paths from `s`.
fn shortest(next: &[Vec<usize>], s: usize) -> (Vec<usize>, Vec<f64>) {
    let mut distance = vec![usize::MAX; next.len()];
    let mut paths = vec![0.0; next.len()];
    (distance[s], paths[s]) = (0, 1.0);
    let mut layer = vec![s];
    while !layer.is_empty() {
        let mut following = Vec::new();
        for &i in &layer {
            for &j in &next[i] {
                if distance[j] == usize::MAX {
                    distance[j] = distance[i] + 1;
                    following.push(j);
                }
                if distance[j] == distance[i] + 1 {
                    paths[j] += paths[i];
                }
            }
        }
        layer = following;
    }
    (distance, paths)
}

#[test]
fn small_random_graphs() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let (mut cyclic, mut unreachable) = (0, 0);
    for round in 0..600 {
        let n = 1 + random.below(14);
        let wanted = random.below(3 * n + 1);
        let edges = random_graph(&mut random, n, wanted);
        let roots: BTreeSet<usize> = (0..1 + random.below(3)).map(|_| random.below(n)).collect();
        let roots: Vec<usize> = roots.into_iter().collect();
        let metrics = compute(n, &edges, &roots, Betweenness::Always);

        let next = neighbours(n, &edges);
        let from: Vec<Vec<bool>> = (0..n).map(|i| reach(&next, &[i], None)).collect();
        let live = reach(&next, &roots, None);
        // dominated[a][b]: removing `a` cuts every path from the roots to `b`.
        let dominated: Vec<Vec<bool>> = (0..n)
            .map(|a| {
                let left = reach(&next, &roots, Some(a));
                (0..n)
                    .map(|b| a != b && live[a] && live[b] && !left[b])
                    .collect()
            })
            .collect();
        let paths: Vec<_> = (0..n).map(|s| shortest(&next, s)).collect();

        for v in 0..n {
            let m = &metrics[v];
            let context = format!("round {round}, node {v}, edges {edges:?}, roots {roots:?}");
            assert_eq!(m.reachable, live[v], "{context}");
            assert_eq!(m.uses, next[v].len(), "{context}");
            assert_eq!(
                m.used_by,
                edges.iter().filter(|e| e.1 == v).count(),
                "{context}"
            );
            let up = (0..n).filter(|&w| w != v && from[v][w]).count();
            let down = (0..n).filter(|&w| w != v && from[w][v]).count();
            assert_eq!(
                (m.upstream_count, m.downstream_count),
                (up, down),
                "{context}"
            );

            assert_eq!(
                m.dom_size,
                dominated[v].iter().filter(|d| **d).count(),
                "{context}"
            );
            let dominators: Vec<usize> = (0..n).filter(|&a| dominated[a][v]).collect();
            // The immediate dominator is dominated by all the others.
            let idom = dominators
                .iter()
                .copied()
                .find(|&d| dominators.iter().all(|&a| a == d || dominated[a][d]));
            assert_eq!(m.idom, idom, "{context}");
            assert_eq!(m.dom_depth, dominators.len(), "{context}");

            let mut score = 0.0;
            for s in (0..n).filter(|&s| s != v) {
                for t in (0..n).filter(|&t| t != v && t != s) {
                    let (through, total) =
                        (paths[s].0[v].saturating_add(paths[v].0[t]), paths[s].0[t]);
                    if total != usize::MAX && through == total {
                        score += paths[s].1[v] * paths[v].1[t] / paths[s].1[t];
                    }
                }
            }
            let scale = if n > 2 {
                ((n - 1) * (n - 2)) as f64
            } else {
                1.0
            };
            assert!(
                (m.betweenness.unwrap() - score / scale).abs() < 1e-9,
                "{context}"
            );

            cyclic += usize::from(next[v].iter().any(|&w| from[w][v]));
            unreachable += usize::from(!live[v]);
        }
    }
    assert!(
        cyclic > 500 && unreachable > 500,
        "the sample lacks variety: {cyclic} {unreachable}"
    );
}

/// More nodes than one block of the transitive count.
#[test]
fn counts_across_blocks() {
    let mut random = Random(42);
    let n = 9_001;
    let edges = random_graph(&mut random, n, 10_500);
    let metrics = compute(n, &edges, &[0], Betweenness::Never);
    let next = neighbours(n, &edges);
    let back = neighbours(n, &edges.iter().map(|&(a, b)| (b, a)).collect::<Vec<_>>());
    let mut largest = 0;
    for v in (0..n).step_by(37) {
        let count =
            |next: &[Vec<usize>]| reach(next, &[v], None).iter().filter(|r| **r).count() - 1;
        assert_eq!(metrics[v].upstream_count, count(&next));
        assert_eq!(metrics[v].downstream_count, count(&back));
        largest = largest.max(metrics[v].upstream_count);
    }
    assert!(largest > 1000, "no large set in the sample: {largest}");
}
