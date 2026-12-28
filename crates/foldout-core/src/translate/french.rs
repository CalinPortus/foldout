//! French words.

use super::words::{
    Group, Heading, Junction, Object, Owner, Quantifier, Sort, Words, enumerate, fragment,
};
use crate::tree::{Filter, Side};

pub struct French;

struct Noun {
    one: &'static str,
    many: &'static str,
    feminine: bool,
}

/// `None` for an object with no noun: "`x` de type `T`".
fn noun(sort: Sort) -> Option<Noun> {
    let (one, many, feminine) = match sort {
        Sort::Nat => ("entier naturel", "entiers naturels", false),
        Sort::Int => ("entier relatif", "entiers relatifs", false),
        Sort::Rat => ("rationnel", "rationnels", false),
        Sort::Real => ("réel", "réels", false),
        Sort::Complex => ("complexe", "complexes", false),
        Sort::Prop => ("proposition", "propositions", true),
        Sort::Type => ("type", "types", false),
        Sort::Fn(_) => ("fonction", "fonctions", true),
        Sort::Inst(_) => ("structure", "structures", true),
        Sort::Obj(_) => return None,
    };
    Some(Noun {
        one,
        many,
        feminine,
    })
}

fn is_feminine(sort: Sort) -> bool {
    noun(sort).is_some_and(|n| n.feminine)
}

fn number(n: usize) -> String {
    const WORDS: [&str; 9] = [
        "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
    ];
    n.checked_sub(2)
        .and_then(|i| WORDS.get(i))
        .map_or_else(|| n.to_string(), |w| (*w).to_owned())
}

fn article(feminine: bool) -> &'static str {
    if feminine { "une" } else { "un" }
}

/// ` de type `T`` when the noun does not give the type.
fn of_type(sort: Sort) -> String {
    sort.printed()
        .map(|ty| format!(" de type {}", fragment(ty)))
        .unwrap_or_default()
}

/// "un réel", "de type `T`".
fn described(sort: Sort) -> String {
    match noun(sort) {
        Some(n) => format!("{} {}{}", article(n.feminine), n.one, of_type(sort)),
        None => of_type(sort).trim_start().to_owned(),
    }
}

/// The variables of a quantifier, noun included, without determiner: "réel `x`", "`x : T`".
fn variables(group: &Group) -> String {
    let noun = noun(group.sort);
    let word = noun.map(|n| if group.count() == 1 { n.one } else { n.many });
    named(group, word, "objet")
}

/// `word`: noun of the variables. `object`: noun of an anonymous variable that has none.
fn named(group: &Group, word: Option<&str>, object: &str) -> String {
    let sort = group.sort;
    let count = group.count();
    let labels = group.labels();
    let lead = word.map(|w| format!("{w} ")).unwrap_or_default();
    if labels.is_empty() {
        return match sort {
            Sort::Inst(ty) => format!("{} {}", word.unwrap_or("structure"), fragment(ty)),
            _ => format!("{}{}", word.unwrap_or(object), of_type(sort)),
        };
    }
    if count > 1 {
        return format!("{lead}{}{}", enumerate(&labels, "et"), of_type(sort));
    }
    let name = group.names[0].unwrap_or_default();
    let typed = match sort.printed() {
        Some(ty) => fragment(&format!("{name} : {ty}")),
        None => labels[0].clone(),
    };
    match group.bound {
        None => format!("{lead}{typed}"),
        Some(b) if b.membership || sort.printed().is_none() => {
            format!("{lead}{}", fragment(b.atom))
        }
        Some(b) => format!("{lead}{typed} vérifiant {}", fragment(b.atom)),
    }
}

/// `que` or `si` before a clause.
fn elide(word: &str, elided: &str, clause: &str, vowels: &[char]) -> String {
    if clause.starts_with(vowels) {
        format!("{elided}{clause}")
    } else {
        format!("{word} {clause}")
    }
}

const VOWELS: [char; 7] = ['a', 'e', 'i', 'o', 'u', 'é', 'ê'];

fn que(clause: &str) -> String {
    elide("que", "qu'", clause, &VOWELS)
}

/// "un entier naturel", "deux entiers naturels". Empty for an object with no noun.
fn counted(group: &Group) -> String {
    match (noun(group.sort), group.count()) {
        (Some(n), 1) => format!(" {} {}", article(n.feminine), n.one),
        (Some(n), count) => format!(" {} {}", number(count), n.many),
        (None, _) => String::new(),
    }
}

/// "`x` et `y` deux réels", "`s` de type `T`".
fn presented(group: &Group) -> String {
    let labels: Vec<String> = group
        .names
        .iter()
        .map(|n| fragment(n.unwrap_or("_")))
        .collect();
    let what = counted(group);
    format!("{}{what}{}", enumerate(&labels, "et"), of_type(group.sort))
}

/// The elements of a set, and whether their noun is feminine: "entiers naturels `n`",
/// "triplets de réels `(x, y, z)`", "valeurs de `(n, x)`, avec `n` un entier naturel et `x` un réel,".
fn elements(groups: &[Group]) -> (String, bool) {
    if let [group] = groups
        && group.count() == 1
    {
        let noun = noun(group.sort);
        let feminine = is_feminine(group.sort);
        return (named(group, noun.map(|n| n.many), "objets"), feminine);
    }
    let tuple = Group::tuple(groups);
    let parts: usize = groups.iter().map(Group::count).sum();
    let word = match parts {
        2 => Some("couples"),
        3 => Some("triplets"),
        _ => None,
    };
    let number = Group::same_number(groups).and_then(noun);
    if let (Some(word), Some(number)) = (word, number) {
        return (format!("{word} {} {tuple}", de(number.many)), false);
    }
    let each: Vec<String> = groups.iter().map(presented).collect();
    let each = enumerate(&each, "et");
    (format!("valeurs de {tuple}, avec {each},"), true)
}

/// "tout réel `x`", "tous `x` et `y` de type `T` et toute fonction `f : U`".
fn every(groups: &[Group]) -> String {
    let piece = |group: &Group| {
        let determiner = match (is_feminine(group.sort), group.count()) {
            (false, 1) => "tout",
            (true, 1) => "toute",
            (false, _) => "tous",
            (true, _) => "toutes",
        };
        format!("{determiner} {}", variables(group))
    };
    let pieces: Vec<String> = groups.iter().map(piece).collect();
    enumerate(&pieces, "et")
}

fn de(noun: &str) -> String {
    elide("de", "d'", noun, &VOWELS)
}

/// "pour tout réel `x` assez grand", without the comma that follows.
fn almost(filter: &Filter, groups: &[Group], feminine: bool) -> String {
    let every = every(groups);
    let e = if feminine { "e" } else { "" };
    match filter {
        Filter::Top => format!("pour {every} {LARGE}{e}"),
        Filter::Cofinite => format!("pour {every} sauf peut-être un nombre fini"),
        Filter::Near(point, side) => {
            let point = fragment(point);
            let which = match side {
                Side::Around => String::new(),
                Side::Within(set) => format!("appartenant à {} et ", fragment(set)),
                Side::Above => format!("strictement supérieur{e} à {point} et "),
                Side::Below => format!("strictement inférieur{e} à {point} et "),
                Side::Except => format!("différent{e} de {point} et "),
            };
            format!("pour {every} {which}{CLOSE} de {point}")
        }
        Filter::Measure(measure) => {
            let measure = fragment(measure);
            format!("pour presque {every}, {BY_MEASURE} {measure}")
        }
        Filter::Other(filter) => {
            let filter = fragment(filter);
            format!("pour presque {every}, {BY_FILTER} {filter}")
        }
    }
}

const LARGE: &str = "assez grand";
const CLOSE: &str = "assez proche";
const BY_MEASURE: &str = "au sens de la mesure";
const BY_FILTER: &str = "au sens du filtre";

impl Words for French {
    fn colon(&self) -> &'static str {
        " :"
    }
    fn suppose(&self) -> &'static str {
        "On suppose"
    }
    fn then(&self) -> &'static str {
        "Alors"
    }
    fn means(&self) -> &'static str {
        "signifie"
    }
    fn axiom(&self) -> &'static str {
        "Axiome : admis sans démonstration"
    }
    fn contradiction(&self) -> &'static str {
        "on obtient une contradiction (`False`)"
    }
    fn hypothesis(&self) -> &'static str {
        "hypothèse"
    }
    fn conclusion(&self) -> &'static str {
        "conclusion"
    }

    fn heading(&self, heading: Heading, dependent: bool) -> &'static str {
        match (heading, dependent) {
            (Heading::AllTrue, false) => "tous les énoncés suivants sont vrais",
            (Heading::AllTrue, true) => "tous les énoncés suivants soient vrais",
            (Heading::OneTrue, false) => "au moins un des énoncés suivants est vrai",
            (Heading::OneTrue, true) => "au moins un des énoncés suivants soit vrai",
            (Heading::Equivalent, false) => "les deux énoncés suivants sont équivalents",
            (Heading::Equivalent, true) => "les deux énoncés suivants soient équivalents",
            (Heading::False, false) => "l'énoncé suivant est faux",
            (Heading::False, true) => "l'énoncé suivant soit faux",
            (Heading::Implication, false) => "l'implication suivante est vraie",
            (Heading::Implication, true) => "l'implication suivante soit vraie",
        }
    }

    fn declare(&self, group: &Group) -> String {
        let count = group.count();
        if group.labels().is_empty() {
            let what = match (noun(group.sort), count) {
                (Some(_), _) => counted(group),
                (None, 1) => " un objet".to_owned(),
                (None, _) => format!(" {} objets", number(count)),
            };
            return format!("On se donne{what}{}", of_type(group.sort));
        }
        let be = if count == 1 { "Soit" } else { "Soient" };
        format!("{be} {}", presented(group))
    }

    fn structures(&self, data: &[String], properties: &[String]) -> String {
        let part = |items: &[String], one: &str, many: &str| match items.len() {
            0 => None,
            1 => Some(format!("{one} {}", items[0])),
            _ => Some(format!("{many} {}", enumerate(items, "et"))),
        };
        let data = part(data, "la structure", "les structures");
        let properties = part(properties, "la propriété", "les propriétés");
        let parts: Vec<String> = data.into_iter().chain(properties).collect();
        format!("On suppose {}", parts.join(", ainsi que "))
    }

    fn quantifier(&self, quantifier: Quantifier, groups: &[Group]) -> String {
        let feminine = groups.iter().all(|g| is_feminine(g.sort));
        let unique = match quantifier {
            Quantifier::All => return format!("pour {}", every(groups)),
            Quantifier::Almost(filter) => return almost(filter, groups, feminine),
            // The plural "des entiers aussi grands que l'on veut" would suggest that what follows is
            // the same for all.
            Quantifier::ArbitrarilyLarge => {
                let one = self.quantifier(Quantifier::Exists, groups);
                return format!("au-delà de n'importe quel seuil, {one}");
            }
            Quantifier::Exists => false,
            Quantifier::Unique => true,
        };
        let pieces: Vec<String> = groups
            .iter()
            .map(|group| {
                let feminine = is_feminine(group.sort);
                let anonymous = group.names[0].is_none();
                let determiner = match (unique, group.count()) {
                    (true, _) => {
                        if feminine {
                            "une unique "
                        } else {
                            "un unique "
                        }
                    }
                    // "il existe `x : T`"
                    (false, _) if noun(group.sort).is_none() && !anonymous => "",
                    (false, 1) => {
                        if feminine {
                            "une "
                        } else {
                            "un "
                        }
                    }
                    (false, _) => "des ",
                };
                format!("{determiner}{}", variables(group))
            })
            .collect();
        let pieces = enumerate(&pieces, "et");
        let plural = groups.iter().map(Group::count).sum::<usize>() > 1;
        let such = match (feminine, plural) {
            (false, false) => "tel",
            (false, true) => "tels",
            (true, false) => "telle",
            (true, true) => "telles",
        };
        format!("il existe {pieces} {such} que")
    }

    fn amount(&self, finite: bool, groups: &[Group], dependent: bool) -> String {
        let lead = match (finite, dependent) {
            (true, false) => "il n'y a qu'un nombre fini",
            (true, true) => "il n'y ait qu'un nombre fini",
            (false, false) => "il y a une infinité",
            (false, true) => "il y ait une infinité",
        };
        let (elements, feminine) = elements(groups);
        let such = if feminine { "telles" } else { "tels" };
        format!("{lead} {} {such} que", de(&elements))
    }

    fn that(&self, lead: &str, clause: &str) -> String {
        format!(
            "{} {}",
            lead.strip_suffix(" que").unwrap_or(lead),
            que(clause)
        )
    }

    fn not(&self, clause: &str, dependent: bool) -> String {
        let lead = if dependent {
            "il ne soit pas vrai"
        } else {
            "il n'est pas vrai"
        };
        format!("{lead} {}", que(clause))
    }

    fn if_then(&self, hypotheses: &str, conclusion: &str) -> String {
        format!(
            "{}, alors {conclusion}",
            elide("si", "s'", hypotheses, &['i'])
        )
    }

    fn iff(&self, left: &str, right: &str) -> String {
        format!("{left} si et seulement si {right}")
    }

    fn join(&self, items: &[String], junction: Junction) -> String {
        match junction {
            Junction::And => enumerate(items, "et"),
            // Before ou, a comma sounds like "and".
            Junction::Or => items.join(" ou "),
        }
    }

    fn object(&self, term: &str, object: &Object) -> String {
        match *object {
            Object::Inductive {
                fields,
                cases,
                proposition,
            } => {
                let what = match proposition {
                    Some(true) => "une proposition définie",
                    Some(false) => "un type défini",
                    None => "défini",
                };
                let names: Vec<String> = cases.iter().map(|c| fragment(c)).collect();
                let by = match names.as_slice() {
                    _ if fields => "ses champs".to_owned(),
                    [] => "ses constructeurs".to_owned(),
                    [one] => format!("son constructeur {one}"),
                    _ => format!("ses constructeurs {}", enumerate(&names, "et")),
                };
                format!("{term} est {what} par {by}")
            }
            Object::Instance(ty) => format!("{term} fournit la structure {}", fragment(ty)),
            Object::Term(sort) => match noun(sort) {
                Some(n) => format!("{term} est {} {}", article(n.feminine), n.one),
                None => format!("{term} est{}", of_type(sort)),
            },
            Object::Field { name, of, sort } => {
                let of = match of {
                    Owner::Argument(x) => fragment(x),
                    Owner::Implied(ty) => format!("la structure {}", fragment(ty)),
                };
                let sort = sort
                    .map(|s| format!(", {}", described(s)))
                    .unwrap_or_default();
                format!("{term} est le champ {} de {of}{sort}", fragment(name))
            }
            Object::Unknown => format!("{term} est défini par son code Lean"),
        }
    }

    fn value(&self, term: &str, object: &Object, value: &str) -> String {
        let value = fragment(value);
        match *object {
            Object::Instance(ty) => {
                format!(
                    "{term} fournit la structure {}, définie par {value}",
                    fragment(ty)
                )
            }
            Object::Term(sort) => match noun(sort) {
                Some(n) if sort.printed().is_none() => {
                    let the = match (n.feminine, n.one.starts_with('e')) {
                        (_, true) => "l'",
                        (true, _) => "la ",
                        (false, _) => "le ",
                    };
                    format!("{term} est {the}{} {value}", n.one)
                }
                _ => format!("{term},{}, vaut {value}", of_type(sort)),
            },
            _ => format!("{term} vaut {value}"),
        }
    }

    fn set(&self, term: &str, member: &Group) -> String {
        let noun = noun(member.sort);
        let such = if is_feminine(member.sort) {
            "telles"
        } else {
            "tels"
        };
        format!(
            "{term} est l'ensemble des {} {such} que",
            named(member, noun.map(|n| n.many), "objets")
        )
    }

    fn structure(&self, term: &str, class: bool) -> String {
        let one = if class { "Une structure" } else { "Un" };
        format!("{one} {term} est la donnée de")
    }

    fn unseen(&self, names: &[String]) -> String {
        let verb = if names.len() > 1 {
            "n'apparaissent"
        } else {
            "n'apparaît"
        };
        format!(
            "{} {verb} pas dans cette définition telle que Lean l'affiche",
            enumerate(names, "et")
        )
    }

    fn alike(&self, formulas: &[String]) -> String {
        let verb = if formulas.len() > 1 {
            "apparaissent"
        } else {
            "apparaît"
        };
        format!(
            "{} {verb} plusieurs fois, mais Lean cache une différence : le sens n'est pas forcément \
             le même partout",
            enumerate(formulas, "et")
        )
    }

    fn hidden(
        &self,
        function: &str,
        argument: Option<&str>,
        values: &[String],
        once: bool,
    ) -> String {
        let value = match values {
            [one] if once => format!("vaut ici {one}"),
            [one] => format!("vaut {one} à un endroit au moins"),
            _ => format!("vaut {} à des endroits différents", enumerate(values, "et")),
        };
        match argument {
            Some(name) => {
                format!("Dans {function}, Lean n'affiche pas l'argument {name}, qui {value}")
            }
            None => format!("Dans {function}, un argument que Lean n'affiche pas {value}"),
        }
    }

    fn hidden_variable(&self, function: &str, variable: &str, once: bool) -> String {
        let place = if once { "" } else { ", à un endroit au moins" };
        format!("{function} dépend aussi de {variable}, que Lean n'affiche pas{place}")
    }

    fn more_hidden(&self, count: usize) -> String {
        let others = match count {
            1 => "un autre argument".to_owned(),
            _ => format!("{} autres arguments", number(count)),
        };
        format!("Lean n'affiche pas non plus {others} de ce genre")
    }

    fn unshown(&self, name: &str) -> String {
        format!(
            "Au moins un des énoncés écrits après {name} dépend aussi de {name}, que Lean n'y affiche \
             pas"
        )
    }

    fn large_enough(&self) -> &'static str {
        LARGE
    }
    fn close_enough(&self) -> &'static str {
        CLOSE
    }
    fn by_measure(&self) -> &'static str {
        BY_MEASURE
    }
    fn by_filter(&self) -> &'static str {
        BY_FILTER
    }

    fn enough(&self, large: bool, close: bool) -> &'static str {
        match (large, close) {
            (true, true) => {
                "Assez grand : à partir d'un certain seuil. Assez proche : dans une certaine zone \
                 autour du point. Le seuil peut dépendre de ce qui est introduit avant la \
                 variable. La zone aussi, ainsi que du point. Aucun des deux ne dépend de la \
                 variable, ni de ce qui est introduit après elle"
            }
            (false, true) => {
                "Assez proche : dans une certaine zone autour du point. Cette zone peut dépendre \
                 du point et de ce qui est introduit avant la variable, jamais de la variable ni \
                 de ce qui est introduit après elle"
            }
            _ => {
                "Assez grand : à partir d'un certain seuil. Ce seuil peut dépendre de ce qui est \
                 introduit avant la variable, jamais de la variable ni de ce qui est introduit \
                 après elle"
            }
        }
    }

    fn measure(&self) -> &'static str {
        "Au sens d'une mesure : les exceptions forment un ensemble de mesure nulle, qui peut être \
         infini"
    }

    fn filter(&self) -> &'static str {
        "Filtre : en Lean, ce qui fixe le sens de « presque tout ». Ce sens peut être loin du sens \
         courant"
    }

    fn subtraction(&self) -> &'static str {
        "Entre entiers naturels, la soustraction s'arrête à 0 : `2 - 3` vaut `0`"
    }

    fn division(&self) -> &'static str {
        "Entre entiers, la division donne le quotient entier : `7 / 2` vaut `3`"
    }

    fn in_lean_definition(&self, sentence: &str) -> String {
        format!(
            "Dans la définition Lean, {}",
            super::uncapitalized(sentence)
        )
    }

    fn holds(&self, name: &str) -> String {
        format!("L'énoncé {name} est vrai")
    }

    fn condition(&self, field: &str, structure: &str) -> String {
        format!("C'est la condition {field}, exigée par la définition de {structure}")
    }

    fn no_field(&self, term: &str, proposition: bool) -> String {
        let always = if proposition {
            " : cette propriété est toujours vraie"
        } else {
            ""
        };
        format!("{term} n'a aucun champ{always}")
    }

    fn satisfying(&self) -> &'static str {
        "vérifiant"
    }

    fn data(&self, group: &Group) -> String {
        let name = enumerate(&group.labels(), "et");
        match group.sort {
            Sort::Inst(ty) => format!("une structure {} ({name})", fragment(ty)),
            sort => match noun(sort) {
                Some(n) => format!("{} {} {name}{}", article(n.feminine), n.one, of_type(sort)),
                None => format!("{name}{}", of_type(sort)),
            },
        }
    }
}
