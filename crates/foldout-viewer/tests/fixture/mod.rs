//! Builds small databases for the tests and a large one for the load check.
//! Shared by the unit tests and by `examples/fixtures.rs`.

#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use rusqlite::{Connection, params};

pub const SCHEMA: &str = include_str!("../../../foldout-core/schema.sql");

#[derive(Clone, Default)]
pub struct Decl {
    pub name: String,
    pub kind: &'static str,
    pub tag: Option<&'static str>,
    pub module: String,
    pub external: bool,
    pub root: bool,
    pub line: i64,
    pub statement: Option<String>,
    pub value: Option<String>,
    pub doc: Option<String>,
    pub source: Option<String>,
    pub hash: Option<String>,
    pub twin: Option<String>,
    pub axioms: Option<String>,
    pub fr: Option<String>,
    pub en: Option<String>,
    /// `statement_json`
    pub tree: Option<String>,
}

#[derive(Default)]
pub struct Fixture {
    pub title: String,
    /// Module, text at the top of its file.
    pub files: Vec<(String, String)>,
    /// More rows of the `meta` table.
    pub meta: Vec<(String, String)>,
    pub version: String,
    pub decls: Vec<Decl>,
    /// user, used, in the statement
    pub deps: Vec<(usize, usize, bool)>,
    /// Exact transitive counts cost too much on the large one.
    pub exact: bool,
    pub betweenness: bool,
    index: HashMap<String, usize>,
}

pub fn display(name: &str) -> &str {
    match name.strip_prefix("_private.") {
        Some(rest) => rest.split_once(".0.").map_or(name, |(_, d)| d),
        None => name,
    }
}

impl Fixture {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.into(),
            version: "1".into(),
            exact: true,
            betweenness: true,
            ..Self::default()
        }
    }

    pub fn meta(&mut self, rows: &[(&str, &str)]) {
        let rows = rows.iter().map(|(k, v)| (k.to_string(), v.to_string()));
        self.meta.extend(rows);
    }

    pub fn add(&mut self, decl: Decl) -> usize {
        let i = self.decls.len();
        self.index.insert(decl.name.clone(), i);
        self.decls.push(decl);
        i
    }

    pub fn get(&mut self, name: &str) -> &mut Decl {
        let i = self.index[name];
        &mut self.decls[i]
    }

    /// `used` holds names. A leading `*` marks a mention in the statement.
    pub fn link(&mut self, user: &str, used: &[&str]) {
        let from = self.index[user];
        for name in used {
            let (plain, stated) = match name.strip_prefix('*') {
                Some(rest) => (rest, true),
                None => (*name, false),
            };
            let to = *self
                .index
                .get(plain)
                .unwrap_or_else(|| panic!("unknown name {plain}"));
            self.deps.push((from, to, stated));
        }
    }

    pub fn write(&self, path: &Path) {
        let _ = std::fs::remove_file(path);
        let mut conn = Connection::open(path).unwrap();
        conn.pragma_update(None, "synchronous", "OFF").unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        self.fill(&mut conn);
    }

    fn fill(&self, conn: &mut Connection) {
        let tx = conn.transaction().unwrap();
        let roots: Vec<&str> = self
            .decls
            .iter()
            .filter(|d| d.root)
            .map(|d| d.name.as_str())
            .collect();
        for (key, value) in [
            ("format_version", self.version.clone()),
            ("title", self.title.clone()),
            ("lean_version", "4.27.0".into()),
            ("roots", serde_json::to_string(&roots).unwrap()),
            ("project", "[\"Primes\"]".into()),
            ("source_url", "https://example.org/primes".into()),
            ("source_license", "Apache-2.0".into()),
            ("foldout_version", "0.1.0".into()),
        ] {
            tx.execute("INSERT INTO meta VALUES (?1, ?2)", params![key, value])
                .unwrap();
        }
        for (name, doc) in &self.files {
            tx.execute("INSERT INTO module VALUES (?1, ?2)", params![name, doc])
                .unwrap();
        }
        for (key, value) in &self.meta {
            tx.execute("INSERT INTO meta VALUES (?1, ?2)", params![key, value])
                .unwrap();
        }
        {
            let mut decl = tx
                .prepare(
                    "INSERT INTO decl VALUES
                     (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?18,?15,?16,?17)",
                )
                .unwrap();
            let mut summary = tx
                .prepare("INSERT INTO summary VALUES (?1, ?2, ?3, 'auto', NULL)")
                .unwrap();
            for (i, d) in self.decls.iter().enumerate() {
                let id = i as i64 + 1;
                let line = (d.line > 0).then_some(d.line);
                decl.execute(params![
                    id,
                    d.name,
                    display(&d.name),
                    d.kind,
                    d.tag,
                    d.module,
                    d.external,
                    d.root,
                    line,
                    line.map(|l| l + 4),
                    d.statement,
                    d.value,
                    d.doc,
                    d.source,
                    d.hash,
                    d.twin,
                    d.axioms,
                    d.tree
                ])
                .unwrap();
                for (lang, text) in [("fr", &d.fr), ("en", &d.en)] {
                    if let Some(text) = text {
                        summary.execute(params![id, lang, text]).unwrap();
                    }
                }
            }
            let mut dep = tx
                .prepare("INSERT OR IGNORE INTO dep VALUES (?1, ?2, ?3)")
                .unwrap();
            for (a, b, stated) in &self.deps {
                dep.execute(params![*a as i64 + 1, *b as i64 + 1, stated])
                    .unwrap();
            }
            let mut metric = tx
                .prepare("INSERT INTO metric VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)")
                .unwrap();
            for m in self.metrics() {
                metric
                    .execute(params![
                        m.id as i64 + 1,
                        m.idom.map(|d| d as i64 + 1),
                        m.dom_size as i64,
                        m.dom_depth as i64,
                        m.betweenness,
                        m.used_by as i64,
                        m.downstream as i64,
                        m.uses as i64,
                        m.upstream as i64
                    ])
                    .unwrap();
            }
        }
        tx.commit().unwrap();
    }

    fn metrics(&self) -> Vec<Metric> {
        let n = self.decls.len();
        let mut down: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut up: Vec<Vec<usize>> = vec![Vec::new(); n];
        let unique: BTreeSet<(usize, usize)> = self.deps.iter().map(|d| (d.0, d.1)).collect();
        for (a, b) in unique {
            if !self.decls[a].external && !self.decls[b].external {
                down[a].push(b);
                up[b].push(a);
            }
        }
        let idom = self.dominators(&down, &up);
        let mut out: Vec<Metric> = (0..n)
            .filter(|&i| !self.decls[i].external)
            .map(|i| Metric {
                id: i,
                idom: idom[i],
                used_by: up[i].len(),
                uses: down[i].len(),
                ..Metric::default()
            })
            .collect();
        let position: HashMap<usize, usize> =
            out.iter().enumerate().map(|(p, m)| (m.id, p)).collect();
        for p in 0..out.len() {
            let mut at = out[p].idom;
            let mut depth = 0;
            while let Some(d) = at {
                let q = position[&d];
                out[q].dom_size += 1;
                depth += 1;
                at = out[q].idom;
            }
            out[p].dom_depth = depth;
        }
        for m in &mut out {
            if self.exact {
                m.downstream = reach(&up, m.id);
                m.upstream = reach(&down, m.id);
            } else {
                m.downstream = m.used_by * 9 + m.id % 40;
                m.upstream = m.uses * 11 + (n - m.id) % 60;
            }
            // Not the real value: same order of magnitude, zero at both ends.
            m.betweenness = self.betweenness.then(|| {
                (m.downstream as f64 * m.upstream as f64) / (n as f64 * n as f64).max(1.0)
            });
        }
        out
    }

    /// Cooper, Harvey, Kennedy. The virtual root is `n`.
    fn dominators(&self, down: &[Vec<usize>], up: &[Vec<usize>]) -> Vec<Option<usize>> {
        let n = down.len();
        let roots: Vec<usize> = (0..n).filter(|&i| self.decls[i].root).collect();
        let mut order = Vec::new();
        let mut seen = vec![false; n];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for &root in &roots {
            if std::mem::replace(&mut seen[root], true) {
                continue;
            }
            stack.push((root, 0));
            while let Some((v, k)) = stack.pop() {
                if let Some(&w) = down[v].get(k) {
                    stack.push((v, k + 1));
                    if !std::mem::replace(&mut seen[w], true) {
                        stack.push((w, 0));
                    }
                } else {
                    order.push(v);
                }
            }
        }
        let mut post = vec![usize::MAX; n + 1];
        for (p, &v) in order.iter().enumerate() {
            post[v] = p;
        }
        post[n] = order.len();
        let mut idom = vec![usize::MAX; n + 1];
        idom[n] = n;
        let mut changed = true;
        while changed {
            changed = false;
            for &v in order.iter().rev() {
                let mut new = if roots.contains(&v) { n } else { usize::MAX };
                for &p in &up[v] {
                    if idom[p] == usize::MAX {
                        continue;
                    }
                    if new == usize::MAX {
                        new = p;
                        continue;
                    }
                    let (mut a, mut b) = (p, new);
                    while a != b {
                        while post[a] < post[b] {
                            a = idom[a];
                        }
                        while post[b] < post[a] {
                            b = idom[b];
                        }
                    }
                    new = a;
                }
                if idom[v] != new {
                    idom[v] = new;
                    changed = true;
                }
            }
        }
        (0..n).map(|v| (idom[v] < n).then_some(idom[v])).collect()
    }
}

#[derive(Default)]
struct Metric {
    id: usize,
    idom: Option<usize>,
    dom_size: usize,
    dom_depth: usize,
    betweenness: Option<f64>,
    used_by: usize,
    downstream: usize,
    uses: usize,
    upstream: usize,
}

fn reach(next: &[Vec<usize>], from: usize) -> usize {
    let mut seen = BTreeSet::from([from]);
    let mut stack = vec![from];
    while let Some(v) = stack.pop() {
        for &w in &next[v] {
            if seen.insert(w) {
                stack.push(w);
            }
        }
    }
    seen.len() - 1
}

fn lib(f: &mut Fixture, name: &str, kind: &'static str, module: &str, statement: &str) {
    f.add(Decl {
        name: name.into(),
        kind,
        module: module.into(),
        external: true,
        statement: Some(statement.into()),
        ..Decl::default()
    });
}

/// A proof that there are infinitely many primes of the form 4k + 3.
/// About 40 declarations: private names, a cycle, library leaves, readings in both languages.
pub fn small() -> Fixture {
    let mut f = Fixture::new("Primes of the form 4k + 3");
    let p = |name: &str, kind: &'static str, line: i64, statement: &str, fr: &str, en: &str| Decl {
        name: name.into(),
        kind,
        module: if line < 100 {
            "Primes.Basic".into()
        } else {
            "Primes.Main".into()
        },
        line: line % 100 + 7,
        statement: Some(statement.into()),
        fr: (!fr.is_empty()).then(|| fr.into()),
        en: (!en.is_empty()).then(|| en.into()),
        source: Some(format!(
            "/-- {name} -/\n{} {statement} := by\n  intro h\n  simp only [Nat.add_mod] at h\n  omega",
            if kind == "def" { "def" } else { "theorem" }
        )),
        ..Decl::default()
    };

    f.add(p(
        "Primes.infinite_primes_three_mod_four",
        "theorem",
        120,
        "theorem Primes.infinite_primes_three_mod_four (n : ℕ) :\n    ∃ p, n < p ∧ Nat.Prime p ∧ p % 4 = 3",
        "Soit `n` un élément de `ℕ`.\nAlors il existe `p` tel que :\n- `n < p`\n- `Nat.Prime p`\n- `p % 4 = 3`",
        "Let `n` be an element of `ℕ`.\nThen there exists `p` such that:\n- `n < p`\n- `Nat.Prime p`\n- `p % 4 = 3`",
    ));
    {
        let root = f.get("Primes.infinite_primes_three_mod_four");
        root.root = true;
        root.axioms = Some("[\"Classical.choice\",\"Quot.sound\",\"propext\"]".into());
        root.doc = Some(
            "There are infinitely many primes of the form `4k + 3`. The proof follows Euclid: take the product of the known ones, multiply by four, subtract one.".into(),
        );
    }
    let theorems = [
        (
            "Primes.exists_new_prime_factor",
            121,
            "(s : Finset ℕ) (hs : ∀ q ∈ s, IsThreeMod q) :\n    ∃ p, p ∉ s ∧ IsThreeMod p",
            "Soit `s` un élément de `Finset ℕ`.\nHypothèse `hs` : pour tout `q` de `s`, `IsThreeMod q`.\nAlors il existe `p` tel que :\n- `p ∉ s`\n- `IsThreeMod p`",
            "Let `s` be an element of `Finset ℕ`.\nHypothesis `hs`: for every `q` in `s`, `IsThreeMod q`.\nThen there exists `p` such that:\n- `p ∉ s`\n- `IsThreeMod p`",
        ),
        (
            "Primes.euclidNumber_mod_four",
            130,
            "(s : Finset ℕ) : euclidNumber s % 4 = 3",
            "Soit `s` un élément de `Finset ℕ`.\nAlors `euclidNumber s % 4 = 3`.",
            "Let `s` be an element of `Finset ℕ`.\nThen `euclidNumber s % 4 = 3`.",
        ),
        (
            "Primes.euclidNumber_pos",
            134,
            "(s : Finset ℕ) : 0 < euclidNumber s",
            "Soit `s` un élément de `Finset ℕ`.\nAlors `0 < euclidNumber s`.",
            "",
        ),
        (
            "Primes.exists_factor_three_mod_four",
            140,
            "{m : ℕ} (hm : m % 4 = 3) : ∃ p, p ∣ m ∧ IsThreeMod p",
            "Soit `m` un élément de `ℕ`.\nHypothèse `hm` : `m % 4 = 3`.\nAlors il existe `p` tel que :\n- `p ∣ m`\n- `IsThreeMod p`",
            "Let `m` be an element of `ℕ`.\nHypothesis `hm`: `m % 4 = 3`.\nThen there exists `p` such that:\n- `p ∣ m`\n- `IsThreeMod p`",
        ),
        (
            "_private.Primes.Main.0.Primes.factor_not_mem_of_dvd_euclidNumber",
            151,
            "{s : Finset ℕ} {p : ℕ} (hp : Nat.Prime p) (h : p ∣ euclidNumber s) : p ∉ s",
            "",
            "",
        ),
        (
            "_private.Primes.Main.0.Primes.strong_induction_step",
            160,
            "{m : ℕ} (ih : ∀ k < m, k % 4 = 3 → ∃ p, p ∣ k ∧ IsThreeMod p) : m % 4 = 3 → ∃ p, p ∣ m ∧ IsThreeMod p",
            "",
            "",
        ),
        (
            "Primes.odd_of_three_mod_four",
            10,
            "{m : ℕ} (h : m % 4 = 3) : m % 2 = 1",
            "Soit `m` un élément de `ℕ`.\nHypothèse `h` : `m % 4 = 3`.\nAlors `m % 2 = 1`.",
            "Let `m` be an element of `ℕ`.\nHypothesis `h`: `m % 4 = 3`.\nThen `m % 2 = 1`.",
        ),
        (
            "Primes.mul_mod_four_eq_one",
            14,
            "{a b : ℕ} (ha : a % 4 = 1) (hb : b % 4 = 1) : a * b % 4 = 1",
            "Soient `a` et `b` des éléments de `ℕ`.\nHypothèse `ha` : `a % 4 = 1`.\nHypothèse `hb` : `b % 4 = 1`.\nAlors `a * b % 4 = 1`.",
            "Let `a` and `b` be elements of `ℕ`.\nHypothesis `ha`: `a % 4 = 1`.\nHypothesis `hb`: `b % 4 = 1`.\nThen `a * b % 4 = 1`.",
        ),
        (
            "Primes.prod_mod_four_eq_one",
            20,
            "(l : List ℕ) (h : ∀ a ∈ l, a % 4 = 1) : l.prod % 4 = 1",
            "Soit `l` un élément de `List ℕ`.\nHypothèse `h` : pour tout `a` de `l`, `a % 4 = 1`.\nAlors `l.prod % 4 = 1`.",
            "",
        ),
        (
            "Primes.mod_four_cases_of_odd",
            26,
            "{m : ℕ} (h : m % 2 = 1) : m % 4 = 1 ∨ m % 4 = 3",
            "Soit `m` un élément de `ℕ`.\nHypothèse `h` : `m % 2 = 1`.\nAlors l'un au moins est vrai :\n- `m % 4 = 1`\n- `m % 4 = 3`",
            "Let `m` be an element of `ℕ`.\nHypothesis `h`: `m % 2 = 1`.\nThen at least one holds:\n- `m % 4 = 1`\n- `m % 4 = 3`",
        ),
        (
            "Primes.prime_ne_two_odd",
            31,
            "{p : ℕ} (hp : Nat.Prime p) (h : p ≠ 2) : p % 2 = 1",
            "",
            "",
        ),
        (
            "Primes.exists_prime_factor",
            36,
            "{n : ℕ} (hn : n ≠ 1) : ∃ p, Nat.Prime p ∧ p ∣ n",
            "Soit `n` un élément de `ℕ`.\nHypothèse `hn` : `n ≠ 1`.\nAlors il existe `p` tel que :\n- `Nat.Prime p`\n- `p ∣ n`",
            "Let `n` be an element of `ℕ`.\nHypothesis `hn`: `n ≠ 1`.\nThen there exists `p` such that:\n- `Nat.Prime p`\n- `p ∣ n`",
        ),
        (
            "Primes.not_dvd_sub_one",
            41,
            "{p k : ℕ} (hp : 1 < p) (h : p ∣ k) : ¬ p ∣ k - 1",
            "",
            "",
        ),
        (
            "Primes.dvd_four_mul_prod",
            47,
            "{s : Finset ℕ} {p : ℕ} (h : p ∈ s) : p ∣ 4 * ∏ q ∈ s, q",
            "",
            "",
        ),
        (
            "Primes.IsThreeMod.prime",
            52,
            "{p : ℕ} (h : IsThreeMod p) : Nat.Prime p",
            "",
            "",
        ),
        (
            "Primes.IsThreeMod.mod_eq",
            55,
            "{p : ℕ} (h : IsThreeMod p) : p % 4 = 3",
            "",
            "",
        ),
        (
            "Primes.IsThreeMod.ne_two",
            58,
            "{p : ℕ} (h : IsThreeMod p) : p ≠ 2",
            "",
            "",
        ),
        (
            "Primes.setOf_infinite",
            125,
            "{p | IsThreeMod p}.Infinite",
            "`{p | IsThreeMod p}.Infinite`.",
            "`{p | IsThreeMod p}.Infinite`.",
        ),
        (
            "Primes.bounded_of_finite",
            127,
            "{s : Set ℕ} (h : s.Finite) : ∃ n, ∀ p ∈ s, p ≤ n",
            "",
            "",
        ),
        (
            "Primes.four_mul_sub_one_mod",
            62,
            "{k : ℕ} (hk : 0 < k) : (4 * k - 1) % 4 = 3",
            "",
            "",
        ),
        (
            "Primes.prod_pos_of_primes",
            66,
            "{s : Finset ℕ} (h : ∀ q ∈ s, Nat.Prime q) : 0 < ∏ q ∈ s, q",
            "",
            "",
        ),
    ];
    for (name, line, statement, fr, en) in theorems {
        let head = format!("theorem {}", display(name));
        let sep = if statement.starts_with(['(', '{']) && !statement.starts_with("{p |") {
            " "
        } else {
            " : "
        };
        f.add(p(
            name,
            "theorem",
            line,
            &format!("{head}{sep}{statement}"),
            fr,
            en,
        ));
    }
    let defs = [
        (
            "Primes.IsThreeMod",
            3,
            "def Primes.IsThreeMod (p : ℕ) : Prop",
            "Nat.Prime p ∧ p % 4 = 3",
            "Pour `p` dans `ℕ`, `IsThreeMod p` signifie :\n- `Nat.Prime p`\n- `p % 4 = 3`",
            "For `p` in `ℕ`, `IsThreeMod p` means:\n- `Nat.Prime p`\n- `p % 4 = 3`",
        ),
        (
            "Primes.euclidNumber",
            105,
            "def Primes.euclidNumber (s : Finset ℕ) : ℕ",
            "4 * ∏ q ∈ s, q - 1",
            "Pour `s` dans `Finset ℕ`, `euclidNumber s` est un élément de `ℕ`.",
            "For `s` in `Finset ℕ`, `euclidNumber s` is an element of `ℕ`.",
        ),
        (
            "Primes.threeModBelow",
            108,
            "def Primes.threeModBelow (n : ℕ) : Finset ℕ",
            "{p ∈ Finset.range (n + 1) | IsThreeMod p}",
            "",
            "",
        ),
    ];
    for (name, line, statement, value, fr, en) in defs {
        let mut d = p(name, "def", line, statement, fr, en);
        d.value = Some(value.into());
        f.add(d);
    }
    let mut d = p(
        "Primes.decidableIsThreeMod",
        "def",
        6,
        "instance Primes.decidableIsThreeMod : DecidablePred IsThreeMod",
        "",
        "",
    );
    d.tag = Some("instance");
    f.add(d);
    let mut d = p(
        "Primes.Factorisation",
        "inductive",
        70,
        "structure Primes.Factorisation (n : ℕ) : Type",
        "",
        "",
    );
    d.tag = Some("structure");
    d.doc = Some("A list of primes whose product is `n`.".into());
    f.add(d);
    f.add(p("Primes.Factorisation.mk", "ctor", 70, "Primes.Factorisation.mk {n : ℕ} (factors : List ℕ) (prime : ∀ p ∈ factors, Nat.Prime p) (prod_eq : factors.prod = n) : Factorisation n", "", ""));
    f.add(p(
        "Primes.Factorisation.factors",
        "def",
        71,
        "Primes.Factorisation.factors {n : ℕ} (self : Factorisation n) : List ℕ",
        "",
        "",
    ));
    f.add(p(
        "Primes.factorisationOf",
        "def",
        80,
        "noncomputable def Primes.factorisationOf (n : ℕ) (hn : 0 < n) : Factorisation n",
        "",
        "",
    ));
    f.get("Primes.exists_prime_factor").twin = Some("Nat.exists_prime_and_dvd".into());
    f.get("Primes.exists_prime_factor").hash = Some("00c0ffee00c0ffee".into());

    for (name, kind, module, statement) in [
        ("Nat", "inductive", "Init.Prelude", "inductive Nat : Type"),
        (
            "Nat.Prime",
            "def",
            "Mathlib.Data.Nat.Prime.Defs",
            "def Nat.Prime (p : ℕ) : Prop",
        ),
        (
            "Nat.exists_prime_and_dvd",
            "theorem",
            "Mathlib.Data.Nat.Prime.Basic",
            "theorem Nat.exists_prime_and_dvd {n : ℕ} (hn : n ≠ 1) : ∃ p, Nat.Prime p ∧ p ∣ n",
        ),
        (
            "Nat.Prime.eq_one_or_self_of_dvd",
            "theorem",
            "Mathlib.Data.Nat.Prime.Basic",
            "theorem Nat.Prime.eq_one_or_self_of_dvd {p : ℕ} (pp : Nat.Prime p) (a : ℕ) (h : a ∣ p) : a = 1 ∨ a = p",
        ),
        (
            "Nat.Prime.two_le",
            "theorem",
            "Mathlib.Data.Nat.Prime.Defs",
            "theorem Nat.Prime.two_le {p : ℕ} : Nat.Prime p → 2 ≤ p",
        ),
        (
            "Nat.strong_induction_on",
            "theorem",
            "Mathlib.Init.Data.Nat.Lemmas",
            "theorem Nat.strong_induction_on {p : ℕ → Prop} (n : ℕ) (h : ∀ n, (∀ m < n, p m) → p n) : p n",
        ),
        (
            "Nat.mul_mod",
            "theorem",
            "Init.Data.Nat.Lemmas",
            "theorem Nat.mul_mod (a b n : ℕ) : a * b % n = (a % n) * (b % n) % n",
        ),
        (
            "Nat.add_mod",
            "theorem",
            "Init.Data.Nat.Lemmas",
            "theorem Nat.add_mod (a b n : ℕ) : (a + b) % n = ((a % n) + (b % n)) % n",
        ),
        (
            "Nat.dvd_sub",
            "theorem",
            "Init.Data.Nat.Dvd",
            "theorem Nat.dvd_sub {k m n : ℕ} (h₁ : k ∣ m) (h₂ : k ∣ n) : k ∣ m - n",
        ),
        (
            "Finset",
            "inductive",
            "Mathlib.Data.Finset.Defs",
            "structure Finset (α : Type u_4) : Type u_4",
        ),
        (
            "Finset.prod",
            "def",
            "Mathlib.Algebra.BigOperators.Group.Finset.Defs",
            "def Finset.prod {ι : Type u_1} {M : Type u_3} [CommMonoid M] (s : Finset ι) (f : ι → M) : M",
        ),
        (
            "Finset.dvd_prod_of_mem",
            "theorem",
            "Mathlib.Algebra.BigOperators.Basic",
            "theorem Finset.dvd_prod_of_mem {ι : Type u_1} {M : Type u_4} [CommMonoid M] (f : ι → M) {a : ι} {s : Finset ι} (ha : a ∈ s) : f a ∣ ∏ i ∈ s, f i",
        ),
        (
            "Finset.mem_filter",
            "theorem",
            "Mathlib.Data.Finset.Filter",
            "theorem Finset.mem_filter {α : Type u_1} {p : α → Prop} [DecidablePred p] {s : Finset α} {a : α} : a ∈ Finset.filter p s ↔ a ∈ s ∧ p a",
        ),
        (
            "Finset.mem_range",
            "theorem",
            "Mathlib.Data.Finset.Range",
            "theorem Finset.mem_range {n m : ℕ} : m ∈ Finset.range n ↔ m < n",
        ),
        (
            "Finset.range",
            "def",
            "Mathlib.Data.Finset.Range",
            "def Finset.range (n : ℕ) : Finset ℕ",
        ),
        (
            "Finset.prod_pos",
            "theorem",
            "Mathlib.Algebra.Order.BigOperators.Ring.Finset",
            "theorem Finset.prod_pos (h0 : ∀ i ∈ s, 0 < f i) : 0 < ∏ i ∈ s, f i",
        ),
        (
            "List.prod_cons",
            "theorem",
            "Mathlib.Algebra.BigOperators.Group.List.Defs",
            "theorem List.prod_cons {M : Type u_4} [Monoid M] {l : List M} {a : M} : (a :: l).prod = a * l.prod",
        ),
        (
            "Set.Infinite",
            "def",
            "Mathlib.Data.Set.Finite.Defs",
            "def Set.Infinite {α : Type u} (s : Set α) : Prop",
        ),
        (
            "Set.Finite.bddAbove",
            "theorem",
            "Mathlib.Order.Bounds.Basic",
            "theorem Set.Finite.bddAbove {α : Type u} [Preorder α] [IsDirected α (· ≤ ·)] [Nonempty α] {s : Set α} (hs : s.Finite) : BddAbove s",
        ),
        (
            "not_lt",
            "theorem",
            "Mathlib.Order.Defs.LinearOrder",
            "theorem not_lt {α : Type u_1} [LinearOrder α] {a b : α} : ¬a < b ↔ b ≤ a",
        ),
        (
            "lt_of_lt_of_le",
            "theorem",
            "Mathlib.Order.Defs.PartialOrder",
            "theorem lt_of_lt_of_le {α : Type u_1} [Preorder α] {a b c : α} (hab : a < b) (hbc : b ≤ c) : a < c",
        ),
        (
            "And.intro",
            "ctor",
            "Init.Prelude",
            "And.intro {a b : Prop} (left : a) (right : b) : a ∧ b",
        ),
        (
            "Exists.intro",
            "ctor",
            "Init.Core",
            "Exists.intro {α : Sort u} {p : α → Prop} (w : α) (h : p w) : Exists p",
        ),
        (
            "propext",
            "axiom",
            "Init.Core",
            "axiom propext {a b : Prop} : (a ↔ b) → a = b",
        ),
    ] {
        lib(&mut f, name, kind, module, statement);
    }

    let fact = "_private.Primes.Main.0.Primes.factor_not_mem_of_dvd_euclidNumber";
    let step = "_private.Primes.Main.0.Primes.strong_induction_step";
    for (user, used) in [
        (
            "Primes.infinite_primes_three_mod_four",
            vec![
                "*Nat",
                "*Nat.Prime",
                "Primes.exists_new_prime_factor",
                "Primes.threeModBelow",
                "Primes.IsThreeMod",
                "Primes.setOf_infinite",
                "Primes.IsThreeMod.prime",
                "Primes.IsThreeMod.mod_eq",
                "not_lt",
                "Finset.mem_filter",
                "Finset.mem_range",
                "And.intro",
                "Exists.intro",
                "lt_of_lt_of_le",
                "propext",
                "Nat.add_mod",
                "Nat.Prime.two_le",
                "Finset.range",
            ],
        ),
        (
            "Primes.setOf_infinite",
            vec![
                "*Primes.IsThreeMod",
                "*Set.Infinite",
                "Primes.bounded_of_finite",
                "Primes.exists_new_prime_factor",
            ],
        ),
        ("Primes.bounded_of_finite", vec!["Set.Finite.bddAbove"]),
        (
            "Primes.exists_new_prime_factor",
            vec![
                "*Primes.IsThreeMod",
                "*Finset",
                "*Nat",
                "Primes.euclidNumber",
                "Primes.euclidNumber_mod_four",
                "Primes.exists_factor_three_mod_four",
                fact,
                "Exists.intro",
                "And.intro",
            ],
        ),
        (
            "Primes.euclidNumber",
            vec!["*Finset", "*Nat", "Finset.prod"],
        ),
        (
            "Primes.euclidNumber_mod_four",
            vec![
                "*Primes.euclidNumber",
                "Primes.four_mul_sub_one_mod",
                "Primes.prod_pos_of_primes",
            ],
        ),
        (
            "Primes.euclidNumber_pos",
            vec!["*Primes.euclidNumber", "Primes.euclidNumber_mod_four"],
        ),
        (
            "Primes.prod_pos_of_primes",
            vec![
                "*Nat.Prime",
                "*Finset.prod",
                "Finset.prod_pos",
                "Nat.Prime.two_le",
            ],
        ),
        ("Primes.four_mul_sub_one_mod", vec!["Nat.add_mod"]),
        (
            "Primes.exists_factor_three_mod_four",
            vec!["*Primes.IsThreeMod", step, "Nat.strong_induction_on"],
        ),
        (
            step,
            vec![
                "*Primes.IsThreeMod",
                "Primes.exists_prime_factor",
                "Primes.prod_mod_four_eq_one",
                "Primes.mod_four_cases_of_odd",
                "Primes.odd_of_three_mod_four",
                "Primes.prime_ne_two_odd",
                "Primes.factorisationOf",
                "Primes.Factorisation.factors",
                "Primes.mul_mod_four_eq_one",
            ],
        ),
        (
            fact,
            vec![
                "*Primes.euclidNumber",
                "*Nat.Prime",
                "Primes.not_dvd_sub_one",
                "Primes.dvd_four_mul_prod",
                "Primes.euclidNumber_pos",
                "Nat.Prime.two_le",
            ],
        ),
        ("Primes.not_dvd_sub_one", vec!["Nat.dvd_sub"]),
        (
            "Primes.dvd_four_mul_prod",
            vec!["*Finset.prod", "Finset.dvd_prod_of_mem"],
        ),
        (
            "Primes.exists_prime_factor",
            vec!["*Nat.Prime", "Nat.exists_prime_and_dvd"],
        ),
        (
            "Primes.prod_mod_four_eq_one",
            vec!["Primes.mul_mod_four_eq_one", "List.prod_cons"],
        ),
        ("Primes.mul_mod_four_eq_one", vec!["Nat.mul_mod"]),
        (
            "Primes.prime_ne_two_odd",
            vec!["*Nat.Prime", "Nat.Prime.eq_one_or_self_of_dvd"],
        ),
        ("Primes.odd_of_three_mod_four", vec!["Nat.add_mod"]),
        ("Primes.IsThreeMod", vec!["*Nat", "Nat.Prime"]),
        (
            "Primes.IsThreeMod.prime",
            vec!["*Primes.IsThreeMod", "*Nat.Prime"],
        ),
        ("Primes.IsThreeMod.mod_eq", vec!["*Primes.IsThreeMod"]),
        (
            "Primes.IsThreeMod.ne_two",
            vec!["*Primes.IsThreeMod", "Primes.IsThreeMod.mod_eq"],
        ),
        (
            "Primes.threeModBelow",
            vec![
                "*Finset",
                "Primes.IsThreeMod",
                "Primes.decidableIsThreeMod",
                "Finset.range",
            ],
        ),
        ("Primes.decidableIsThreeMod", vec!["*Primes.IsThreeMod"]),
        // A cycle, as merged compiler names can make.
        (
            "Primes.Factorisation",
            vec!["Primes.Factorisation.mk", "Nat"],
        ),
        (
            "Primes.Factorisation.mk",
            vec!["*Primes.Factorisation", "*Nat.Prime"],
        ),
        (
            "Primes.Factorisation.factors",
            vec!["*Primes.Factorisation", "Primes.factorisationOf"],
        ),
        (
            "Primes.factorisationOf",
            vec![
                "*Primes.Factorisation",
                "Primes.Factorisation.mk",
                "Primes.Factorisation.factors",
                "Primes.exists_prime_factor",
            ],
        ),
    ] {
        f.link(user, &used);
    }
    f
}

/// Extreme values: long names and texts, missing columns, a doubtful axiom.
pub fn odd() -> Fixture {
    let mut f = Fixture::new(
        "Odd values, a rather long title that must not push the buttons out of the top bar",
    );
    let long = format!("Odd.{}", "a_very_long_component_".repeat(9));
    f.add(Decl {
        name: long.clone(),
        kind: "theorem",
        module: format!("Odd.{}", "Deep.".repeat(30)),
        root: true,
        line: 3,
        statement: Some(format!(
            "theorem {long} :\n    {}",
            "x + y ∈ s ∧ ".repeat(840)
        )),
        doc: Some("d".repeat(600)),
        axioms: Some("[\"propext\",\"sorryAx\",\"Odd.magic\"]".into()),
        fr: Some(format!(
            "Alors :\n{}",
            "- `x + y ∈ s`\n  - `x`\n    - `y`\n      - `z ≤ 1`\n".repeat(30)
        )),
        ..Decl::default()
    });
    f.add(Decl {
        name: "Odd.bare".into(),
        kind: "mystery",
        module: String::new(),
        ..Decl::default()
    });
    f.add(Decl {
        name: "Odd.unpaired".into(),
        kind: "axiom",
        module: "Odd".into(),
        line: 9,
        statement: Some("axiom Odd.unpaired : False".into()),
        en: Some("An `unpaired backtick, and nothing in French.".into()),
        ..Decl::default()
    });
    f.add(Decl {
        name: "Odd.unreachable".into(),
        kind: "theorem",
        module: "Odd".into(),
        line: 30,
        statement: Some("theorem Odd.unreachable : True".into()),
        ..Decl::default()
    });
    f.link(&long, &["Odd.bare", "Odd.unpaired"]);
    f.link("Odd.bare", &["Odd.unpaired"]);
    f
}

/// `n` project declarations and `edges` links, plus `n / 10` library leaves.
pub fn large(n: usize, edges: usize) -> Fixture {
    let mut f = Fixture::new("Load check");
    f.exact = false;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |max: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as usize) % max.max(1)
    };
    let words = [
        "norm", "le", "zeta", "bound", "sum", "contour", "kernel", "residue", "trivial", "zero",
        "mul", "tendsto",
    ];
    for i in 0..n {
        let name = format!(
            "Load.Part{:03}.{}_{}_{}_{i}",
            i * 200 / n,
            words[next(words.len())],
            words[next(words.len())],
            words[next(words.len())]
        );
        let statement = format!("theorem {name} (x : ℝ) (hx : 0 < x) : ‖f x‖ ≤ {i} * x");
        f.add(Decl {
            kind: if i % 9 == 4 { "def" } else { "theorem" },
            module: format!("Load.Part{:03}", i * 200 / n),
            root: i == 0,
            line: (i % 900) as i64 + 1,
            source: Some(format!(
                "{statement} := by\n{}",
                "  nlinarith [norm_nonneg (f x)]\n".repeat(20)
            )),
            hash: Some(format!("{i:016x}")),
            twin: (i % 997 == 5).then(|| "Load.lib_3".to_owned()),
            fr: Some(format!(
                "Soit `x` un élément de `ℝ`.\nHypothèse `hx` : `0 < x`.\nAlors `‖f x‖ ≤ {i} * x`."
            )),
            en: Some(format!(
                "Let `x` be an element of `ℝ`.\nHypothesis `hx`: `0 < x`.\nThen `‖f x‖ ≤ {i} * x`."
            )),
            axioms: (i == 0).then(|| "[\"propext\"]".to_owned()),
            statement: Some(statement),
            name,
            ..Decl::default()
        });
    }
    for i in 0..n / 10 {
        lib(
            &mut f,
            &format!("Load.lib_{i}"),
            "theorem",
            "Mathlib.Load",
            "theorem Load.lib : True",
        );
    }
    // Every declaration but the first has a user before it. The root and a hub are very wide.
    for i in 1..n {
        let user = if i < 400 { 0 } else { next(i) };
        f.deps.push((user, i, false));
    }
    for _ in n..edges {
        let a = next(n - 1);
        let b = match next(10) {
            0 => n + next(n / 10),
            1 => (a + 1 + next(30)).min(n - 1),
            2 => next(40),
            _ => a + 1 + next(n - a - 1),
        };
        if a != b {
            f.deps.push((a, b, a % 3 == 0));
        }
    }
    f
}
