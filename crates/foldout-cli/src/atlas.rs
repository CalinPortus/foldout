//! Read access to `atlas.db`.

use crate::text::count;
use anyhow::{Context, Result, bail};
use foldout_core::{FORMAT_VERSION, names, open};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::collections::HashSet;
use std::path::Path;

pub struct Atlas {
    pub db: Connection,
    /// Shared by the main theorems. Left out of the names of the project.
    namespace: String,
    /// Last components that several declarations of the project have.
    shared: HashSet<String>,
    /// Display names of the main theorems.
    roots: HashSet<String>,
}

/// `ORDER BY` of every list of dependencies. Reference: `docs/format.md`, "Default order".
/// `d` is the declaration, `m` its metrics, `dep` the link.
pub const ORDER: &str = "d.external, COALESCE(m.dom_size, 0) DESC, \
     COALESCE(m.downstream_count, 0) DESC, d.external AND NOT dep.in_statement, \
     d.external AND d.tag IS 'instance', d.display";

impl Atlas {
    pub fn open(path: &Path) -> Result<Atlas> {
        if !path.is_file() {
            bail!("file not found: {}", path.display());
        }
        let db =
            open::read_only(path).with_context(|| format!("cannot open {}", path.display()))?;
        let version: Option<String> = db
            .query_row(
                "SELECT value FROM meta WHERE key = 'format_version'",
                [],
                |r| r.get(0),
            )
            .optional()
            .with_context(|| format!("{} is not an atlas", path.display()))?;
        if version.as_deref() != Some(&FORMAT_VERSION.to_string()) {
            bail!(
                "{}: format version {}, this program reads version {FORMAT_VERSION}",
                path.display(),
                version.as_deref().unwrap_or("unknown")
            );
        }
        let mut atlas = Atlas {
            db,
            namespace: String::new(),
            shared: HashSet::new(),
            roots: HashSet::new(),
        };
        let roots: Vec<String> = match atlas.meta("roots")? {
            Some(json) => serde_json::from_str(&json).context("invalid list of main theorems")?,
            None => Vec::new(),
        };
        let shown = || roots.iter().map(|raw| names::display(raw));
        atlas.namespace = names::common_namespace(shown()).to_owned();
        atlas.roots = shown().map(str::to_owned).collect();
        let project = "SELECT display FROM decl WHERE NOT external";
        let project: Vec<String> = atlas.rows(project, [], |r| r.get(0))?;
        let mut seen = HashSet::new();
        for end in project.iter().map(|d| names::last_component(d)) {
            if !seen.insert(end) {
                atlas.shared.insert(end.to_owned());
            }
        }
        Ok(atlas)
    }

    /// Name shown in the lists, as in the viewer. Library names stay whole.
    pub fn short<'a>(&self, display: &'a str, external: bool) -> &'a str {
        if external {
            return display;
        }
        // On an error the name stays whole, which is always right.
        let taken = |name: &str| {
            let sql = "SELECT 1 FROM decl WHERE display = ?1";
            let found = self
                .db
                .prepare_cached(sql)
                .and_then(|mut s| s.exists([name]));
            found.unwrap_or(true)
        };
        let shared = |end: &str| !self.roots.contains(display) && self.shared.contains(end);
        names::short(display, &self.namespace, taken, shared)
    }

    /// Text at the top of a file. `None` too in an atlas made before this table.
    pub fn file_doc(&self, module: &str) -> Result<Option<String>> {
        let there = self.number("SELECT COUNT(*) FROM sqlite_master WHERE name = 'module'")?;
        if there == 0 {
            return Ok(None);
        }
        let sql = "SELECT doc FROM module WHERE name = ?1";
        Ok(self.db.query_row(sql, [module], |r| r.get(0)).optional()?)
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }

    pub fn number(&self, sql: &str) -> Result<usize> {
        Ok(self.db.query_row(sql, [], |r| r.get::<_, i64>(0))? as usize)
    }

    pub fn rows<T>(
        &self,
        sql: &str,
        params: impl rusqlite::Params,
        row: impl FnMut(&Row) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>> {
        let mut statement = self.db.prepare(sql)?;
        let rows = statement
            .query_map(params, row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Identifier of the declaration called `name`. In this order: raw name, displayed name, short
    /// name, end of a name.
    pub fn find(&self, name: &str) -> Result<i64> {
        struct Known {
            id: i64,
            raw: String,
            display: String,
            module: String,
            external: bool,
        }
        if let Some(id) = self
            .db
            .query_row("SELECT id FROM decl WHERE name = ?1", params![name], |r| {
                r.get(0)
            })
            .optional()?
        {
            return Ok(id);
        }
        let all = self.rows(
            "SELECT id, name, display, module, external FROM decl ORDER BY external, display, name",
            [],
            |r| {
                Ok(Known {
                    id: r.get(0)?,
                    raw: r.get(1)?,
                    display: r.get(2)?,
                    module: r.get(3)?,
                    external: r.get(4)?,
                })
            },
        )?;
        // `b.c` ends `a.b.c`, not `a.bb.c`.
        let wanted = names::components(name);
        let tests: [&dyn Fn(&Known) -> bool; 3] = [
            &|d| d.display == name,
            &|d| d.display.ends_with(name) && self.short(&d.display, d.external) == name,
            &|d| names::components(&d.display).ends_with(&wanted),
        ];
        for test in tests {
            let found: Vec<&Known> = all.iter().filter(|d| test(d)).collect();
            match found.as_slice() {
                [] => {}
                [one] => return Ok(one.id),
                several => {
                    let mut message = format!(
                        "`{name}` matches {} declarations, give a longer name:",
                        count(several.len())
                    );
                    for d in several.iter().take(20) {
                        // Two private declarations can share their displayed name.
                        let twin = several.iter().filter(|o| o.display == d.display).count() > 1;
                        let shown = if twin { &d.raw } else { &d.display };
                        message.push_str(&format!("\n  {shown}"));
                        if !d.module.is_empty() {
                            message.push_str(&format!("  (module {})", d.module));
                        }
                    }
                    if several.len() > 20 {
                        message.push_str(&format!("\n  … and {} more", count(several.len() - 20)));
                    }
                    bail!(message)
                }
            }
        }
        let lower = name.to_lowercase();
        let close: Vec<&str> = all
            .iter()
            .filter(|d| d.display.to_lowercase().contains(&lower))
            .map(|d| d.display.as_str())
            .take(10)
            .collect();
        if close.is_empty() {
            bail!("no declaration is called `{name}`");
        }
        bail!(
            "no declaration is called `{name}`. Names that contain it:\n  {}",
            close.join("\n  ")
        )
    }
}

/// Kind in plain words.
pub fn kind(kind: &str, tag: Option<&str>) -> &'static str {
    match (kind, tag) {
        ("theorem", _) => "theorem",
        (_, Some("instance")) => "instance",
        ("inductive", Some("structure")) => "structure",
        ("inductive", Some("class")) => "class",
        ("inductive", _) => "inductive type",
        ("ctor", _) => "constructor",
        ("recursor", _) => "recursion principle",
        ("opaque", _) => "opaque definition",
        ("axiom", _) => "axiom",
        ("quot", _) => "built-in quotient",
        _ => "definition",
    }
}
