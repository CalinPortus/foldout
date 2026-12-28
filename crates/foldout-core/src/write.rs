//! Writer of `atlas.db`. Schema: `schema.sql`.

use crate::SCHEMA;
use crate::fold::Folded;
use crate::metrics::Metric;
use crate::open;
use anyhow::{Context, Result};
use rusqlite::params;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

/// Everything stored in the file. The vectors follow the order of `folded.decls`; the row
/// identifier of a declaration is its position plus one.
pub struct Atlas<'a> {
    pub meta: Vec<(String, String)>,
    pub folded: &'a Folded,
    /// `None` for external declarations.
    pub metrics: &'a [Option<Metric>],
    pub sources: &'a [Option<String>],
    /// Module → text at the top of its file.
    pub files: &'a BTreeMap<String, String>,
    /// Position of a root → names of the axioms it uses, when known.
    pub roots: &'a [(usize, Option<Vec<String>>)],
    /// (declaration, language, text)
    pub summaries: &'a [(usize, &'static str, String)],
}

/// Writes a temporary file next to `target`, then renames it. On error `target` is untouched and
/// the temporary file is removed.
pub fn write(target: &Path, atlas: &Atlas) -> Result<()> {
    let temporary = Temporary::create(target)?;
    fill(&temporary.path, atlas)?;
    File::options()
        .write(true)
        .open(&temporary.path)?
        .sync_all()?;
    fs::rename(&temporary.path, target).with_context(|| {
        format!(
            "cannot replace {}: is it open in another program?",
            target.display()
        )
    })
}

/// Removed when dropped. After the rename there is nothing left to remove.
struct Temporary {
    path: PathBuf,
}

impl Temporary {
    fn create(target: &Path) -> Result<Temporary> {
        let name = target
            .file_name()
            .with_context(|| format!("not a file name: {}", target.display()))?;
        let mut name = name.to_os_string();
        name.push(format!(".{}.tmp", std::process::id()));
        let path = target.with_file_name(name);
        // `create_new`: never follow or truncate something already there.
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .with_context(|| format!("cannot create {}", path.display()))?;
        Ok(Temporary { path })
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// (everything else, `CREATE INDEX` statements). Each index of `schema.sql` is on one line.
fn split_schema(schema: &str) -> (String, String) {
    let (indexes, tables): (Vec<&str>, Vec<&str>) =
        schema.lines().partition(|l| l.starts_with("CREATE INDEX"));
    (tables.join("\n"), indexes.join("\n"))
}

fn row_id(position: usize) -> i64 {
    position as i64 + 1
}

fn fill(path: &Path, atlas: &Atlas) -> Result<()> {
    let mut db = open::private(path)?;
    // The file is private until the rename: a crash loses nothing, no journal is needed.
    db.pragma_update_and_check(None, "journal_mode", "OFF", |_| Ok(()))?;
    db.pragma_update(None, "synchronous", "OFF")?;
    // Negative: KiB.
    db.pragma_update(None, "cache_size", -128 * 1024)?;
    let tx = db.transaction()?;
    let (tables, indexes) = split_schema(SCHEMA);
    tx.execute_batch(&tables)?;
    {
        let mut insert = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
        for (key, value) in &atlas.meta {
            insert.execute(params![key, value])?;
        }

        let mut insert = tx.prepare(
            "INSERT INTO decl (id, name, display, kind, tag, module, external, is_root, line,
               end_line, statement_pp, value_pp, doc, source, statement_json, statement_hash,
               library_twin, axioms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        )?;
        for (i, decl) in atlas.folded.decls.iter().enumerate() {
            let root = atlas.roots.iter().find(|(r, _)| *r == i);
            let axioms = root
                .and_then(|(_, axioms)| axioms.as_ref())
                .map(serde_json::to_string)
                .transpose()?;
            insert.execute(params![
                row_id(i),
                decl.name,
                decl.display,
                decl.kind.as_str(),
                decl.tag,
                decl.module,
                decl.external,
                root.is_some(),
                decl.line,
                decl.end_line,
                decl.stmt,
                decl.value,
                decl.doc,
                atlas.sources.get(i).cloned().flatten(),
                decl.tree.as_ref().map(|t| t.get()),
                decl.hash,
                decl.twin,
                axioms,
            ])?;
        }

        let mut insert = tx.prepare("INSERT INTO module (name, doc) VALUES (?1, ?2)")?;
        for (name, doc) in atlas.files {
            insert.execute(params![name, doc])?;
        }

        let mut insert =
            tx.prepare("INSERT INTO dep (src_id, dst_id, in_statement) VALUES (?1, ?2, ?3)")?;
        for dep in &atlas.folded.deps {
            insert.execute(params![row_id(dep.src), row_id(dep.dst), dep.in_statement])?;
        }

        let mut insert = tx.prepare(
            "INSERT INTO metric (decl_id, idom, dom_size, dom_depth, betweenness, used_by,
               downstream_count, uses, upstream_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        for (i, metric) in atlas.metrics.iter().enumerate() {
            let Some(m) = metric else { continue };
            insert.execute(params![
                row_id(i),
                m.idom.map(row_id),
                m.dom_size as i64,
                m.dom_depth as i64,
                m.betweenness,
                m.used_by as i64,
                m.downstream_count as i64,
                m.uses as i64,
                m.upstream_count as i64,
            ])?;
        }

        let mut insert = tx.prepare(
            "INSERT INTO summary (decl_id, lang, text, origin) VALUES (?1, ?2, ?3, 'auto')",
        )?;
        for (i, lang, text) in atlas.summaries {
            insert.execute(params![row_id(*i), lang, text])?;
        }
    }
    // After the rows: an index filled in random order is several times slower.
    tx.execute_batch(&indexes)?;
    tx.commit()?;
    db.close().map_err(|(_, e)| e)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn objects(sql: &[&str]) -> Vec<(String, Option<String>)> {
        let db = Connection::open_in_memory().unwrap();
        sql.iter().for_each(|s| db.execute_batch(s).unwrap());
        let mut query = db
            .prepare("SELECT name, sql FROM sqlite_master ORDER BY name")
            .unwrap();
        query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    #[test]
    fn split_schema_is_complete() {
        let (tables, indexes) = split_schema(SCHEMA);
        assert!(!tables.contains("INDEX") && indexes.lines().count() == 4);
        assert_eq!(objects(&[&tables, &indexes]), objects(&[SCHEMA]));
    }
}
