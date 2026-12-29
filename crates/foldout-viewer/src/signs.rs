//! Signs of printed Lean, such as `‖` and `μHE[`, and the declaration that each one stands for.
//!
//! `signs` of a statement tree, see docs/format.md.

use std::collections::HashMap;
use std::ops::Range;

use crate::i18n::Key;
use crate::mentions::{Meaning, Mention};
use crate::names;

/// Text of foldout for a sign: in the language of the reader, and about this use of the constant. The
/// comment of `LE.le` says "less-equal", even when the sign is `⊆`.
pub fn own_text(sign: &str, constant: &str) -> Option<Key> {
    Some(match (sign, constant) {
        // Lean writes these four between sets only.
        ("⊆", "LE.le") => Key::SignSubset,
        ("⊂", "LT.lt") => Key::SignStrictSubset,
        ("⊇", "GE.ge") => Key::SignSuperset,
        ("⊃", "GT.gt") => Key::SignStrictSuperset,
        // Lean writes `max` and `min` when any two elements can be compared.
        ("⊔", "Max.max") => Key::SignJoin,
        ("⊓", "Min.min") => Key::SignMeet,
        ("∉", "Not") => Key::SignNotMember,
        ("↑", "Fin.val") => Key::SignFinValue,
        ("!![", "DFunLike.coe") => Key::SignMatrix,
        ("![", "Matrix.vecCons") | ("!", "WithLp.toLp") => Key::SignVector,
        ("{", "Insert.insert") => Key::SignSet,
        ("[", "List.cons") => Key::SignList,
        ("ℕ", "Nat") => Key::SignNaturals,
        ("ℤ", "Int") => Key::SignIntegers,
        ("ℚ", "Rat") => Key::SignRationals,
        ("ℝ", "Real") => Key::SignReals,
        ("ℂ", "Complex") => Key::SignComplexes,
        ("ℝ≥0", "NNReal") => Key::SignNonnegReals,
        ("ℝ≥0∞", "ENNReal") => Key::SignExtendedReals,
        ("ℕ+", "PNat") => Key::SignPositiveNaturals,
        ("=", "Eq") => Key::SignEqual,
        ("≠", "Ne") => Key::SignNotEqual,
        ("≤", "LE.le") => Key::SignLessEqual,
        ("<", "LT.lt") => Key::SignLess,
        ("≥", "GE.ge") => Key::SignGreaterEqual,
        (">", "GT.gt") => Key::SignGreater,
        ("+", "HAdd.hAdd") => Key::SignAdd,
        ("*", "HMul.hMul") => Key::SignMultiply,
        ("-", "HSub.hSub") => Key::SignSubtract,
        ("-", "Neg.neg") => Key::SignOpposite,
        ("/", "HDiv.hDiv") => Key::SignDivide,
        ("⁻¹", "Inv.inv") => Key::SignInverse,
        ("%", "HMod.hMod") => Key::SignRemainder,
        ("^", "HPow.hPow") => Key::SignPower,
        ("•", "HSMul.hSMul") => Key::SignScale,
        ("∣", "Dvd.dvd") => Key::SignDivides,
        ("∈", "Membership.mem") => Key::SignMember,
        ("∪", "Union.union") => Key::SignUnion,
        ("∩", "Inter.inter") => Key::SignIntersection,
        ("∅", "EmptyCollection.emptyCollection") => Key::SignEmpty,
        ("{", "Set.ofPred") | ("{", "Finset.filter") => Key::SignSetSuchThat,
        ("{", "Subtype") => Key::SignTypeSuchThat,
        ("{", "Singleton.singleton") => Key::SignSingleton,
        ("''", "Set.image") => Key::SignImage,
        ("∃", "Exists") => Key::SignExists,
        ("∃!", "ExistsUnique") => Key::SignExistsOne,
        ("∧", "And") => Key::SignAnd,
        ("∨", "Or") => Key::SignOr,
        ("¬", "Not") => Key::SignNot,
        ("↔", "Iff") => Key::SignIff,
        ("∑", "Finset.sum") => Key::SignSum,
        ("∏", "Finset.prod") => Key::SignProduct,
        ("∏ᶠ", "finprod") => Key::SignFinProduct,
        ("∑ᶠ", "finsum") => Key::SignFinSum,
        ("∑'", "tsum") => Key::SignInfiniteSum,
        ("∫", "MeasureTheory.integral") => Key::SignIntegral,
        ("×", "Prod") => Key::SignPairs,
        ("⊕", "Sum") => Key::SignEither,
        ("∘", "Function.comp") => Key::SignCompose,
        ("‖", "Norm.norm") => Key::SignNorm,
        ("|", "abs") => Key::SignAbs,
        ("⟪", "Inner.inner") | ("⟫_", "Inner.inner") => Key::SignInner,
        ("√", "Real.sqrt") => Key::SignSqrt,
        ("π", "Real.pi") => Key::SignPi,
        ("rexp", "Real.exp") => Key::SignExp,
        ("⇑", "DFunLike.coe") => Key::SignAsFunction,
        ("↥", "Subtype") | ("↑", "Set.Elem") => Key::SignAsType,
        ("↑", "Nat.cast")
        | ("↑", "Int.cast")
        | ("↑", "Rat.cast")
        | ("↑", "NNReal.toReal")
        | ("↑", "Complex.ofReal")
        | ("↑", "Real.toEReal") => Key::SignOtherNumber,
        ("↑", "Subtype.val") => Key::SignUnderlying,
        ("↑", "SetLike.coe") => Key::SignAsSet,
        ("↑", "Units.val") => Key::SignUnitValue,
        ("ˣ", "Units") => Key::SignUnits,
        ("→₀", "Finsupp") => Key::SignFiniteSupport,
        ("→+*", "RingHom") => Key::SignRingMaps,
        ("→+", "AddMonoidHom") => Key::SignAddMaps,
        ("→*", "MonoidHom") => Key::SignMulMaps,
        ("→ₗ[", "LinearMap") => Key::SignLinearMaps,
        ("≃", "Equiv") => Key::SignBijections,
        ("↪", "Function.Embedding") => Key::SignInjections,
        ("𝓝", "nhds") => Key::SignNear,
        ("∀ᶠ", "Filter.Eventually") => Key::SignEventually,
        ("∀ᵐ", "Filter.Eventually") => Key::SignAlmostAll,
        ("⊥", "Bot.bot") => Key::SignBottom,
        ("⊤", "Top.top") => Key::SignTop,
        ("⨅", "iInf") => Key::SignInfimum,
        ("⨆", "iSup") => Key::SignSupremum,
        ("if", "ite")
        | ("then", "ite")
        | ("else", "ite")
        | ("if h :", "dite")
        | ("then", "dite")
        | ("else", "dite")
        | ("bif", "cond")
        | ("then", "cond")
        | ("else", "cond") => Key::SignConditional,
        ("⟨", "Subtype.mk") | ("⟩", "Subtype.mk") | ("⟨", "Fin.mk") | ("⟩", "Fin.mk") => {
            Key::SignWithProof
        }
        ("*ᵥ", "Matrix.mulVec") => Key::SignMatrixVector,
        ("⬝ᵥ", "dotProduct") => Key::SignDot,
        ("ᵀ", "Matrix.transpose") => Key::SignTranspose,
        ("⧸", "HasQuotient.Quotient") => Key::SignQuotient,
        ("++", "HAppend.hAppend") => Key::SignAppend,
        ("^[", "Nat.iterate") => Key::SignRepeat,
        ("⌈", "Int.ceil") | ("⌉", "Int.ceil") => Key::SignCeil,
        ("⌊", "Int.floor") | ("⌋", "Int.floor") => Key::SignFloor,
        ("⌈", "Nat.ceil") | ("⌉₊", "Nat.ceil") => Key::SignCeilNatural,
        ("⌊", "Nat.floor") | ("⌋₊", "Nat.floor") => Key::SignFloorNatural,
        _ => return None,
    })
}

/// Signs of the language: no declaration goes with them. The spaces are the ones that Lean prints:
/// `→` alone is a part of `→+*`.
const LANGUAGE: [(&str, Key); 6] = [
    // These two can start a longer sign that has no meaning.
    ("∀ ", Key::SignForAll),
    ("fun ", Key::SignFun),
    (" → ", Key::SignArrow),
    (" ↦ ", Key::SignMapsTo),
    ("⋯", Key::SignLeftOut),
    ("✝", Key::SignHiddenName),
];

#[derive(Clone, Debug, Default)]
pub struct Signs {
    /// By first character, longest first. `None`: several meanings, or not a sign.
    known: HashMap<char, Vec<(String, Option<Meaning>)>>,
}

impl Signs {
    /// Several lists are read as one: a sign that differs from one to the other has no meaning.
    pub fn new(signs: impl IntoIterator<Item = (String, Option<Mention>)>) -> Self {
        let mut whole: HashMap<String, Option<Mention>> = HashMap::new();
        for (sign, mention) in signs {
            whole
                .entry(sign)
                .and_modify(|known| {
                    if *known != mention {
                        *known = None;
                    }
                })
                .or_insert(mention);
        }
        let mut whole: HashMap<String, Option<Meaning>> = whole
            .into_iter()
            .map(|(sign, mention)| {
                let meaning = match (sign.as_str(), mention) {
                    // Every meaning of this one is a change of kind.
                    ("↑", None) => Some(Meaning::Language(Key::SignCarried)),
                    (_, mention) => mention.map(Meaning::Declaration),
                };
                (sign, meaning)
            })
            .collect();
        for (sign, key) in LANGUAGE {
            let meaning = Some(Meaning::Language(key));
            whole.entry(sign.to_owned()).or_insert(meaning);
        }
        let mut known: HashMap<char, Vec<_>> = HashMap::new();
        for (sign, mention) in whole {
            if let Some(first) = sign.chars().next() {
                known.entry(first).or_default().push((sign, mention));
            }
        }
        for list in known.values_mut() {
            list.sort_by(|(a, _), (b, _)| b.len().cmp(&a.len()).then(a.cmp(b)));
        }
        Self { known }
    }

    pub fn has(&self, sign: &str) -> bool {
        let list = sign.chars().next().and_then(|first| self.known.get(&first));
        list.is_some_and(|list| list.iter().any(|(known, _)| known == sign))
    }

    /// Places in `lean`, in bytes and in order, without the spaces around the sign.
    /// `lean` is on one line, with single spaces.
    pub fn find(&self, lean: &str) -> Vec<(Range<usize>, Meaning)> {
        let mut out = Vec::new();
        let mut at = 0;
        // End of the last sign.
        let mut read = 0;
        while let Some(c) = lean[at..].chars().next() {
            let list = self.known.get(&c).map_or(&[][..], Vec::as_slice);
            let is_here = |(sign, _): &&(String, _)| is_at(&lean[read..], at - read, sign);
            let Some((sign, mention)) = list.iter().find(is_here) else {
                at += c.len_utf8();
                continue;
            };
            let end = at + sign.len();
            let start = at + sign.len() - sign.trim_start().len();
            let place = start..start + sign.trim().len();
            match mention {
                Some(mention) if !place.is_empty() => out.push((place, *mention)),
                Some(_) => {}
                // `∀ {`: the brace has several meanings, the word before it has one.
                None => out.extend(LANGUAGE[..2].iter().filter_map(|(word, key)| {
                    let inside = at + sign.find(word)?;
                    let place = inside..inside + word.trim_end().len();
                    is_at(&lean[read..], inside - read, word)
                        .then_some((place, Meaning::Language(*key)))
                })),
            }
            at = end;
            read = end;
        }
        out
    }
}

/// A sign made of letters is not a part of a word: `π` is not in `hπ`. `lean` starts after the sign
/// before: `ℝ` is in `⟫_ℝ`.
fn is_at(lean: &str, at: usize, sign: &str) -> bool {
    let inside = |c: char| names::in_name(c) && !matches!(c, '!' | '?');
    let letter = |c: char| inside(c) && !matches!(c, '_' | '\'');
    let (before, after) = (&lean[..at], lean[at..].strip_prefix(sign));
    let opens = sign.starts_with(letter);
    let closes = sign.ends_with(letter);
    after.is_some_and(|after| {
        !(opens && before.ends_with(|c| inside(c) || c == '.'))
            && !(closes && after.starts_with(inside))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mention(id: i64) -> Mention {
        Mention {
            id: id as _,
            external: true,
        }
    }

    /// `0`: no meaning.
    fn signs(list: &[(&str, i64)]) -> Signs {
        let entry = |(sign, id): &(&str, i64)| {
            let known = (*id != 0).then(|| mention(*id));
            ((*sign).to_owned(), known)
        };
        Signs::new(list.iter().map(entry))
    }

    fn found(signs: &Signs, lean: &str) -> String {
        let show = |(range, meaning): (Range<usize>, Meaning)| match meaning {
            Meaning::Declaration(m) => format!("{}>{}", &lean[range], m.id),
            _ => format!("{}>language", &lean[range]),
        };
        let all: Vec<String> = signs.find(lean).into_iter().map(show).collect();
        all.join(" ")
    }

    #[test]
    fn the_longest_sign_is_read_first() {
        let s = signs(&[("‖", 1), ("μHE[", 2), (" = ", 3), ("![", 4), ("!", 5)]);
        assert_eq!(found(&s, "‖u‖ = μHE[2] ![a, b]"), "‖>1 ‖>1 =>3 μHE[>2 ![>4");
        assert_eq!(found(&s, "n!"), "!>5");
        assert_eq!(found(&s, "a=b"), "");
        assert_eq!(found(&s, ""), "");
    }

    #[test]
    fn a_sign_without_a_meaning_hides_a_shorter_one() {
        let s = signs(&[("|", 1), (" | ", 0), (" - ", 2)]);
        assert_eq!(found(&s, "{x | |x - 1| = 2}"), "|>1 ->2 |>1");
    }

    #[test]
    fn letters_are_not_looked_for_inside_words() {
        let s = signs(&[("π", 1), ("ℝ", 2), ("ℝ≥0", 3), (" ∂", 4)]);
        assert_eq!(found(&s, "π * hπ + π' + x.π + π_1 + 2π"), "π>1");
        assert_eq!(found(&s, "ℝ ∧ ℝ≥0, f x ∂μ"), "ℝ>2 ℝ≥0>3 ∂>4");
    }

    #[test]
    fn a_sign_can_touch_a_name_or_a_sign() {
        let s = signs(&[("ˣ", 1), ("ᵀ", 2), ("⟪", 3), ("⟫_", 3), ("ℝ", 4), ("⁻¹", 5)]);
        assert_eq!(found(&s, "Mˣ (A B)ᵀ x₁ᵀ y⁻¹"), "ˣ>1 ᵀ>2 ᵀ>2 ⁻¹>5");
        assert_eq!(found(&s, "⟪u, z⟫_ℝ • u_ℝ"), "⟪>3 ⟫_>3 ℝ>4");
    }

    #[test]
    fn the_signs_of_the_language_are_always_known() {
        let s = signs(&[("∀ᶠ ", 1), ("↑", 0), ("∀ {", 0), ("eq_fun {", 0)]);
        assert_eq!(
            found(&s, "∀ x, A → (fun y ↦ ↑y) = x✝ ⋯"),
            "∀>language →>language fun>language ↦>language ↑>language ✝>language ⋯>language"
        );
        // A part of a longer sign, even in a file that does not list it.
        assert_eq!(
            found(&s, "∀ᶠ x, M →+* N, funny x, eq_fun {z}, ∀ {y}"),
            "∀ᶠ>1 ∀>language"
        );
        // The text of an author.
        assert_eq!(found(&Signs::default(), "∀ x, A → B"), "");
    }

    #[test]
    fn lists_that_disagree_give_no_meaning() {
        let s = signs(&[("+", 1), ("+", 1), ("-", 1), ("-", 2), ("*", 1), ("*", 0)]);
        assert_eq!(found(&s, "+-*"), "+>1");
    }
}
