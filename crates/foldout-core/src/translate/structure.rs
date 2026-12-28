//! Parts of a structure, read from its constructor.

use super::mention::{Names, identifiers};
use crate::tree::{Binder, Class, Info, Node, Tree};

pub struct Parts<'a> {
    /// Parameters of the structure, as the constructor names them.
    pub parameters: &'a [Binder],
    /// Fields that hold an object, in the order of the source.
    pub data: Vec<&'a Binder>,
    /// Fields that hold a fact.
    pub properties: Vec<&'a Binder>,
}

/// `tree`: the structure. `None` when the constructor does not match it, or when the properties
/// cannot be read after the data.
pub fn parts<'a>(tree: &Tree, constructor: &'a Tree) -> Option<Parts<'a>> {
    let (parameters, fields) = constructor.binders.split_at_checked(tree.binders.len())?;
    // The constructor can name an instance argument that the structure leaves without a name.
    let same = |a: &Binder, b: &Binder| {
        let hidden = b.name.is_none() && b.info != Info::Explicit;
        a.ty == b.ty && a.class == b.class && (a.name == b.name || hidden)
    };
    if !parameters
        .iter()
        .zip(&tree.binders)
        .all(|(a, b)| same(a, b))
    {
        return None;
    }
    if fields.iter().any(|f| f.name.is_none()) {
        return None;
    }
    // A field moves above the properties written before it: they must have nothing to do with it.
    for (i, field) in fields.iter().enumerate() {
        if field.class == Class::Prop {
            continue;
        }
        let mut before = fields[..i]
            .iter()
            .filter(|f| f.class == Class::Prop)
            .peekable();
        if before.peek().is_some() && field.ty.contains('⋯') {
            return None;
        }
        let linked = |p: &Binder| {
            let mut names = Names::default();
            names.add_type(p);
            field.name.as_deref().is_some_and(|n| names.contains(n))
                || p.name
                    .as_deref()
                    .is_some_and(|n| identifiers(&field.ty).any(|w| w == n))
        };
        if before.any(linked) {
            return None;
        }
    }
    let (properties, data) = fields.iter().partition(|f| f.class == Class::Prop);
    Some(Parts {
        parameters,
        data,
        properties,
    })
}

/// Field read by a projection.
pub struct Projection<'a> {
    pub field: &'a str,
    /// Position of the structure in the arguments of the projection.
    pub at: usize,
    /// Type that the constructor gives to the field. `None` when it is written with names that the
    /// arguments of the projection do not have.
    pub ty: Option<&'a str>,
}

/// - Lean writes the body of a projection `self.2`: second field.
/// - The arguments are the parameters of the structure, then the structure.
pub fn projection<'a>(name: &str, tree: &Tree, constructor: &'a Tree) -> Option<Projection<'a>> {
    let (at, number) = numbered_field(tree)?;
    let binder = constructor.binders.get(at + number.checked_sub(1)?)?;
    let field = binder.name.as_deref()?;
    if field != crate::names::last_component(name) {
        return None;
    }
    let (parameters, fields) = constructor.binders.split_at(at);
    let same = |(a, b): (&Binder, &Binder)| a.name == b.name && a.ty == b.ty;
    let words: Vec<&str> = identifiers(&binder.ty).collect();
    let another = |b: &Binder| b.name.as_deref().is_some_and(|n| words.contains(&n));
    let clear = parameters.iter().zip(&tree.binders).all(same)
        && !fields.iter().any(another)
        && !binder.ty.contains(['⋯', '✝']);
    Some(Projection {
        field,
        at,
        ty: clear.then_some(binder.ty.as_str()),
    })
}

/// `x.2`, alone or applied: position of the argument `x`, number of the field. The body of the tree
/// is a value, or a formula when the field is a proposition.
pub fn numbered_field(tree: &Tree) -> Option<(usize, usize)> {
    let text = match (&tree.value, &tree.body) {
        (Some(value), _) => value,
        (None, Some(Node::Atom(formula))) => formula,
        _ => return None,
    };
    let head = text.split(' ').next()?;
    let (argument, number) = head.split_once('.')?;
    let at = tree
        .binders
        .iter()
        .position(|b| b.name.as_deref() == Some(argument))?;
    Some((at, number.parse().ok()?))
}
