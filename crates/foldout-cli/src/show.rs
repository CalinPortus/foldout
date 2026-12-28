//! `foldout show`

use crate::atlas::{Atlas, ORDER, kind};
use crate::text::{count, indented, plural, section, table};
use anyhow::Result;
use foldout_core::translate::Lang;
use rusqlite::{OptionalExtension, params};

struct Declaration {
    name: String,
    display: String,
    kind: &'static str,
    module: String,
    external: bool,
    is_root: bool,
    lines: Option<(i64, Option<i64>)>,
    statement: Option<String>,
    value: Option<String>,
    doc: Option<String>,
    twin: Option<String>,
}

pub fn show(atlas: &Atlas, name: &str, lang: Lang, top: usize) -> Result<String> {
    let id = atlas.find(name)?;
    let decl = atlas.db.query_row(
        "SELECT name, display, kind, tag, module, external, is_root, line, end_line,
                statement_pp, value_pp, doc, library_twin
         FROM decl WHERE id = ?1",
        [id],
        |r| {
            Ok(Declaration {
                name: r.get(0)?,
                display: r.get(1)?,
                kind: kind(
                    &r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?.as_deref(),
                ),
                module: r.get(4)?,
                external: r.get(5)?,
                is_root: r.get(6)?,
                lines: match r.get(7)? {
                    Some(line) => Some((line, r.get(8)?)),
                    None => None,
                },
                statement: r.get(9)?,
                value: r.get(10)?,
                doc: r.get(11)?,
                twin: r.get(12)?,
            })
        },
    )?;

    let mut out = format!("{}\n", decl.display);
    let mut facts = vec![decl.kind.to_owned()];
    if decl.is_root {
        facts.push("main theorem".to_owned());
    }
    if decl.external {
        facts.push("from a library".to_owned());
    }
    if decl.name != decl.display {
        facts.push("private to its module".to_owned());
    }
    out += &format!("  {}\n", facts.join(", "));
    // Empty when the graph does not tell it.
    if !decl.module.is_empty() {
        out += &format!("  module {}", decl.module);
        match decl.lines {
            Some((line, Some(end))) if end > line => out += &format!(", lines {line} to {end}"),
            Some((line, _)) => out += &format!(", line {line}"),
            None => {}
        }
        out.push('\n');
    }

    if let Some(doc) = &decl.doc {
        section(&mut out, "Comment of the author");
        indented(&mut out, doc, "  ");
    }
    section(&mut out, "Statement, in Lean");
    match &decl.statement {
        Some(statement) => indented(&mut out, statement, "  "),
        None => out += "  not recorded in this atlas\n",
    }
    if let Some(value) = &decl.value {
        section(&mut out, "Definition, in Lean");
        indented(&mut out, value, "  ");
    }

    reading(atlas, &mut out, id, lang)?;
    if !decl.external
        && let Some(doc) = atlas.file_doc(&decl.module)?
    {
        section(
            &mut out,
            "Explanation at the top of the file (comes with the proof, not checked by Lean)",
        );
        indented(&mut out, &doc, "  ");
    }
    importance(atlas, &mut out, id, &decl)?;

    // The atlas holds nothing about what the library uses: "0 declarations" would be false.
    if !decl.external {
        list(atlas, &mut out, id, top, Side::Uses)?;
    }
    list(atlas, &mut out, id, top, Side::UsedBy)?;
    Ok(out)
}

fn reading(atlas: &Atlas, out: &mut String, id: i64, lang: Lang) -> Result<()> {
    // A text checked by a person comes before a machine one.
    let found: Option<(String, String, Option<String>)> = atlas
        .db
        .query_row(
            "SELECT text, origin, reviewed_by FROM summary WHERE decl_id = ?1 AND lang = ?2
             ORDER BY CASE origin WHEN 'human' THEN 0 WHEN 'auto' THEN 1 ELSE 2 END LIMIT 1",
            params![id, lang.code()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let language = match lang {
        Lang::Fr => "French",
        Lang::En => "English",
    };
    let Some((text, origin, reviewer)) = found else {
        section(out, &format!("Reading, in {language}"));
        out.push_str("  none in this atlas\n");
        return Ok(());
    };
    let origin = match origin.as_str() {
        "auto" => "fixed rules, no AI",
        "llm" => "written by an AI",
        _ => "written by a person",
    };
    let review = reviewer
        .map(|r| format!(", reviewed by {r}"))
        .unwrap_or_default();
    section(out, &format!("Reading, in {language} ({origin}{review})"));
    indented(out, &text, "  ");
    Ok(())
}

fn importance(atlas: &Atlas, out: &mut String, id: i64, decl: &Declaration) -> Result<()> {
    section(out, "Importance");
    struct Row {
        idom: Option<String>,
        serves_only: usize,
        betweenness: Option<f64>,
        used_by: usize,
        downstream: usize,
        uses: usize,
        upstream: usize,
    }
    let row = atlas
        .db
        .query_row(
            "SELECT (SELECT display FROM decl WHERE id = m.idom), m.dom_size, m.betweenness,
                    m.used_by, m.downstream_count, m.uses, m.upstream_count
             FROM metric m WHERE m.decl_id = ?1",
            [id],
            |r| {
                let number = |i| r.get::<_, i64>(i).map(|n| n as usize);
                Ok(Row {
                    idom: r.get(0)?,
                    serves_only: number(1)?,
                    betweenness: r.get(2)?,
                    used_by: number(3)?,
                    downstream: number(4)?,
                    uses: number(5)?,
                    upstream: number(6)?,
                })
            },
        )
        .optional()?;
    let Some(m) = row else {
        out.push_str("  Outside the proof: a library provides it, foldout does not open it.\n");
        return Ok(());
    };
    let mut rows = vec![
        vec![
            "exist only for it".to_owned(),
            plural(m.serves_only, "declaration", "declarations"),
        ],
        vec![
            "depend on it".to_owned(),
            format!(
                "{}, {} directly",
                plural(m.downstream, "declaration", "declarations"),
                count(m.used_by)
            ),
        ],
        vec![
            "it depends on".to_owned(),
            format!(
                "{} of the proof, {} directly",
                plural(m.upstream, "declaration", "declarations"),
                count(m.uses)
            ),
        ],
    ];
    let links = "links other parts".to_owned();
    if m.betweenness == Some(0.0) {
        // Zero by construction for a theorem that nothing uses.
        if !decl.is_root {
            let none = "no: no shortest chain of \"uses\" goes through it".to_owned();
            rows.push(vec![links, none]);
        }
    } else if let Some(b) = m.betweenness {
        let better: i64 = atlas.db.query_row(
            "SELECT COUNT(*) FROM metric WHERE betweenness > ?1",
            [b],
            |r| r.get(0),
        )?;
        let total = atlas.number("SELECT COUNT(*) FROM metric")?;
        rows.push(vec![
            links,
            format!(
                "{:.3} % of the pairs of declarations (betweenness), rank {} of {}",
                100.0 * b,
                count(better as usize + 1),
                count(total)
            ),
        ]);
    }
    if let Some(step) = m.idom {
        let step = atlas.short(&step, false).to_owned();
        rows.push(vec!["exists only for".to_owned(), step]);
    } else if !decl.is_root && m.downstream > 0 {
        rows.push(vec![
            "exists only for".to_owned(),
            "no single step: several parts share it".to_owned(),
        ]);
    }
    if let Some(twin) = &decl.twin {
        rows.push(vec!["already in a library as".to_owned(), twin.clone()]);
    }
    table(out, &rows, "  ");
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Uses,
    UsedBy,
}

fn list(atlas: &Atlas, out: &mut String, id: i64, top: usize, side: Side) -> Result<()> {
    let (here, there, title) = match side {
        Side::Uses => ("src_id", "dst_id", "Uses"),
        Side::UsedBy => ("dst_id", "src_id", "Used by"),
    };
    let rows = atlas.rows(
        &format!(
            "SELECT d.display, d.kind, d.tag, d.external, m.dom_size, dep.in_statement
             FROM dep JOIN decl d ON d.id = dep.{there} LEFT JOIN metric m ON m.decl_id = d.id
             WHERE dep.{here} = ?1 ORDER BY {ORDER}"
        ),
        [id],
        |r| {
            let external: bool = r.get(3)?;
            let mut notes = Vec::new();
            match (external, r.get::<_, Option<i64>>(4)?) {
                (true, _) => notes.push("from a library".to_owned()),
                (false, Some(n)) if n > 0 => {
                    notes.push(format!("{} exist only for it", count(n as usize)));
                }
                _ => {}
            }
            if r.get(5)? {
                notes.push(match side {
                    Side::Uses => "in the statement".to_owned(),
                    Side::UsedBy => "in its statement".to_owned(),
                });
            }
            Ok(vec![
                atlas.short(&r.get::<_, String>(0)?, external).to_owned(),
                kind(
                    &r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?.as_deref(),
                )
                .to_owned(),
                notes.join(", "),
            ])
        },
    )?;
    section(
        out,
        &format!(
            "{title}: {}",
            plural(rows.len(), "declaration", "declarations")
        ),
    );
    table(out, &rows[..rows.len().min(top)], "  ");
    if rows.len() > top {
        out.push_str(&format!(
            "  … {} more, see --top\n",
            count(rows.len() - top)
        ));
    }
    Ok(())
}
