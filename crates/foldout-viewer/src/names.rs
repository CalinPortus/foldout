//! Shortening of Lean names. Pure text, no measure: the canvas uses a monospace font.

/// Characters that Lean accepts in a name without quotes, `isIdRest` in its sources. The `ˣ` of `Mˣ`
/// and the `¹` of `x⁻¹` are signs.
pub fn in_name(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '_' | '\'' | '!' | '?')
        || matches!(c,
            '\u{c0}'..='\u{17f}' | '\u{391}'..='\u{3a9}' | '\u{3b1}'..='\u{3fb}'
            | '\u{1f00}'..='\u{1ffe}' | '\u{2100}'..='\u{214f}' | '\u{1d49c}'..='\u{1d59f}'
            // Below the line.
            | '\u{2080}'..='\u{2089}' | '\u{2090}'..='\u{209c}' | '\u{1d62}'..='\u{1d6a}' | '\u{2c7c}')
            && !matches!(c, '×' | '÷' | 'λ' | 'Π' | 'Σ')
}

/// Last component of a dotted name. A component between « » may hold dots.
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

/// What comes before the last component, without the final dot.
pub fn namespace(name: &str) -> &str {
    let end = name.len() - last_component(name).len();
    name[..end].trim_end_matches('.')
}

/// Where each component starts, the last one first.
fn starts(name: &str) -> impl Iterator<Item = usize> {
    let mut rest = name;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let start = rest.len() - last_component(rest).len();
        rest = rest[..start].trim_end_matches('.');
        Some(start)
    })
}

/// Namespace shared by every name, without the final dot. Empty when there is none.
pub fn common_namespace<'a>(mut names: impl Iterator<Item = &'a str>) -> &'a str {
    let Some(mut common) = names.next().map(namespace) else {
        return "";
    };
    for name in names {
        while !common.is_empty() && !is_inside(name, common) {
            common = namespace(common);
        }
    }
    common
}

fn is_inside(name: &str, namespace: &str) -> bool {
    inside(name, namespace).is_some()
}

/// `name` without `namespace`. `None` when it is not in it. No namespace: the whole name.
pub fn inside<'a>(name: &'a str, namespace: &str) -> Option<&'a str> {
    if namespace.is_empty() {
        return Some(name);
    }
    let rest = name.strip_prefix(namespace)?.strip_prefix('.')?;
    (!rest.is_empty()).then_some(rest)
}

/// Name as seen from inside a namespace: the part they share is left out, as Lean itself allows.
pub fn relative<'a>(name: &'a str, mut from: &str) -> &'a str {
    while !from.is_empty() {
        if let Some(rest) = inside(name, from) {
            return rest;
        }
        from = namespace(from);
    }
    name
}

/// Shortest start of a namespace worth showing in front of a name that is cut.
const HEAD: usize = 3;

/// At most `max` characters. The last component matters most: it is cut last.
/// Then what tells it apart: many names end the same way and differ by their namespace only.
/// An ellipsis stands for every part left out.
pub fn fit(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_owned();
    }
    let (tail, above) = (last_component(name), namespace(name));
    if above.is_empty() {
        return elide_middle(name, max);
    }
    // As many whole components as possible, two at least.
    let ends = starts(above).map(|i| &name[i..]);
    let best = ends.take_while(|end| end.chars().count() < max).last();
    if let Some(best) = best {
        return format!("…{best}");
    }
    // The start of the nearest one, while the last component stays whole.
    let left = max.saturating_sub(tail.chars().count() + 2);
    if left >= HEAD {
        let head: String = last_component(above).chars().take(left).collect();
        return format!("{head}….{tail}");
    }
    if max < 4 {
        return elide_middle(tail, max);
    }
    format!("…{}", elide_middle(tail, max - 1))
}

/// Same as [`fit`] for a name whose last component is also the one of its neighbours in a list:
/// `PatchImpliesCompression.assemblyStep` beside `Recut.assemblyStep`. The component above is then
/// the one to read, and the last one is cut first.
pub fn fit_apart(name: &str, max: usize) -> String {
    let usual = fit(name, max);
    let (tail, above) = (last_component(name), last_component(namespace(name)));
    let [above_len, tail_len] = [above, tail].map(|part| part.chars().count());
    // The dot, and an ellipsis for each part.
    let room = max.saturating_sub(3);
    let head = above_len.min(room.saturating_sub(HEAD));
    let whole = above_len + 1 + tail_len < max;
    if above.is_empty() || whole || head <= HEAD || tail_len <= HEAD {
        return usual;
    }
    let mut out = start(above, head);
    out.push('.');
    let left = max - out.chars().count() - 1;
    out + &start(tail, left)
}

/// The first `max` characters, and an ellipsis when something is left out.
fn start(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if out.len() < text.len() {
        out.push('…');
    }
    out
}

/// Shortest start of a component worth showing.
const START: usize = 4;

/// The longest end of a namespace that fits: its start is the same for most of the names.
/// When no whole component fits, the last one loses its end: `NineM…` can be read, `…eMain` cannot.
/// `None` when nothing worth showing fits.
pub fn fit_end(namespace: &str, fits: impl Fn(&str) -> bool) -> Option<String> {
    if namespace.is_empty() {
        return None;
    }
    if fits(namespace) {
        return Some(namespace.to_owned());
    }
    let mut whole: Vec<usize> = starts(namespace).filter(|i| *i > 0).collect();
    whole.reverse();
    let ends = whole.iter().map(|i| format!("…{}", &namespace[*i..]));
    let last = last_component(namespace);
    let before = if last == namespace { "" } else { "…" };
    let cuts = (START..last.chars().count()).rev();
    let cuts = cuts.map(|max| format!("{before}{}", start(last, max)));
    ends.chain(cuts).find(|end| fits(end))
}

/// Name that the compiler makes, by the rule of `Lean.Name.isInternalDetail`.
/// The private prefix does not count: a person wrote the name behind it.
pub fn is_generated(name: &str) -> bool {
    let name = match name.strip_prefix("_private.") {
        Some(rest) => rest.split_once(".0.").map_or(name, |(_, own)| own),
        None => name,
    };
    let numbered = |part: &str, prefix: &str| {
        part.strip_prefix(prefix)
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit() || c == '_'))
    };
    let last = last_component(name);
    if ["eq_", "match_", "proof_", "omega_"]
        .iter()
        .any(|prefix| numbered(last, prefix))
    {
        return true;
    }
    let mut rest = name;
    while !rest.is_empty() {
        let part = last_component(rest);
        if part.starts_with('_') || part.chars().all(|c| c.is_ascii_digit()) {
            return true;
        }
        rest = namespace(rest);
    }
    false
}

/// Place of a declaration in printed Lean, by the last component of its name:
/// Lean leaves out the namespaces that are open.
pub fn position(text: &str, name: &str) -> Option<usize> {
    let word = last_component(name);
    if word.is_empty() {
        return None;
    }
    text.match_indices(word).map(|(i, _)| i).find(|&i| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(in_name) && !after.is_some_and(in_name)
    })
}

/// Cuts the middle: both ends of a Lean name carry meaning.
pub fn elide_middle(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_owned();
    }
    if max <= 1 {
        return "…".to_owned();
    }
    let tail = (max - 1) / 2;
    let head = max - 1 - tail;
    let mut out: String = text.chars().take(head).collect();
    out.push('…');
    out.extend(text.chars().skip(count - tail));
    out
}

/// Splits a name on at most `rows` rows of `width` characters. The middle is cut when it does
/// not fit. Breaks after `_` or `.`, else before `_`, else before a capital, else anywhere.
pub fn wrap(name: &str, width: usize, rows: usize) -> Vec<String> {
    let text = elide_middle(name, width * rows);
    let mut chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    while chars.len() > width && out.len() + 1 < rows {
        let left = rows - out.len() - 1;
        // The rest must still fit on the rows left.
        let min = chars.len().saturating_sub(width * left).max(width / 3);
        let last = |good: &dyn Fn(usize) -> bool| (min.max(1)..=width).rev().find(|&i| good(i));
        let cut = last(&|i| matches!(chars[i - 1], '_' | '.'))
            .or_else(|| last(&|i| chars[i] == '_'))
            .or_else(|| last(&|i| chars[i - 1].is_lowercase() && chars[i].is_uppercase()))
            .unwrap_or(width);
        let rest = chars.split_off(cut);
        out.push(chars.into_iter().collect());
        chars = rest;
    }
    out.push(chars.into_iter().collect());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components() {
        assert_eq!(last_component("A.B.foo"), "foo");
        assert_eq!(last_component("foo"), "foo");
        assert_eq!(last_component("A.«term_∣_.x»"), "«term_∣_.x»");
        assert_eq!(last_component("A."), "A.");
        assert_eq!(last_component(""), "");
    }

    #[test]
    fn namespaces() {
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
    fn fit_keeps_whole_components_first() {
        assert_eq!(fit("Nat.Prime.two_le", 20), "Nat.Prime.two_le");
        assert_eq!(fit("Nat.Prime.two_le", 15), "…Prime.two_le");
        assert_eq!(fit("Independent.two_le_of_x", 20), "Indepen….two_le_of_x");
        // The last component is cut when nothing else is left to cut.
        assert_eq!(fit("Independent.two_le_of_x", 16), "Ind….two_le_of_x");
        assert_eq!(fit("Independent.two_le_of_x", 15), "…two_le_of_x");
        assert_eq!(fit("Independent.two_le_of_x", 11), "…two_l…of_x");
        assert_eq!(fit("two_le_of_something", 10), "two_l…hing");
        for max in 0..60 {
            let shown = fit(
                "NineLinearObstruction.not_fieldCriterion_of_det_ne_zero",
                max,
            );
            assert!(shown.chars().count() <= max.max(1), "{max}: {shown}");
        }
    }

    /// Names of the samples that end the same way.
    #[test]
    fn names_with_the_same_end_stay_distinct() {
        let sets: [&[&str]; 6] = [
            &["Prime.not_dvd_one", "Irreducible.not_dvd_one"],
            &[
                "MulZeroClass.toZero",
                "AddMonoid.toZero",
                "AddZero.toZero",
                "AddZeroClass.toZero",
                "SemigroupWithZero.toZero",
                "MonoidWithZero.toZero",
                "MulZeroOneClass.toZero",
            ],
            &["le_total", "LinearOrder.le_total"],
            &[
                "nine_circle_configuration",
                "NineMain.nine_circle_configuration",
            ],
            &[
                "NineMain.polynomialEmbedding_injective",
                "IndependentTensor.polynomialEmbedding_injective",
            ],
            &[
                "IndependentTensor.Poly",
                "NineRational.Poly",
                "NineGrid.Poly",
            ],
        ];
        for set in sets {
            let ends = set.iter().map(|name| last_component(name).chars().count());
            // Narrower, the last component takes all the room.
            let least = ends.max().unwrap() + 2 + HEAD;
            for max in least.max(19)..50 {
                let shown: std::collections::BTreeSet<String> =
                    set.iter().map(|name| fit(name, max)).collect();
                assert_eq!(shown.len(), set.len(), "{max}: {shown:?}");
            }
        }
    }

    /// Names of the abc proof, at the width of a deep entry of the outline.
    #[test]
    fn the_last_component_is_cut_last() {
        for (name, max, shown) in [
            ("abc.variants.lt_constant_mul", 22, "varia….lt_constant_mul"),
            (
                "ExtendedRiemannHypothesis.Price.Height.heightObstruction",
                18,
                "…heightObstruction",
            ),
            ("Tensor.Diagonal.Host.assemblyStep", 14, "…assemblyStep"),
            (
                "Tensor.Diagonal.Recut.assemblyStep",
                17,
                "Rec….assemblyStep",
            ),
            ("Tensor.Diagonal.Scale", 8, "…Scale"),
        ] {
            assert_eq!(fit(name, max), shown);
        }
        // Another declaration bears the short name: the ellipsis tells them apart.
        let short = "nine_circle_configuration";
        assert_ne!(fit("NineMain.nine_circle_configuration", 25), short);
        let name = "Tensor.Diagonal.Grammar.Params.Plan.compress";
        for max in 9..44 {
            assert!(fit(name, max).ends_with("compress"), "{max}");
        }
    }

    /// Steps of abc that stand under the same parent.
    #[test]
    fn neighbours_with_the_same_end() {
        let names = [
            "Tensor.Diagonal.PatchImpliesCompression.assemblyStep",
            "Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep",
            "Tensor.Diagonal.HasPhaseA.assemblyStep",
            "Tensor.Diagonal.HasMatrix.assemblyStep",
            "Tensor.Diagonal.Recut.assemblyStep",
        ];
        let at = |max: usize| names.map(|name| fit_apart(name, max));
        assert_eq!(
            at(22),
            [
                "PatchImpliesComp….ass…",
                "CompressionImpli….ass…",
                "HasPhaseA.assemblySte…",
                "HasMatrix.assemblySte…",
                "…Recut.assemblyStep",
            ]
        );
        for max in 0..60 {
            for shown in at(max) {
                assert!(shown.chars().count() <= max.max(1), "{max}: {shown}");
            }
        }
        for max in 12..60 {
            let shown: std::collections::HashSet<String> = at(max).into();
            assert_eq!(shown.len(), names.len(), "{max}: {shown:?}");
        }
        // One component, or a last component too short to cut.
        assert_eq!(fit_apart("assemblyStep", 8), fit("assemblyStep", 8));
        assert_eq!(fit_apart("PatchImplies.mk", 10), fit("PatchImplies.mk", 10));
    }

    #[test]
    fn a_namespace_keeps_its_end() {
        let end = |max: usize| fit_end("Tensor.Diagonal.Host", |s| s.chars().count() <= max);
        assert_eq!(end(20).as_deref(), Some("Tensor.Diagonal.Host"));
        assert_eq!(end(19).as_deref(), Some("…Diagonal.Host"));
        assert_eq!(end(13).as_deref(), Some("…Host"));
        assert_eq!(end(4), None);
        let long = |max: usize| fit_end("A.PatchImpliesCompression", |s| s.chars().count() <= max);
        assert_eq!(long(14).as_deref(), Some("…PatchImplies…"));
        assert_eq!(long(6).as_deref(), Some("…Patc…"));
        assert_eq!(long(5), None);
        let alone = |max: usize| fit_end("NineMain", |s| s.chars().count() <= max);
        assert_eq!(alone(8).as_deref(), Some("NineMain"));
        assert_eq!(alone(6).as_deref(), Some("NineM…"));
        assert_eq!(alone(4), None);
        assert_eq!(fit_end("", |_| true), None);
        assert_eq!(
            fit_end("A.«b.c»", |s| s.chars().count() < 7).as_deref(),
            Some("…«b.c»")
        );
    }

    #[test]
    fn generated_names() {
        for name in [
            "Foo.bar._simp_1_1",
            "Foo.match_1",
            "Foo.eq_1",
            "Foo.proof_2_1",
            "_private.Mathlib.Order.0.Foo._proof_3",
            "Foo._auxLemma.4",
        ] {
            assert!(is_generated(name), "{name}");
        }
        for name in [
            "Nat.exists_prime_and_dvd",
            "_private.Mathlib.Order.0.Foo.helper",
            "eq_one_of_mul",
            "Foo.match_left",
            "Finset.«term_∣_.x»",
        ] {
            assert!(!is_generated(name), "{name}");
        }
    }

    #[test]
    fn positions_are_whole_words() {
        let text = "A_min = H ∧ MainAsymptotic ∧ (c i).carrier = K'";
        assert_eq!(position(text, "P.H"), Some(8));
        assert_eq!(position(text, "P.C.carrier"), text.find("carrier"));
        assert_eq!(position(text, "P.Main"), None);
        assert_eq!(position(text, "P.K"), None);
    }

    #[test]
    fn middle_is_cut() {
        assert_eq!(elide_middle("abcdefghij", 5), "ab…ij");
        assert_eq!(elide_middle("abc", 5), "abc");
        assert_eq!(elide_middle("ℝℝℝℝℝℝ", 3), "ℝ…ℝ");
        assert_eq!(elide_middle("abc", 0), "…");
    }

    #[test]
    fn wrap_never_exceeds_the_box() {
        for name in [
            "short",
            "exists_infinite_primes_of_the_form_four_mul_add_three",
            &"x".repeat(200),
            &"ab_".repeat(80),
            "",
        ] {
            for width in [5, 12, 26] {
                let rows = wrap(name, width, 2);
                assert!(rows.len() <= 2, "{rows:?}");
                assert!(rows.iter().all(|r| r.chars().count() <= width), "{rows:?}");
            }
        }
        assert_eq!(
            wrap("exists_infinite_primes", 16, 2),
            ["exists_infinite_", "primes"]
        );
        assert_eq!(
            wrap("NineMain.evaluationMatrix_det_ne_zero", 25, 2),
            ["NineMain.evaluationMatrix", "_det_ne_zero"]
        );
        assert_eq!(
            wrap("NineField.coordinateTensorEmbedding_injective", 25, 2),
            ["NineField.coordinate", "TensorEmbedding_injective"]
        );
    }
}
