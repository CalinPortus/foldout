//! Everything the file holds about one definition: what is stored under its name, and who uses it.

use std::collections::HashSet;

use rusqlite::{Row, params};

use super::{Kind, Store, optional_text, unsigned};
use crate::model::DeclId;
use crate::names;

/// Longest list of steps that use the object.
pub const USERS_MAX: usize = 30;

/// Made by Lean for each type, never written by a person.
const MADE: [&str; 9] = [
    "casesOn",
    "recOn",
    "brecOn",
    "below",
    "noConfusion",
    "noConfusionType",
    "ctorIdx",
    "ctorElim",
    "ctorElimType",
];

#[derive(Clone, Debug)]
pub struct Piece {
    pub id: DeclId,
    /// Name as seen from the object.
    pub name: String,
    pub kind: Kind,
    /// A theorem for Lean, whatever `kind` says.
    proved: bool,
    pub module: String,
    /// Length in the file. 0: unknown.
    pub lines: u64,
    pub statement: Option<String>,
    pub value: Option<String>,
    pub doc: Option<String>,
    pub source: Option<String>,
    /// Steps that rest on it, directly or not.
    pub serves: u64,
    /// Steps that serve only it.
    pub own: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Object {
    /// Data that the definition asks for, in the order of the file.
    pub parts: Vec<Piece>,
    /// Conditions that the definition asks for, then those of the structures under its name. Lean
    /// lists them as theorems.
    pub rules: Vec<Piece>,
    /// Definitions stored under its name, the most used first.
    pub vocabulary: Vec<Piece>,
    /// Proved, by file.
    pub theorems: Vec<Piece>,
    /// Files, with the number of theorems whose statement names the object.
    pub files: Vec<(String, u64)>,
    /// Steps outside its name that use it, or something under its name.
    pub users: Vec<Piece>,
    /// How many there are: `users` stops at [`USERS_MAX`].
    pub users_total: usize,
}

const COLUMNS: &str = "d.id, d.display, d.kind, d.tag, d.module, d.line, d.end_line,
    d.statement_pp, d.value_pp, d.doc, d.source, m.downstream_count, m.dom_size";

impl Store {
    pub fn object(&self, id: DeclId) -> Object {
        let Some(brief) = self.brief(id) else {
            return Object::default();
        };
        let owner = brief.display.as_str();
        // `/` comes right after `.`: a range keeps the index, and `_` stays a plain character.
        let (first, last) = (format!("{owner}."), format!("{owner}/"));
        let piece = |r: &Row<'_>| read_piece(r, owner);
        let under: Vec<Piece> = self.or_note(
            self.conn
                .prepare(&format!(
                    "SELECT {COLUMNS} FROM decl d LEFT JOIN metric m ON m.decl_id = d.id
                     WHERE d.display > ?1 AND d.display < ?2 AND d.external = 0
                     ORDER BY d.module, d.line, d.id"
                ))
                .and_then(|mut s| s.query_map([&first, &last], piece)?.collect()),
        );
        let fields: HashSet<String> = self.fields(id).into_iter().collect();
        // A structure under its name has conditions too: nobody proves them.
        let inner = under.iter().filter(|piece| piece.kind.is_type());
        let inner: HashSet<String> = inner.flat_map(|piece| self.fields(piece.id)).collect();
        let mut inner_rules = Vec::new();
        let mut object = Object::default();
        for piece in under {
            let full = format!("{owner}.{}", piece.name);
            let made = MADE.contains(&names::last_component(&full))
                || names::is_generated(&full)
                || piece.kind == Kind::Recursor
                || (piece.kind == Kind::Constructor && brief.kind != Kind::Inductive);
            match (fields.contains(&full), piece.proved) {
                (true, true) => object.rules.push(piece),
                (true, false) => object.parts.push(piece),
                (false, true) if inner.contains(&full) => inner_rules.push(piece),
                (false, true) => object.theorems.push(piece),
                (false, false) if made => {}
                // What a value of this type can be.
                (false, false) if piece.kind == Kind::Constructor => object.parts.push(piece),
                (false, false) => object.vocabulary.push(piece),
            }
        }
        object.rules.append(&mut inner_rules);
        object
            .vocabulary
            .sort_by_key(|piece| std::cmp::Reverse(piece.serves));
        object.files = self.or_note(
            self.conn
                .prepare(
                    "SELECT d.module, count(*) AS theorems FROM dep p JOIN decl d ON d.id = p.src_id
                     WHERE p.dst_id = ?1 AND p.in_statement = 1
                       AND d.kind = 'theorem' AND d.external = 0
                     GROUP BY d.module ORDER BY theorems DESC, d.module",
                )
                .and_then(|mut s| {
                    s.query_map([id], |r| {
                        Ok((optional_text(r, 0)?.unwrap_or_default(), unsigned(r, 1)?))
                    })?
                    .collect()
                }),
        );
        object.users = self.or_note(
            self.conn
                .prepare(&format!(
                    "SELECT {COLUMNS} FROM decl d LEFT JOIN metric m ON m.decl_id = d.id
                     WHERE d.id IN (
                         SELECT p.src_id FROM decl o JOIN dep p ON p.dst_id = o.id
                         WHERE o.id = ?1 OR (o.display > ?2 AND o.display < ?3))
                       AND d.id <> ?1 AND NOT (d.display > ?2 AND d.display < ?3)
                       AND d.external = 0
                     ORDER BY m.dom_size DESC, m.downstream_count DESC, d.id"
                ))
                .and_then(|mut s| s.query_map(params![id, first, last], piece)?.collect()),
        );
        object.users_total = object.users.len();
        object.users.truncate(USERS_MAX);
        object
    }
}

fn read_piece(r: &Row<'_>, owner: &str) -> rusqlite::Result<Piece> {
    let text = |i| -> rusqlite::Result<Option<String>> {
        Ok(optional_text(r, i)?.filter(|s| !s.trim().is_empty()))
    };
    let display = text(1)?.unwrap_or_default();
    let kind = text(2)?.unwrap_or_default();
    let line = |i| r.get::<_, Option<i64>>(i);
    let lines = match (line(5)?, line(6)?) {
        (Some(first), Some(last)) if first > 0 && last >= first => last - first + 1,
        _ => 0,
    };
    let source = text(10)?;
    Ok(Piece {
        id: r.get(0)?,
        name: names::inside(&display, owner)
            .unwrap_or(&display)
            .to_owned(),
        kind: Kind::new(&kind, text(3)?.as_deref()).written(source.as_deref(), &display),
        proved: kind == "theorem",
        module: text(4)?.unwrap_or_default(),
        lines: u64::try_from(lines).unwrap_or_default(),
        statement: text(7)?,
        value: text(8)?,
        doc: text(9)?,
        source,
        serves: unsigned(r, 11)?,
        own: unsigned(r, 12)?,
    })
}
