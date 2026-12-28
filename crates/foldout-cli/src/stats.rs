//! `foldout stats`

use crate::atlas::{Atlas, kind};
use crate::text::{count, plural, section, table};
use anyhow::Result;

/// Levels of the dominator tree shown.
const LEVELS: usize = 3;

/// Axioms that Lean and Mathlib use everywhere.
const STANDARD_AXIOMS: [&str; 3] = ["propext", "Classical.choice", "Quot.sound"];

pub fn stats(atlas: &Atlas, top: usize) -> Result<String> {
    let mut out = String::new();
    heading(atlas, &mut out)?;
    main_theorems(atlas, &mut out)?;
    size(atlas, &mut out)?;
    skeleton(atlas, &mut out, top)?;
    pivotal(atlas, &mut out, top)?;
    definitions(atlas, &mut out, top)?;
    twins(atlas, &mut out, top)?;
    Ok(out)
}

fn heading(atlas: &Atlas, out: &mut String) -> Result<()> {
    out.push_str(&atlas.meta("title")?.unwrap_or_default());
    out.push('\n');
    if let Some(about) = atlas.meta("about")? {
        out.push_str(&format!("  {about}\n"));
    }
    for (key, label) in [
        ("lean_version", "Lean"),
        ("source_url", "source"),
        ("source_license", "license"),
    ] {
        if let Some(value) = atlas.meta(key)? {
            out.push_str(&format!("  {label}: {value}\n"));
        }
    }
    Ok(())
}

fn main_theorems(atlas: &Atlas, out: &mut String) -> Result<()> {
    section(out, "Main theorems");
    let roots = atlas.rows(
        "SELECT display, axioms FROM decl WHERE is_root ORDER BY id",
        [],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)),
    )?;
    for (name, axioms) in roots {
        let axioms: Option<Vec<String>> = axioms.map(|a| serde_json::from_str(&a)).transpose()?;
        out.push_str(&format!(
            "  {name}\n    {}\n",
            describe_axioms(axioms.as_deref())
        ));
    }
    Ok(())
}

fn describe_axioms(axioms: Option<&[String]>) -> String {
    let Some(axioms) = axioms else {
        return "axioms: not recorded in this atlas".to_owned();
    };
    let (standard, others): (Vec<&String>, Vec<&String>) = axioms
        .iter()
        .partition(|a| STANDARD_AXIOMS.contains(&a.as_str()));
    let list = |names: &[&String]| {
        names
            .iter()
            .map(|n| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (standard.as_slice(), others.as_slice()) {
        ([], []) => "axioms: none".to_owned(),
        (standard, []) => format!("axioms: only standard ones of Lean ({})", list(standard)),
        (_, others) if others.iter().any(|a| *a == "sorryAx") => {
            "NOT PROVED: the proof has a hole (sorryAx)".to_owned()
        }
        (_, others) => format!(
            "rests on extra axioms, accepted without proof: {}",
            list(others)
        ),
    }
}

fn size(atlas: &Atlas, out: &mut String) -> Result<()> {
    section(out, "Size");
    let kinds = atlas.rows(
        "SELECT kind, tag, COUNT(*) FROM decl WHERE NOT external GROUP BY kind, tag",
        [],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, i64>(2)? as usize,
            ))
        },
    )?;
    let mut by_kind: Vec<(&str, usize)> = Vec::new();
    for (k, tag, n) in &kinds {
        let label = kind(k, tag.as_deref());
        match by_kind.iter_mut().find(|(l, _)| *l == label) {
            Some((_, total)) => *total += n,
            None => by_kind.push((label, *n)),
        }
    }
    by_kind.sort_by_key(|(label, n)| (std::cmp::Reverse(*n), *label));
    let total: usize = by_kind.iter().map(|(_, n)| n).sum();
    let parts: Vec<String> = by_kind
        .iter()
        .map(|(l, n)| format!("{l}: {}", count(*n)))
        .collect();
    out.push_str(&format!(
        "  {} in the proof\n",
        plural(total, "declaration", "declarations")
    ));
    out.push_str(&format!("    {}\n", parts.join(", ")));
    let external = atlas.number("SELECT COUNT(*) FROM decl WHERE external")?;
    out.push_str(&format!(
        "  {} taken from libraries\n",
        plural(external, "declaration", "declarations")
    ));
    let inside = atlas
        .number("SELECT COUNT(*) FROM dep JOIN decl d ON d.id = dst_id WHERE NOT d.external")?;
    let outside =
        atlas.number("SELECT COUNT(*) FROM dep JOIN decl d ON d.id = dst_id WHERE d.external")?;
    out.push_str(&format!(
        "  {} inside the proof, {} to libraries\n",
        plural(inside, "\"uses\" link", "\"uses\" links"),
        count(outside)
    ));
    Ok(())
}

struct Step {
    id: i64,
    name: String,
    kind: &'static str,
    serves: usize,
}

fn steps(atlas: &Atlas, parent: Option<i64>) -> Result<Vec<Step>> {
    atlas.rows(
        "SELECT d.id, d.display, d.kind, d.tag, m.dom_size FROM metric m JOIN decl d ON d.id = m.decl_id
         WHERE m.idom IS ?1 AND (m.dom_size > 0 OR d.is_root)
         ORDER BY m.dom_size DESC, m.downstream_count DESC, d.display",
        [parent],
        |r| {
            Ok(Step {
                id: r.get(0)?,
                name: atlas.short(&r.get::<_, String>(1)?, false).to_owned(),
                kind: kind(&r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?.as_deref()),
                serves: r.get::<_, i64>(4)? as usize,
            })
        },
    )
}

fn skeleton(atlas: &Atlas, out: &mut String, top: usize) -> Result<()> {
    section(out, "Skeleton: the steps the proof cannot avoid");
    out.push_str("  Everything under a step serves that step only.\n");
    out.push_str("  Number: declarations of the proof that exist only for this step.\n\n");
    let mut rows = Vec::new();
    level(atlas, None, 0, top, &mut rows)?;
    table(out, &rows, "  ");
    Ok(())
}

fn level(
    atlas: &Atlas,
    parent: Option<i64>,
    depth: usize,
    top: usize,
    rows: &mut Vec<Vec<String>>,
) -> Result<()> {
    if depth == LEVELS {
        return Ok(());
    }
    let steps = steps(atlas, parent)?;
    let margin = "  ".repeat(depth);
    for step in steps.iter().take(top) {
        rows.push(vec![
            format!("{margin}{}", step.name),
            count(step.serves),
            step.kind.to_owned(),
        ]);
        level(atlas, Some(step.id), depth + 1, top, rows)?;
    }
    if steps.len() > top {
        rows.push(vec![format!("{margin}… {} more", count(steps.len() - top))]);
    }
    Ok(())
}

fn pivotal(atlas: &Atlas, out: &mut String, top: usize) -> Result<()> {
    section(out, "Pivotal lemmas");
    if atlas.number("SELECT COUNT(*) FROM metric WHERE betweenness IS NOT NULL")? == 0 {
        out.push_str("  Not computed. Import again with --betweenness.\n");
        return Ok(());
    }
    out.push_str("  They link distant parts: many shortest chains of \"uses\" go through them.\n");
    out.push_str("  Percentage: share of the pairs of declarations linked through the lemma.\n\n");
    let rows = atlas.rows(
        "SELECT d.display, m.betweenness, m.downstream_count, m.upstream_count
         FROM metric m JOIN decl d ON d.id = m.decl_id
         WHERE d.kind = 'theorem' AND m.betweenness > 0
         ORDER BY m.betweenness DESC, d.display LIMIT ?1",
        [top as i64],
        |r| {
            Ok(vec![
                atlas.short(&r.get::<_, String>(0)?, false).to_owned(),
                format!("{:.3} %", 100.0 * r.get::<_, f64>(1)?),
                format!("serves {}", count(r.get::<_, i64>(2)? as usize)),
                format!("rests on {}", count(r.get::<_, i64>(3)? as usize)),
            ])
        },
    )?;
    list(out, &rows);
    Ok(())
}

fn definitions(atlas: &Atlas, out: &mut String, top: usize) -> Result<()> {
    section(out, "Most used definitions of the proof");
    out.push_str("  Number: declarations that depend on it, directly or not.\n\n");
    let rows = atlas.rows(
        "SELECT d.display, m.downstream_count, m.used_by, d.kind, d.tag
         FROM metric m JOIN decl d ON d.id = m.decl_id
         WHERE d.kind IN ('def', 'inductive', 'opaque') AND m.downstream_count > 0
         ORDER BY m.downstream_count DESC, m.used_by DESC, d.display LIMIT ?1",
        [top as i64],
        |r| {
            Ok(vec![
                atlas.short(&r.get::<_, String>(0)?, false).to_owned(),
                count(r.get::<_, i64>(1)? as usize),
                format!("{} directly", count(r.get::<_, i64>(2)? as usize)),
                kind(
                    &r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?.as_deref(),
                )
                .to_owned(),
            ])
        },
    )?;
    list(out, &rows);
    Ok(())
}

fn twins(atlas: &Atlas, out: &mut String, top: usize) -> Result<()> {
    section(out, "Already in a library");
    let compared = atlas
        .number("SELECT COUNT(*) FROM decl WHERE NOT external AND statement_hash IS NOT NULL")?;
    if compared == 0 {
        out.push_str("  Not known: this proof was not compared with a library.\n");
        return Ok(());
    }
    out.push_str(
        "  Theorems of the proof whose statement exists in a library: nothing new to read.\n\n",
    );
    let rows = atlas.rows(
        "SELECT d.display, d.library_twin FROM decl d LEFT JOIN metric m ON m.decl_id = d.id
         WHERE d.library_twin IS NOT NULL
         ORDER BY COALESCE(m.downstream_count, 0) DESC, d.display",
        [],
        |r| {
            Ok(vec![
                atlas.short(&r.get::<_, String>(0)?, false).to_owned(),
                format!("same as {}", r.get::<_, String>(1)?),
            ])
        },
    )?;
    let shown = rows.len().min(top);
    list(out, &rows[..shown]);
    if rows.len() > shown {
        out.push_str(&format!("  … {} more\n", count(rows.len() - shown)));
    }
    Ok(())
}

fn list(out: &mut String, rows: &[Vec<String>]) {
    if rows.is_empty() {
        out.push_str("  none\n");
    }
    table(out, rows, "  ");
}
