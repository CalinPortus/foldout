//! Vertical placement of the unfolded nodes. Pure function.
//!
//! - The nodes form a forest: each one hangs from the node that first showed it.
//! - Column = depth in that forest. The caller fixes the width of a column.
//! - Subtrees are packed along their outlines: no overlap, no crossing between tree edges.
//! - The relative order of two nodes depends on the forest only:
//!   opening a node moves the others apart and never swaps them.

#[derive(Clone, Copy, Debug)]
pub struct Item {
    /// Index of the parent. A parent comes before its children.
    pub parent: Option<usize>,
    pub height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Gaps {
    /// Between two children of the same node.
    pub sibling: f32,
    /// Between two nodes of the same column with different parents.
    pub group: f32,
}

/// Outline of a subtree: top and bottom at each level, relative to the top of its root.
struct Outline(Vec<(f32, f32)>);

/// Top of each item, in the order of `items`.
pub fn place(items: &[Item], gaps: Gaps) -> Vec<f32> {
    let n = items.len();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (i, item) in items.iter().enumerate() {
        match item.parent {
            Some(p) => {
                debug_assert!(p < i, "a parent comes before its children");
                children[p].push(i);
            }
            None => roots.push(i),
        }
    }

    // Offset of each item from the top of its parent.
    let mut offset = vec![0.0f32; n];
    let mut outlines: Vec<Option<Outline>> = (0..n).map(|_| None).collect();
    for i in (0..n).rev() {
        let below = stack(&children[i], &mut offset, &mut outlines, gaps);
        let height = items[i].height;
        let mut levels = vec![(0.0, height)];
        if let (Some(&first), Some(&last)) = (children[i].first(), children[i].last()) {
            // The parent faces the middle of its children.
            let middle = (offset[first] + offset[last] + items[last].height) / 2.0;
            let shift = height / 2.0 - middle;
            for &c in &children[i] {
                offset[c] += shift;
            }
            levels.extend(below.0.iter().map(|(t, b)| (t + shift, b + shift)));
        }
        outlines[i] = Some(Outline(levels));
    }
    stack(&roots, &mut offset, &mut outlines, gaps);

    let mut top = vec![0.0f32; n];
    for (i, item) in items.iter().enumerate() {
        top[i] = offset[i] + item.parent.map_or(0.0, |p| top[p]);
    }
    top
}

/// Stacks subtrees downwards, each as high as its outline allows.
fn stack(
    nodes: &[usize],
    offset: &mut [f32],
    outlines: &mut [Option<Outline>],
    gaps: Gaps,
) -> Outline {
    let mut all: Vec<(f32, f32)> = Vec::new();
    for &node in nodes {
        let Outline(levels) = outlines[node].take().unwrap_or(Outline(Vec::new()));
        let mut shift = if all.is_empty() { 0.0 } else { f32::MIN };
        for (level, ((_, bottom), (top, _))) in all.iter().zip(&levels).enumerate() {
            let gap = if level == 0 { gaps.sibling } else { gaps.group };
            shift = shift.max(bottom + gap - top);
        }
        offset[node] = shift;
        for (level, (top, bottom)) in levels.iter().enumerate() {
            let (top, bottom) = (top + shift, bottom + shift);
            match all.get_mut(level) {
                Some(slot) => *slot = (slot.0.min(top), slot.1.max(bottom)),
                None => all.push((top, bottom)),
            }
        }
    }
    Outline(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAPS: Gaps = Gaps {
        sibling: 8.0,
        group: 20.0,
    };

    fn items(parents: &[Option<usize>]) -> Vec<Item> {
        parents
            .iter()
            .enumerate()
            .map(|(i, &parent)| Item {
                parent,
                height: 40.0 + (i % 3) as f32 * 10.0,
            })
            .collect()
    }

    fn columns(items: &[Item]) -> Vec<usize> {
        let mut col = vec![0; items.len()];
        for (i, item) in items.iter().enumerate() {
            col[i] = item.parent.map_or(0, |p| col[p] + 1);
        }
        col
    }

    fn assert_no_overlap(items: &[Item], top: &[f32]) {
        let col = columns(items);
        for i in 0..items.len() {
            for j in 0..i {
                if col[i] == col[j] {
                    let (a, b) = if top[i] < top[j] { (i, j) } else { (j, i) };
                    let gap = top[b] - (top[a] + items[a].height);
                    assert!(gap >= GAPS.sibling - 0.01, "{i} {j}: {gap}");
                }
            }
        }
    }

    /// Small deterministic generator, enough to vary the shapes.
    fn random_forest(seed: u64, n: usize) -> Vec<Item> {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let parents: Vec<Option<usize>> = (0..n)
            .map(|i| (i > 0 && !next().is_multiple_of(17)).then(|| (next() as usize) % i))
            .collect();
        items(&parents)
    }

    #[test]
    fn parent_faces_its_children() {
        let list = items(&[None, Some(0), Some(0), Some(0)]);
        let top = place(&list, GAPS);
        let centre = |i: usize| top[i] + list[i].height / 2.0;
        let middle = (top[1] + top[3] + list[3].height) / 2.0;
        assert!((centre(0) - middle).abs() < 0.01);
        assert!(top[1] < top[2] && top[2] < top[3]);
    }

    #[test]
    fn random_forests_do_not_overlap() {
        for seed in 1..60 {
            let list = random_forest(seed, 90);
            assert_no_overlap(&list, &place(&list, GAPS));
        }
    }

    #[test]
    fn unrelated_subtrees_share_the_height() {
        // Second subtree is a leaf at level 0: it sits next to the first one, not below its children.
        let list = items(&[None, Some(0), Some(0), Some(1), Some(1), Some(1), Some(1)]);
        let top = place(&list, GAPS);
        assert!(top[2] < top[6]);
        assert_no_overlap(&list, &top);
    }

    #[test]
    fn empty_and_deep() {
        assert!(place(&[], GAPS).is_empty());
        let chain: Vec<Item> = (0..5000)
            .map(|i: usize| Item {
                parent: i.checked_sub(1),
                height: 40.0,
            })
            .collect();
        assert!(place(&chain, GAPS).iter().all(|t| t.abs() < 0.01));
    }
}
