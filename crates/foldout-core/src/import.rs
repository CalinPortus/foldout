//! `graph.jsonl` to `atlas.db`, all stages.

use crate::fold::{self, Decl, Folded};
use crate::jsonl::{Graph, Header, Kind};
use crate::metrics::{self, BETWEENNESS_LIMIT, Betweenness, Metric};
use crate::source::{self, Sources};
use crate::translate::{Lang, Subject, lone_name, translate};
use crate::tree::{Class, Tree};
use crate::write::{self, Atlas};
use crate::{FORMAT_VERSION, names};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// One per language. Default: name of the graph file.
    pub title: Vec<Localized>,
    /// What the proof shows, in plain words. One per language.
    pub about: Vec<Localized>,
    /// Folder that holds the Lean files of the proof.
    pub src: Option<PathBuf>,
    /// Replace the roots of the header.
    pub roots: Vec<String>,
    pub source_url: Option<String>,
    pub source_license: Option<String>,
    pub betweenness: Betweenness,
}

/// A text given at import, and its language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Localized {
    /// `None`: English, the default.
    pub lang: Option<String>,
    pub text: String,
}

impl From<&str> for Localized {
    /// `fr=Bonjour`, or the text alone. Two or three lower-case letters before the first `=` are a
    /// language, anything else belongs to the text: `x = y`, `E=mc²`.
    fn from(argument: &str) -> Localized {
        let (lang, text) = match argument.split_once('=') {
            Some((lang, text))
                if matches!(lang.len(), 2 | 3) && lang.bytes().all(|b| b.is_ascii_lowercase()) =>
            {
                (Some(lang), text)
            }
            _ => (None, argument),
        };
        Localized {
            lang: lang.filter(|l| *l != "en").map(str::to_owned),
            text: text.trim().to_owned(),
        }
    }
}

/// Entries of `meta` for one text: `key` in English, `key.<lang>` otherwise.
fn localized(key: &str, texts: &[Localized]) -> Result<Vec<(String, String)>> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for Localized { lang, text } in texts {
        let language = lang.as_deref().unwrap_or("en");
        if text.is_empty() {
            bail!("the {key} is empty, language `{language}`");
        }
        let key = match lang {
            Some(lang) => format!("{key}.{lang}"),
            None => key.to_owned(),
        };
        if entries.iter().any(|(k, _)| *k == key) {
            bail!("two texts for `{key}`, language `{language}`");
        }
        entries.push((key, text.clone()));
    }
    Ok(entries)
}

#[derive(Debug, Default)]
pub struct Report {
    pub project: usize,
    pub external: usize,
    pub deps: usize,
    pub roots: Vec<String>,
    pub translated: usize,
    pub with_source: usize,
    /// Files that start with a text of the author.
    pub files_with_text: usize,
    /// Helpers merged into their owner.
    pub merged: usize,
    /// Facts the user has to know, one sentence each.
    pub warnings: Vec<String>,
}

/// `progress` receives the name of each stage before it starts.
pub fn import(
    graph: &Path,
    target: &Path,
    options: &Options,
    progress: &mut dyn FnMut(&str),
) -> Result<Report> {
    let mut report = Report::default();
    check_target(graph, target)?;
    let mut texts = localized("title", &options.title)?;
    texts.extend(localized("about", &options.about)?);
    progress("reading the graph");
    let raw = Graph::read_file(graph)?;
    progress("folding the helpers");
    let complete = raw.header.is_some();
    let mut folded = fold::fold(raw.decls, complete);
    let header = raw.header.unwrap_or_default();
    if folded.missing_refs > 0 {
        report.warnings.push(format!(
            "{} references to declarations absent from the file were dropped",
            folded.missing_refs
        ));
    }

    let mut roots = find_roots(&folded, &header, &options.roots)?;
    folded.drop_lenders(&mut roots);
    report.merged = folded.merged;
    report.external = folded.decls.iter().filter(|d| d.external).count();
    report.project = folded.decls.len() - report.external;
    report.deps = folded.deps.len();
    report.roots = roots
        .iter()
        .map(|&r| folded.decls[r].name.clone())
        .collect();

    progress("measuring the importance of each declaration");
    let metrics = project_metrics(&folded, &roots, options.betweenness, &mut report.warnings);

    progress("translating the statements");
    let namespace = names::common_namespace(roots.iter().map(|&r| &*folded.decls[r].display));
    let summaries = summaries(&folded, &roots, namespace, complete)?;
    report.translated = summaries.len() / Lang::ALL.len();

    let sources = match &options.src {
        Some(dir) => source::collect(dir, &folded.decls)?,
        None => Sources::default(),
    };
    report.with_source = sources.texts.iter().flatten().count();
    report.files_with_text = sources.files.len();
    if sources.without_file > 0 {
        report.warnings.push(format!(
            "{} declarations have no source text: their file is not in the source folder",
            sources.without_file
        ));
    }
    if sources.out_of_range > 0 {
        report.warnings.push(format!(
            "{} declarations have no source text: their lines are past the end of the file, the \
             source folder holds another version",
            sources.out_of_range
        ));
    }

    let roots: Vec<(usize, Option<Vec<String>>)> = roots
        .into_iter()
        .map(|r| (r, header.axioms.get(&folded.decls[r].name).cloned()))
        .collect();
    let meta = meta(graph, options, texts, &header, &folded, &report.roots)?;
    progress("writing the atlas");
    write::write(
        target,
        &Atlas {
            meta,
            folded: &folded,
            metrics: &metrics,
            sources: &sources.texts,
            files: &sources.files,
            roots: &roots,
            summaries: &summaries,
        },
    )?;
    Ok(report)
}

/// Refuses early what the writer would refuse after the computation.
fn check_target(graph: &Path, target: &Path) -> Result<()> {
    if target.is_dir() {
        bail!("{} is a folder, not a file", target.display());
    }
    let folder = match target.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    if !folder.is_dir() {
        bail!("folder not found: {}", folder.display());
    }
    if let (Ok(a), Ok(b)) = (graph.canonicalize(), target.canonicalize())
        && a == b
    {
        bail!("the output would replace the input: {}", target.display());
    }
    Ok(())
}

/// Positions of the main theorems, in the order given.
fn find_roots(folded: &Folded, header: &Header, asked: &[String]) -> Result<Vec<usize>> {
    let wanted = if asked.is_empty() {
        &header.roots
    } else {
        asked
    };
    if wanted.is_empty() {
        let mut used = vec![false; folded.decls.len()];
        folded.deps.iter().for_each(|d| used[d.dst] = true);
        let unused: Vec<&str> = folded
            .decls
            .iter()
            .zip(&used)
            .filter(|(d, used)| !d.external && !**used)
            .map(|(d, _)| d.name.as_str())
            .collect();
        bail!(
            "the file does not name its main theorems: pass them with --root NAME\n\
             declarations that nothing uses: {}",
            sample(&unused)
        );
    }
    let index = folded.index();
    let mut by_display: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, decl) in folded.decls.iter().enumerate() {
        by_display.entry(&decl.display).or_default().push(i);
    }
    let mut roots = Vec::new();
    for name in wanted {
        let at = match (
            index.get(name.as_str()),
            by_display.get(name.as_str()).map(Vec::as_slice),
        ) {
            (Some(&at), _) | (None, Some(&[at])) => at,
            (None, Some(several)) => {
                let names: Vec<&str> = several
                    .iter()
                    .map(|&i| folded.decls[i].name.as_str())
                    .collect();
                bail!("root `{name}` is ambiguous: {}", sample(&names))
            }
            (None, None) => {
                let last = names::components(name).pop().unwrap_or_default();
                let close: Vec<&str> = folded
                    .decls
                    .iter()
                    .filter(|d| !d.external && names::components(&d.display).pop() == Some(last))
                    .map(|d| d.name.as_str())
                    .collect();
                let hint = if close.is_empty() {
                    String::new()
                } else {
                    format!("\nsame last component: {}", sample(&close))
                };
                bail!("root `{name}` is not in the file{hint}")
            }
        };
        if folded.decls[at].external {
            bail!("root `{name}` is outside the proof project");
        }
        if !roots.contains(&at) {
            roots.push(at);
        }
    }
    Ok(roots)
}

fn sample(names: &[&str]) -> String {
    const SHOWN: usize = 10;
    let mut text = names
        .iter()
        .take(SHOWN)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > SHOWN {
        text.push_str(&format!(", and {} more", names.len() - SHOWN));
    }
    text
}

/// Metrics of the project part of the graph, `None` for external declarations.
fn project_metrics(
    folded: &Folded,
    roots: &[usize],
    betweenness: Betweenness,
    warnings: &mut Vec<String>,
) -> Vec<Option<Metric>> {
    let mut rank = vec![None; folded.decls.len()];
    let mut project = Vec::new();
    for (i, decl) in folded.decls.iter().enumerate() {
        if !decl.external {
            rank[i] = Some(project.len());
            project.push(i);
        }
    }
    let edges: Vec<(usize, usize)> = folded
        .deps
        .iter()
        .filter_map(|d| Some((rank[d.src]?, rank[d.dst]?)))
        .collect();
    let roots: Vec<usize> = roots.iter().filter_map(|&r| rank[r]).collect();
    let computed = metrics::compute(project.len(), &edges, &roots, betweenness);

    if betweenness == Betweenness::Auto && computed.first().is_some_and(|m| m.betweenness.is_none())
    {
        warnings.push(format!(
            "betweenness not computed: the graph is too large, cost {:.1e} for a limit of {:.1e}. \
             Pass --betweenness to compute it anyway",
            metrics::betweenness_cost(&computed) as f64,
            BETWEENNESS_LIMIT as f64
        ));
    }
    let unreachable = computed.iter().filter(|m| !m.reachable).count();
    if unreachable > 0 {
        warnings.push(format!(
            "{unreachable} project declarations are not used by any root theorem"
        ));
    }

    let mut metrics: Vec<Option<Metric>> = vec![None; folded.decls.len()];
    for (&i, mut metric) in project.iter().zip(computed) {
        metric.idom = metric.idom.map(|d| project[d]);
        metrics[i] = Some(metric);
    }
    metrics
}

fn tree(decl: &Decl) -> Result<Option<Tree>> {
    decl.tree
        .as_ref()
        .map(|json| Tree::parse(json.get()))
        .transpose()
        .with_context(|| format!("invalid statement tree of `{}`", decl.name))
}

/// What the constructors say of an inductive type.
enum Shape {
    /// One constructor: a structure, described by its fields.
    Fields {
        constructor: Box<Tree>,
        /// Arguments of the constructor before the fields. `None` when unknown.
        parameters: Option<usize>,
    },
    /// Several constructors, whatever the tag.
    Cases,
}

impl Shape {
    /// `name` is a field that holds a fact.
    fn requires(&self, name: &str) -> bool {
        let Shape::Fields {
            constructor,
            parameters: Some(parameters),
        } = self
        else {
            return false;
        };
        let mut fields = constructor.binders.iter().skip(*parameters);
        fields.any(|b| b.class == Class::Prop && b.name.as_deref() == Some(name))
    }
}

/// Constructors of the inductive type at `owner`, without its name, in the order of the source.
/// Empty when some of them can be missing: the header alone promises that a type of the project
/// refers to all of them.
fn constructors<'a>(
    folded: &'a Folded,
    owner: usize,
    index: &HashMap<&str, usize>,
) -> Vec<&'a str> {
    let from = folded.deps.partition_point(|d| d.src < owner);
    let deps = folded.deps[from..].iter().take_while(|d| d.src == owner);
    let mut found: Vec<&Decl> = deps
        .map(|d| &folded.decls[d.dst])
        .filter(|d| d.kind == Kind::Ctor && parent(&d.name, index) == Some(owner))
        .collect();
    found.sort_by_key(|d| (d.line, &d.display));
    let name = |d: &'a Decl| names::last_component(&d.display);
    found.into_iter().map(name).collect()
}

/// Position of an inductive type → its shape. Absent when the graph does not settle it.
///
/// - The graph holds only the declarations that the proof uses: one constructor in the file does
///   not prove that there is one in the source.
/// - The tags `structure` and `class` prove it. A class with several constructors has no tag.
fn shapes(folded: &Folded, index: &HashMap<&str, usize>) -> Result<HashMap<usize, Shape>> {
    let mut found: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, decl) in folded.decls.iter().enumerate() {
        if decl.kind == Kind::Ctor
            && let Some(owner) = parent(&decl.name, index)
        {
            found.entry(owner).or_default().push(i);
        }
    }
    let mut shapes = HashMap::new();
    for (owner, constructors) in found {
        let &[one] = constructors.as_slice() else {
            shapes.insert(owner, Shape::Cases);
            continue;
        };
        let one = &folded.decls[one];
        let owner_decl = &folded.decls[owner];
        let single = matches!(owner_decl.tag.as_deref(), Some("structure" | "class"));
        if owner_decl.kind == Kind::Inductive
            && single
            && let Some(constructor) = tree(one)?
        {
            let shape = Shape::Fields {
                constructor: Box::new(constructor),
                parameters: tree(owner_decl)?.map(|t| t.binders.len()),
            };
            shapes.insert(owner, shape);
        }
    }
    Ok(shapes)
}

/// Declaration whose name is the namespace of `name`. A private constructor can belong to a public
/// structure.
pub(crate) fn parent(name: &str, index: &HashMap<&str, usize>) -> Option<usize> {
    let parent = names::parent(name);
    index
        .get(parent)
        .or_else(|| index.get(names::display(parent)))
        .copied()
}

/// The only declaration of the statement of `src` whose name ends with `printed`. `None` outside the
/// project: the reader sees the names of a library whole.
fn named_in_statement(folded: &Folded, src: usize, printed: &str) -> Option<usize> {
    let end = names::components(printed);
    let from = folded.deps.partition_point(|d| d.src < src);
    let mut found = folded.deps[from..]
        .iter()
        .take_while(|d| d.src == src)
        .filter(|d| d.in_statement)
        .filter(|d| names::components(&folded.decls[d.dst].display).ends_with(&end))
        .map(|d| d.dst);
    match (found.next(), found.next()) {
        (Some(one), None) if !folded.decls[one].external => Some(one),
        _ => None,
    }
}

/// - `namespace`: shared by the main theorems, left out of the names of the project.
/// - `complete`: the file has a header.
fn summaries(
    folded: &Folded,
    roots: &[usize],
    namespace: &str,
    complete: bool,
) -> Result<Vec<(usize, &'static str, String)>> {
    let index = folded.index();
    let shapes = shapes(folded, &index)?;
    let displays: HashSet<&str> = folded.decls.iter().map(|d| d.display.as_str()).collect();
    let mut ends: HashMap<&str, usize> = HashMap::new();
    for decl in folded.decls.iter().filter(|d| !d.external) {
        *ends
            .entry(names::last_component(&decl.display))
            .or_default() += 1;
    }
    let shown = |i: usize| {
        let decl = &folded.decls[i];
        if decl.external {
            return decl.display.as_str();
        }
        let shared =
            |end: &str| !roots.contains(&i) && ends.get(end).is_some_and(|count| *count > 1);
        names::short(&decl.display, namespace, |n| displays.contains(n), shared)
    };
    let mut summaries = Vec::new();
    for (i, decl) in folded.decls.iter().enumerate() {
        let Some(tree) = tree(decl)? else { continue };
        let owner = match decl.kind {
            Kind::Inductive => Some(i),
            Kind::Def => parent(&decl.name, &index),
            _ => None,
        };
        let shape = owner.and_then(|o| shapes.get(&o));
        let cases = decl.kind == Kind::Inductive && matches!(shape, Some(Shape::Cases));
        // The exact name of the structure: a private `S.h` of the author is not the field `S.h`.
        let condition_of = index
            .get(names::parent(&decl.name))
            .filter(|_| decl.kind == Kind::Theorem)
            .filter(|o| {
                let field = names::last_component(&decl.name);
                shapes.get(o).is_some_and(|s| s.requires(field))
            });
        let all = match decl.kind {
            Kind::Inductive if complete && !decl.external => constructors(folded, i, &index),
            _ => Vec::new(),
        };
        let subject = Subject {
            name: shown(i),
            kind: decl.kind,
            tag: decl.tag.as_deref().filter(|_| !cases),
            stmt: decl.stmt.as_deref(),
            constructor: match shape {
                Some(Shape::Fields { constructor, .. }) => Some(&**constructor),
                _ => None,
            },
            proves: lone_name(&tree)
                .and_then(|printed| named_in_statement(folded, i, printed))
                .map(shown),
            condition_of: condition_of.map(|o| shown(*o)),
            cases: &all,
        };
        for lang in Lang::ALL {
            summaries.push((i, lang.code(), translate(&subject, &tree, lang)));
        }
    }
    Ok(summaries)
}

fn meta(
    graph: &Path,
    options: &Options,
    texts: Vec<(String, String)>,
    header: &Header,
    folded: &Folded,
    roots: &[String],
) -> Result<Vec<(String, String)>> {
    // Without a header, the first component of the project modules.
    let project: Vec<String> = if header.project.is_empty() {
        let prefixes: BTreeSet<&str> = folded
            .decls
            .iter()
            .filter(|d| !d.external)
            .filter_map(|d| names::components(&d.module).first().copied())
            .collect();
        prefixes.into_iter().map(str::to_owned).collect()
    } else {
        header.project.clone()
    };
    let mut meta = vec![
        ("format_version", FORMAT_VERSION.to_string()),
        ("roots", serde_json::to_string(roots)?),
        ("project", serde_json::to_string(&project)?),
        ("foldout_version", env!("CARGO_PKG_VERSION").to_owned()),
    ];
    let optional = [
        ("lean_version", &header.lean),
        ("source_url", &options.source_url),
        ("source_license", &options.source_license),
    ];
    meta.extend(
        optional
            .into_iter()
            .filter_map(|(key, value)| Some((key, value.clone()?))),
    );
    let mut meta: Vec<(String, String)> =
        meta.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    if !texts.iter().any(|(key, _)| key == "title") {
        let name = graph.file_name().unwrap_or_default().to_string_lossy();
        let name = name.trim_end_matches(".gz").trim_end_matches(".jsonl");
        meta.push(("title".to_owned(), name.to_owned()));
    }
    meta.extend(texts);
    Ok(meta)
}
