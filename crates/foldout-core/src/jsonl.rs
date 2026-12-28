//! Reader of `graph.jsonl`, plain or gzip.

use anyhow::{Context, Result, bail};
use flate2::bufread::MultiGzDecoder;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Format version accepted in the header.
pub const VERSION: u64 = 1;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Header {
    pub foldout: u64,
    #[serde(default)]
    pub lean: Option<String>,
    #[serde(default)]
    pub imports: Vec<String>,
    #[serde(default)]
    pub project: Vec<String>,
    #[serde(default)]
    pub roots: Vec<String>,
    /// Root name → names of the axioms its proof uses.
    #[serde(default)]
    pub axioms: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Theorem,
    Def,
    Inductive,
    Ctor,
    Recursor,
    Opaque,
    Axiom,
    Quot,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Theorem => "theorem",
            Kind::Def => "def",
            Kind::Inductive => "inductive",
            Kind::Ctor => "ctor",
            Kind::Recursor => "recursor",
            Kind::Opaque => "opaque",
            Kind::Axiom => "axiom",
            Kind::Quot => "quot",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One declaration line. Unknown keys are ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct RawDecl {
    #[serde(rename = "n")]
    pub name: String,
    #[serde(rename = "m")]
    pub module: String,
    #[serde(rename = "k")]
    pub kind: Kind,
    #[serde(default, rename = "ext")]
    pub external: bool,
    /// 0 when unknown.
    #[serde(default)]
    pub line: u32,
    #[serde(default)]
    pub end_line: u32,
    #[serde(default)]
    pub aux: bool,
    #[serde(default)]
    pub refs: Vec<String>,
    #[serde(default)]
    pub srefs: Vec<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub stmt: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub doc: Option<String>,
    #[serde(default)]
    pub hash: Option<String>,
    #[serde(default)]
    pub twin: Option<String>,
    #[serde(default)]
    pub tree: Option<Box<RawValue>>,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub header: Option<Header>,
    pub decls: Vec<RawDecl>,
}

impl Graph {
    pub fn read_file(path: &Path) -> Result<Graph> {
        let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        Graph::read(BufReader::with_capacity(1 << 20, file))
            .with_context(|| format!("cannot read {}", path.display()))
    }

    /// Detects gzip by its first two bytes, not by the file name.
    pub fn read(mut input: impl BufRead) -> Result<Graph> {
        if input.fill_buf()?.starts_with(&[0x1f, 0x8b]) {
            Graph::read_text(BufReader::with_capacity(
                1 << 20,
                MultiGzDecoder::new(input),
            ))
        } else {
            Graph::read_text(input)
        }
    }

    fn read_text(mut input: impl BufRead) -> Result<Graph> {
        let mut graph = Graph::default();
        let mut first_line: HashMap<String, usize> = HashMap::new();
        let mut buf = Vec::new();
        let mut number = 0;
        loop {
            buf.clear();
            number += 1;
            let read = input
                .read_until(b'\n', &mut buf)
                .with_context(|| format!("line {number}"))?;
            if read == 0 {
                break;
            }
            let text = std::str::from_utf8(&buf)
                .with_context(|| format!("line {number}: not UTF-8"))?
                .trim_start_matches('\u{feff}')
                .trim();
            if text.is_empty() {
                continue;
            }
            if graph.header.is_none() && graph.decls.is_empty() && is_header(text) {
                let header: Header = serde_json::from_str(text)
                    .map_err(|e| describe(number, "invalid header", &e))?;
                if header.foldout != VERSION {
                    bail!(
                        "line {number}: format version {}, this program reads version {VERSION}",
                        header.foldout
                    );
                }
                graph.header = Some(header);
                continue;
            }
            let decl: RawDecl = serde_json::from_str(text)
                .map_err(|e| describe(number, "invalid declaration", &e))?;
            if let Some(first) = first_line.insert(decl.name.clone(), number) {
                bail!("line {number}: `{}` is already on line {first}", decl.name);
            }
            graph.decls.push(decl);
        }
        if graph.decls.is_empty() {
            bail!("no declaration in the file");
        }
        Ok(graph)
    }
}

fn is_header(text: &str) -> bool {
    #[derive(Deserialize)]
    struct Probe {
        #[serde(default)]
        foldout: Option<serde::de::IgnoredAny>,
    }
    serde_json::from_str::<Probe>(text).is_ok_and(|p| p.foldout.is_some())
}

/// serde_json reports "line 1" for each JSON line: only the column is meaningful.
fn describe(number: usize, what: &str, e: &serde_json::Error) -> anyhow::Error {
    let message = e.to_string();
    let message = message.split(" at line ").next().unwrap_or_default();
    anyhow::anyhow!("line {number}, column {}: {what}: {message}", e.column())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;

    fn read(text: &str) -> Result<Graph> {
        Graph::read(text.as_bytes())
    }

    const ATLAS: &str = r#"{"n":"a","m":"M","k":"theorem","line":3,"aux":false,"refs":["b"]}
{"n":"b","m":"L","k":"def","ext":true}
"#;

    #[test]
    fn atlas_file_without_header() {
        let g = read(ATLAS).unwrap();
        assert!(g.header.is_none());
        assert_eq!(g.decls.len(), 2);
        assert_eq!(g.decls[0].refs, ["b"]);
        assert!(g.decls[1].external);
        assert_eq!(g.decls[1].line, 0);
    }

    #[test]
    fn header_and_unknown_keys() {
        let g = read(concat!(
            r#"{"foldout":1,"lean":"4.34.1","roots":["a"],"axioms":{"a":["propext"]},"later":[1]}"#,
            "\n\n",
            r#"{"n":"a","m":"M","k":"axiom","refs":[],"later":{"x":null},"tree":{"binders":[ ]}}"#,
        ))
        .unwrap();
        let h = g.header.unwrap();
        assert_eq!(h.lean.as_deref(), Some("4.34.1"));
        assert_eq!(h.axioms["a"], ["propext"]);
        assert_eq!(
            g.decls[0].tree.as_ref().unwrap().get(),
            r#"{"binders":[ ]}"#
        );
    }

    #[test]
    fn gzip_is_detected_by_content() {
        let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
        gz.write_all(ATLAS.as_bytes()).unwrap();
        let bytes = gz.finish().unwrap();
        assert_eq!(Graph::read(bytes.as_slice()).unwrap().decls.len(), 2);
        // Several gzip members in one file are legal.
        let twice = [bytes.clone(), {
            let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
            gz.write_all(br#"{"n":"c","m":"M","k":"def"}"#).unwrap();
            gz.finish().unwrap()
        }]
        .concat();
        assert_eq!(Graph::read(twice.as_slice()).unwrap().decls.len(), 3);
        assert!(Graph::read(&bytes[..bytes.len() - 12]).is_err());
    }

    #[test]
    fn errors_give_the_line() {
        for (text, want) in [
            (
                "{\"n\":\"a\",\"m\":\"M\",\"k\":\"def\"}\n{oops}",
                "line 2, column 2",
            ),
            ("{\"n\":\"a\",\"m\":\"M\"}", "missing field `k`"),
            (
                "{\"n\":\"a\",\"m\":\"M\",\"k\":\"lemma\"}",
                "unknown variant `lemma`",
            ),
            ("{\"foldout\":2}", "format version 2"),
            ("\n", "no declaration"),
            (
                "{\"n\":\"a\",\"m\":\"M\",\"k\":\"def\"}\n{\"n\":\"a\",\"m\":\"M\",\"k\":\"def\"}",
                "line 2: `a` is already on line 1",
            ),
        ] {
            let error = format!("{:#}", read(text).unwrap_err());
            assert!(error.contains(want), "{error}");
        }
    }
}
