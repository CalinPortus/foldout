//! Lean names: private prefix, components, owner of a compiler-generated helper, short form.

/// Splits `_private.<module>.0.<name>` into (`_private.<module>.0.`, `<name>`).
/// The prefix is empty for a public name.
pub fn split_private(name: &str) -> (&str, &str) {
    if name.starts_with("_private.")
        && let Some(at) = name.find(".0.")
    {
        return name.split_at(at + ".0.".len());
    }
    ("", name)
}

/// Name without the private prefix.
pub fn display(name: &str) -> &str {
    split_private(name).1
}

/// Byte offsets where each component starts. A dot between `«` and `»` does not separate.
fn component_starts(name: &str) -> Vec<usize> {
    let mut starts = vec![0];
    let mut quoted = false;
    for (i, c) in name.char_indices() {
        match c {
            '«' => quoted = true,
            '»' => quoted = false,
            '.' if !quoted => starts.push(i + 1),
            _ => {}
        }
    }
    starts
}

/// Components of a name, `«»` kept.
pub fn components(name: &str) -> Vec<&str> {
    let starts = component_starts(name);
    let ends = starts.iter().skip(1).map(|s| s - 1).chain([name.len()]);
    starts.iter().zip(ends).map(|(&s, e)| &name[s..e]).collect()
}

fn digits_after(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix)
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// The `INTERNAL` pattern of the Riemann Proof Atlas (`graph.py`).
/// Its alternatives `_simp`, `_proof`… all start with `_`, which the first one covers.
fn is_atlas_internal(component: &str) -> bool {
    component.starts_with('_')
        || digits_after(component, "match_")
        || digits_after(component, "proof_")
        || digits_after(component, "eq_")
        || matches!(component, "eq_def" | "eq_unfold" | "congr_simp")
}

/// Same, plus the numbering of recent Lean versions: `match_1_4`, `eq_1_2`, `omega_3`.
/// These are the prefixes tested by `Name.isInternalDetail`.
fn is_internal(component: &str) -> bool {
    is_atlas_internal(component)
        || ["match_", "eq_", "omega_"].iter().any(|p| {
            component.strip_prefix(p).is_some_and(|d| {
                !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit() || b == b'_')
            })
        })
}

/// Name without its internal suffixes, private prefix kept. The first component always stays.
///
/// - Any name: trailing internal components go, as in `graph.py`.
/// - `aux` name: everything from the first internal component goes. `f.match_1_1.splitter` and
///   `f._sparseCasesOn_1.else_eq` belong to `f` although their last component looks ordinary.
pub fn strip_internal(name: &str, aux: bool) -> &str {
    let (prefix, plain) = split_private(name);
    let starts = component_starts(plain);
    let parts = components(plain);
    let mut keep = parts.len();
    if aux && let Some(first) = parts.iter().skip(1).position(|p| is_internal(p)) {
        keep = first + 1;
    }
    while keep > 1 && is_atlas_internal(parts[keep - 1]) {
        keep -= 1;
    }
    if keep == parts.len() {
        name
    } else {
        &name[..prefix.len() + starts[keep] - 1]
    }
}

/// Proof or matcher that Lean made inside a declaration: `f._proof_1`, `f.match_1.splitter`.
///
/// Lean makes one of each in a file, under the name of the first declaration that needs it, then
/// gives it to the others. Its name says nothing about them.
pub fn is_shared(name: &str, aux: bool) -> bool {
    let stripped = strip_internal(name, aux);
    let made = name.get(stripped.len() + 1..).unwrap_or_default();
    ["_proof_", "match_", "_sparseCasesOn_"]
        .iter()
        .any(|p| made.starts_with(p))
}

/// Raw name of the declaration that owns `name`, possibly itself.
/// Resolution order: `docs/format.md`, "Folding".
pub fn owner(name: &str, aux: bool, exists: impl Fn(&str) -> bool) -> &str {
    let stripped = strip_internal(name, aux);
    if stripped.len() == name.len() || exists(stripped) {
        return stripped;
    }
    let public = display(stripped);
    if exists(public) { public } else { stripped }
}

/// Last component of a dotted name.
///
/// This function, those below and [`short`] follow the rules of `foldout-viewer`, `names.rs` and
/// `Store::label`: a reading and the screen give the same name to a declaration.
pub fn last_component(name: &str) -> &str {
    let mut depth = 0u32;
    let mut start = 0;
    for (i, c) in name.char_indices() {
        match c {
            '«' => depth += 1,
            '»' => depth = depth.saturating_sub(1),
            '.' if depth == 0 && i + 1 < name.len() => start = i + 1,
            _ => {}
        }
    }
    &name[start..]
}

/// Name without its last component, empty when there is only one.
pub fn parent(name: &str) -> &str {
    let end = name.len() - last_component(name).len();
    name[..end].trim_end_matches('.')
}

/// Namespace shared by every name, without the final dot. Empty when there is none.
pub fn common_namespace<'a>(mut names: impl Iterator<Item = &'a str>) -> &'a str {
    let Some(mut common) = names.next().map(parent) else {
        return "";
    };
    for name in names {
        while !common.is_empty() && !is_inside(name, common) {
            common = parent(common);
        }
    }
    common
}

fn is_inside(name: &str, namespace: &str) -> bool {
    name.strip_prefix(namespace)
        .is_some_and(|rest| rest.starts_with('.') && rest.len() > 1)
}

/// Name as seen from inside a namespace: the part they share is left out, as Lean itself allows.
pub fn relative<'a>(name: &'a str, mut namespace: &str) -> &'a str {
    while !namespace.is_empty() {
        if is_inside(name, namespace) {
            return &name[namespace.len() + 1..];
        }
        namespace = parent(namespace);
    }
    name
}

/// Name shown to the reader: `display` seen from `namespace`, the one of the main theorems. It stays
/// whole when another declaration would read the same, or when it would be one component that ends
/// another name: Lean prints `Scale` for `A.Scale` inside `A`, and for `B.Scale` inside `B`.
///
/// - `taken`: some declaration of the atlas has this display name.
/// - `shared`: several declarations of the project have this last component. The caller answers no
///   for a main theorem: no statement uses it, and the screen says what it is.
pub fn short<'a>(
    display: &'a str,
    namespace: &str,
    taken: impl Fn(&str) -> bool,
    shared: impl Fn(&str) -> bool,
) -> &'a str {
    let label = relative(display, namespace);
    if label == display || last_component(label) == label && shared(label) {
        return display;
    }
    // The same end under each namespace that a reader could think of.
    let mut from = namespace;
    loop {
        let other = match from {
            "" => label.to_owned(),
            _ => format!("{from}.{label}"),
        };
        if other != display && taken(&other) {
            return display;
        }
        if from.is_empty() {
            return label;
        }
        from = parent(from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_that_lean_shares() {
        for (name, aux, shared) in [
            ("f._proof_1", true, true),
            ("_private.M.0.f._proof_1_4", true, true),
            ("f.match_1", true, true),
            ("f.match_1_1.splitter", true, true),
            ("f._sparseCasesOn_1.else_eq", true, true),
            // About `f` itself.
            ("f.eq_1", true, false),
            ("f._simp_1", true, false),
            ("f._autoParam", true, false),
            ("f.congr_simp", false, false),
            // Written by someone.
            ("f", false, false),
            ("f.match_left", false, false),
            ("_private.M.0.f", true, false),
        ] {
            assert_eq!(is_shared(name, aux), shared, "{name}");
        }
    }

    #[test]
    fn short_form_of_one_declaration_only() {
        let names = [
            "W.Even",
            "W.Sub.Even",
            "W.Sub.Nat.pred",
            "Nat.pred",
            "W.Odd",
        ];
        let taken = |n: &str| names.contains(&n);
        let short = |name| short(name, "W.Sub", taken, |_| false);
        // `Even` would name both.
        assert_eq!(short("W.Even"), "W.Even");
        assert_eq!(short("W.Sub.Even"), "W.Sub.Even");
        // `Nat.pred` is the one of the library.
        assert_eq!(short("W.Sub.Nat.pred"), "W.Sub.Nat.pred");
        assert_eq!(short("W.Odd"), "Odd");
        assert_eq!(short("Z.Odd"), "Z.Odd");
    }

    /// `Scale` is the text of two structures, each in its own namespace.
    #[test]
    fn one_component_that_ends_two_names() {
        let names = [
            "W.Scale",
            "W.Far.Scale",
            "W.Far.Scale.of",
            "W.Box",
            "W.Box.of",
        ];
        let taken = |n: &str| names.contains(&n);
        let shared = |c: &str| names.iter().filter(|n| last_component(n) == c).count() > 1;
        let short = |name| short(name, "W", taken, shared);
        assert_eq!(short("W.Scale"), "W.Scale");
        assert_eq!(short("W.Box"), "Box");
        // Two components: the reader sees which one it is.
        assert_eq!(short("W.Far.Scale"), "Far.Scale");
        assert_eq!(short("W.Far.Scale.of"), "Far.Scale.of");
    }

    /// Same cases as the viewer.
    #[test]
    fn short_form() {
        assert_eq!(last_component("A.B.foo"), "foo");
        assert_eq!(last_component("foo"), "foo");
        assert_eq!(last_component("A.«term_∣_.x»"), "«term_∣_.x»");
        assert_eq!(last_component("A."), "A.");
        assert_eq!(last_component(""), "");
        assert_eq!(parent("A.B.foo"), "A.B");
        assert_eq!(parent("foo"), "");
        let common = |names: &[&'static str]| common_namespace(names.iter().copied());
        assert_eq!(common(&["A.B.foo"]), "A.B");
        assert_eq!(common(&["A.B.foo", "A.C.bar"]), "A");
        assert_eq!(common(&["A.B.foo", "Z.bar"]), "");
        assert_eq!(common(&["foo"]), "");
        assert_eq!(common(&[]), "");
        assert_eq!(relative("A.B.foo", "A"), "B.foo");
        assert_eq!(relative("AB.foo", "A"), "AB.foo");
        assert_eq!(relative("A", "A"), "A");
        assert_eq!(relative("foo", ""), "foo");
        assert_eq!(relative("A.C.bar", "A.B"), "C.bar");
        assert_eq!(relative("A.bar", "A.B.C"), "bar");
        assert_eq!(relative("Z.bar", "A.B"), "Z.bar");
    }

    #[test]
    fn private_prefix() {
        assert_eq!(
            split_private("_private.A.B.0.f.g"),
            ("_private.A.B.0.", "f.g")
        );
        assert_eq!(split_private("f.g"), ("", "f.g"));
        assert_eq!(display("_private.A.0.f"), "f");
        assert_eq!(display("_private.odd"), "_private.odd");
    }

    #[test]
    fn quoted_components() {
        assert_eq!(components("A.«x.y».z"), ["A", "«x.y»", "z"]);
        assert_eq!(strip_internal("A.«x._y»", true), "A.«x._y»");
    }

    #[test]
    fn suffixes() {
        for (name, aux, want) in [
            ("f._proof_1", true, "f"),
            ("f._proof_1_4", true, "f"),
            ("f._simp_1_2", true, "f"),
            ("f.eq_1", true, "f"),
            ("f.eq_def", false, "f"),
            ("f.congr_simp", false, "f"),
            ("f.match_1.eq_2", true, "f"),
            ("f.match_1_4", true, "f"),
            ("f.match_1_1.splitter", true, "f"),
            ("f._sparseCasesOn_1.else_eq", true, "f"),
            ("f._unary.induct_unfolding", true, "f"),
            ("_private.M.0.f._proof_1", true, "_private.M.0.f"),
            // Private declarations of the author carry `aux` in an Atlas file.
            ("_private.M.0.N.f", true, "_private.M.0.N.f"),
            // No owner left: the only component stays.
            ("_private.M.0._auto_50", true, "_private.M.0._auto_50"),
            // Written by the author.
            ("f.match_1_4", false, "f.match_1_4"),
            ("f.eq_of_lt", true, "f.eq_of_lt"),
            ("f.proof_idea", true, "f.proof_idea"),
            ("eq_1", true, "eq_1"),
        ] {
            assert_eq!(strip_internal(name, aux), want, "{name}");
        }
    }

    #[test]
    fn resolution_order() {
        let known = |names: &'static [&'static str]| move |n: &str| names.contains(&n);
        let helper = "_private.M.0.f._proof_1";
        assert_eq!(
            owner(helper, true, known(&["_private.M.0.f", "f"])),
            "_private.M.0.f"
        );
        assert_eq!(owner(helper, true, known(&["f"])), "f");
        assert_eq!(owner(helper, true, known(&[])), "_private.M.0.f");
        // The private `f` of another module is not the owner.
        assert_eq!(
            owner(helper, true, known(&["_private.L.0.f"])),
            "_private.M.0.f"
        );
    }
}
