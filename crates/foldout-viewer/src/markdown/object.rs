//! One definition and everything about it as Markdown: the material of an object sheet, see
//! docs/objects/README.md. What a program can collect, without a judgement.

use super::{Choice, FACTS, Page, code};
use crate::i18n::{Key, t, tf, tn};
use crate::names;
use crate::sheet::{Section, Sheet};
use crate::store::{Meta, Object, Piece, Store, USERS_MAX};

/// File to save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export {
    pub name: String,
    pub text: String,
}

pub fn export(store: &Store, meta: &Meta, sheet: &Sheet, apart: bool) -> Export {
    let brief = &sheet.details.brief;
    let mut choice = Choice::default();
    choice.tick_all(true);
    choice.full = true;
    // Replaced by the lists below.
    *choice.tick(Section::Uses) = false;
    *choice.tick(Section::UsedBy) = false;
    let mut page = Page::default();
    page.add(super::page(store, meta, sheet, apart, &choice).trim_end());
    let object = store.object(brief.id);
    page.object(&object, names::last_component(&brief.display));
    Export {
        name: file_name(&brief.label),
        text: page.0.join("\n\n") + "\n",
    }
}

/// Windows refuses some characters, and some whole names such as `CON`: hence the prefix.
fn file_name(label: &str) -> String {
    let safe = |c: char| match c {
        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
        c if c.is_control() => '-',
        c => c,
    };
    let label: String = label.chars().map(safe).take(100).collect();
    format!("foldout-{label}.md")
}

impl Page {
    fn object(&mut self, object: &Object, name: &str) {
        self.title(Key::ObjectTitle);
        self.add(tf(
            Key::ObjectNames,
            &[("name", &code(&format!("{name}.")))],
        ));
        let counts = [
            (Key::ObjectParts, object.parts.len()),
            (Key::ObjectRules, object.rules.len()),
            (Key::ObjectVocabulary, object.vocabulary.len()),
            (Key::ObjectTheorems, object.theorems.len()),
        ];
        self.list(
            counts
                .into_iter()
                .map(|(key, count)| format!("{}{FACTS}{count}", t(key))),
        );
        self.add(t(Key::ObjectTodo));
        let todo = [
            Key::ObjectTodoRules,
            Key::ObjectTodoSort,
            Key::ObjectTodoMain,
            Key::ObjectTodoCheck,
        ];
        self.list(todo.into_iter().map(|key| t(key).to_owned()));

        // The definition above holds their source.
        let bare = |page: &mut Self, piece: &Piece| page.piece(piece, false);
        let whole = |page: &mut Self, piece: &Piece| page.piece(piece, true);
        self.pieces(Key::ObjectParts, None, &object.parts, bare);
        self.pieces(
            Key::ObjectRules,
            Some(Key::ObjectRulesHint),
            &object.rules,
            bare,
        );
        self.pieces(
            Key::ObjectVocabulary,
            Some(Key::ObjectVocabularyHint),
            &object.vocabulary,
            whole,
        );
        let mut module = String::new();
        self.pieces(
            Key::ObjectTheorems,
            None,
            &object.theorems,
            |page, piece| {
                if piece.module != module {
                    module.clone_from(&piece.module);
                    page.add(tf(Key::DetailsPlaceNoLine, &[("module", &code(&module))]));
                }
                page.piece(piece, true);
            },
        );

        if !object.files.is_empty() {
            self.title(Key::ObjectFiles);
            let total = object.files.iter().map(|(_, count)| count).sum();
            self.add(tn(Key::ObjectFilesTotal, total));
            let files = object.files.iter();
            self.list(files.map(|(file, count)| format!("{}{FACTS}{count}", code(file))));
        }
        self.pieces(
            Key::ObjectUsers,
            Some(Key::ObjectUsersHint),
            &object.users,
            |page, piece| page.piece(piece, false),
        );
        let left = object.users_total.saturating_sub(USERS_MAX);
        if left > 0 {
            self.add(tn(Key::CopyLeft, left as u64));
        }
    }

    fn title(&mut self, key: Key) {
        self.add(format!("## {}", t(key)));
    }

    fn pieces(
        &mut self,
        title: Key,
        hint: Option<Key>,
        pieces: &[Piece],
        mut add: impl FnMut(&mut Self, &Piece),
    ) {
        if pieces.is_empty() {
            return;
        }
        self.title(title);
        self.add(hint.map_or("", t));
        for piece in pieces {
            add(self, piece);
        }
    }

    /// `whole`: with the text of the author, proof included.
    fn piece(&mut self, piece: &Piece, whole: bool) {
        self.add(format!("### {}", code(&piece.name)));
        let facts = [
            Some(t(piece.kind.label()).to_owned()),
            (piece.lines > 0).then(|| tn(Key::ObjectLines, piece.lines)),
            (piece.serves > 0).then(|| tn(Key::PlaceDownstream, piece.serves)),
            (piece.own > 0).then(|| tn(Key::PlaceOwn, piece.own)),
        ];
        self.list(facts.into_iter().flatten());
        let source = piece.source.as_deref().filter(|_| whole);
        // The source opens with the comment.
        if source.is_none() {
            self.quote(piece.doc.as_deref().unwrap_or_default());
        }
        // The source can leave out conditions written earlier in the file.
        if let Some(statement) = &piece.statement {
            self.lean(statement);
        }
        match (source, &piece.value) {
            (Some(source), _) => self.lean(source),
            (None, Some(value)) if whole => self.lean(value),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accepts_the_name_of_the_file() {
        for (label, expected) in [
            ("Tensor.Layout", "foldout-Tensor.Layout.md"),
            ("CON", "foldout-CON.md"),
            ("«a/b:c»?", "foldout-«a-b-c»-.md"),
        ] {
            assert_eq!(file_name(label), expected);
        }
        assert!(file_name(&"é".repeat(400)).chars().count() < 120);
    }
}
