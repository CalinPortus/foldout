//! Statement tree of a declaration. Reference: `docs/format.md`, "Statement tree".

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct Tree {
    #[serde(default)]
    pub binders: Vec<Binder>,
    #[serde(default)]
    pub concl: Option<Node>,
    #[serde(default)]
    pub body: Option<Node>,
    /// Body of a definition written `{x : T | p x}`.
    #[serde(default)]
    pub set: Option<Set>,
    /// Printed body of any other definition. The names are those of the binders.
    #[serde(default)]
    pub value: Option<String>,
    /// Number type of the result of a definition, all the binders given.
    #[serde(default)]
    pub num: Option<Num>,
    /// Formulas with one text and several meanings.
    #[serde(default)]
    pub alike: Vec<String>,
    /// Implicit arguments that change the meaning and that the text does not show.
    #[serde(default)]
    pub hidden: Vec<Hidden>,
    /// Operations whose result is not the one of school arithmetic.
    #[serde(default)]
    pub ops: Vec<Op>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Hidden {
    /// Constant, as printed.
    #[serde(rename = "f")]
    pub function: String,
    #[serde(rename = "n")]
    pub argument: String,
    #[serde(rename = "v")]
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    /// Stops at 0.
    NatSub,
    /// Whole quotient, like `IntDiv`.
    NatDiv,
    IntDiv,
    /// Written by a later version.
    #[serde(other)]
    Other,
}

/// Standard number type. The printed type does not tell it: a proof can define its own `Real`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Num {
    Nat,
    Int,
    Rat,
    Real,
    Complex,
    /// Written by a later version.
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Set {
    #[serde(rename = "b")]
    pub binder: Binder,
    #[serde(rename = "a")]
    pub condition: Node,
}

impl Tree {
    /// Without the depth limit of serde_json, 128 levels: a node takes two of them.
    /// Recursion uses the stack of the caller.
    pub fn parse(json: &str) -> serde_json::Result<Tree> {
        let mut input = serde_json::Deserializer::from_str(json);
        input.disable_recursion_limit();
        let tree = Tree::deserialize(&mut input)?;
        input.end()?;
        Ok(tree)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Binder {
    #[serde(default, rename = "n")]
    pub name: Option<String>,
    pub ty: String,
    #[serde(default, rename = "bi")]
    pub info: Info,
    #[serde(rename = "cls")]
    pub class: Class,
    #[serde(default)]
    pub num: Option<Num>,
    /// Tree of the type, hypotheses only.
    #[serde(default)]
    pub p: Option<Node>,
    /// Variable of `∀ᶠ` or `∃ᶠ`: a formula depends on it, and nothing tells it. Written on the node.
    #[serde(skip)]
    pub unshown: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Info {
    #[default]
    Explicit,
    Implicit,
    Strict,
    Inst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Prop,
    Sort,
    Fn,
    Inst,
    Obj,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Flat")]
pub enum Node {
    Atom(String),
    And(Vec<Node>),
    Or(Vec<Node>),
    Not(Box<Node>),
    Iff(Box<[Node; 2]>),
    Imp(Box<[Node; 2]>),
    All(Vec<Binder>, Box<Node>),
    Ex(Vec<Binder>, Box<Node>),
    /// Several binders are nested: `∃! x, ∃! y, p`, not a unique pair.
    ExUnique(Vec<Binder>, Box<Node>),
    /// `{b | a}.Finite`. Several binders: a set of tuples.
    Finite(Vec<Binder>, Box<Node>),
    /// `{b | a}.Infinite`.
    Infinite(Vec<Binder>, Box<Node>),
    /// `∀ᶠ b in filter, a`.
    Eventually(Filter, Box<Binder>, Box<Node>),
    /// `∃ᶠ b in filter, a`: by definition, `¬ ∀ᶠ b in filter, ¬ a`.
    Frequently(Filter, Box<Binder>, Box<Node>),
}

/// What "for almost every" is about. The variable is not visible in the texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// The large numbers, in the usual order.
    Top,
    /// All the elements but finitely many.
    Cofinite,
    /// The elements close to a point.
    Near(String, Side),
    /// All the elements but a set of measure zero. Holds the measure.
    Measure(String),
    /// Any other one, as printed.
    Other(String),
}

/// Elements around a point `a`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Side {
    /// `𝓝 a`: `a` is one of them.
    Around,
    /// `𝓝[s] a`, with `s`: `a` is one of them when it is in `s`.
    Within(String),
    /// `𝓝[>] a`
    Above,
    /// `𝓝[<] a`
    Below,
    /// `𝓝[≠] a`
    Except,
}

impl Filter {
    /// Texts that the reader sees, in the order of the words.
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        let (first, second) = match self {
            Filter::Top | Filter::Cofinite => (None, None),
            Filter::Near(point, Side::Within(set)) => (Some(set), Some(point)),
            Filter::Near(text, _) | Filter::Measure(text) | Filter::Other(text) => {
                (Some(text), None)
            }
        };
        first.into_iter().chain(second).map(String::as_str)
    }
}

/// Shape of a node in JSON.
#[derive(Deserialize)]
struct Flat {
    t: String,
    #[serde(default)]
    s: Option<String>,
    #[serde(default)]
    at: Option<String>,
    #[serde(default)]
    pt: Option<String>,
    #[serde(default)]
    set: Option<String>,
    #[serde(default)]
    mu: Option<String>,
    #[serde(default)]
    unshown: bool,
    #[serde(default)]
    a: Vec<Node>,
    #[serde(default)]
    b: Vec<Binder>,
}

impl TryFrom<Flat> for Node {
    type Error = String;

    fn try_from(flat: Flat) -> Result<Node, String> {
        let Flat {
            t,
            s,
            at,
            pt,
            set,
            mu,
            unshown,
            mut a,
            mut b,
        } = flat;
        let count = a.len();
        let wrong = || format!("node `{t}` with {count} operands");
        Ok(match t.as_str() {
            "atom" => Node::Atom(s.ok_or("node `atom` without `s`")?),
            "and" | "or" if count < 2 => return Err(wrong()),
            "and" => Node::And(a),
            "or" => Node::Or(a),
            "not" if count == 1 => Node::Not(Box::new(a.remove(0))),
            "iff" | "imp" => {
                let pair = Box::new(<[Node; 2]>::try_from(a).map_err(|_| wrong())?);
                if t == "iff" {
                    Node::Iff(pair)
                } else {
                    Node::Imp(pair)
                }
            }
            "all" | "ex" | "exu" | "fin" | "inf" if count == 1 => {
                if b.is_empty() {
                    return Err(format!("node `{t}` without binders"));
                }
                let body = Box::new(a.remove(0));
                match t.as_str() {
                    "all" => Node::All(b, body),
                    "ex" => Node::Ex(b, body),
                    "exu" => Node::ExUnique(b, body),
                    "fin" => Node::Finite(b, body),
                    _ => Node::Infinite(b, body),
                }
            }
            "evt" | "frq" if count == 1 => {
                if b.len() != 1 {
                    return Err(format!("node `{t}` with {} binders", b.len()));
                }
                let text = |text: Option<String>, key: &str| {
                    text.ok_or_else(|| format!("node `{t}` without `{key}`"))
                };
                let near = |side| Ok::<_, String>(Filter::Near(text(pt, "pt")?, side));
                let filter = match at.as_deref() {
                    Some("top") => Filter::Top,
                    Some("cofinite") => Filter::Cofinite,
                    Some("near") => near(Side::Around)?,
                    Some("within") => near(Side::Within(text(set, "set")?))?,
                    Some("above") => near(Side::Above)?,
                    Some("below") => near(Side::Below)?,
                    Some("except") => near(Side::Except)?,
                    Some("measure") => Filter::Measure(text(mu, "mu")?),
                    // Also a kind of a later version.
                    _ => Filter::Other(text(s, "s")?),
                };
                let (mut binder, body) = (Box::new(b.remove(0)), Box::new(a.remove(0)));
                binder.unshown = unshown;
                match t.as_str() {
                    "evt" => Node::Eventually(filter, binder, body),
                    _ => Node::Frequently(filter, binder, body),
                }
            }
            "not" | "all" | "ex" | "exu" | "fin" | "inf" | "evt" | "frq" => return Err(wrong()),
            _ => return Err(format!("unknown node type `{t}`")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_node() {
        let tree = Tree::parse(
            r#"{"binders":[{"n":"x","ty":"ℝ","bi":"implicit","cls":"obj","z":0},
                {"ty":"0 < x","bi":"explicit","cls":"prop","p":{"t":"atom","s":"0 < x"}}],
              "concl":{"t":"iff","a":[
                {"t":"exu","b":[{"n":"y","ty":"ℝ","bi":"explicit","cls":"obj"}],
                 "a":[{"t":"not","a":[{"t":"atom","s":"x = y"}]}]},
                {"t":"imp","a":[{"t":"atom","s":"a"},{"t":"atom","s":"b"}]}]}}"#,
        )
        .unwrap();
        assert_eq!(tree.binders[0].info, Info::Implicit);
        assert_eq!(tree.binders[1].name, None);
        assert!(matches!(&tree.concl, Some(Node::Iff(p)) if matches!(p[0], Node::ExUnique(..))));
    }

    #[test]
    fn parses_the_body_of_a_definition() {
        let set = Tree::parse(
            r#"{"binders":[],"set":{"b":{"n":"z","ty":"ℝ","bi":"explicit","cls":"obj"},
              "a":{"t":"atom","s":"0 < z"}}}"#,
        )
        .unwrap()
        .set
        .unwrap();
        assert_eq!(set.binder.name.as_deref(), Some("z"));
        assert_eq!(set.condition, Node::Atom("0 < z".to_owned()));
        let tree = Tree::parse(r#"{"binders":[],"value":"a ^ 2"}"#).unwrap();
        assert_eq!(tree.value.as_deref(), Some("a ^ 2"));
        assert_eq!(Tree::parse(r#"{"binders":[]}"#).unwrap(), Tree::default());
    }

    #[test]
    fn parses_what_the_text_hides() {
        let tree = Tree::parse(
            r#"{"binders":[],"concl":{"t":"fin","b":[{"n":"a","ty":"ℕ","cls":"obj","num":"nat"},
                {"n":"b","ty":"ℕ","cls":"obj","num":"nat"}],
                "a":[{"t":"inf","b":[{"n":"c","ty":"T","cls":"obj"}],"a":[{"t":"atom","s":"P"}]}]},
              "hidden":[{"f":"Near","n":"flavor","v":"Flavor.dyadic","later":1}],
              "ops":["nat_sub","nat_div","int_div","of_a_later_version"]}"#,
        )
        .unwrap();
        let Some(Node::Finite(pair, inner)) = &tree.concl else {
            panic!("{tree:?}")
        };
        assert_eq!(pair.len(), 2);
        assert!(matches!(&**inner, Node::Infinite(one, _) if one.len() == 1));
        assert_eq!(
            tree.hidden,
            [Hidden {
                function: "Near".to_owned(),
                argument: "flavor".to_owned(),
                value: "Flavor.dyadic".to_owned(),
            }]
        );
        assert_eq!(tree.ops, [Op::NatSub, Op::NatDiv, Op::IntDiv, Op::Other]);
    }

    #[test]
    fn parses_filters() {
        let node = |t: &str, at: &str| {
            let json = format!(
                r#"{{"t":"{t}","at":"{at}","s":"F","pt":"a","set":"S","mu":"μ",
                    "b":[{{"n":"x","ty":"ℝ","cls":"obj"}}],
                    "a":[{{"t":"atom","s":"P x"}}]}}"#
            );
            serde_json::from_str::<Node>(&json).unwrap()
        };
        let other = Filter::Other("F".to_owned());
        let near = |side| Filter::Near("a".to_owned(), side);
        for (at, want, texts) in [
            ("top", &Filter::Top, &[][..]),
            ("cofinite", &Filter::Cofinite, &[]),
            ("near", &near(Side::Around), &["a"]),
            ("within", &near(Side::Within("S".to_owned())), &["S", "a"]),
            ("above", &near(Side::Above), &["a"]),
            ("below", &near(Side::Below), &["a"]),
            ("except", &near(Side::Except), &["a"]),
            ("measure", &Filter::Measure("μ".to_owned()), &["μ"]),
            ("other", &other, &["F"]),
            ("of_a_later_version", &other, &["F"]),
        ] {
            assert!(matches!(node("evt", at), Node::Eventually(f, ..) if f == *want));
            assert!(matches!(node("frq", at), Node::Frequently(f, ..) if f == *want));
            assert!(want.texts().eq(texts.iter().copied()), "{at}");
        }
        let node = |unshown: &str| {
            let json = format!(
                r#"{{"t":"evt","at":"top","s":"F"{unshown},"b":[{{"n":"x","ty":"ℝ","cls":"obj"}}],
                    "a":[{{"t":"atom","s":"P"}}]}}"#
            );
            serde_json::from_str::<Node>(&json).unwrap()
        };
        let unshown = |node: &Node| matches!(node, Node::Eventually(_, b, _) if b.unshown);
        assert!(unshown(&node(r#","unshown":true"#)));
        assert!(!unshown(&node("")));
    }

    #[test]
    fn rejects_malformed_nodes() {
        for (json, want) in [
            (r#"{"t":"xor","a":[]}"#, "unknown node type `xor`"),
            (
                r#"{"t":"and","a":[{"t":"atom","s":"a"}]}"#,
                "node `and` with 1 operands",
            ),
            (r#"{"t":"atom"}"#, "without `s`"),
            (
                r#"{"t":"ex","a":[{"t":"atom","s":"a"}]}"#,
                "without binders",
            ),
            (r#"{"t":"imp","a":[]}"#, "node `imp` with 0 operands"),
            (
                r#"{"t":"fin","a":[{"t":"atom","s":"a"}]}"#,
                "without binders",
            ),
            (r#"{"t":"inf","a":[]}"#, "node `inf` with 0 operands"),
            (r#"{"t":"frq","a":[]}"#, "node `frq` with 0 operands"),
            (
                r#"{"t":"evt","at":"top","a":[{"t":"atom","s":"a"}]}"#,
                "node `evt` with 0 binders",
            ),
            (
                r#"{"t":"evt","at":"other","b":[{"ty":"T","cls":"obj"}],
                    "a":[{"t":"atom","s":"a"}]}"#,
                "node `evt` without `s`",
            ),
            (
                r#"{"t":"evt","at":"above","s":"F","b":[{"ty":"T","cls":"obj"}],
                    "a":[{"t":"atom","s":"a"}]}"#,
                "node `evt` without `pt`",
            ),
            (
                r#"{"t":"evt","at":"within","s":"F","pt":"a","b":[{"ty":"T","cls":"obj"}],
                    "a":[{"t":"atom","s":"a"}]}"#,
                "node `evt` without `set`",
            ),
            (
                r#"{"t":"evt","at":"measure","s":"F","b":[{"ty":"T","cls":"obj"}],
                    "a":[{"t":"atom","s":"a"}]}"#,
                "node `evt` without `mu`",
            ),
        ] {
            let error = serde_json::from_str::<Node>(json).unwrap_err().to_string();
            assert!(error.contains(want), "{error}");
        }
    }
}
