//! Read-only access to atlas.db. Everything is read on demand, through indexes.

use std::cell::{OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rusqlite::{Connection, ErrorCode, MAIN_DB, OpenFlags, OptionalExtension, Row, params};

use crate::i18n::{Key, current, t, tf};
use crate::mentions::{Mention, Mentions, Used};
use crate::model::{Children, DeclId, Links, Source};
use crate::names;
use crate::signs::Signs;
use crate::tactics;

mod backbone;
mod object;
pub use backbone::{Backbone, Entry, Limits, Order, Part};
pub use object::{Object, Piece, USERS_MAX};

pub const FORMAT_VERSION: &str = "1";

/// Why a file, or a part of it, cannot be read or saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenError {
    NotFound,
    NotDatabase,
    /// Table that is missing.
    NotAtlas(&'static str),
    NoVersion,
    Version(String),
    Empty,
    /// Cut short or overwritten.
    Damaged,
    /// Name of the file beside it that holds its last changes.
    Unsaved(String),
    /// The file does not open. Text of SQLite or of the system.
    Read(String),
    /// The file is open, one query failed. Text of SQLite.
    Query(String),
    /// A text could not be saved. Text of the system.
    Save(String),
}

impl OpenError {
    pub fn title(&self) -> &'static str {
        t(match self {
            Self::Save(_) => Key::ErrorSaveTitle,
            _ => Key::ErrorTitle,
        })
    }

    pub fn message(&self) -> String {
        match self {
            Self::NotFound => t(Key::ErrorNotFound).to_owned(),
            Self::NotDatabase => t(Key::ErrorNotDatabase).to_owned(),
            Self::NotAtlas(table) => tf(Key::ErrorNotAtlas, &[("table", table)]),
            Self::Version(found) => tf(
                Key::ErrorVersion,
                &[("found", found), ("expected", &FORMAT_VERSION)],
            ),
            Self::NoVersion => t(Key::ErrorNoVersion).to_owned(),
            Self::Empty => t(Key::ErrorEmpty).to_owned(),
            Self::Damaged => t(Key::ErrorDamaged).to_owned(),
            Self::Unsaved(name) => tf(Key::ErrorUnsaved, &[("name", name)]),
            Self::Read(detail) => tf(Key::ErrorRead, &[("detail", detail)]),
            Self::Query(detail) => tf(Key::ErrorQuery, &[("detail", detail)]),
            Self::Save(detail) => tf(Key::ErrorSave, &[("detail", detail)]),
        }
    }

    /// `other` tells what was being done, for the errors without a message of their own.
    fn new(error: &rusqlite::Error, other: fn(String) -> Self) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase) => Self::NotDatabase,
            Some(ErrorCode::DatabaseCorrupt) => Self::Damaged,
            _ => other(error.to_string()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Theorem,
    /// A theorem that its author calls a lemma. Only the source text tells.
    Lemma,
    Definition,
    Abbreviation,
    Structure,
    Class,
    Instance,
    Inductive,
    Constructor,
    Recursor,
    Opaque,
    Axiom,
    Quotient,
    Other,
}

impl Kind {
    fn new(kind: &str, tag: Option<&str>) -> Self {
        match (kind, tag) {
            (_, Some("instance")) => Self::Instance,
            (_, Some("class")) => Self::Class,
            (_, Some("structure")) => Self::Structure,
            (_, Some("abbrev")) => Self::Abbreviation,
            ("theorem", _) => Self::Theorem,
            ("def", _) => Self::Definition,
            ("inductive", _) => Self::Inductive,
            ("ctor", _) => Self::Constructor,
            ("recursor", _) => Self::Recursor,
            ("opaque", _) => Self::Opaque,
            ("axiom", _) => Self::Axiom,
            ("quot", _) => Self::Quotient,
            _ => Self::Other,
        }
    }

    /// With the word of the author, read in the source text.
    fn written(self, source: Option<&str>, display: &str) -> Self {
        match (self, source) {
            (Self::Theorem, Some(source)) if tactics::is_lemma(source, display) => Self::Lemma,
            _ => self,
        }
    }

    pub fn label(self) -> Key {
        match self {
            Self::Theorem => Key::KindTheorem,
            Self::Lemma => Key::KindLemma,
            Self::Definition => Key::KindDefinition,
            Self::Abbreviation => Key::KindAbbreviation,
            Self::Structure => Key::KindStructure,
            Self::Class => Key::KindClass,
            Self::Instance => Key::KindInstance,
            Self::Inductive => Key::KindInductive,
            Self::Constructor => Key::KindConstructor,
            Self::Recursor => Key::KindRecursor,
            Self::Opaque => Key::KindOpaque,
            Self::Axiom => Key::KindAxiom,
            Self::Quotient => Key::KindQuotient,
            Self::Other => Key::KindOther,
        }
    }

    /// One plain sentence, for the words that Lean alone uses that way.
    pub fn hint(self) -> Option<Key> {
        Some(match self {
            Self::Theorem | Self::Definition | Self::Other => return None,
            Self::Lemma => Key::HintLemma,
            Self::Abbreviation => Key::HintAbbreviation,
            Self::Structure => Key::HintStructure,
            Self::Class => Key::HintClass,
            Self::Instance => Key::HintInstance,
            Self::Inductive => Key::HintInductive,
            Self::Constructor => Key::HintConstructor,
            Self::Recursor => Key::HintRecursor,
            Self::Opaque => Key::HintOpaque,
            Self::Axiom => Key::HintAxiom,
            Self::Quotient => Key::HintQuotient,
        })
    }

    /// Part of the vocabulary of the proof.
    pub fn is_notion(self) -> bool {
        matches!(
            self,
            Self::Definition
                | Self::Abbreviation
                | Self::Structure
                | Self::Class
                | Self::Inductive
                | Self::Opaque
        )
    }

    /// Made by its constructors.
    fn is_type(self) -> bool {
        matches!(self, Self::Structure | Self::Class | Self::Inductive)
    }
}

/// What the lists and the canvas need. Small, cached.
#[derive(Clone, Debug)]
pub struct Brief {
    pub id: DeclId,
    pub display: String,
    /// `display` without the namespace of the roots. Library names stay whole.
    pub label: String,
    /// Set when another declaration bears the same name: only the file tells them apart.
    pub module: Option<Module>,
    pub kind: Kind,
    /// A theorem for Lean, whatever `kind` says: an instance may be a proved property.
    pub proved: bool,
    pub external: bool,
    pub is_root: bool,
    /// Comment of the library, whole. `None` for a declaration of the proof: its panel has readings.
    pub library_doc: Option<String>,
    /// Entries in the dependency table, library included.
    pub deps: u64,
    pub dom_size: u64,
    pub used_by: u64,
    pub downstream: u64,
    pub upstream: u64,
}

impl Brief {
    pub fn kind_label(&self) -> Key {
        match self.kind {
            Kind::Theorem | Kind::Lemma if self.is_root => Key::KindMain,
            Kind::Instance if self.proved => Key::KindProvedInstance,
            kind => kind.label(),
        }
    }
}

/// Lean file of a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    /// `name` without the namespace of the roots, as for a declaration.
    pub label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Human,
    Model,
    Auto,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub lang: String,
    pub text: String,
    pub origin: Origin,
    pub reviewed_by: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub dom_size: u64,
    pub used_by: u64,
    pub downstream: u64,
    pub uses: u64,
    pub upstream: u64,
}

/// Everything the right panel shows about one declaration, lists excluded.
#[derive(Clone, Debug)]
pub struct Details {
    pub brief: Brief,
    pub module: String,
    pub line: Option<u32>,
    pub statement: Option<String>,
    pub value: Option<String>,
    pub doc: Option<String>,
    /// Text at the top of the file of the declaration.
    pub file_doc: Option<String>,
    pub source: Option<String>,
    pub twin: Option<String>,
    /// Declaration of the twin, when the file holds it. `None` for a twin written with its library.
    pub twin_id: Option<DeclId>,
    /// Roots only.
    pub axioms: Option<Vec<String>>,
    pub place: Option<Place>,
    pub readings: Vec<Reading>,
    /// What the readings name.
    pub mentions: Mentions,
    /// What `statement` and `value` name.
    pub printed_mentions: Mentions,
}

/// Reading in `lang`, else in any other language.
/// In one language: a person first, then a model, then the fixed rules.
pub fn best_reading<'a>(readings: &'a [Reading], lang: &str) -> Option<&'a Reading> {
    readings
        .iter()
        .min_by_key(|r| (r.lang != lang, r.origin as u8))
}

impl Details {
    pub fn reading(&self, lang: &str) -> Option<&Reading> {
        best_reading(&self.readings, lang)
    }
}

/// A notion that a statement rests on.
#[derive(Clone, Debug)]
pub struct Term {
    pub id: DeclId,
    pub readings: Vec<Reading>,
    /// Definition that uses it. `None`: the statement itself does.
    pub via: Option<DeclId>,
    /// Short Lean body that the reading leaves out: "`H` is a real number" explains nothing.
    pub value: Option<String>,
    /// What the readings and `value` name.
    pub mentions: Mentions,
}

/// Notions explained under one statement.
#[derive(Clone, Debug, Default)]
pub struct Terms {
    pub list: Vec<Term>,
    /// The statement rests on others, which the list leaves out.
    pub cut: bool,
}

/// Text of the `meta` table with its translations, chosen when it is drawn:
/// the language may change while a file is open.
#[derive(Clone, Debug, Default)]
pub struct Localized {
    text: Option<String>,
    by_lang: Vec<(String, String)>,
}

impl Localized {
    pub fn get(&self, lang: &str) -> Option<&str> {
        self.by_lang
            .iter()
            .find(|(code, _)| code == lang)
            .map(|(_, text)| text)
            .or(self.text.as_ref())
            .map(String::as_str)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub id: DeclId,
    /// The statement of the user mentions the used one.
    pub in_statement: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Meta {
    title: Localized,
    /// Name of the file, for a proof without a title.
    stem: String,
    /// What the proof shows, as given at import. Lean does not check it.
    about: Localized,
    pub lean: Option<String>,
    pub source_url: Option<String>,
    pub source_license: Option<String>,
    pub roots: Vec<DeclId>,
    /// Project declarations.
    pub project: u64,
    pub library: u64,
}

impl Meta {
    pub fn title(&self) -> &str {
        self.title.get(current().code()).unwrap_or(&self.stem)
    }

    pub fn about(&self) -> Option<&str> {
        self.about.get(current().code())
    }
}

/// Lists of the left panel, except the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ranking {
    Pivotal,
    Definitions,
    Twins,
}

#[derive(Clone, Debug, Default)]
pub struct Ranked {
    pub ids: Vec<DeclId>,
    pub total: usize,
    /// `Pivotal` only: betweenness was not computed, the order is the number of users.
    pub fallback: bool,
    /// `Twins` only: the statements were compared with the library.
    pub compared: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Found {
    pub ids: Vec<DeclId>,
    pub total: usize,
    /// More matches exist than were ranked.
    pub cut: bool,
}

/// Steps whose comment, or files whose text, holds the words searched.
#[derive(Clone, Debug, Default)]
pub struct Told {
    pub hits: Vec<Hit>,
    pub total: usize,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub id: DeclId,
    /// Name of the step or of the file.
    pub name: String,
    /// Part of the comment around the longest word found, on one line.
    pub text: String,
    /// Places of the words in `text`, in characters, in order, apart from each other.
    pub words: Vec<Range<usize>>,
}

/// Comment of a step of the proof, or text at the top of a file.
struct Comment {
    /// The step, or the one of the file with the most steps of its own.
    id: DeclId,
    /// On one line.
    text: String,
    /// `text` in lower case, with as many characters.
    lower: String,
    /// Name of the step or of the file.
    name: String,
    /// Steps that only serve this one.
    own: u64,
}

impl Comment {
    /// `id`, text, name, steps of its own.
    fn read(r: &Row<'_>) -> rusqlite::Result<Self> {
        let doc = optional_text(r, 1)?.unwrap_or_default();
        let text = doc.split_whitespace().collect::<Vec<_>>().join(" ");
        Ok(Self {
            id: r.get(0)?,
            lower: lower(&text),
            text,
            name: optional_text(r, 2)?.unwrap_or_default(),
            own: unsigned(r, 3)?,
        })
    }
}

/// What a short name could be confused with.
#[derive(Default)]
struct Names {
    /// Display names, with the number of declarations that bear them.
    whole: HashMap<String, u32>,
    /// Last components of the names of the proof, counted in the same way.
    ends: HashMap<String, u32>,
}

pub struct Store {
    conn: Connection,
    path: PathBuf,
    briefs: RefCell<HashMap<DeclId, Rc<Brief>>>,
    children: RefCell<HashMap<DeclId, Rc<Children>>>,
    /// Namespace shared by the roots, known once `meta` was read.
    namespace: OnceCell<String>,
    /// Read once, in one pass over an index.
    names: OnceCell<Names>,
    /// Some statement tree has `signs`. Files made before that key have none.
    signed: OnceCell<bool>,
    comments: OnceCell<Vec<Comment>>,
    files: OnceCell<Vec<Comment>>,
    /// First query error, shown once to the user.
    fault: RefCell<Option<OpenError>>,
}

const MAGIC: &[u8] = b"SQLite format 3\0";
/// Header of a database. Bytes 18 and 19: how it is written and read, 2 for the WAL mode.
const HEADER: usize = 100;

const NO_LOCK_VFS: &str = if cfg!(windows) {
    "win32-none"
} else {
    "unix-none"
};

/// Longest list kept for a ranking.
const RANKED_MAX: usize = 300;
/// Matches read before ranking a search.
const SEARCH_MAX: usize = 4000;
const SEARCH_SHOWN: usize = 60;
/// Shorter, a word is in nearly every comment.
pub const COMMENT_WORD: usize = 3;
/// Characters of a comment shown before the longest word found, and in all.
const HIT_BEFORE: usize = 40;
const HIT_CHARS: usize = 150;
/// Longest list of notions explained under one statement.
pub const TERMS_MAX: usize = 60;
/// Longest body shown beside a reading, as for `value` in docs/format.md.
const VALUE_MAX: usize = 200;

impl Store {
    /// Without file locks: network folders refuse them, and the writer never touches a finished
    /// file. A copy in memory is the last resort.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let head = read_header(path)?;
        if head[19] == 2 {
            // SQLite would write two files beside this one, and wait for locks on a share.
            if let Some(name) = unsaved_changes(path) {
                return Err(OpenError::Unsaved(name));
            }
            return Self::open_in_memory(path);
        }
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        // SQLite reads nothing on open: a format error shows up on the first query.
        let opened = Connection::open_with_flags_and_vfs(path, flags, NO_LOCK_VFS)
            .map_err(|e| OpenError::new(&e, OpenError::Read))
            .and_then(Self::probe);
        match opened {
            Ok(conn) => Ok(Self::new(conn, path)),
            Err(OpenError::Read(_)) => Self::open_in_memory(path),
            Err(e) => Err(e),
        }
    }

    /// In memory and not in the temporary folder: nothing is left behind, even after a crash.
    fn open_in_memory(path: &Path) -> Result<Self, OpenError> {
        let mut head = read_header(path)?;
        // SQLite refuses the WAL mode in memory. Without a WAL file both modes read the same.
        head[18..20].fill(1);
        let system = |e: std::io::Error| OpenError::Read(e.to_string());
        let mut file = File::open(path).map_err(|_| OpenError::NotFound)?;
        let size = file.metadata().map_err(system)?.len();
        file.seek(SeekFrom::Start(HEADER as u64)).map_err(system)?;
        let sqlite = |e: rusqlite::Error| OpenError::new(&e, OpenError::Read);
        let mut conn = Connection::open_in_memory().map_err(sqlite)?;
        conn.deserialize_read_exact(MAIN_DB, head.chain(file), size as usize, true)
            .map_err(sqlite)?;
        Ok(Self::new(Self::probe(conn)?, path))
    }

    fn new(conn: Connection, path: &Path) -> Self {
        Self {
            conn,
            path: path.to_owned(),
            briefs: RefCell::default(),
            children: RefCell::default(),
            namespace: OnceCell::new(),
            names: OnceCell::new(),
            signed: OnceCell::new(),
            comments: OnceCell::new(),
            files: OnceCell::new(),
            fault: RefCell::default(),
        }
    }

    /// First reads, checks of the format.
    fn probe(conn: Connection) -> Result<Connection, OpenError> {
        let _ = conn.pragma_update(None, "cache_size", -65536);
        let read = |e: rusqlite::Error| OpenError::new(&e, OpenError::Read);
        let tables: HashSet<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
            .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect())
            .map_err(read)?;
        for table in ["meta", "decl", "dep", "metric", "summary"] {
            if !tables.contains(table) {
                return Err(OpenError::NotAtlas(table));
            }
        }
        let version: Option<String> = conn
            .query_row(
                "SELECT CAST(value AS TEXT) FROM meta WHERE key = 'format_version'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(read)?;
        match version {
            Some(v) if v == FORMAT_VERSION => {}
            Some(v) => return Err(OpenError::Version(v)),
            None => return Err(OpenError::NoVersion),
        }
        let any: Option<i64> = conn
            .query_row("SELECT id FROM decl LIMIT 1", [], |r| r.get(0))
            .optional()
            .map_err(read)?;
        if any.is_none() {
            return Err(OpenError::Empty);
        }
        // One read transaction for the life of the store. Otherwise each query checks the file
        // for changes: slow on a network share.
        conn.execute_batch("BEGIN").map_err(read)?;
        Ok(conn)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// First error met while reading, given once.
    pub fn take_fault(&self) -> Option<OpenError> {
        self.fault.borrow_mut().take()
    }

    /// A damaged file must not stop the program: note the error, show what is readable.
    fn or_note<T: Default>(&self, result: rusqlite::Result<T>) -> T {
        result.unwrap_or_else(|e| {
            let error = OpenError::new(&e, OpenError::Query);
            self.fault.borrow_mut().get_or_insert(error);
            T::default()
        })
    }

    fn ids(&self, sql: &str, params: impl rusqlite::Params) -> Vec<DeclId> {
        self.or_note(
            self.conn
                .prepare_cached(sql)
                .and_then(|mut s| s.query_map(params, |r| r.get(0))?.collect()),
        )
    }

    fn count(&self, sql: &str) -> u64 {
        self.or_note(self.conn.query_row(sql, [], |r| unsigned(r, 0)))
    }

    pub fn meta(&self) -> Meta {
        let all: Vec<(String, String)> = self.or_note(
            self.conn
                .prepare("SELECT key, value FROM meta ORDER BY key")
                .and_then(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()),
        );
        let filled = || all.iter().filter(|(_, value)| !value.trim().is_empty());
        let get = |key: &str| -> Option<String> {
            let found = filled().find(|(k, _)| k == key);
            found.map(|(_, value)| value.trim().to_owned())
        };
        let localized = |key: &str| Localized {
            text: get(key),
            by_lang: filled()
                .filter_map(|(k, value)| {
                    let lang = k.strip_prefix(key)?.strip_prefix('.')?;
                    Some((lang.to_owned(), value.trim().to_owned()))
                })
                .collect(),
        };
        // By name: `is_root` has no index, and the rows are wide.
        let mut roots: Vec<DeclId> = get("roots")
            .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
            .unwrap_or_default()
            .iter()
            .flat_map(|name| self.ids("SELECT id FROM decl WHERE name = ?1", [name]))
            .collect();
        if roots.is_empty() {
            roots = self.ids("SELECT id FROM decl WHERE is_root = 1 ORDER BY id", []);
        }
        let displays: Vec<String> = roots
            .iter()
            .filter_map(|id| {
                let sql = "SELECT display FROM decl WHERE id = ?1";
                self.conn.query_row(sql, [id], |r| r.get(0)).ok()
            })
            .collect();
        let namespace = names::common_namespace(displays.iter().map(String::as_str));
        let _ = self.namespace.set(namespace.to_owned());
        let project = self.count("SELECT count(*) FROM metric");
        Meta {
            title: localized("title"),
            stem: {
                let stem = self.path.file_stem().unwrap_or_default();
                stem.to_string_lossy().into_owned()
            },
            about: localized("about"),
            lean: get("lean_version"),
            source_url: get("source_url"),
            source_license: get("source_license"),
            roots,
            project,
            library: self
                .count("SELECT count(*) FROM decl")
                .saturating_sub(project),
        }
    }

    pub fn brief(&self, id: DeclId) -> Option<Rc<Brief>> {
        if let Some(brief) = self.briefs.borrow().get(&id) {
            return Some(brief.clone());
        }
        let mut found = self.or_note(
            self.conn
                .prepare_cached(
                    "SELECT d.id, d.display, d.name, d.kind, d.tag, d.external, d.is_root,
                            (SELECT count(*) FROM dep WHERE src_id = d.id),
                            m.dom_size, m.used_by, m.downstream_count, m.upstream_count,
                            CASE WHEN d.external THEN d.doc END,
                            CASE WHEN d.kind = 'theorem' AND NOT d.external
                                 AND instr(d.source, 'lemma') THEN d.source END
                     FROM decl d LEFT JOIN metric m ON m.decl_id = d.id WHERE d.id = ?1",
                )
                .and_then(|mut s| s.query_row([id], read_brief).optional()),
        )?;
        if !found.external {
            found.label = self.label(&found.display, found.is_root);
        }
        found.module = self.homonym_module(id, &found.display);
        let brief = Rc::new(found);
        self.briefs.borrow_mut().insert(id, brief.clone());
        Some(brief)
    }

    fn names(&self) -> &Names {
        self.names.get_or_init(|| {
            // The index on `display` holds the names, `metric` has one row for each of the proof.
            let sql = "SELECT d.display, m.decl_id IS NOT NULL
                       FROM decl d LEFT JOIN metric m ON m.decl_id = d.id";
            self.or_note(self.conn.prepare(sql).and_then(|mut s| {
                let mut names = Names::default();
                let mut rows = s.query([])?;
                while let Some(r) = rows.next()? {
                    let name = optional_text(r, 0)?.unwrap_or_default();
                    if r.get(1)? {
                        let end = names::last_component(&name).to_owned();
                        *names.ends.entry(end).or_default() += 1;
                    }
                    *names.whole.entry(name).or_default() += 1;
                }
                Ok(names)
            }))
        })
    }

    fn namespace(&self) -> &str {
        self.namespace.get().map_or("", String::as_str)
    }

    /// Name without the namespace of the roots. It stays whole:
    /// - when another declaration would read the same;
    /// - when a single word is left and ends another name of the proof: Lean writes that word
    ///   for either of them, depending on the file. Not said of a main theorem: no statement uses
    ///   it, and the screen says what it is.
    ///
    /// Same rule as `names::short` in foldout-core: the readings hold these names.
    fn label(&self, display: &str, root: bool) -> String {
        let mut namespace = self.namespace();
        let label = names::relative(display, namespace);
        if label == display {
            return label.to_owned();
        }
        let names = self.names();
        let single = names::namespace(label).is_empty();
        if single && !root && names.ends.get(label).is_some_and(|n| *n > 1) {
            return display.to_owned();
        }
        // The same end under each namespace that a reader could think of.
        loop {
            let other = match namespace {
                "" => label.to_owned(),
                _ => format!("{namespace}.{label}"),
            };
            if other != display && names.whole.contains_key(&other) {
                return display.to_owned();
            }
            if namespace.is_empty() {
                return label.to_owned();
            }
            namespace = names::namespace(namespace);
        }
    }

    /// Two files may each hold a private declaration of the same name.
    fn homonym_module(&self, id: DeclId, display: &str) -> Option<Module> {
        if self.names().whole.get(display).is_none_or(|n| *n < 2) {
            return None;
        }
        let all: Vec<(DeclId, String)> = self.or_note(
            self.conn
                .prepare_cached("SELECT id, module FROM decl WHERE display = ?1")
                .and_then(|mut s| {
                    s.query_map([display], |r| {
                        Ok((r.get(0)?, optional_text(r, 1)?.unwrap_or_default()))
                    })?
                    .collect()
                }),
        );
        let (_, name) = all.iter().find(|(other, _)| *other == id)?;
        if name.is_empty() {
            return None;
        }
        let label = names::relative(name, self.namespace());
        let same = |(_, other): &(DeclId, String)| {
            other != name && names::relative(other, self.namespace()) == label
        };
        Some(Module {
            name: name.clone(),
            label: if all.iter().any(same) { name } else { label }.to_owned(),
        })
    }

    pub fn find(&self, name: &str) -> Option<DeclId> {
        let exact = self.ids("SELECT id FROM decl WHERE name = ?1", [name]);
        let id = exact.first().copied();
        id.or_else(|| {
            self.ids("SELECT id FROM decl WHERE display = ?1 LIMIT 1", [name])
                .first()
                .copied()
        })
    }

    pub fn details(&self, id: DeclId) -> Option<Details> {
        let brief = (*self.brief(id)?).clone();
        let mut details = self.or_note(
            self.conn
                .prepare_cached(
                    "SELECT d.module, d.line, d.statement_pp, d.value_pp, d.doc, d.source,
                            d.library_twin, d.axioms,
                            m.dom_size, m.used_by, m.downstream_count, m.uses, m.upstream_count
                     FROM decl d LEFT JOIN metric m ON m.decl_id = d.id WHERE d.id = ?1",
                )
                .and_then(|mut s| {
                    s.query_row([id], |r| {
                        let text = |i| -> rusqlite::Result<Option<String>> {
                            Ok(optional_text(r, i)?.filter(|s| !s.trim().is_empty()))
                        };
                        Ok(Details {
                            brief,
                            module: text(0)?.unwrap_or_default(),
                            line: r
                                .get::<_, Option<i64>>(1)?
                                .and_then(|n| u32::try_from(n).ok())
                                .filter(|n| *n > 0),
                            statement: text(2)?,
                            value: text(3)?,
                            doc: text(4)?,
                            file_doc: None,
                            source: text(5)?,
                            twin: text(6)?.filter(|name| !names::is_generated(name)),
                            twin_id: None,
                            axioms: text(7)?.and_then(|v| serde_json::from_str(&v).ok()),
                            place: match r.get::<_, Option<i64>>(8)? {
                                Some(_) => Some(Place {
                                    dom_size: unsigned(r, 8)?,
                                    used_by: unsigned(r, 9)?,
                                    downstream: unsigned(r, 10)?,
                                    uses: unsigned(r, 11)?,
                                    upstream: unsigned(r, 12)?,
                                }),
                                None => None,
                            },
                            readings: Vec::new(),
                            mentions: Mentions::default(),
                            printed_mentions: Mentions::default(),
                        })
                    })
                    .optional()
                }),
        )?;
        details.twin_id = details.twin.as_deref().and_then(|name| self.find(name));
        if !details.brief.external {
            details.file_doc = self.file_doc(&details.module);
        }
        details.readings = self.readings(id);
        details.mentions = self.mentions(id, true, None);
        details.printed_mentions = match details.brief.kind.is_type() {
            true => self.mentions(id, false, None),
            false => details.mentions.clone(),
        };
        Some(details)
    }

    /// `None` too in an atlas made before this table.
    fn file_doc(&self, module: &str) -> Option<String> {
        let there = self.count("SELECT COUNT(*) FROM sqlite_master WHERE name = 'module'") > 0;
        if !there {
            return None;
        }
        let doc: Option<String> = self.or_note(
            self.conn
                .prepare_cached("SELECT doc FROM module WHERE name = ?1")
                .and_then(|mut s| s.query_row([module], |r| r.get(0)).optional()),
        );
        doc.filter(|doc| !doc.trim().is_empty())
    }

    fn readings(&self, id: DeclId) -> Vec<Reading> {
        let mut readings: Vec<Reading> = self.or_note(
            self.conn
                .prepare_cached(
                    "SELECT lang, text, origin, reviewed_by FROM summary WHERE decl_id = ?1",
                )
                .and_then(|mut s| {
                    s.query_map([id], |r| {
                        let origin: String = r.get(2)?;
                        Ok(Reading {
                            lang: r.get(0)?,
                            text: r.get(1)?,
                            origin: match origin.as_str() {
                                "human" => Origin::Human,
                                "auto" => Origin::Auto,
                                _ => Origin::Model,
                            },
                            reviewed_by: optional_text(r, 3)?.filter(|s| !s.is_empty()),
                        })
                    })?
                    .collect()
                }),
        );
        readings.retain(|r| !r.text.trim().is_empty());
        readings
    }

    /// Notions of the project needed to understand the statement of `id`.
    /// - Those of the statement first, in the order in which the reader meets them.
    /// - Then those of their definitions, in the same way.
    /// - A type class is named, not opened: its fields are the plumbing of the algebra.
    /// - A class that is a property is opened: some proofs state their main steps this way.
    /// - A field is left out: the structure that holds it tells what it is.
    pub fn terms(&self, id: DeclId) -> Terms {
        let mut seen = HashSet::from([id]);
        // Declaration to read, and the notion it belongs to.
        let mut queue = VecDeque::from([(id, None)]);
        let mut terms: Vec<Term> = Vec::new();
        let mut fields: HashSet<String> = self.fields(id).into_iter().collect();
        while let Some((at, via)) = queue.pop_front() {
            let Some(user) = self.brief(at) else { continue };
            let constructor = at != id && user.kind == Kind::Constructor;
            let whole = user.kind.is_notion() || constructor;
            let text = self.printed(at);
            let mut found: Vec<(usize, Rc<Brief>)> = self
                .project_uses(at)
                .into_iter()
                .filter(|link| (whole || link.in_statement) && !seen.contains(&link.id))
                .filter_map(|link| self.brief(link.id))
                .filter(|used| used.kind.is_notion() || used.kind == Kind::Constructor)
                .map(|used| {
                    let place = names::position(&text, &used.display);
                    (place.unwrap_or(usize::MAX), used)
                })
                // A class that the text does not name is there for Lean only.
                .filter(|(place, used)| *place < usize::MAX || used.kind != Kind::Class)
                .collect();
            // Stable: the default order for what the text does not name.
            found.sort_by_key(|(place, _)| *place);
            for (_, used) in found {
                seen.insert(used.id);
                if used.kind == Kind::Constructor {
                    // Read at once: it stands for the notion that names it.
                    queue.push_front((used.id, via));
                    continue;
                }
                terms.push(Term {
                    id: used.id,
                    readings: Vec::new(),
                    via,
                    value: None,
                    mentions: Mentions::default(),
                });
                if used.kind != Kind::Class || self.is_property(used.id) {
                    // Known at once: a field must not count as one more term.
                    fields.extend(self.fields(used.id));
                    queue.push_back((used.id, Some(used.id)));
                }
            }
            // One more than the list holds: enough to know that some are missing.
            let known = terms
                .iter()
                .filter(|term| self.is_told_apart(term, &fields));
            if known.count() > TERMS_MAX {
                break;
            }
        }
        terms.retain(|term| self.is_told_apart(term, &fields));
        let cut = terms.len() > TERMS_MAX;
        terms.truncate(TERMS_MAX);
        for term in &mut terms {
            term.readings = self.readings(term.id);
            term.value = self.untold_value(term.id);
            term.mentions = self.mentions(term.id, true, None);
        }
        Terms { list: terms, cut }
    }

    /// Not a field of a structure that the list explains.
    fn is_told_apart(&self, term: &Term, fields: &HashSet<String>) -> bool {
        self.brief(term.id)
            .is_some_and(|brief| !fields.contains(&brief.display))
    }

    /// Printed body, when it is short and the statement tree does not hold it:
    /// the readings are made from the tree.
    fn untold_value(&self, id: DeclId) -> Option<String> {
        let tree = self.tree(id)?;
        let told = ["concl", "body", "set", "value"];
        if told.iter().any(|part| tree.get(part).is_some()) {
            return None;
        }
        let value: Option<String> = self.or_note(
            self.conn
                .prepare_cached("SELECT value_pp FROM decl WHERE id = ?1")
                .and_then(|mut s| s.query_row([id], |r| optional_text(r, 0))),
        );
        let words: Vec<&str> = value.as_deref()?.split_whitespace().collect();
        let line = words.join(" ");
        (!line.is_empty() && line.chars().count() <= VALUE_MAX).then_some(line)
    }

    /// `statement_json`, see docs/format.md.
    fn tree(&self, id: DeclId) -> Option<serde_json::Value> {
        self.read_tree(id)?.ok()
    }

    /// `None`: the file holds no tree for `id`. A tree nested too deep is an error.
    fn read_tree(&self, id: DeclId) -> Option<serde_json::Result<serde_json::Value>> {
        let json: Option<String> = self.or_note(
            self.conn
                .prepare_cached("SELECT statement_json FROM decl WHERE id = ?1")
                .and_then(|mut s| s.query_row([id], |r| optional_text(r, 0))),
        );
        Some(serde_json::from_str(&json?))
    }

    /// Lean text of a declaration, as the reader sees it: signature and body.
    fn printed(&self, id: DeclId) -> String {
        self.or_note(
            self.conn
                .prepare_cached("SELECT statement_pp, value_pp FROM decl WHERE id = ?1")
                .and_then(|mut s| {
                    s.query_row([id], |r| {
                        let text = |i| optional_text(r, i);
                        Ok(format!(
                            "{}\n{}",
                            text(0)?.unwrap_or_default(),
                            text(1)?.unwrap_or_default()
                        ))
                    })
                }),
        )
    }

    /// `class C (n : ℕ) : Prop`.
    fn is_property(&self, id: DeclId) -> bool {
        self.printed(id).trim_end().ends_with(" Prop")
    }

    /// Constructors of a type.
    fn constructors(&self, id: DeclId) -> Vec<Rc<Brief>> {
        if !self.brief(id).is_some_and(|brief| brief.kind.is_type()) {
            return Vec::new();
        }
        let links = self.project_uses(id);
        let used = links.iter().filter_map(|link| self.brief(link.id));
        used.filter(|used| used.kind == Kind::Constructor).collect()
    }

    /// Full names of the fields of a type: the named arguments of its constructors.
    fn fields(&self, id: DeclId) -> Vec<String> {
        let constructors = self.constructors(id);
        let shared = binders_of(&self.tree(id).unwrap_or_default()).len();
        let fields = constructors.iter().flat_map(|constructor| {
            let tree = self.tree(constructor.id).unwrap_or_default();
            fields_of(&constructor.display, &tree, shared)
        });
        fields.collect()
    }

    /// What the text of the proof of `id` can name.
    pub fn proof_mentions(&self, id: DeclId, locals: &HashSet<String>) -> Mentions {
        self.mentions(id, false, Some(locals))
    }

    /// What the readings of `id` can name. The reading of a type is the one of its constructors,
    /// the reading of a theorem tells its statement alone.
    /// `constructors`: without them, what the printed text of `id` can name.
    /// `locals`: names given in the proof of `id`. With them, what this proof can name.
    fn mentions(
        &self,
        id: DeclId,
        constructors: bool,
        locals: Option<&HashSet<String>>,
    ) -> Mentions {
        let Some(brief) = self.brief(id) else {
            return Mentions::default();
        };
        let mut variables = HashMap::new();
        let own = Used {
            mention: Mention {
                id,
                external: brief.external,
            },
            display: brief.display.clone(),
            label: brief.label.clone(),
            alias: None,
        };
        let mut used = Vec::new();
        let mut structures = HashSet::new();
        let mut signs = Vec::new();
        let constructors = match constructors {
            true => self.constructors(id),
            false => Vec::new(),
        };
        for at in std::iter::once(id).chain(constructors.iter().map(|c| c.id)) {
            match self.read_tree(at) {
                Some(Ok(tree)) => {
                    variables_of(&tree, &mut variables);
                    signs.extend(self.signs(&tree));
                }
                // Its variables are unknown: any name can be one.
                Some(Err(_)) => return Mentions::default(),
                None => {}
            }
            let rows: Vec<(DeclId, String, bool, bool, bool)> = self.or_note(
                self.conn
                    .prepare_cached(
                        "SELECT d.id, d.display, d.external, d.is_root,
                                d.tag IN ('structure', 'class') FROM dep p
                         JOIN decl d ON d.id = p.dst_id
                         WHERE p.src_id = ?1 AND p.dst_id <> ?2 AND (p.in_statement OR NOT ?3)",
                    )
                    .and_then(|mut s| {
                        s.query_map(params![at, id, brief.proved && locals.is_none()], |r| {
                            let flag = |i| -> rusqlite::Result<bool> {
                                Ok(r.get::<_, Option<bool>>(i)?.unwrap_or(false))
                            };
                            let display = optional_text(r, 1)?.unwrap_or_default();
                            Ok((r.get(0)?, display, flag(2)?, flag(3)?, flag(4)?))
                        })?
                        .collect()
                    }),
            );
            for (id, display, external, root, structure) in rows {
                if structure && !external {
                    structures.insert(display.clone());
                }
                used.push(Used {
                    mention: Mention { id, external },
                    label: match external {
                        true => display.clone(),
                        false => self.label(&display, root),
                    },
                    display,
                    alias: None,
                });
            }
        }
        for Used { display, alias, .. } in &mut used {
            let (owner, field) = (names::namespace(display), names::last_component(display));
            if structures.contains(owner) {
                let outer = names::namespace(owner);
                *alias = (!outer.is_empty()).then(|| format!("{outer}.{field}"));
            }
        }
        let inside = match brief.kind.is_type() {
            true => &brief.display,
            false => names::namespace(&brief.display),
        };
        if let Some(locals) = locals {
            // Text of the author: Lean does not tell what its signs stand for.
            let variables = variables.into_keys().chain(locals.iter().cloned());
            return Mentions::new(&own, false, inside, &used, variables.collect());
        }
        let held = variables.iter().filter(|(_, held)| **held);
        let mut conditions: HashSet<String> = held.map(|(name, _)| name.clone()).collect();
        if !self.signed() {
            // Nothing tells whether `insert` is the condition or `Insert.insert`.
            for name in self.names().whole.keys() {
                conditions.remove(names::last_component(name));
            }
        }
        let variables = variables.into_keys().collect();
        Mentions::new(&own, !brief.proved, inside, &used, variables)
            .explain(conditions, Signs::new(signs))
    }

    fn signed(&self) -> bool {
        *self.signed.get_or_init(|| {
            let sql =
                "SELECT EXISTS (SELECT 1 FROM decl WHERE instr(statement_json, '\"signs\":'))";
            self.or_note(self.conn.query_row(sql, [], |r| r.get(0)))
        })
    }

    /// `signs` of a statement tree.
    fn signs(&self, tree: &serde_json::Value) -> Vec<(String, Option<Mention>)> {
        let Some(signs) = tree.get("signs").and_then(|signs| signs.as_object()) else {
            return Vec::new();
        };
        let mention = |constant: &str| {
            let brief = self.brief(self.find(constant)?)?;
            Some(Mention {
                id: brief.id,
                external: brief.external,
            })
        };
        signs
            .iter()
            .map(|(sign, constant)| (sign.clone(), constant.as_str().and_then(mention)))
            .collect()
    }

    /// What `id` uses, in the default order of docs/format.md.
    pub fn uses(&self, id: DeclId) -> Vec<Link> {
        self.links(
            "SELECT p.dst_id, p.in_statement FROM dep p
             JOIN decl d ON d.id = p.dst_id LEFT JOIN metric m ON m.decl_id = p.dst_id
             WHERE p.src_id = ?1
             ORDER BY d.external, m.dom_size DESC, m.downstream_count DESC,
                      d.external AND NOT ifnull(p.in_statement, 0),
                      d.external AND d.tag IS 'instance',
                      d.display",
            id,
        )
    }

    fn project_uses(&self, id: DeclId) -> Vec<Link> {
        self.links(
            "SELECT p.dst_id, p.in_statement FROM dep p
             JOIN decl d ON d.id = p.dst_id LEFT JOIN metric m ON m.decl_id = p.dst_id
             WHERE p.src_id = ?1 AND d.external = 0
             ORDER BY m.dom_size DESC, m.downstream_count DESC, d.display",
            id,
        )
    }

    pub fn used_by(&self, id: DeclId) -> Vec<Link> {
        self.links(
            "SELECT p.src_id, p.in_statement FROM dep p
             JOIN decl d ON d.id = p.src_id LEFT JOIN metric m ON m.decl_id = p.src_id
             WHERE p.dst_id = ?1
             ORDER BY d.external, m.dom_size DESC, m.downstream_count DESC, d.display",
            id,
        )
    }

    fn links(&self, sql: &str, id: DeclId) -> Vec<Link> {
        self.or_note(self.conn.prepare_cached(sql).and_then(|mut s| {
            s.query_map([id], |r| {
                Ok(Link {
                    id: r.get(0)?,
                    in_statement: r.get::<_, Option<bool>>(1)?.unwrap_or(false),
                })
            })?
            .collect()
        }))
    }

    /// Children in the dominator tree, largest part first. `None`: top of the tree.
    pub fn dominated(&self, id: Option<DeclId>) -> Vec<DeclId> {
        self.ids(
            "SELECT decl_id FROM metric WHERE idom IS ?1
             ORDER BY dom_size DESC, downstream_count DESC, decl_id",
            params![id],
        )
    }

    /// Links between the steps of the proof, and from them to the library.
    /// `metric` holds the steps, all of them and nothing else. A look at `decl` for each link reads
    /// the wide table many times over: a proof with millions of links would not open.
    pub fn network(&self) -> Links {
        let steps: HashSet<DeclId> = self
            .ids("SELECT decl_id FROM metric", [])
            .into_iter()
            .collect();
        let sql = "SELECT src_id, dst_id FROM dep";
        self.or_note(self.conn.prepare(sql).and_then(|mut s| {
            let mut links = Links::default();
            let mut rows = s.query([])?;
            while let Some(r) = rows.next()? {
                let (user, used) = (r.get(0)?, r.get(1)?);
                if steps.contains(&user) {
                    links.add(user, used, !steps.contains(&used));
                }
            }
            Ok(links)
        }))
    }

    /// Parent in the dominator tree.
    pub fn dominator(&self, id: DeclId) -> Option<DeclId> {
        let sql = "SELECT idom FROM metric WHERE decl_id = ?1 AND idom IS NOT NULL";
        self.ids(sql, [id]).first().copied()
    }

    /// Steps that each theorem gathers: its own steps, without its largest part.
    /// - Large theorems nest, each one a thin cover around the next: the size alone would name
    ///   the same branch again and again.
    /// - The roots are left out, and the theorems that gather fewer than `least` steps.
    pub fn gathered(&self, least: u64) -> HashMap<DeclId, u64> {
        let sql = "SELECT id, own FROM (
                     SELECT d.id, m.dom_size - coalesce(
                       (SELECT max(k.dom_size) + 1 FROM metric k WHERE k.idom = d.id), 0) AS own
                     FROM metric m JOIN decl d ON d.id = m.decl_id
                     WHERE d.kind = 'theorem' AND d.is_root = 0 AND m.dom_size >= ?1)
                   WHERE own >= ?1";
        let least = i64::try_from(least).unwrap_or(i64::MAX);
        self.or_note(self.conn.prepare(sql).and_then(|mut s| {
            s.query_map([least], |r| Ok((r.get(0)?, unsigned(r, 1)?)))?
                .collect()
        }))
    }

    /// Shortest path from a root down to `target`, both included.
    /// Walks up from the target: a declaration has fewer users than a root has dependencies.
    pub fn path_from_root(&self, target: DeclId, roots: &[DeclId]) -> Option<Vec<DeclId>> {
        let roots: HashSet<DeclId> = roots.iter().copied().collect();
        // Next step towards the target.
        let mut next: HashMap<DeclId, DeclId> = HashMap::from([(target, target)]);
        let mut queue = VecDeque::from([target]);
        while let Some(id) = queue.pop_front() {
            if roots.contains(&id) {
                let mut path = vec![id];
                let mut at = id;
                while at != target {
                    at = next[&at];
                    path.push(at);
                }
                return Some(path);
            }
            for user in self.ids("SELECT src_id FROM dep WHERE dst_id = ?1", [id]) {
                next.entry(user).or_insert_with(|| {
                    queue.push_back(user);
                    id
                });
            }
        }
        None
    }

    /// `ranking` on a connection of its own, for a background thread.
    /// A file that cannot be read is an error, never an empty list.
    pub fn rank(path: &Path, ranking: Ranking) -> Result<Ranked, OpenError> {
        let store = Self::open(path)?;
        let ranked = store.ranking(ranking);
        store.take_fault().map_or(Ok(ranked), Err)
    }

    fn exists(&self, sql: &str) -> bool {
        let sql = format!("SELECT EXISTS ({sql})");
        self.or_note(self.conn.query_row(&sql, [], |r| r.get(0)))
    }

    /// May read every row of `decl`: call it from a background thread.
    fn ranking(&self, ranking: Ranking) -> Ranked {
        match ranking {
            Ranking::Pivotal => {
                let computed = self.exists("SELECT 1 FROM metric WHERE betweenness > 0");
                let sql = if computed {
                    "SELECT decl_id FROM metric WHERE betweenness > 0
                     ORDER BY betweenness DESC, downstream_count DESC, decl_id"
                } else {
                    "SELECT decl_id FROM metric WHERE downstream_count > 0
                     ORDER BY downstream_count DESC, dom_size DESC, decl_id"
                };
                let mut ranked = self.pick(sql, |kind, is_root| kind == Kind::Theorem && !is_root);
                ranked.fallback = !computed;
                ranked
            }
            Ranking::Definitions => self.pick(
                "SELECT decl_id FROM metric
                 ORDER BY used_by DESC, downstream_count DESC, decl_id",
                |kind, _| kind.is_notion(),
            ),
            Ranking::Twins => {
                let twins: Vec<(DeclId, String)> = self.or_note(
                    self.conn
                        .prepare(
                            "SELECT d.id, d.library_twin FROM decl d
                             JOIN metric m ON m.decl_id = d.id
                             WHERE d.library_twin IS NOT NULL AND d.library_twin <> ''
                             ORDER BY m.dom_size DESC, m.downstream_count DESC, d.display",
                        )
                        .and_then(|mut s| {
                            s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
                        }),
                );
                // A name made by the compiler tells the reader nothing.
                let ids: Vec<DeclId> = twins
                    .into_iter()
                    .filter(|(_, twin)| !names::is_generated(twin))
                    .map(|(id, _)| id)
                    .collect();
                Ranked {
                    total: ids.len(),
                    ids: ids.into_iter().take(RANKED_MAX).collect(),
                    compared: self
                        .exists("SELECT 1 FROM decl WHERE external = 0 AND statement_hash <> ''"),
                    ..Ranked::default()
                }
            }
        }
    }

    /// Sorts on `metric`, then filters on one pass over `decl`:
    /// a lookup per row, in the order of the ranking, reads the wide table many times over.
    fn pick(&self, sql: &str, keep: impl Fn(Kind, bool) -> bool) -> Ranked {
        let kept: HashSet<DeclId> = self.or_note(
            self.conn
                .prepare("SELECT id, kind, tag, is_root FROM decl WHERE external = 0")
                .and_then(|mut s| {
                    let mut kept = HashSet::new();
                    let mut rows = s.query([])?;
                    while let Some(r) = rows.next()? {
                        let kind: Option<String> = r.get(1)?;
                        let tag: Option<String> = r.get(2)?;
                        let kind = Kind::new(kind.as_deref().unwrap_or_default(), tag.as_deref());
                        if keep(kind, r.get::<_, Option<bool>>(3)?.unwrap_or(false)) {
                            kept.insert(r.get(0)?);
                        }
                    }
                    Ok(kept)
                }),
        );
        let ids: Vec<DeclId> = self
            .ids(sql, [])
            .into_iter()
            .filter(|id| kept.contains(id))
            .collect();
        Ranked {
            total: ids.len(),
            ids: ids.into_iter().take(RANKED_MAX).collect(),
            ..Ranked::default()
        }
    }

    fn comments(&self) -> &[Comment] {
        self.comments.get_or_init(|| {
            self.texts(
                "SELECT d.id, d.doc, d.display, coalesce(m.dom_size, 0) FROM decl d
                 LEFT JOIN metric m ON m.decl_id = d.id
                 WHERE d.external = 0 AND d.doc IS NOT NULL ORDER BY d.id",
            )
        })
    }

    fn files(&self) -> &[Comment] {
        self.files.get_or_init(|| {
            // SQLite takes `id` from the row that holds the maximum.
            self.texts(
                "SELECT best.id, f.doc, f.name, best.own FROM module f JOIN (
                     SELECT d.module, d.id, max(coalesce(m.dom_size, 0)) AS own FROM decl d
                     LEFT JOIN metric m ON m.decl_id = d.id
                     WHERE d.external = 0 GROUP BY d.module
                 ) best ON best.module = f.name ORDER BY f.name",
            )
        })
    }

    fn texts(&self, sql: &str) -> Vec<Comment> {
        self.or_note(
            self.conn
                .prepare(sql)
                .and_then(|mut s| s.query_map([], Comment::read)?.collect()),
        )
    }

    /// Steps of the proof with every word of `text` in their comment, or in their comment and their
    /// name together. First the comments where each word found starts a word, then the steps with the
    /// most steps of their own.
    pub fn search_comments(&self, text: &str) -> Told {
        Self::search_in(|| self.comments(), text)
    }

    /// The same in the texts at the top of the files.
    pub fn search_files(&self, text: &str) -> Told {
        Self::search_in(|| self.files(), text)
    }

    /// `list`: read when the words are long enough.
    fn search_in<'a>(list: impl FnOnce() -> &'a [Comment], text: &str) -> Told {
        let words: Vec<String> = text.split_whitespace().map(lower).collect();
        if words.iter().all(|word| word.chars().count() < COMMENT_WORD) {
            return Told::default();
        }
        let mut found: Vec<(bool, Reverse<u64>, DeclId, &Comment)> = Vec::new();
        for comment in list() {
            let in_text = |word: &&String| comment.lower.contains(word.as_str());
            let told: Vec<&String> = words.iter().filter(in_text).collect();
            let name = lower(&comment.name);
            let all = words
                .iter()
                .all(|word| told.contains(&word) || name.contains(word.as_str()));
            // A word of one letter is found anywhere.
            let long = told.iter().any(|word| word.chars().count() >= COMMENT_WORD);
            if all && long {
                let inside = !told.iter().all(|word| starts_a_word(&comment.lower, word));
                found.push((inside, Reverse(comment.own), comment.id, comment));
            }
        }
        found.sort_by_key(|(inside, own, id, _)| (*inside, *own, *id));
        let shown = found.iter().take(SEARCH_SHOWN);
        Told {
            hits: shown.map(|(.., comment)| hit(comment, &words)).collect(),
            total: found.len(),
        }
    }

    /// Names holding every word of `text`:
    /// 1. the names that are exactly the first word, from the proof or from the library;
    /// 2. the names that end with it, namespace aside;
    /// 3. the names that hold it, proof before library, then the closest and the shortest;
    /// 4. the names where only the namespace holds it, in the same order;
    /// 5. the names of the proof where only the part left out on screen holds it.
    pub fn search(&self, text: &str) -> Found {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        let Some(first) = words.iter().max_by_key(|w| w.len()) else {
            return Found::default();
        };
        let mut pattern = String::from("%");
        for c in first.chars() {
            if matches!(c, '%' | '_' | '\\') {
                pattern.push('\\');
            }
            pattern.push(c);
        }
        pattern.push('%');
        // The index on `display` holds all that is read here.
        let rows: Vec<(DeclId, String)> = self.or_note(
            self.conn
                .prepare_cached("SELECT id, display FROM decl WHERE display LIKE ?1 ESCAPE '\\'")
                .and_then(|mut s| {
                    s.query_map([&pattern], |r| Ok((r.get(0)?, r.get(1)?)))?
                        .collect()
                }),
        );
        let mut hits: Vec<(u8, usize, DeclId, String)> = rows
            .into_iter()
            .filter_map(|(id, display)| {
                let lower = display.to_lowercase();
                if !words.iter().all(|w| lower.contains(w.as_str())) {
                    return None;
                }
                let last = names::last_component(&lower);
                let rank = match () {
                    () if lower == words[0] => 0,
                    () if last == words[0] => 1,
                    () if last.starts_with(&words[0]) => 2,
                    () if last.contains(&words[0]) => 3,
                    () if self
                        .label(&display, false)
                        .to_lowercase()
                        .contains(&words[0]) =>
                    {
                        4
                    }
                    () => 5,
                };
                Some((rank, display.chars().count(), id, display))
            })
            .collect();
        hits.sort();
        let total = hits.len();
        let cut = total > SEARCH_MAX;
        hits.truncate(SEARCH_MAX);
        let mut ranked: Vec<(u8, bool, u8, usize, DeclId)> = hits
            .into_iter()
            .map(|(rank, len, id, _)| {
                let external = self
                    .conn
                    .prepare_cached("SELECT external FROM decl WHERE id = ?1")
                    .and_then(|mut s| s.query_row([id], |r| r.get::<_, bool>(0)))
                    .unwrap_or(false);
                // `TriangularCovering.root` says nothing about "ring".
                let group = match rank {
                    0..=1 => rank,
                    2..=3 => 2,
                    // A library name is shown whole.
                    5 if !external => 4,
                    _ => 3,
                };
                (group, external, rank, len, id)
            })
            .collect();
        ranked.sort();
        Found {
            total: if cut { SEARCH_MAX } else { total },
            cut,
            ids: ranked
                .into_iter()
                .take(SEARCH_SHOWN)
                .map(|(.., id)| id)
                .collect(),
        }
    }
}

/// One character for each character: a place in one text is the same in the other.
fn lower(text: &str) -> String {
    let one = |c: char| c.to_lowercase().next().unwrap_or(c);
    text.chars().map(one).collect()
}

/// `word` starts a word of `text`: "ring" in "a ring", not in "covering".
fn starts_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word)
        .any(|(at, _)| !text[..at].ends_with(char::is_alphanumeric))
}

fn hit(comment: &Comment, words: &[String]) -> Hit {
    let chars: Vec<char> = comment.text.chars().collect();
    let place = |at: usize| comment.lower[..at].chars().count();
    let first = |word: &String| {
        let mut found = comment.lower.match_indices(word.as_str()).map(|(at, _)| at);
        let whole = |at: &usize| !comment.lower[..*at].ends_with(char::is_alphanumeric);
        found.clone().find(whole).or_else(|| found.next())
    };
    // The longest word tells the most. Some words can be in the name alone.
    let there = words
        .iter()
        .filter(|word| comment.lower.contains(word.as_str()));
    let longest = there.max_by_key(|word| word.chars().count());
    let at = longest.and_then(first).map_or(0, place);
    // Between two words.
    let mut start = match at > HIT_BEFORE {
        true => (at - HIT_BEFORE..at)
            .find(|&i| chars[i] == ' ')
            .map_or(at, |i| i + 1),
        false => 0,
    };
    let mut end = chars.len().min(start + HIT_CHARS);
    if end < chars.len() {
        end = (at + 1..end)
            .rev()
            .find(|&i| chars[i] == ' ')
            .unwrap_or(end);
    } else if chars.len() <= HIT_CHARS {
        start = 0;
    }
    let mut text = String::from(if start > 0 { "…" } else { "" });
    text.extend(&chars[start..end]);
    if end < chars.len() {
        text.push('…');
    }
    let shown = lower(&text);
    let mut places: Vec<Range<usize>> = Vec::new();
    for word in words {
        let short = word.chars().count() < COMMENT_WORD;
        for (at, _) in shown.match_indices(word.as_str()) {
            let inside = shown[..at].ends_with(char::is_alphanumeric)
                || shown[at + word.len()..].starts_with(char::is_alphanumeric);
            if short && inside {
                continue;
            }
            let from = shown[..at].chars().count();
            places.push(from..from + word.chars().count());
        }
    }
    places.sort_by_key(|range| (range.start, range.end));
    let mut words: Vec<Range<usize>> = Vec::new();
    for place in places {
        match words.last_mut() {
            Some(last) if place.start <= last.end => last.end = last.end.max(place.end),
            _ => words.push(place),
        }
    }
    Hit {
        id: comment.id,
        name: comment.name.clone(),
        text,
        words,
    }
}

impl Source for Store {
    fn children(&self, id: DeclId) -> Rc<Children> {
        if let Some(children) = self.children.borrow().get(&id) {
            return children.clone();
        }
        let mut children = Children::default();
        for link in self.uses(id) {
            match self.brief(link.id) {
                Some(b) if b.external => children.library.push(link.id),
                Some(_) => children.project.push(link.id),
                None => {}
            }
        }
        let children = Rc::new(children);
        self.children.borrow_mut().insert(id, children.clone());
        children
    }
}

/// Arguments in a statement tree.
fn binders_of(tree: &serde_json::Value) -> &[serde_json::Value] {
    let binders = tree.get("binders").and_then(|list| list.as_array());
    binders.map_or(&[], Vec::as_slice)
}

/// Full names of the named arguments of a constructor, those of its type left out.
/// - `tree`: `statement_json` of the constructor.
/// - `shared`: number of arguments of the type. They come first.
fn fields_of(constructor: &str, tree: &serde_json::Value, shared: usize) -> Vec<String> {
    let owner = names::namespace(constructor);
    let name = |binder: &'_ serde_json::Value| Some(binder.get("n")?.as_str()?.to_owned());
    let binders = binders_of(tree);
    let (arguments, fields) = binders.split_at(shared.min(binders.len()));
    let arguments: HashSet<String> = arguments.iter().filter_map(name).collect();
    let names = fields.iter().filter_map(name).map(|name| {
        // `leg_1`: the field `leg`, printed after an argument `leg`.
        let first = name.rsplit_once('_').filter(|(first, number)| {
            arguments.contains(*first) && number.chars().all(|c| c.is_ascii_digit())
        });
        format!(
            "{owner}.{}",
            first.map_or(name.as_str(), |(first, _)| first)
        )
    });
    names.collect()
}

/// Every variable that a statement tree declares. `true`: it names a hypothesis wherever it is.
fn variables_of(tree: &serde_json::Value, out: &mut HashMap<String, bool>) {
    match tree {
        serde_json::Value::Array(list) => list.iter().for_each(|item| variables_of(item, out)),
        serde_json::Value::Object(map) => {
            let text = |key: &str| map.get(key).and_then(|value| value.as_str());
            // A hidden argument has a name too, and no class.
            if let (Some(name), Some(class)) = (text("n"), text("cls")) {
                let held = class == "prop";
                let known = out.entry(name.to_owned()).or_insert(held);
                *known &= held;
            }
            map.values().for_each(|item| variables_of(item, out));
        }
        _ => {}
    }
}

fn read_brief(r: &Row<'_>) -> rusqlite::Result<Brief> {
    let display = match optional_text(r, 1)?.filter(|s| !s.is_empty()) {
        Some(display) => display,
        None => optional_text(r, 2)?.unwrap_or_default(),
    };
    let kind: Option<String> = r.get(3)?;
    let kind = kind.unwrap_or_default();
    let tag: Option<String> = r.get(4)?;
    let written = optional_text(r, 13)?;
    let kind_of = Kind::new(&kind, tag.as_deref()).written(written.as_deref(), &display);
    Ok(Brief {
        id: r.get(0)?,
        label: display.clone(),
        display,
        module: None,
        kind: kind_of,
        proved: kind == "theorem",
        external: r.get::<_, Option<bool>>(5)?.unwrap_or(false),
        is_root: r.get::<_, Option<bool>>(6)?.unwrap_or(false),
        deps: unsigned(r, 7)?,
        dom_size: unsigned(r, 8)?,
        used_by: unsigned(r, 9)?,
        downstream: unsigned(r, 10)?,
        upstream: unsigned(r, 11)?,
        library_doc: optional_text(r, 12)?.filter(|doc| !doc.trim().is_empty()),
    })
}

fn unsigned(r: &Row<'_>, i: usize) -> rusqlite::Result<u64> {
    Ok(r.get::<_, Option<i64>>(i)?.unwrap_or(0).max(0) as u64)
}

/// Text that is not valid UTF-8 is repaired, not refused.
fn optional_text(r: &Row<'_>, i: usize) -> rusqlite::Result<Option<String>> {
    use rusqlite::types::ValueRef;
    Ok(match r.get_ref(i)? {
        ValueRef::Text(bytes) | ValueRef::Blob(bytes) => {
            Some(String::from_utf8_lossy(bytes).into_owned())
        }
        _ => None,
    })
}

fn read_header(path: &Path) -> Result<[u8; HEADER], OpenError> {
    let file = File::open(path).map_err(|_| OpenError::NotFound)?;
    if path.is_dir() {
        return Err(OpenError::NotDatabase);
    }
    let mut head = Vec::with_capacity(HEADER);
    file.take(HEADER as u64)
        .read_to_end(&mut head)
        .map_err(|e| OpenError::Read(e.to_string()))?;
    if !head.starts_with(MAGIC) {
        return Err(OpenError::NotDatabase);
    }
    head.try_into().map_err(|_| OpenError::Damaged)
}

/// Name of the WAL file, when it holds changes that the database may not have yet.
fn unsaved_changes(path: &Path) -> Option<String> {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    let wal = PathBuf::from(wal);
    let size = std::fs::metadata(&wal).ok()?.len();
    (size > 0).then(|| wal.file_name().unwrap_or_default().to_string_lossy().into())
}

/// Removes the copies that earlier versions left in the temporary folder:
/// `foldout-PID-N.db`, with `-shm` and `-wal` beside it.
/// The copy of a program that still runs stays, and so does any other file.
pub fn remove_old_copies(folder: &Path) {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let copies: BTreeSet<(u32, String)> = entries
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let (pid, copy) = copy_name(&name)?;
            Some((pid, copy.to_owned()))
        })
        .collect();
    for (pid, copy) in copies {
        if may_run(pid) {
            continue;
        }
        let path = folder.join(&copy);
        let gone = match File::open(&path) {
            Ok(file) => {
                let mut head = Vec::new();
                let read = file.take(MAGIC.len() as u64).read_to_end(&mut head);
                // Windows refuses to remove a file that a program has open.
                read.is_ok() && head == MAGIC && std::fs::remove_file(&path).is_ok()
            }
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        };
        for side in ["-shm", "-wal"].iter().filter(|_| gone) {
            let _ = std::fs::remove_file(folder.join(format!("{copy}{side}")));
        }
    }
}

/// `foldout-12-0.db-shm` gives 12 and `foldout-12-0.db`.
fn copy_name(name: &str) -> Option<(u32, &str)> {
    let end = name.strip_suffix("-shm").or(name.strip_suffix("-wal"));
    let copy = end.unwrap_or(name);
    let (pid, n) = copy
        .strip_prefix("foldout-")?
        .strip_suffix(".db")?
        .split_once('-')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(pid) && digits(n)).then_some((pid.parse().ok()?, copy))
}

/// Windows needs no answer: it protects the files that are open.
fn may_run(pid: u32) -> bool {
    let known = Path::new("/proc/self").exists();
    cfg!(unix) && (!known || Path::new(&format!("/proc/{pid}")).exists())
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
