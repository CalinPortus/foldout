//! Command line. A path opens a file. The flags serve the check runs only.

use std::path::PathBuf;

use crate::store::{Part, Ranking};
use crate::ui::Tab;

#[derive(Default)]
pub struct Options {
    pub file: Option<PathBuf>,
    pub lang: Option<String>,
    pub dark: Option<bool>,
    pub size: Option<[f32; 2]>,
    /// Check runs: pixels per point, 1.5 for a display at 150 %.
    pub scale: Option<f32>,
    /// Folder of the start screen, in place of the one of the program.
    pub samples: Option<PathBuf>,
    /// A check run that reads and writes the settings of the user.
    pub keep_settings: bool,
    /// Takes a picture, then exits.
    pub screenshot: Option<PathBuf>,
    pub steps: Vec<Step>,
    /// Checks the message shown on a crash.
    pub panic: bool,
}

/// What a check run does before the picture, in the order of the command line.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// `NAME`, or `lib:NAME` for the library node of a declaration.
    Unfold(String),
    UnfoldAll,
    More(String),
    Select(String),
    Tab(Tab),
    /// Part of the backbone.
    Part(Part),
    /// Most steps under a theorem of the backbone.
    Most(u64),
    /// Opens the outline down to a declaration.
    Outline(String),
    Search(String),
    Scroll(f32),
    /// Opens the menu of the copy. Copies nothing: the clipboard belongs to the user.
    Copy,
    Follow,
    Legend,
    Fit,
    /// Leaves a pointer at this place of the window, for its tooltip. The one of the user stays free.
    Point([f32; 2]),
    /// Picks a language, as the list of the top bar does.
    Lang(String),
}

impl Options {
    /// Unknown flags are ignored: a wrong shortcut must not stop the program.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut out = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().unwrap_or_default();
            match arg.as_str() {
                "--lang" => out.lang = Some(value()),
                "--theme" => out.dark = Some(value() == "dark"),
                "--size" => out.size = parse_size(&value()),
                "--scale" => out.scale = value().parse().ok(),
                "--samples" => out.samples = Some(value().into()),
                "--keep-settings" => out.keep_settings = true,
                "--screenshot" => out.screenshot = Some(value().into()),
                "--unfold" => out.steps.push(Step::Unfold(value())),
                "--unfold-all" => out.steps.push(Step::UnfoldAll),
                "--more" => out.steps.push(Step::More(value())),
                "--select" => out.steps.push(Step::Select(value())),
                "--tab" => out.steps.extend(parse_tab(&value()).map(Step::Tab)),
                "--part" => out.steps.extend(parse_part(&value()).map(Step::Part)),
                "--most" => out.steps.extend(value().parse().ok().map(Step::Most)),
                "--outline" => out.steps.push(Step::Outline(value())),
                "--search" => out.steps.push(Step::Search(value())),
                "--scroll" => out.steps.extend(value().parse().ok().map(Step::Scroll)),
                "--copy" => out.steps.push(Step::Copy),
                "--follow" => out.steps.push(Step::Follow),
                "--legend" => out.steps.push(Step::Legend),
                "--fit" => out.steps.push(Step::Fit),
                "--point" => out.steps.extend(parse_size(&value()).map(Step::Point)),
                "--pick-lang" => out.steps.push(Step::Lang(value())),
                "--panic" => out.panic = true,
                flag if flag.starts_with("--") => {}
                path => out.file = Some(path.into()),
            }
        }
        out
    }
}

fn parse_size(text: &str) -> Option<[f32; 2]> {
    let (w, h) = text.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?])
}

fn parse_tab(text: &str) -> Option<Tab> {
    Some(match text {
        "outline" => Tab::Outline,
        "backbone" => Tab::Backbone,
        "pivotal" => Tab::Ranking(Ranking::Pivotal),
        "definitions" => Tab::Ranking(Ranking::Definitions),
        "twins" => Tab::Ranking(Ranking::Twins),
        _ => return None,
    })
}

fn parse_part(text: &str) -> Option<Part> {
    Some(match text {
        "all" => Part::All,
        "links" => Part::Links,
        "bricks" => Part::Bricks,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags() {
        let args = "a.db --size 1000x700 --unfold x --unfold lib:y --tab twins --tab backbone --part links --part x --most 50 --most x --outline z --what --theme dark \
                    --scale 1.5 --pick-lang fr --point 10x20.5 --point 10";
        let o = Options::parse(args.split_whitespace().map(str::to_owned));
        assert_eq!(o.file, Some("a.db".into()));
        assert_eq!(o.size, Some([1000.0, 700.0]));
        assert_eq!(
            o.steps,
            [
                Step::Unfold("x".into()),
                Step::Unfold("lib:y".into()),
                Step::Tab(Tab::Ranking(Ranking::Twins)),
                Step::Tab(Tab::Backbone),
                Step::Part(Part::Links),
                Step::Most(50),
                Step::Outline("z".into()),
                Step::Lang("fr".into()),
                Step::Point([10.0, 20.5]),
            ]
        );
        assert_eq!(o.dark, Some(true));
        assert_eq!(o.scale, Some(1.5));
        assert!(Options::parse(["--size".to_owned()]).size.is_none());
    }
}
