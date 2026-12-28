//! Command line of foldout.

mod atlas;
mod show;
mod stats;
mod text;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use foldout_core::import::{Localized, Options, import};
use foldout_core::metrics::Betweenness;
use foldout_core::translate::Lang;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;
use text::{count, plural};

/// Reads a compiled Lean proof, one declaration at a time.
#[derive(Parser)]
#[command(name = "foldout", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Turn a dependency graph (graph.jsonl or graph.jsonl.gz) into an atlas (atlas.db)
    Import(ImportArgs),
    /// Overview of an atlas: size, main theorems, skeleton, pivotal lemmas
    Stats {
        /// Atlas file
        atlas: PathBuf,
        /// Entries shown in each list
        #[arg(long, default_value_t = 10, value_name = "N")]
        top: usize,
    },
    /// One declaration: statement, reading, importance, what it uses, what uses it
    Show {
        /// Atlas file
        atlas: PathBuf,
        /// Name, or the end of a name when only one declaration ends so
        name: String,
        /// Language of the reading
        #[arg(long, value_enum, default_value_t = Language::En)]
        lang: Language,
        /// Entries shown in each list
        #[arg(long, default_value_t = 20, value_name = "N")]
        top: usize,
    },
}

#[derive(Args)]
struct ImportArgs {
    /// Dependency graph written by the Lean extractor
    graph: PathBuf,
    /// Atlas file to write
    #[arg(short, long, value_name = "ATLAS.db")]
    output: PathBuf,
    /// Name of the proof shown to the reader, in English. Repeat with fr=TEXT for another language
    /// [default: name of the graph file]
    #[arg(long, value_name = "[LANG=]TEXT")]
    title: Vec<String>,
    /// What the proof shows, in one or two plain sentences. Same form as the title
    #[arg(long, value_name = "[LANG=]TEXT")]
    about: Vec<String>,
    /// Folder that holds the Lean files, to store the source of each declaration
    #[arg(long, value_name = "DIR")]
    src: Option<PathBuf>,
    /// Main theorem. Repeat for several. Replaces the list of the graph file
    #[arg(long, value_name = "NAME")]
    root: Vec<String>,
    /// Address where the proof is published
    #[arg(long, value_name = "URL")]
    source_url: Option<String>,
    /// License of the proof
    #[arg(long, value_name = "TEXT")]
    source_license: Option<String>,
    /// Compute betweenness whatever the size of the proof
    #[arg(long)]
    betweenness: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    Fr,
    En,
}

impl From<Language> for Lang {
    fn from(language: Language) -> Lang {
        match language {
            Language::Fr => Lang::Fr,
            Language::En => Lang::En,
        }
    }
}

/// The JSON reader and the translator recurse on the depth of a statement. Windows gives 1 MB to
/// the main thread.
const STACK: usize = 256 << 20;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let worker = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || run(cli));
    let result = match worker.context("cannot start a thread") {
        // A panic has already printed its message.
        Ok(handle) => handle
            .join()
            .unwrap_or_else(|_| Err(anyhow::anyhow!("internal error"))),
        Err(e) => Err(e),
    };
    match result.and_then(|text| print(&text)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

/// `foldout stats … | head` closes the pipe early: not an error.
fn print(text: &str) -> Result<()> {
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(e) if e.kind() != ErrorKind::BrokenPipe => Err(e).context("cannot write the output"),
        _ => Ok(()),
    }
}

fn run(cli: Cli) -> Result<String> {
    match cli.command {
        Command::Import(args) => run_import(args),
        Command::Stats { atlas, top } => stats::stats(&atlas::Atlas::open(&atlas)?, top),
        Command::Show {
            atlas,
            name,
            lang,
            top,
        } => show::show(&atlas::Atlas::open(&atlas)?, &name, lang.into(), top),
    }
}

fn run_import(args: ImportArgs) -> Result<String> {
    let localized = |texts: &[String]| texts.iter().map(|t| Localized::from(t.as_str())).collect();
    let options = Options {
        title: localized(&args.title),
        about: localized(&args.about),
        src: args.src,
        roots: args.root,
        source_url: args.source_url,
        source_license: args.source_license,
        betweenness: if args.betweenness {
            Betweenness::Always
        } else {
            Betweenness::Auto
        },
    };
    let start = Instant::now();
    let report = import(&args.graph, &args.output, &options, &mut |stage| {
        eprintln!("[{:5.1} s] {stage}", start.elapsed().as_secs_f64());
    })?;
    eprintln!("[{:5.1} s] done", start.elapsed().as_secs_f64());
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    let mut out = format!("{}\n", args.output.display());
    out += &format!(
        "  {}\n",
        plural(
            report.project,
            "declaration of the proof",
            "declarations of the proof"
        )
    );
    out += &format!(
        "  {}\n",
        plural(
            report.external,
            "declaration taken from libraries",
            "declarations taken from libraries"
        )
    );
    out += &format!(
        "  {}\n",
        plural(report.deps, "\"uses\" link", "\"uses\" links")
    );
    out += &format!(
        "  {} read in French and English\n",
        count(report.translated)
    );
    if options.src.is_some() {
        out += &format!("  {} with their Lean source\n", count(report.with_source));
        out += &format!(
            "  {} with an explanation at the top\n",
            plural(report.files_with_text, "file", "files")
        );
    }
    out += &format!(
        "  {} compiler-generated helpers folded into their owner\n",
        count(report.merged)
    );
    out += &format!(
        "  main {}: {}\n",
        if report.roots.len() == 1 {
            "theorem"
        } else {
            "theorems"
        },
        report.roots.join(", ")
    );
    Ok(out)
}
