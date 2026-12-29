//! Unfolding state and selection history. No drawing, no database.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

pub type DeclId = i64;

/// Number of entries shown at once in a long list.
pub const PAGE: usize = 12;

/// Dependencies of one declaration, in the default order of docs/format.md.
#[derive(Debug, Default)]
pub struct Children {
    pub project: Vec<DeclId>,
    pub library: Vec<DeclId>,
}

pub trait Source {
    fn children(&self, id: DeclId) -> Rc<Children>;
}

/// A list that opens on the canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    /// What a declaration uses inside the proof.
    Project(DeclId),
    /// What a declaration takes from the library.
    Library(DeclId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKey {
    Decl(DeclId),
    /// "Library: N" node of a declaration.
    Library(DeclId),
    /// "+ N more" node of a list.
    More(Group),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub key: NodeKey,
    /// Index of the node that first showed this one. Comes before in the list.
    pub parent: Option<usize>,
    pub column: usize,
    /// Entries behind a `Library` or `More` node.
    pub count: usize,
    pub open: bool,
}

#[derive(Clone, Debug, Default)]
pub struct View {
    pub nodes: Vec<Node>,
    /// Pairs of indices, from user to used.
    pub edges: Vec<(usize, usize)>,
    pub index: HashMap<NodeKey, usize>,
}

impl View {
    pub fn get(&self, key: NodeKey) -> Option<&Node> {
        self.index.get(&key).map(|&i| &self.nodes[i])
    }
}

#[derive(Clone, Debug, Default)]
struct Open {
    /// Length of the prefix shown.
    shown: usize,
    /// Entries beyond the prefix, revealed because they lie on a path.
    pinned: Vec<DeclId>,
}

#[derive(Default)]
pub struct Unfolding {
    starts: Vec<DeclId>,
    open: HashMap<Group, Open>,
    /// Node that first showed each node. Kept as long as that node still shows it,
    /// so that a later link never moves a node to another column.
    home: HashMap<NodeKey, NodeKey>,
}

impl Unfolding {
    pub fn new(roots: &[DeclId]) -> Self {
        Self {
            starts: roots.to_vec(),
            ..Self::default()
        }
    }

    /// Every step that the roots reach. The library stays out: it would double the nodes.
    pub fn whole(roots: &[DeclId], source: &dyn Source) -> Self {
        let mut out = Self::new(roots);
        let mut seen: HashSet<DeclId> = roots.iter().copied().collect();
        let mut left = roots.to_vec();
        while let Some(id) = left.pop() {
            let children = source.children(id);
            if children.project.is_empty() {
                continue;
            }
            left.extend(children.project.iter().filter(|c| seen.insert(**c)));
            let open = Open {
                shown: 0,
                pinned: children.project.clone(),
            };
            out.open.insert(Group::Project(id), open);
        }
        out
    }

    pub fn is_open(&self, group: Group) -> bool {
        self.open.contains_key(&group)
    }

    pub fn toggle(&mut self, group: Group) {
        if self.open.remove(&group).is_none() {
            self.open.insert(
                group,
                Open {
                    shown: PAGE,
                    pinned: Vec::new(),
                },
            );
        }
    }

    /// Next entries of a long list.
    pub fn more(&mut self, group: Group) {
        self.open.entry(group).or_default().shown += PAGE;
    }

    /// Opens a path, from a start to its last declaration.
    /// Nodes that were folded show only the next step of the path.
    pub fn reveal(&mut self, path: &[DeclId], source: &dyn Source) {
        let Some(&first) = path.first() else { return };
        self.add_start(first);
        for pair in path.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let children = source.children(from);
            let (group, list) = if children.library.contains(&to) {
                (Group::Library(from), &children.library)
            } else {
                (Group::Project(from), &children.project)
            };
            if let Group::Library(_) = group {
                self.open.entry(Group::Project(from)).or_default();
            }
            let open = self.open.entry(group).or_default();
            let shown = list.iter().take(open.shown).any(|c| *c == to);
            if !shown && !open.pinned.contains(&to) {
                open.pinned.push(to);
            }
        }
    }

    /// Shows a declaration apart, when no root rests on it.
    pub fn add_start(&mut self, id: DeclId) {
        if !self.starts.contains(&id) {
            self.starts.push(id);
        }
    }

    /// Entries of a list that are shown, and the number of hidden ones.
    fn shown(&self, group: Group, list: &[DeclId]) -> (Vec<DeclId>, usize) {
        let Some(open) = self.open.get(&group) else {
            return (Vec::new(), list.len());
        };
        let shown: Vec<DeclId> = list
            .iter()
            .enumerate()
            .filter(|(i, id)| *i < open.shown || open.pinned.contains(id))
            .map(|(_, id)| *id)
            .collect();
        let hidden = list.len() - shown.len();
        (shown, hidden)
    }

    /// Nodes that `key` shows when open, in display order, with their count.
    fn below(&self, key: NodeKey, source: &dyn Source) -> Vec<(NodeKey, usize)> {
        let mut out = Vec::new();
        let push_group = |group: Group, list: &[DeclId], out: &mut Vec<(NodeKey, usize)>| {
            let (shown, hidden) = self.shown(group, list);
            out.extend(shown.into_iter().map(|id| (NodeKey::Decl(id), 0)));
            if hidden > 0 {
                out.push((NodeKey::More(group), hidden));
            }
        };
        match key {
            NodeKey::Decl(id) => {
                let group = Group::Project(id);
                if let Some(open) = self.open.get(&group) {
                    let children = source.children(id);
                    push_group(group, &children.project, &mut out);
                    // A path shows only its own steps: no library node beside it.
                    let whole = open.shown > 0 || self.is_open(Group::Library(id));
                    if whole && !children.library.is_empty() {
                        out.push((NodeKey::Library(id), children.library.len()));
                    }
                }
            }
            NodeKey::Library(id) => {
                let group = Group::Library(id);
                if self.is_open(group) {
                    push_group(group, &source.children(id).library, &mut out);
                }
            }
            NodeKey::More(_) => {}
        }
        out
    }

    fn is_node_open(&self, key: NodeKey) -> bool {
        match key {
            NodeKey::Decl(id) => self.is_open(Group::Project(id)),
            NodeKey::Library(id) => self.is_open(Group::Library(id)),
            NodeKey::More(_) => false,
        }
    }

    /// What is visible: everything the starts reach through open nodes.
    /// Reachability, not a count of users: a cycle must not keep itself alive.
    pub fn view(&mut self, source: &dyn Source) -> View {
        type Below = Rc<Vec<(NodeKey, usize)>>;
        let mut below: HashMap<NodeKey, Below> = HashMap::new();
        let mut below_of = |this: &Self, key: NodeKey| -> Below {
            below
                .entry(key)
                .or_insert_with(|| Rc::new(this.below(key, source)))
                .clone()
        };

        // Choose one home for each node, the previous one when it still holds.
        let mut home: HashMap<NodeKey, Option<NodeKey>> = HashMap::new();
        let mut kept: VecDeque<NodeKey> = VecDeque::new();
        let mut orphans: VecDeque<(NodeKey, NodeKey)> = VecDeque::new();
        let starts: Vec<NodeKey> = self.starts.iter().map(|id| NodeKey::Decl(*id)).collect();
        for &key in &starts {
            if home.insert(key, None).is_none() {
                kept.push_back(key);
            }
        }
        loop {
            while let Some(key) = kept.pop_front() {
                for &(child, _) in below_of(self, key).iter() {
                    if home.contains_key(&child) {
                        continue;
                    }
                    if self.home.get(&child).is_none_or(|h| *h == key) {
                        home.insert(child, Some(key));
                        kept.push_back(child);
                    } else {
                        orphans.push_back((child, key));
                    }
                }
            }
            // Their previous home is gone: take the first node that still shows them.
            let Some((child, key)) = orphans.pop_front() else {
                break;
            };
            if let std::collections::hash_map::Entry::Vacant(slot) = home.entry(child) {
                slot.insert(Some(key));
                kept.push_back(child);
            }
        }

        // Depth-first order: parents first, siblings in display order.
        let mut view = View::default();
        let mut stack: Vec<(NodeKey, Option<usize>, usize)> =
            starts.iter().rev().map(|k| (*k, None, 0)).collect();
        while let Some((key, parent, count)) = stack.pop() {
            if view.index.contains_key(&key) {
                continue;
            }
            let i = view.nodes.len();
            view.index.insert(key, i);
            view.nodes.push(Node {
                key,
                parent,
                column: parent.map_or(0, |p| view.nodes[p].column + 1),
                count,
                open: self.is_node_open(key),
            });
            for &(child, count) in below_of(self, key).iter().rev() {
                if home.get(&child) == Some(&Some(key)) {
                    stack.push((child, Some(i), count));
                }
            }
        }
        for i in 0..view.nodes.len() {
            for (child, _) in below_of(self, view.nodes[i].key).iter() {
                if let Some(&j) = view.index.get(child) {
                    view.edges.push((i, j));
                }
            }
        }

        // A node folded away forgets what was open below it.
        let visible: HashSet<NodeKey> = view.index.keys().copied().collect();
        self.open.retain(|group, _| match *group {
            Group::Project(id) => visible.contains(&NodeKey::Decl(id)),
            Group::Library(id) => visible.contains(&NodeKey::Library(id)),
        });
        self.home = home
            .into_iter()
            .filter_map(|(key, parent)| parent.map(|p| (key, p)))
            .collect();
        view
    }
}

/// Every link of the file, whatever is unfolded.
#[derive(Default)]
pub struct Links {
    /// Steps of the proof that a step uses.
    used: HashMap<DeclId, Vec<DeclId>>,
    /// What it takes from the library.
    library: HashMap<DeclId, Vec<DeclId>>,
    users: HashMap<DeclId, Vec<DeclId>>,
}

/// Place of a step next to the selected one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tone {
    /// No link with it, near or far.
    Apart,
    /// Linked through other steps.
    Linked,
    /// The step itself, what it uses and what uses it.
    Direct,
}

impl Links {
    pub fn add(&mut self, user: DeclId, used: DeclId, library: bool) {
        let below = if library {
            &mut self.library
        } else {
            &mut self.used
        };
        below.entry(user).or_default().push(used);
        self.users.entry(used).or_default().push(user);
    }

    /// Levels under the roots: number of links on the shortest way to the farthest step.
    /// Same count as the columns of `Unfolding::whole`.
    pub fn levels(&self, roots: &[DeclId]) -> u64 {
        let mut seen: HashSet<DeclId> = roots.iter().copied().collect();
        let mut level = roots.to_vec();
        let mut count = 0;
        loop {
            let below = level.iter().filter_map(|id| self.used.get(id)).flatten();
            level = below.copied().filter(|id| seen.insert(*id)).collect();
            if level.is_empty() {
                return count;
            }
            count += 1;
        }
    }

    /// All that a step rests on, and all that rests on it. The others are apart.
    pub fn cluster(&self, id: DeclId) -> HashMap<DeclId, Tone> {
        let mut out = HashMap::from([(id, Tone::Direct)]);
        // One way, then the other: the users of what it uses have no link with it.
        let none = HashMap::new();
        for (links, library) in [(&self.used, &self.library), (&self.users, &none)] {
            let mut seen = HashSet::from([id]);
            let mut level = vec![id];
            let mut tone = Tone::Direct;
            while !level.is_empty() {
                let next = level.iter().flat_map(|id| [links.get(id), library.get(id)]);
                let next = next.flatten().flatten();
                level = next.copied().filter(|id| seen.insert(*id)).collect();
                for id in &level {
                    let slot = out.entry(*id).or_insert(tone);
                    *slot = tone.max(*slot);
                }
                tone = Tone::Linked;
            }
        }
        out
    }
}

/// Selection history, like the one of a web browser.
#[derive(Default)]
pub struct History {
    items: Vec<DeclId>,
    /// Number of items up to and including the current one.
    at: usize,
}

impl History {
    const MAX: usize = 500;

    pub fn push(&mut self, id: DeclId) {
        if self.current() == Some(id) {
            return;
        }
        self.items.truncate(self.at);
        self.items.push(id);
        if self.items.len() > Self::MAX {
            self.items.remove(0);
        }
        self.at = self.items.len();
    }

    pub fn current(&self) -> Option<DeclId> {
        self.at.checked_sub(1).map(|i| self.items[i])
    }

    pub fn can_go_back(&self) -> bool {
        self.at > 1
    }

    pub fn can_go_forward(&self) -> bool {
        self.at < self.items.len()
    }

    pub fn back(&mut self) -> Option<DeclId> {
        if !self.can_go_back() {
            return None;
        }
        self.at -= 1;
        self.current()
    }

    pub fn forward(&mut self) -> Option<DeclId> {
        if !self.can_go_forward() {
            return None;
        }
        self.at += 1;
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Project edges, then library edges.
    struct Graph(HashMap<DeclId, Rc<Children>>);

    impl Graph {
        fn new(project: &[(DeclId, &[DeclId])], library: &[(DeclId, &[DeclId])]) -> Self {
            let mut map: HashMap<DeclId, Children> = HashMap::new();
            for (id, list) in project {
                map.entry(*id).or_default().project = list.to_vec();
            }
            for (id, list) in library {
                map.entry(*id).or_default().library = list.to_vec();
            }
            Self(map.into_iter().map(|(k, v)| (k, Rc::new(v))).collect())
        }
    }

    impl Source for Graph {
        fn children(&self, id: DeclId) -> Rc<Children> {
            self.0.get(&id).cloned().unwrap_or_default()
        }
    }

    fn decls(view: &View) -> Vec<DeclId> {
        view.nodes
            .iter()
            .filter_map(|n| match n.key {
                NodeKey::Decl(id) => Some(id),
                _ => None,
            })
            .collect()
    }

    fn check(view: &View) {
        for (i, node) in view.nodes.iter().enumerate() {
            assert!(node.parent.is_none_or(|p| p < i));
            assert_eq!(
                node.column,
                node.parent.map_or(0, |p| view.nodes[p].column + 1)
            );
            assert_eq!(view.index[&node.key], i);
        }
        assert_eq!(view.index.len(), view.nodes.len());
    }

    #[test]
    fn starts_with_the_roots_alone() {
        let graph = Graph::new(&[(1, &[2, 3])], &[]);
        let mut u = Unfolding::new(&[1]);
        assert_eq!(decls(&u.view(&graph)), [1]);
    }

    #[test]
    fn the_whole_proof_opens_at_once() {
        // 1 -> 2, 3 ; 2 -> 4 ; 4 -> 1, 5 ; a list longer than a page under 3.
        let long: Vec<DeclId> = (100..100 + 3 * PAGE as DeclId).collect();
        let graph = Graph::new(
            &[(1, &[2, 3]), (2, &[4]), (3, &long), (4, &[1, 5])],
            &[(2, &[50]), (5, &[50])],
        );
        let view = Unfolding::whole(&[1], &graph).view(&graph);
        check(&view);
        assert_eq!(view.nodes.len(), 5 + long.len());
        assert_eq!(decls(&view).len(), view.nodes.len(), "steps alone");
        assert_eq!(view.nodes.iter().map(|n| n.column).max(), Some(3));
    }

    #[test]
    fn shared_node_appears_once_and_survives_one_fold() {
        // 1 -> 2, 3 ; 2 -> 4 ; 3 -> 4
        let graph = Graph::new(&[(1, &[2, 3]), (2, &[4]), (3, &[4])], &[]);
        let mut u = Unfolding::new(&[1]);
        for id in [1, 2, 3] {
            u.toggle(Group::Project(id));
        }
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 2, 4, 3]);
        assert_eq!(view.edges.len(), 4);

        u.toggle(Group::Project(2));
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 2, 3, 4]);
        u.toggle(Group::Project(3));
        assert_eq!(decls(&u.view(&graph)), [1, 2, 3]);
    }

    #[test]
    fn a_cluster_goes_both_ways() {
        // 1 -> 2 -> 3 -> 4 -> library 50 ; 1 -> 5 -> 4 ; 6 -> 3
        let mut links = Links::default();
        for (user, used) in [(1, 2), (2, 3), (3, 4), (1, 5), (5, 4), (6, 3)] {
            links.add(user, used, false);
        }
        links.add(4, 50, true);
        let cluster = |id| {
            let mut all: Vec<_> = links.cluster(id).into_iter().collect();
            all.sort_unstable();
            all
        };
        use Tone::{Direct, Linked};
        assert_eq!(
            cluster(2),
            [
                (1, Direct),
                (2, Direct),
                (3, Direct),
                (4, Linked),
                (50, Linked)
            ]
        );
        assert_eq!(
            cluster(5),
            [(1, Direct), (4, Direct), (5, Direct), (50, Linked)],
            "3 also uses 4: apart"
        );
        let up = [1, 2, 3, 4, 5, 6, 50].map(|id| links.cluster(50).get(&id).copied());
        assert_eq!(up[3], Some(Direct));
        assert!(
            up.iter().all(Option::is_some),
            "a library entry has its users"
        );
        assert_eq!(links.levels(&[1]), 2, "the shortest way counts");
    }

    #[test]
    fn a_cycle_does_not_keep_itself_alive() {
        // 1 -> 2 -> 3 -> 2, 3 -> 1
        let graph = Graph::new(&[(1, &[2]), (2, &[3]), (3, &[2, 1])], &[]);
        let mut u = Unfolding::new(&[1]);
        for id in [1, 2, 3] {
            u.toggle(Group::Project(id));
        }
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 2, 3]);
        assert_eq!(view.edges.len(), 4);
        u.toggle(Group::Project(1));
        assert_eq!(decls(&u.view(&graph)), [1]);
        // What was open below was forgotten.
        u.toggle(Group::Project(1));
        assert_eq!(decls(&u.view(&graph)), [1, 2]);
    }

    #[test]
    fn homes_never_form_a_loop() {
        // 1 -> 2, 3 ; 2 -> 4 ; 3 -> 5 ; 4 -> 5 ; 5 -> 4
        let graph = Graph::new(
            &[(1, &[2, 3]), (2, &[4]), (3, &[5]), (4, &[5]), (5, &[4])],
            &[],
        );
        let mut u = Unfolding::new(&[1]);
        for id in [1, 2, 4, 5, 3] {
            u.toggle(Group::Project(id));
            check(&u.view(&graph));
        }
        // 4 loses its home. It is still reached through 3 and 5, whose home was 4.
        u.toggle(Group::Project(2));
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 2, 3, 5, 4]);
    }

    #[test]
    fn opening_never_moves_or_swaps_what_is_shown() {
        // Dense graph with cycles: i uses i*2, i*3, i*5, i+7, modulo 60.
        let lists: Vec<(DeclId, Vec<DeclId>)> = (0..60)
            .map(|i| (i, vec![i * 2 % 60, i * 3 % 60, i * 5 % 60, (i + 7) % 60]))
            .collect();
        let edges: Vec<(DeclId, &[DeclId])> =
            lists.iter().map(|(i, l)| (*i, l.as_slice())).collect();
        let graph = Graph::new(&edges, &[]);
        let mut u = Unfolding::new(&[1]);
        let mut before = u.view(&graph);
        for step in 0..40 {
            let closed: Vec<DeclId> = decls(&before)
                .into_iter()
                .filter(|id| !u.is_open(Group::Project(*id)))
                .collect();
            let Some(id) = closed.get(step * 7 % closed.len().max(1)) else {
                break;
            };
            u.toggle(Group::Project(*id));
            let after = u.view(&graph);
            check(&after);
            let kept: Vec<NodeKey> = after
                .nodes
                .iter()
                .map(|n| n.key)
                .filter(|k| before.index.contains_key(k))
                .collect();
            let old: Vec<NodeKey> = before.nodes.iter().map(|n| n.key).collect();
            assert_eq!(kept, old);
            for node in &before.nodes {
                assert_eq!(after.get(node.key).unwrap().column, node.column);
            }
            before = after;
        }
        assert!(before.nodes.len() > 30);
    }

    #[test]
    fn long_lists_open_by_pages() {
        let list: Vec<DeclId> = (10..40).collect();
        let graph = Graph::new(&[(1, &list)], &[]);
        let group = Group::Project(1);
        let mut u = Unfolding::new(&[1]);
        u.toggle(group);
        let view = u.view(&graph);
        assert_eq!(decls(&view).len(), 1 + PAGE);
        assert_eq!(view.get(NodeKey::More(group)).unwrap().count, 30 - PAGE);
        u.more(group);
        u.more(group);
        let view = u.view(&graph);
        assert_eq!(decls(&view).len(), 31);
        assert!(view.get(NodeKey::More(group)).is_none());
    }

    #[test]
    fn library_is_one_node_until_opened() {
        let lib: Vec<DeclId> = (100..120).collect();
        let graph = Graph::new(&[(1, &[2])], &[(1, &lib), (2, &[100])]);
        let mut u = Unfolding::new(&[1]);
        u.toggle(Group::Project(1));
        let view = u.view(&graph);
        assert_eq!(decls(&view), [1, 2]);
        assert_eq!(view.get(NodeKey::Library(1)).unwrap().count, 20);
        u.toggle(Group::Library(1));
        u.toggle(Group::Project(2));
        u.toggle(Group::Library(2));
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view).len(), 2 + PAGE);
        // 100 is shared: one node, two edges.
        let shared = view.index[&NodeKey::Decl(100)];
        assert_eq!(view.edges.iter().filter(|(_, b)| *b == shared).count(), 2);
    }

    #[test]
    fn a_path_shows_only_its_steps() {
        let list: Vec<DeclId> = (10..40).collect();
        let graph = Graph::new(
            &[(1, &list), (35, &[50, 51])],
            &[(1, &[90]), (50, &[91, 92])],
        );
        let mut u = Unfolding::new(&[1]);
        u.reveal(&[1, 35, 50], &graph);
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 35, 50]);
        assert_eq!(
            view.get(NodeKey::More(Group::Project(1))).unwrap().count,
            29
        );
        assert!(view.get(NodeKey::Library(1)).is_none());
        // The next page gives the first entries and keeps the revealed one.
        u.more(Group::Project(1));
        let view = u.view(&graph);
        assert_eq!(
            view.get(NodeKey::More(Group::Project(1))).unwrap().count,
            17
        );
        assert!(view.get(NodeKey::Decl(35)).is_some());
        assert!(view.get(NodeKey::Library(1)).is_some());
        // A library leaf at the end of the path.
        u.reveal(&[1, 35, 50, 92], &graph);
        let view = u.view(&graph);
        check(&view);
        assert_eq!(view.get(NodeKey::Decl(92)).unwrap().column, 4);
    }

    #[test]
    fn several_roots_and_a_start_apart() {
        let graph = Graph::new(&[(1, &[2, 3]), (2, &[3])], &[]);
        let mut u = Unfolding::new(&[1, 2]);
        u.toggle(Group::Project(1));
        let view = u.view(&graph);
        check(&view);
        assert_eq!(decls(&view), [1, 3, 2]);
        u.reveal(&[7], &graph);
        assert_eq!(decls(&u.view(&graph)), [1, 3, 2, 7]);
        assert!(Unfolding::new(&[]).view(&graph).nodes.is_empty());
    }

    #[test]
    fn history() {
        let mut h = History::default();
        assert_eq!(h.back(), None);
        for id in [1, 2, 2, 3] {
            h.push(id);
        }
        assert_eq!(h.back(), Some(2));
        assert_eq!(h.back(), Some(1));
        assert_eq!(h.back(), None);
        assert_eq!(h.forward(), Some(2));
        h.push(9);
        assert!(!h.can_go_forward());
        assert_eq!(h.back(), Some(2));
    }
}
