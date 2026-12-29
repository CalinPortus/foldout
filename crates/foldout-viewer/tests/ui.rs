//! Drives the whole interface without a window: real clicks and keys, painted text read back.

mod fixture;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use eframe::egui::{
    self, Context, Event, Key as KeyCode, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape,
    Theme, Vec2, pos2, vec2,
};
use foldout_viewer::i18n::{self, Key, Lang, t, tf};
use foldout_viewer::options::Options;
use foldout_viewer::settings::{Settings, choose_lang};
use foldout_viewer::ui::App;

/// The language is global: one test at a time.
static TURN: Mutex<()> = Mutex::new(());

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("foldout-ui-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, fixture: &fixture::Fixture) -> PathBuf {
        let path = self.0.join(name);
        fixture.write(&path);
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Driver {
    /// Counts the preparation of the triangles in the time of a frame.
    tessellate: bool,
    ctx: Context,
    app: App,
    size: Vec2,
    time: f64,
    /// Text on screen after the last frame, with its place.
    texts: Vec<(String, Rect)>,
    /// Same texts, with the centre of each character.
    placed: Vec<(String, Vec<Pos2>)>,
    /// Those that are too wide: whole, then as painted with an ellipsis.
    cut: Vec<(String, String)>,
    /// Pale texts.
    faded: Vec<String>,
    copied: Vec<String>,
    /// Files let go on the window, for the next frame.
    dropped: Vec<PathBuf>,
    _turn: MutexGuard<'static, ()>,
}

fn collect(
    shape: &Shape,
    clip: Rect,
    out: &mut Vec<(String, Rect)>,
    cut: &mut Vec<(String, String)>,
) {
    match shape {
        Shape::Text(text) => {
            let rect = text.visual_bounding_rect();
            if clip.intersects(rect) {
                out.push((text.galley.text().to_owned(), rect));
                if text.galley.elided {
                    let painted = text.galley.rows.iter().map(|row| row.text()).collect();
                    cut.push((text.galley.text().to_owned(), painted));
                }
            }
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, clip, out, cut)),
        _ => {}
    }
}

fn place(shape: &Shape, out: &mut Vec<(String, Vec<Pos2>)>) {
    match shape {
        Shape::Text(text) => {
            let rows = text.galley.rows.iter();
            let centers = rows.flat_map(|row| {
                let origin = text.pos + row.pos.to_vec2();
                let glyphs = row.glyphs.iter();
                glyphs.map(move |g| origin + g.logical_rect().center().to_vec2())
            });
            out.push((text.galley.text().to_owned(), centers.collect()));
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|s| place(s, out)),
        _ => {}
    }
}

/// Texts whose characters let the background through.
fn pale(shape: &Shape, out: &mut Vec<String>) {
    match shape {
        Shape::Text(text) => {
            let rows = text.galley.rows.iter();
            let mut ink = rows.flat_map(|row| &row.visuals.mesh.vertices);
            if ink.next().is_some_and(|dot| dot.color.a() < 128) {
                out.push(text.galley.text().to_owned());
            }
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|s| pale(s, out)),
        _ => {}
    }
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("the program reads the path".into())
    }
}

fn dropped(path: PathBuf) -> egui::DroppedFileHandle {
    std::sync::Arc::new(Dropped(path))
}

impl Driver {
    fn new(lang: &str, file: Option<&Path>, dark: bool, size: Vec2) -> Self {
        let options = Options {
            file: file.map(Path::to_owned),
            dark: Some(dark),
            ..Options::default()
        };
        Self::with(lang, Settings::default(), options, size)
    }

    fn with(lang: &str, settings: Settings, options: Options, size: Vec2) -> Self {
        let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        i18n::set_current(Lang::from_tag(lang).unwrap());
        let ctx = Context::default();
        let app = App::new(&ctx, settings, options);
        let mut driver = Self {
            tessellate: false,
            ctx,
            app,
            size,
            time: 0.0,
            texts: Vec::new(),
            placed: Vec::new(),
            cut: Vec::new(),
            faded: Vec::new(),
            copied: Vec::new(),
            dropped: Vec::new(),
            _turn: turn,
        };
        driver.rest();
        driver
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            dropped_files: self.dropped.drain(..).map(dropped).collect(),
            ..RawInput::default()
        };
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| app.show(ui));
        // No renderer here to take them.
        output.textures_delta.clear();
        self.texts.clear();
        self.cut.clear();
        self.placed.clear();
        self.faded.clear();
        for clipped in &output.shapes {
            let clip = clipped.clip_rect;
            place(&clipped.shape, &mut self.placed);
            pale(&clipped.shape, &mut self.faded);
            collect(&clipped.shape, clip, &mut self.texts, &mut self.cut);
        }
        if self.tessellate {
            self.ctx.tessellate(output.shapes, 1.0);
        }
        for command in output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.copied.push(text);
            }
        }
    }

    /// Long enough for the moves of the canvas and for the background lists.
    fn rest(&mut self) {
        for _ in 0..16 {
            self.frame(Vec::new());
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    /// Five lines down for each turn.
    fn wheel(&mut self, at: Pos2, turns: usize) {
        for _ in 0..turns {
            self.frame(vec![
                Event::PointerMoved(at),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: vec2(0.0, -5.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
        self.rest();
    }

    fn drop_file(&mut self, path: &Path) {
        self.dropped.push(path.to_owned());
        self.rest();
    }

    fn click(&mut self, at: Pos2) {
        self.press(at, PointerButton::Primary);
        self.rest();
    }

    fn key(&mut self, key: KeyCode, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
        self.rest();
    }

    /// Leaves the pointer still, long enough for a tooltip.
    fn hover(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.rest();
    }

    fn search(&mut self, text: &str) {
        self.key(KeyCode::F, Modifiers::COMMAND);
        self.frame(vec![Event::Text(text.into())]);
        self.rest();
    }

    /// Finds a declaration by its name, and opens it.
    fn select(&mut self, full_name: &str) {
        self.search(full_name);
        self.key(KeyCode::Enter, Modifiers::NONE);
        assert!(self.selected(full_name), "{full_name}");
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown.contains(text))
    }

    /// Canvas: between the two panels, under the buttons and above the legend strip.
    fn canvas(&self) -> Rect {
        let side = (self.size.x * 0.21).clamp(226.0, 330.0);
        let right = (self.size.x * 0.29).clamp(300.0, 460.0);
        Rect::from_min_max(
            pos2(side + 2.0, 90.0),
            pos2(self.size.x - right - 2.0, self.size.y - 70.0),
        )
    }

    fn at(&self, text: &str, within: Rect) -> Option<Rect> {
        let found = self
            .texts
            .iter()
            .find(|(shown, rect)| shown.replace('\n', "") == text && within.contains(rect.min));
        found.map(|(_, rect)| *rect)
    }

    /// A long name takes up to three lines, painted one by one.
    fn node(&self, name: &str) -> Option<Rect> {
        let canvas = self.canvas();
        self.at(name, canvas).or_else(|| {
            (2..=3).find_map(|rows| {
                self.texts.windows(rows).find_map(|w| {
                    let whole: String = w.iter().map(|(text, _)| text.as_str()).collect();
                    let rect = w.iter().fold(w[0].1, |all, (_, rect)| all.union(*rect));
                    (whole == name && canvas.contains(w[0].1.min)).then_some(rect)
                })
            })
        })
    }

    /// From the main theorem or any other step in sight: names have a fixed width per character.
    fn zoom(&self) -> f32 {
        let canvas = self.canvas();
        let name = |text: &str| text.contains('_') && !text.contains(' ');
        let mut rows = self.texts.iter().filter(|(text, rect)| {
            name(text) && text.chars().count() > 9 && canvas.contains(rect.min)
        });
        rows.next().map_or(1.0, |(text, rect)| {
            // The last character does not fill its cell.
            (rect.width() + 1.0) / (text.chars().count() as f32 * 7.5)
        })
    }

    /// Text of the details panel, without its place.
    fn details(&self) -> Vec<&str> {
        let left = self.canvas().right();
        let right = self.texts.iter().filter(|(_, rect)| rect.left() > left);
        right.map(|(text, _)| text.as_str()).collect()
    }

    /// Right edge of the node, where its fold marker sits.
    fn click_marker(&mut self, name: &str, library: bool) {
        let rect = self.node(name).unwrap_or_else(|| panic!("no node {name}"));
        let width = if library { 142.0 } else { 190.0 };
        // The kind is written under the name: the marker is a little lower than the name.
        let down = if library { 0.0 } else { 8.0 };
        let zoom = self.zoom();
        self.click(pos2(
            rect.left() + width * zoom,
            rect.center().y + down * zoom,
        ));
    }

    fn click_text(&mut self, text: &str) {
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let rect = self.at(text, screen);
        let rect = rect.unwrap_or_else(|| panic!("{text} is not on screen"));
        self.click(rect.center());
    }

    fn open_copy_menu(&mut self) {
        // The button says for a moment that the last copy is done.
        while self.shows(t(Key::Copied)) {
            self.rest();
        }
        self.click_text(t(Key::CopySheet));
    }

    /// Every section of the selected declaration.
    fn copy_all(&mut self, full: bool) -> String {
        self.open_copy_menu();
        self.click_text(t(Key::CopyTickAll));
        self.click_last(t(if full { Key::CopyFull } else { Key::CopyShort }));
        self.click_text(t(Key::CopyNow));
        self.copied.pop().expect("a copy")
    }

    /// A menu is painted after the panel under it.
    fn click_last(&mut self, text: &str) {
        let mut found = self.texts.iter().rev().filter(|(shown, _)| shown == text);
        let rect = found
            .next()
            .unwrap_or_else(|| panic!("{text} is not on screen"))
            .1;
        self.click(rect.center());
    }

    /// Full name on top of the details panel: what is selected.
    fn selected(&self, full_name: &str) -> bool {
        self.texts
            .iter()
            .any(|(shown, rect)| shown == full_name && rect.left() > self.canvas().right())
    }
}

const LARGE: Vec2 = vec2(1920.0, 1080.0);
/// Lists read in the background.
const LISTS: [Key; 4] = [
    Key::WayBackbone,
    Key::WayPivotal,
    Key::WayDefinitions,
    Key::WayTwins,
];
const ROOT: &str = "infinite_primes_three_mod_four";

#[test]
fn unfold_select_go_back_and_fold() {
    let dir = Folder::new("unfold");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    assert!(ui.selected("Primes.infinite_primes_three_mod_four"));
    assert!(ui.node(ROOT).is_some());
    assert!(
        ui.node("setOf_infinite").is_none(),
        "opens on the root alone"
    );
    assert!(ui.shows(t(Key::CanvasStart)));

    ui.click_marker(ROOT, false);
    for name in ["exists_new_prime_factor", "setOf_infinite", "IsThreeMod"] {
        assert!(ui.node(name).is_some(), "{name}");
    }
    assert!(ui.node("euclidNumber_mod_four").is_none());
    assert!(!ui.shows(t(Key::CanvasStart)));

    ui.click_marker("exists_new_prime_factor", false);
    assert!(ui.node("euclidNumber_mod_four").is_some());
    let unfolded = "Primes.exists_new_prime_factor";
    assert!(ui.selected(unfolded), "unfolding explains the step");

    let at = ui.node("euclidNumber_mod_four").unwrap().center();
    ui.click(at);
    assert!(ui.selected("Primes.euclidNumber_mod_four"));

    ui.key(KeyCode::ArrowLeft, Modifiers::ALT);
    assert!(ui.selected(unfolded));
    ui.key(KeyCode::ArrowLeft, Modifiers::ALT);
    assert!(ui.selected("Primes.infinite_primes_three_mod_four"));
    ui.key(KeyCode::ArrowRight, Modifiers::ALT);
    ui.key(KeyCode::ArrowRight, Modifiers::ALT);
    assert!(ui.selected("Primes.euclidNumber_mod_four"));
    ui.press(pos2(960.0, 1000.0), PointerButton::Extra1);
    ui.rest();
    assert!(ui.selected(unfolded));
    ui.press(pos2(960.0, 1000.0), PointerButton::Extra2);
    ui.rest();
    assert!(ui.selected("Primes.euclidNumber_mod_four"));

    ui.click_marker("exists_new_prime_factor", false);
    assert!(ui.node("euclidNumber_mod_four").is_none(), "folded");
    assert!(ui.node("setOf_infinite").is_some(), "the rest stays");
}

#[test]
fn the_whole_proof_unfolds_and_folds_back() {
    let dir = Folder::new("whole");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    let count = |ui: &Driver| {
        let mut texts = ui.texts.iter().map(|(text, _)| text);
        let text = texts.find(|text| text.starts_with("Unfold all (")).unwrap();
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        digits.parse::<usize>().unwrap()
    };
    let levels = count(&ui);
    assert!(levels > 1);
    ui.click_text(&format!("Unfold all ({levels})"));
    let columns = ["exists_new_prime_factor", "euclidNumber_mod_four"].map(|n| ui.node(n).unwrap());
    assert!(columns[0].left() < columns[1].left());
    assert!(ui.selected("Primes.infinite_primes_three_mod_four"));
    assert_eq!(count(&ui), levels, "the same whatever is unfolded");
    ui.click_text(t(Key::BarFoldAll));
    assert!(ui.node("exists_new_prime_factor").is_none());
}

/// Seen from afar, a step picked in a list comes back in view, close enough to read.
#[test]
fn a_step_is_readable_after_the_whole_proof() {
    let dir = Folder::new("afar");
    let file = dir.write("medium.db", &fixture::large(600, 4000));
    for size in [LARGE, vec2(1360.0, 860.0), vec2(1000.0, 700.0)] {
        let mut ui = Driver::new("en", Some(&file), false, size);
        let texts = ui.texts.iter().map(|(text, _)| text.clone());
        let mut buttons = texts.filter(|t| t.starts_with("Unfold all ("));
        let button = buttons.next().unwrap();
        drop(buttons);
        ui.click_text(&button);
        let names = |ui: &Driver| {
            let free = ui.canvas().shrink2(vec2(0.0, 40.0));
            let kinds = ui.texts.iter();
            let kinds = kinds.filter(|(text, _)| text.starts_with(t(Key::KindTheorem)));
            kinds.filter(|(_, rect)| free.contains(rect.min)).count()
        };
        assert_eq!(names(&ui), 0, "{size}: too far to read");
        ui.search("4");
        ui.key(KeyCode::Enter, Modifiers::NONE);
        assert!(names(&ui) > 0, "{size}: readable");
    }
}

/// Right part of the canvas, between the band and the strip. As in `Canvas::map_width`.
fn map_of(ui: &Driver) -> Rect {
    let canvas = ui.canvas();
    let width = ((canvas.width() + 4.0) * 0.16).clamp(76.0, 150.0);
    canvas.with_min_x(canvas.right() - width).shrink(4.0)
}

/// Full name of the selected step, under its title in the details.
fn chosen(ui: &Driver) -> String {
    let details = ui.details();
    let name = details.iter().find(|text| text.starts_with("Load.Part"));
    name.expect("a name").replace('\n', "")
}

/// First place of the map whose tooltip holds this text.
fn on_map(ui: &mut Driver, text: &str) -> Option<Pos2> {
    let map = map_of(ui);
    // The first tooltip takes its time, the next ones follow the pointer.
    ui.hover(map.right_bottom());
    let steps = |from: f32, to: f32| {
        let count = ((to - from) / 6.0) as usize;
        (0..count).map(move |i| from + 6.0 * i as f32)
    };
    for y in steps(map.top(), map.bottom()) {
        for x in steps(map.left(), map.right()) {
            ui.frame(vec![Event::PointerMoved(pos2(x, y))]);
            ui.frame(Vec::new());
            if ui.shows(text) {
                return Some(pos2(x, y));
            }
        }
    }
    None
}

#[test]
fn the_map_leads_to_a_place_and_to_a_landmark() {
    let dir = Folder::new("map");
    let file = dir.write("medium.db", &fixture::large(200, 1200));
    for (lang, dark) in [("en", false), ("fr", true)] {
        let mut ui = Driver::new(lang, Some(&file), dark, LARGE);
        let map = map_of(&ui);
        ui.hover(map.center());
        assert!(!ui.shows(t(Key::MapHint)), "a single step needs no map");
        let unfold = t(Key::BarUnfoldAll);
        let start = unfold.split('{').next().unwrap();
        let mut texts = ui.texts.iter().map(|(text, _)| text);
        let button = texts.find(|text| text.starts_with(start)).unwrap().clone();
        ui.click_text(&button);
        let before = chosen(&ui);

        // The wheel works over the map too. Close, a small move of the pointer changes all.
        let small = ui.placed.len();
        ui.frame(vec![Event::PointerMoved(map.center())]);
        for _ in 0..14 {
            ui.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, 5.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            }]);
        }
        ui.rest();
        assert!(ui.placed.len() > small, "names show");

        // A drag moves the view and selects nothing.
        let seen = |ui: &Driver| {
            let canvas = ui.canvas();
            let texts = ui.texts.iter();
            let texts = texts.filter(|(_, rect)| canvas.contains(rect.center()));
            texts.map(|(text, _)| text.clone()).collect::<Vec<_>>()
        };
        let from = map.center_bottom();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        ui.frame(vec![Event::PointerMoved(from)]);
        ui.frame(vec![button(from, true)]);
        for k in 1..=10 {
            let at = from.lerp(map.center_top(), k as f32 / 10.0);
            ui.frame(vec![Event::PointerMoved(at)]);
        }
        ui.frame(vec![button(map.center_top(), false)]);
        ui.rest();
        assert_eq!(chosen(&ui), before, "a drag selects nothing");
        let top = seen(&ui);
        ui.click(map.center_bottom() - vec2(0.0, 2.0));
        assert_eq!(
            chosen(&ui),
            before,
            "a click beside the marks selects nothing"
        );
        assert!(!seen(&ui).is_empty(), "a click shows a step");
        assert_ne!(seen(&ui), top, "a click moves the view");

        // From far away again.
        ui.wheel(ui.canvas().center() - vec2(150.0, 0.0), 20);
        // Away from any tooltip.
        ui.hover(pos2(2.0, 2.0));
        assert!(seen(&ui).is_empty(), "too far to read");

        // A landmark says how many steps use it. A click opens it, close enough to read.
        let words = t(Key::RowUsedBy).split("{n} ").last().unwrap();
        let at = on_map(&mut ui, words).expect("a landmark");
        ui.click(at);
        let name = chosen(&ui);
        assert_ne!(name, before);
        assert!(ui.zoom() > 0.7, "{lang}: {}", ui.zoom());
        assert!(!seen(&ui).is_empty(), "{lang}: readable");
    }
}

/// The step brought into view is never under the map.
#[test]
fn the_map_hides_no_chosen_step() {
    let dir = Folder::new("beside");
    let file = dir.write("medium.db", &fixture::large(200, 1200));
    for size in [LARGE, vec2(1360.0, 860.0), vec2(1100.0, 700.0)] {
        let mut ui = Driver::new("en", Some(&file), false, size);
        let texts = ui.texts.iter().map(|(text, _)| text.clone());
        let button = texts
            .into_iter()
            .find(|t| t.starts_with("Unfold all ("))
            .unwrap();
        ui.click_text(&button);
        for text in ["_4", "_77", "_131"] {
            ui.search(text);
            ui.key(KeyCode::Enter, Modifiers::NONE);
            let full = chosen(&ui);
            let name = ["Load.Part000.", "Load."]
                .iter()
                .find_map(|start| full.strip_prefix(start));
            let name = name.unwrap().to_owned();
            let rect = ui.node(&name);
            let rect = rect.unwrap_or_else(|| panic!("{size}: {name} is out of sight"));
            assert!(rect.right() < map_of(&ui).left(), "{size}: {name}");
        }
    }
}

/// `FOLDOUT_FILE=abc.db cargo test --release --test ui -- --ignored --nocapture whole_file`.
#[test]
#[ignore = "needs a file"]
fn whole_file_stays_usable() {
    let file = PathBuf::from(std::env::var("FOLDOUT_FILE").unwrap());
    let start = std::time::Instant::now();
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    println!("open {:?}", start.elapsed());
    ui.tessellate = true;
    let texts = ui.texts.iter().map(|(text, _)| text.clone());
    let button = texts
        .into_iter()
        .find(|t| t.starts_with("Unfold all ("))
        .unwrap();
    let start = std::time::Instant::now();
    ui.click_text(&button);
    println!("{button} {:?}", start.elapsed());
    let at = ui.canvas().center();
    for step in 0..9 {
        let start = std::time::Instant::now();
        for _ in 0..5 {
            ui.frame(vec![Event::PointerMoved(at)]);
        }
        println!("zoom {step}: {:?} a frame", start.elapsed() / 5);
        ui.wheel(at, 2);
    }
    // Full name of a step used by many others: its links cross the whole graph.
    if let Ok(step) = std::env::var("FOLDOUT_STEP") {
        ui.select(&step);
        let start = std::time::Instant::now();
        for _ in 0..5 {
            ui.frame(vec![Event::PointerMoved(at)]);
        }
        let spent = start.elapsed() / 5;
        println!("{step}: {spent:?} a frame");
        assert!(spent.as_millis() < 100, "{spent:?}");
    }
}

#[test]
fn library_opens_on_click() {
    let dir = Folder::new("library");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.click_marker(ROOT, false);
    assert!(ui.node("Finset.mem_range").is_none());
    ui.click_marker("Library: 12", true);
    assert!(ui.node("Finset.mem_range").is_some());
}

#[test]
fn search_reveals_a_hidden_step() {
    let dir = Folder::new("search");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.key(KeyCode::F, Modifiers::COMMAND);
    ui.frame(vec![Event::Text("mul_mod".into())]);
    ui.rest();
    assert!(ui.shows("mul_mod_four_eq_one"));
    ui.key(KeyCode::Escape, Modifiers::NONE);
    assert!(!ui.shows("mul_mod_four_eq_one"), "Escape closes");

    ui.key(KeyCode::F, Modifiers::COMMAND);
    ui.frame(vec![Event::Text("mul_mod_four".into())]);
    ui.rest();
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("Primes.mul_mod_four_eq_one"));
    assert!(ui.node("mul_mod_four_eq_one").is_some(), "on the canvas");
}

#[test]
fn copy_gives_the_statement() {
    let dir = Folder::new("copy");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.click_text(t(Key::Copy));
    assert_eq!(ui.copied.len(), 1);
    assert!(ui.copied[0].contains("∃ p, n < p"), "{:?}", ui.copied);
}

#[test]
fn an_object_is_exported_from_its_definition() {
    let dir = Folder::new("export");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    assert!(
        !ui.shows(t(Key::ObjectExport)),
        "a theorem is not an object"
    );
    ui.select("Primes.IsThreeMod");
    ui.click_text(t(Key::ObjectExport));
    let export = ui.app.take_export().expect("a text to save");
    assert_eq!(export.name, "foldout-IsThreeMod.md");
    assert!(export.text.starts_with("# `IsThreeMod`"));
    assert!(ui.app.take_export().is_none(), "saved once");
    assert!(ui.copied.is_empty(), "the clipboard stays as it is");

    // The smallest window: the buttons leave the kind on one row.
    for lang in ["en", "fr"] {
        drop(ui);
        ui = Driver::new(lang, Some(&file), false, vec2(820.0, 540.0));
        ui.select("Primes.IsThreeMod");
        let screen = Rect::from_min_size(Pos2::ZERO, ui.size);
        let kind = t(Key::KindDefinition);
        let canvas = ui.canvas().right();
        let kinds = ui.texts.iter().filter(|(text, _)| text == kind);
        let shown = kinds.map(|(_, rect)| *rect).find(|r| r.left() > canvas);
        let shown = shown.expect("the kind in the panel");
        assert!(shown.height() < 25.0, "{lang}: {shown:?}");
        for key in [Key::CopySheet, Key::ObjectExport] {
            let button = ui.at(t(key), screen).expect("a button");
            assert!(!button.intersects(shown), "{lang}: {key:?}");
        }
    }
}

/// Titles of the sections of a copy, from top to bottom.
fn titles(copy: &str) -> Vec<&str> {
    copy.lines().filter_map(|l| l.strip_prefix("## ")).collect()
}

fn names(keys: &[Key]) -> Vec<&'static str> {
    keys.iter().map(|key| t(*key)).collect()
}

#[test]
fn the_sheet_is_copied_with_the_chosen_sections() {
    let dir = Folder::new("sheet");
    let file = dir.write("small.db", &fixture::small());
    let other = dir.write("large.db", &fixture::large(60, 90));
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.select("Primes.exists_new_prime_factor");
    ui.open_copy_menu();
    assert!(ui.shows(t(Key::CopyShortHint)));
    assert!(ui.copied.is_empty(), "the menu alone copies nothing");
    ui.click_text(t(Key::CopyNow));
    assert!(!ui.shows(t(Key::CopyNow)), "the menu closes");
    assert!(ui.shows(t(Key::Copied)));
    let first = ui.copied.pop().unwrap();
    assert!(first.starts_with(
        "# `exists_new_prime_factor`\n\n`Primes.exists_new_prime_factor`\n\n- Theorem\n- Module `Primes.Main`, line 28\n- Seen in the proof: Primes of the form 4k + 3\n\n"
    ), "{first}");
    let usual = [
        Key::ReadingTitle,
        Key::TermsTitle,
        Key::StatementTitle,
        Key::ProofTitle,
        Key::SignsTitle,
    ];
    assert_eq!(titles(&first), names(&usual));
    assert!(first.contains(
        "Then there exists `p` such that:\n\n- `p ∉ s`\n- `IsThreeMod p`\n\n*Automatic reading"
    ));
    assert!(first.contains(t(Key::StatementReference)));
    assert!(
        !first.contains(&*dir.0.to_string_lossy()),
        "no path of the user"
    );

    // The last text painted is the one of the menu.
    ui.open_copy_menu();
    ui.click_last(t(Key::ReadingTitle));
    ui.click_last(t(Key::UsesTitle));
    ui.click_last(t(Key::CopyFull));
    let hint = i18n::tf(Key::CopyFullHint, &[("n", &60)]);
    assert!(ui.shows(&hint), "a tick keeps the menu open");
    ui.click_text(t(Key::CopyNow));
    let second = ui.copied.pop().unwrap();
    let chosen = [
        Key::TermsTitle,
        Key::StatementTitle,
        Key::ProofTitle,
        Key::SignsTitle,
        Key::UsesTitle,
    ];
    assert_eq!(titles(&second), names(&chosen));

    // The choice serves the next declaration, and the next file.
    ui.select("Primes.euclidNumber_pos");
    ui.open_copy_menu();
    ui.click_text(t(Key::CopyNow));
    let third = ui.copied.pop().unwrap();
    assert!(third.starts_with("# `euclidNumber_pos`"));
    assert!(!titles(&third).contains(&t(Key::ReadingTitle)));
    assert!(titles(&third).contains(&t(Key::UsesTitle)));
    ui.drop_file(&other);
    ui.open_copy_menu();
    ui.click_text(t(Key::CopyNow));
    let fourth = ui.copied.pop().unwrap();
    assert!(
        fourth.contains("- Seen in the proof: Load check"),
        "{fourth}"
    );
    assert!(!titles(&fourth).contains(&t(Key::ReadingTitle)));
    assert!(titles(&fourth).contains(&t(Key::UsesTitle)));
}

#[test]
fn the_menu_of_the_copy_closes_without_copying() {
    let dir = Folder::new("copymenu");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.open_copy_menu();
    assert!(ui.shows(t(Key::CopyNow)));
    ui.key(KeyCode::Escape, Modifiers::NONE);
    assert!(!ui.shows(t(Key::CopyNow)), "Escape");
    ui.open_copy_menu();
    ui.click(ui.canvas().center_bottom());
    assert!(!ui.shows(t(Key::CopyNow)), "a click elsewhere");
    ui.open_copy_menu();
    ui.open_copy_menu();
    assert!(!ui.shows(t(Key::CopyNow)), "a second click");
    assert!(ui.copied.is_empty());

    // Smallest window: the button that copies stays in sight.
    drop(ui);
    let small = vec2(820.0, 540.0);
    let mut ui = Driver::new("fr", Some(&file), false, small);
    ui.open_copy_menu();
    let screen = Rect::from_min_size(Pos2::ZERO, small);
    let button = ui.at(t(Key::CopyNow), screen).unwrap();
    assert!(screen.contains_rect(button), "{button:?}");
}

/// The menu belongs to the declaration on screen and to its button.
#[test]
fn the_menu_of_the_copy_leaves_with_its_button() {
    let dir = Folder::new("copyleaves");
    let mut f = fixture::small();
    f.meta(&[("about", "Primes never end.")]);
    let file = dir.write("small.db", &f);
    // Headers with the same number of lines, then not.
    for (from, to) in [
        ("Primes.euclidNumber_pos", "Primes.euclidNumber_mod_four"),
        ("Nat.Prime.two_le", "Primes.IsThreeMod"),
    ] {
        let mut ui = Driver::new("fr", Some(&file), false, LARGE);
        ui.select(from);
        ui.select(to);
        ui.open_copy_menu();
        ui.key(KeyCode::ArrowLeft, Modifiers::ALT);
        assert!(ui.selected(from));
        assert!(!ui.shows(t(Key::CopyNow)), "{from} {to}");
    }
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 600.0));
    ui.open_copy_menu();
    ui.wheel(pos2(1354.0, 400.0), 4);
    assert!(!ui.shows(t(Key::CopySheet)));
    assert!(!ui.shows(t(Key::CopyNow)), "alone on screen");
}

/// The menu offers what this declaration has.
#[test]
fn the_menu_of_the_copy_offers_the_sections_of_the_declaration() {
    let dir = Folder::new("copyword");
    let small = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&small), false, LARGE);
    let button = ui.at(t(Key::CopySheet), Rect::from_min_size(Pos2::ZERO, LARGE));
    ui.hover(button.unwrap().center());
    assert!(ui.shows(t(Key::CopySheetHint)));
    ui.open_copy_menu();
    assert!(ui.shows(t(Key::CopyNow)) && ui.shows(t(Key::SourceTitle)));
    for absent in [Key::TwinTitle, Key::BodyTitle] {
        assert!(!ui.shows(t(absent)), "{absent:?}");
    }
}

/// Long lists are cut in the short copy, the one of the library too, and say it.
/// Two declarations with the same name go with their modules.
#[test]
fn lists_of_a_copy_are_counted_and_told_apart() {
    let dir = Folder::new("copylists");
    let mut f = fixture::Fixture::new("copylists");
    let mut add = |name: &str, module: &str, external: bool| {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "def",
            root: name == "P.main",
            module: module.into(),
            external,
            ..fixture::Decl::default()
        });
        name.to_owned()
    };
    add("P.main", "P.Main", false);
    let mut used = vec![
        format!("*{}", add("_private.P.A.0.P.size", "P.A", false)),
        format!("*{}", add("_private.P.B.0.P.size", "P.B", false)),
    ];
    used.extend((0..13).map(|i| add(&format!("P.step{i:02}"), "P.Main", false)));
    used.extend((0..14).map(|i| add(&format!("Lib.item{i:02}"), "Lib", true)));
    let used: Vec<&str> = used.iter().map(String::as_str).collect();
    f.link("P.main", &used);
    let mut ui = Driver::new("en", Some(&dir.write("lists.db", &f)), false, LARGE);

    let rows = |copy: &str, start: &str| copy.matches(&format!("\n- `{start}")).count();
    let short = ui.copy_all(false);
    assert_eq!((rows(&short, "P."), rows(&short, "Lib.")), (12, 12));
    assert!(short.contains("\n15 steps\n") && short.contains("\nLean library: 14 items\n"));
    assert!(short.contains("\nShortened list: 3 more.\n"));
    assert!(short.contains("\nShortened list: 2 more.\n"));
    let full = ui.copy_all(true);
    assert_eq!((rows(&full, "P."), rows(&full, "Lib.")), (15, 14));
    assert!(!full.contains("Shortened"));
    for module in ["P.A", "P.B"] {
        let term = format!("### `P.size`\n\nDefinition · Module `{module}`\n");
        assert_eq!(full.matches(&term).count(), 1, "{full}");
        let row = format!("- `P.size` · Definition · Module `{module}` · in the statement\n");
        assert_eq!(full.matches(&row).count(), 1, "{full}");
    }
}

/// "Copied" is shorter than the label of the button: the text beside it must not take its room.
#[test]
fn nothing_moves_after_a_copy() {
    let dir = Folder::new("copymoves");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, vec2(820.0, 540.0));
    let places = |ui: &Driver| -> Vec<(String, Rect)> {
        let left = ui.canvas().right();
        let panel = ui.texts.iter();
        let buttons = names(&[Key::Copied, Key::CopySheet]);
        let panel = panel.filter(|(text, rect)| {
            rect.left() > left && rect.top() > 45.0 && !buttons.contains(&text.as_str())
        });
        panel.cloned().collect()
    };
    let before = places(&ui);
    ui.open_copy_menu();
    ui.click_text(t(Key::CopyNow));
    assert!(ui.shows(t(Key::Copied)));
    assert_eq!(places(&ui), before);
}

/// A copy travels alone: what makes a proof doubtful goes with it, whatever is chosen.
#[test]
fn a_copy_without_sections_keeps_the_name_and_the_warnings() {
    let dir = Folder::new("barecopy");
    let mut f = fixture::small();
    f.get("Primes.infinite_primes_three_mod_four").axioms =
        Some("[\"sorryAx\",\"my_axiom\"]".into());
    let file = dir.write("small.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.open_copy_menu();
    ui.click_text(t(Key::CopyTickNone));
    ui.click_text(t(Key::CopyNow));
    let copy = ui.copied.pop().unwrap();
    assert!(titles(&copy).is_empty(), "{copy}");
    assert!(copy.contains("`Primes.infinite_primes_three_mod_four`"));
    assert!(copy.contains(&format!("**{}**", t(Key::AxiomsSorry))));
    assert!(copy.contains("accept it without proof: `my_axiom`.**"));

    // The reading alone: no text points to a statement that is not there.
    ui.open_copy_menu();
    ui.click_last(t(Key::ReadingTitle));
    ui.click_text(t(Key::CopyNow));
    let copy = ui.copied.pop().unwrap();
    assert_eq!(titles(&copy), names(&[Key::ReadingTitle]));
    assert!(copy.contains(t(Key::ReadingAuto)));
    assert!(!copy.contains(t(Key::StatementReference)));

    ui.open_copy_menu();
    ui.click_text(t(Key::CopyTickAll));
    ui.click_text(t(Key::CopyNow));
    let copy = ui.copied.pop().unwrap();
    assert!(titles(&copy).len() > 5, "{copy}");
    assert!(copy.contains(t(Key::StatementReference)));
}

/// Everything that the panel tells is in the full copy, sections in the same order.
#[test]
fn the_full_copy_tells_what_the_panel_tells() {
    let dir = Folder::new("samecopy");
    let mut told = fixture::small();
    told.meta(&[("about", "Primes * never_end.\nTruly.")]);
    let told = dir.write("told.db", &told);
    let odd = dir.write("odd.db", &fixture::odd());
    let texts = |ui: &Driver| -> Vec<String> {
        let left = ui.canvas().right();
        let panel = ui.texts.iter();
        // Under the top bar.
        let panel = panel.filter(|(_, rect)| rect.left() > left && rect.top() > 45.0);
        panel.map(|(text, _)| text.clone()).collect()
    };
    // Marks of the Markdown, and spaces: the copy cuts its lines elsewhere.
    let plain = |text: &str| -> String {
        let marks = ['`', '\\', '*', '>', '#'];
        let kept = text.chars().filter(|c| !c.is_whitespace());
        kept.filter(|c| !marks.contains(c)).collect()
    };
    let start = |key: Key| t(key).split(['{', '(']).next().unwrap();
    let mut compared = 0;
    for (lang, file, others) in [
        (
            "en",
            &told,
            &[
                "Primes.IsThreeMod",
                "Primes.Factorisation",
                "Primes.Factorisation.mk",
                "Primes.exists_prime_factor",
                "Nat.Prime",
            ][..],
        ),
        ("fr", &told, &["Primes.exists_new_prime_factor"]),
        ("fr", &odd, &["Odd.unpaired", "Odd.unreachable"]),
    ] {
        // High enough for a whole sheet.
        let mut ui = Driver::new(lang, Some(file), false, vec2(1920.0, 7000.0));
        ui.open_copy_menu();
        ui.click_text(t(Key::CopyTickAll));
        ui.click_last(t(Key::CopyFull));
        ui.key(KeyCode::Escape, Modifiers::NONE);
        for name in std::iter::once(None).chain(others.iter().map(Some)) {
            if let Some(name) = name {
                ui.select(name);
            }
            ui.open_copy_menu();
            ui.click_text(t(Key::CopyNow));
            let copy = ui.copied.pop().unwrap();
            if ui.shows(t(Key::SourceTitle)) {
                ui.click_text(t(Key::SourceTitle));
            }
            let panel = texts(&ui);
            // The panel has tooltips instead.
            let mut known = titles(&copy);
            known.retain(|title| *title != t(Key::SignsTitle));
            let order = panel.iter().map(String::as_str);
            let order: Vec<&str> = order.filter(|text| known.contains(text)).collect();
            assert_eq!(order, known, "{lang} {name:?}");
            let whole = plain(&copy);
            for text in &panel {
                let button = [Key::Copy, Key::Copied, Key::CopySheet, Key::ShowLess]
                    .iter()
                    .any(|key| text == t(*key))
                    || text.starts_with(start(Key::ShowAll));
                // A name cut to the width of its row, a bullet.
                if button || text.contains('…') || text.chars().count() < 2 {
                    continue;
                }
                assert!(whole.contains(&plain(text)), "{lang} {text:?}\n{copy}");
                compared += 1;
            }
        }
    }
    assert!(compared > 200, "{compared}");
}

/// The title of the text of the file, then all of it.
#[test]
fn the_text_of_the_file_opens_on_demand() {
    let dir = Folder::new("file-text");
    let mut small = fixture::small();
    let name = "Primes.exists_prime_factor";
    let module = small.get(name).module.clone();
    let rest = "Longer. ".repeat(60);
    let doc = format!("# The idea\n\nWhy it works.\n\n## The plan\n\n{rest}");
    small.files = vec![(module, doc)];
    let file = dir.write("small.db", &small);
    for lang in ["en", "fr"] {
        let mut ui = Driver::new(lang, Some(&file), false, vec2(1600.0, 3000.0));
        ui.select(name);
        assert!(ui.shows(t(Key::FileTitle)) && ui.shows(t(Key::FileNote)));
        assert!(ui.shows("The idea"));
        assert!(!ui.shows("Why it works.") && !ui.shows("The plan"));
        // 2 titles of 3 words with their mark, 3 words, 60 words.
        let more = i18n::tn(Key::FileMore, 69);
        ui.click_text(&more);
        assert!(ui.shows("Why it works.") && ui.shows("The plan"));
        ui.click_text(t(Key::ShowLess));
        assert!(!ui.shows("The plan") && ui.shows(&more));
    }
}

#[test]
fn the_language_switch_changes_interface_and_reading() {
    let dir = Folder::new("language");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    assert!(ui.shows("such that"));
    ui.click_text("English");
    ui.click_text("Français");
    assert_eq!(i18n::current().code(), "fr");
    assert!(ui.shows("tel que"));
    assert!(ui.shows("Étapes clés"));
    assert!(!ui.shows("such that"));
    assert!(!ui.shows("Key steps"));
}

/// A real click on the list, then a second start that finds the choice.
#[test]
fn the_picked_language_is_there_at_the_next_start() {
    let dir = Folder::new("kept");
    let file = dir.0.join("sub").join("viewer.json");
    let settings = || Settings::at(Some(file.clone()));
    let mut ui = Driver::with("en", settings(), Options::default(), LARGE);
    assert_eq!(settings().lang(), None);
    ui.click_text("English");
    ui.click_text("Français");
    drop(ui);
    let next = choose_lang(None, settings().lang(), &["en-US".to_owned()]);
    assert_eq!(next.code(), "fr");
}

/// Two levels deep. In a small window there is room for two columns only:
/// the main theorem leaves the view, and the band keeps a way back to it.
#[test]
fn unfolding_keeps_whole_nodes_in_view() {
    let dir = Folder::new("view");
    let file = dir.write("small.db", &fixture::small());
    let parent = "exists_new_prime_factor";
    for (size, with_root) in [
        (LARGE, true),
        (vec2(1360.0, 860.0), true),
        (vec2(1000.0, 700.0), false),
    ] {
        let mut ui = Driver::new("en", Some(&file), false, size);
        ui.click_marker(ROOT, false);
        ui.click_marker(parent, false);
        let canvas = ui.canvas();
        let children = ["euclidNumber_mod_four", "exists_factor_three_mod_four"];
        let mut whole = vec![parent, children[0], children[1]];
        if with_root {
            whole.push(ROOT);
        } else {
            assert!(ui.node(ROOT).is_none(), "{size}: cut or whole, never half");
            let band = canvas.with_min_y(44.0).with_max_y(124.0);
            let back = ui
                .texts
                .iter()
                .any(|(text, rect)| band.contains(rect.center()) && text.starts_with("infin"));
            assert!(back, "{size}: no way back");
        }
        // The fixed distance between two columns tells the zoom.
        let left = |name: &str| ui.node(name).map(|rect| rect.left());
        let zoom = (left(children[0]).unwrap() - left(parent).unwrap()) / 270.0;
        assert!((0.7..=1.01).contains(&zoom), "{size}: zoom {zoom}");
        for name in whole {
            let rect = ui.node(name).unwrap_or_else(|| panic!("{size}: {name}"));
            // Box around the text, then the fold marker over its right edge.
            let box_left = rect.left() - 30.0 * zoom;
            let box_right = rect.left() + (190.0 + 9.0) * zoom;
            assert!(box_left > canvas.left(), "{size}: {name} {box_left}");
            assert!(box_right < canvas.right(), "{size}: {name} {box_right}");
        }
    }
}

/// Deep in a proof the main theorem is out of sight: a button leads back to it.
#[test]
fn the_way_back_stays_on_screen() {
    let dir = Folder::new("trail");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, vec2(1360.0, 860.0));
    ui.key(KeyCode::F, Modifiers::COMMAND);
    ui.frame(vec![Event::Text("mul_mod_four".into())]);
    ui.rest();
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("Primes.mul_mod_four_eq_one"));
    assert!(ui.node(ROOT).is_none());
    let band = ui.canvas().with_min_y(44.0).with_max_y(124.0);
    let first = ui
        .texts
        .iter()
        .filter(|(text, rect)| band.contains(rect.center()) && text.starts_with("infin"))
        .map(|(_, rect)| rect.center())
        .next();
    ui.click(first.expect("the main theorem in the band"));
    assert!(ui.selected("Primes.infinite_primes_three_mod_four"));
    assert!(ui.node(ROOT).is_some());
}

/// Steps of the proof first. The library waits behind one line with its count.
#[test]
fn the_details_separate_steps_and_library() {
    let dir = Folder::new("links");
    let file = dir.write("small.db", &fixture::small());
    let tall = vec2(1920.0, 2600.0);
    let mut ui = Driver::new("en", Some(&file), false, tall);
    let uses = ui
        .details()
        .iter()
        .position(|text| *text == "Uses")
        .unwrap();
    assert_eq!(ui.details()[uses + 1], "6 steps");
    assert!(!ui.details().contains(&"Finset.mem_range"));
    assert!(!ui.details().contains(&"Used by"), "nothing uses a root");

    ui.click_text("Lean library: 12 items");
    let list = ui.details();
    let place = |name: &str| list.iter().position(|text| *text == name);
    let first = place("Finset.mem_range").expect("open");
    assert!(place("setOf_infinite").unwrap() < first, "steps first");
    ui.click_text("Lean library: 12 items");
    assert!(!ui.details().contains(&"Finset.mem_range"), "folded again");
}

/// The file says nothing about what the library uses: no list, one sentence.
#[test]
fn a_library_declaration_says_where_foldout_stops() {
    let dir = Folder::new("stop");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, vec2(1920.0, 2600.0));
    ui.key(KeyCode::F, Modifiers::COMMAND);
    ui.frame(vec![Event::Text("Finset.mem_range".into())]);
    ui.rest();
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("Finset.mem_range"));
    assert!(ui.shows(t(Key::DetailsLibraryStop)));
    assert!(!ui.details().contains(&"Uses"));
    assert!(ui.details().contains(&"Used by"));
}

#[test]
fn an_empty_list_explains_itself() {
    let dir = Folder::new("empty");
    let mut f = fixture::small();
    // The only twin left is a name made by the compiler.
    f.get("Primes.exists_prime_factor").twin = Some("Nat.rec._proof_3".into());
    let file = dir.write("small.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.click_text(t(Key::WayTwins));
    assert!(ui.shows(t(Key::WayTwinsEmpty)));
    assert!(!ui.shows("exists_prime_factor"));
}

/// Ten levels deep in the default window, with names of the abc proof.
/// The last component of every name is whole, and no two entries read the same.
#[test]
fn deep_entries_of_the_outline_stay_readable() {
    let dir = Folder::new("deep");
    let mut f = fixture::Fixture::new("deep");
    let line = [
        "Theory.ABC.abc",
        "Theory.ABC.abc.variants.lt_constant_mul",
        "Theory.ABC.finite_obstruction",
        "Theory.ABC.Cost.no_transport",
        "Theory.ABC.Cost.prices",
        "Theory.ABC.HeightPrice.exists_price",
        "Theory.ExtendedRiemannHypothesis.Price.Height.heightObstruction",
        "Theory.ExtendedRiemannHypothesis.Price.Height.noCrossing",
        "Theory.Transcendence.Tensor.Diagonal.PatchImpliesCompression.assemblyStep",
        "Theory.Transcendence.Tensor.Diagonal.PatchImpliesCompression.stepFlavor",
        "Theory.Transcendence.Tensor.Diagonal.Grammar.Params.Plan.compress",
    ];
    let beside = [
        "Theory.Transcendence.Tensor.Diagonal.Host.assemblyStep",
        "Theory.Transcendence.Tensor.Diagonal.Recut.assemblyStep",
        "Theory.Transcendence.Tensor.Diagonal.CrossingImpliesPatch.assemblyStep",
        "Theory.Transcendence.Schanuel.Cube.of_estimates",
    ];
    for name in line.iter().chain(&beside) {
        f.add(fixture::Decl {
            name: (*name).into(),
            kind: "theorem",
            root: *name == line[0],
            ..fixture::Decl::default()
        });
    }
    for pair in line.windows(2) {
        f.link(pair[0], &[pair[1]]);
    }
    f.link(line[7], &beside);
    let file = dir.write("deep.db", &f);

    let size = vec2(1360.0, 860.0);
    let mut ui = Driver::new("fr", Some(&file), false, size);
    let left = ui.canvas().left();
    // Entries of the outline: monospace, under its help text.
    let entries = |ui: &Driver| -> Vec<(String, Rect)> {
        let texts = ui.texts.iter();
        let help = texts
            .clone()
            .find(|(text, _)| text == t(Key::WayOutlineHelp));
        let top = help.expect("help").1.bottom();
        texts
            .filter(|(text, rect)| {
                let count = text.chars().all(|c| c.is_ascii_digit());
                !count && rect.top() > top && rect.right() < left
            })
            .cloned()
            .collect()
    };
    for depth in 1..line.len() - 1 {
        let list = entries(&ui);
        let (_, rect) = &list[depth];
        // The arrow, before the mark of the kind.
        ui.click(pos2(rect.left() - 29.0, rect.center().y));
    }
    let list = entries(&ui);
    assert_eq!(list.len(), line.len() + beside.len(), "{list:?}");
    let names: Vec<&str> = list.iter().map(|(text, _)| text.as_str()).collect();
    for name in line.iter().chain(&beside) {
        let last = name.rsplit('.').next().unwrap();
        assert!(
            names.iter().any(|shown| shown.ends_with(last)),
            "{last}: {names:?}"
        );
    }
    let distinct: std::collections::BTreeSet<&&str> = names.iter().collect();
    assert_eq!(distinct.len(), names.len(), "{names:?}");
    for pair in list[..line.len()].windows(2) {
        assert!(pair[0].1.left() < pair[1].1.left(), "{pair:?}");
    }
}

/// A row holds the last component of a long name, and enough of the one above to tell the rows
/// apart. The second line never repeats the start of what the first one cuts.
#[test]
fn a_list_tells_names_with_the_same_end_apart() {
    let dir = Folder::new("ends");
    let mut f = fixture::Fixture::new("ends");
    let far = "Theory.Transcendence.Tensor.Diagonal";
    let names = [
        "Theory.ABC.abc".to_owned(),
        format!("{far}.PatchImpliesCompression.assemblyStep"),
        format!("{far}.CrossingImpliesPatch.assemblyStep"),
        format!("{far}.Host.assemblyStep"),
        "Theory.ABC.last".to_owned(),
        "Theory.ABC.a_single_component_that_is_far_too_long".to_owned(),
    ];
    for (i, name) in names.iter().enumerate() {
        f.add(fixture::Decl {
            name: name.clone(),
            kind: "theorem",
            root: i == 0,
            ..fixture::Decl::default()
        });
    }
    for step in &names[1..4] {
        f.link(&names[0], &[step]);
        f.link(step, &[&names[4]]);
    }
    f.link(&names[0], &[&names[5]]);
    f.link(&names[5], &[&names[4]]);
    let file = dir.write("ends.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    ui.click_text(t(Key::WayPivotal));
    let left = ui.canvas().left();
    let list = ui.texts.iter().filter(|(_, rect)| rect.left() < left);
    let list: Vec<&str> = list.map(|(text, _)| text.as_str()).collect();
    // The name, then its second line.
    let rows: Vec<&[&str]> = list
        .windows(2)
        .filter(|pair| pair[1].starts_with("sert à"))
        .collect();
    assert_eq!(rows.len(), 4, "{list:?}");
    for near in ["PatchImpliesCompression", "CrossingImpliesPatch", "Host"] {
        let row = rows.iter().find(|row| {
            let whole = row[0].ends_with(&format!("{near}.assemblyStep"));
            let start = row[0].starts_with(&near[..3]) && row[0].ends_with("….assemblyStep");
            whole || start && (row[1].ends_with(near) || !row[1].ends_with('…'))
        });
        assert!(row.is_some(), "{near}: {rows:?}");
    }
    assert!(ui.cut.is_empty(), "{:?}", ui.cut);
}

/// Parts, order and minimum of the backbone, by hand.
#[test]
fn the_backbone_sorts_and_filters() {
    let dir = Folder::new("backbone");
    let mut small = fixture::small();
    // The only tree of the file.
    small.add(fixture::Decl {
        name: "Primes.plain_fact".into(),
        kind: "theorem",
        tree: Some(r#"{"v":1,"binders":[],"concl":{"t":"atom","s":"1 = 1"}}"#.into()),
        ..fixture::Decl::default()
    });
    let file = dir.write("small.db", &small);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    ui.click_text(t(Key::WayBackbone));
    assert!(ui.shows(t(Key::WayBackboneHelp)));
    let rows = |ui: &Driver| -> Vec<String> {
        let left = ui.canvas().left();
        let list = ui.texts.iter().filter(|(_, rect)| rect.left() < left);
        let names = list.filter(|(text, rect)| text.contains('_') && rect.top() > 300.0);
        names.map(|(text, _)| text.clone()).collect()
    };
    let all = rows(&ui);
    // Cut in the middle, like any long name.
    assert!(all[0].starts_with("infinite_prime"), "{all:?}");
    assert!(all.len() > 4, "{all:?}");
    // Nothing links two named statements here: the list says that this is no fault.
    ui.click_text(t(Key::PartLinks));
    assert!(ui.shows(t(Key::WayLinksEmpty)));
    assert!(rows(&ui).is_empty());
    ui.click_text(t(Key::PartBricks));
    let bricks = rows(&ui);
    // The main theorem rests on others.
    assert!(
        !bricks.is_empty() && !bricks.contains(&all[0]),
        "{bricks:?}"
    );
    assert!(ui.shows("sert à"));
    // The base of a proof is sorted by what rests on it.
    assert!(ui.shows(t(Key::OrderServes)));
    ui.click_text(t(Key::LeastNone));
    let least = i18n::tn(Key::LeastSome, 1000);
    ui.click_text(&least);
    assert!(ui.shows(t(Key::WayOutOfLimits)));
    // A smaller number would show nothing more in an empty part.
    ui.click_text(t(Key::PartLinks));
    ui.click_text(t(Key::LeastNone));
    ui.click_text(&least);
    assert!(ui.shows(t(Key::WayLinksEmpty)));
    // The other parts keep their own choice.
    ui.click_text(t(Key::PartAll));
    assert_eq!(rows(&ui), all);
    ui.click_text(t(Key::OrderOwn));
    ui.click_text(t(Key::OrderRests));
    assert!(ui.shows("repose sur"));
    assert!(ui.shows(t(Key::LeastNone)));
    // Less to read under each one. The number that is limited is in sight.
    ui.click_text(t(Key::OrderRests));
    ui.click_text(t(Key::OrderOwn));
    let most = i18n::tn(Key::MostSome, 10);
    ui.click_text(t(Key::MostNone));
    ui.click_text(&most);
    let light = rows(&ui);
    assert!(!light.is_empty(), "{light:?}");
    for heavy in [all[0].as_str(), "exists_new_prime_factor"] {
        assert!(all.iter().any(|name| name == heavy), "{heavy}");
        assert!(!light.iter().any(|name| name == heavy), "{heavy}");
    }
    assert!(ui.shows("repose sur"));
    ui.click_text(&most);
    ui.click_text(t(Key::MostNone));
    assert_eq!(rows(&ui), all);
    // A row opens its theorem.
    ui.click_text("exists_new_prime_factor");
    assert!(ui.selected("exists_new_prime_factor"));
    assert!(ui.cut.is_empty(), "{:?}", ui.cut);
}

/// The box is there only when it is of use.
#[test]
fn the_backbone_can_hide_the_lemmas() {
    let dir = Folder::new("lemmas");
    let mut small = fixture::small();
    let plain = dir.write("plain.db", &small);
    let mut ui = Driver::new("fr", Some(&plain), false, LARGE);
    ui.click_text(t(Key::WayBackbone));
    assert!(ui.shows("exists_new_prime_factor"));
    assert!(!ui.shows(t(Key::NoLemma)));
    // One window at a time: they share the language.
    drop(ui);
    small.get("Primes.exists_new_prime_factor").source =
        Some("lemma exists_new_prime_factor : A := by\n  omega".into());
    let file = dir.write("lemmas.db", &small);
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.click_text(t(Key::WayBackbone));
    let in_list = |ui: &Driver, name: &str| {
        let left = ui.canvas().left();
        let mut texts = ui.texts.iter();
        texts.any(|(text, rect)| rect.left() < left && text.contains(name))
    };
    assert!(in_list(&ui, "exists_new_prime_factor"));
    assert!(in_list(&ui, t(Key::KindLemma)));
    ui.click_text(t(Key::NoLemma));
    assert!(!in_list(&ui, "exists_new_prime_factor"));
    assert!(in_list(&ui, "infinite_prime"));
    ui.click_text(t(Key::NoLemma));
    assert!(in_list(&ui, "exists_new_prime_factor"));
    assert!(ui.cut.is_empty(), "{:?}", ui.cut);
}

/// A file without the trees of the statements cannot tell what a theorem links.
#[test]
fn a_file_without_trees_does_not_deny_a_link() {
    let dir = Folder::new("no-trees");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    ui.click_text(t(Key::WayBackbone));
    ui.click_text(t(Key::PartLinks));
    assert!(ui.shows(t(Key::WayLinksUnknown)));
    assert!(!ui.shows(t(Key::WayLinksEmpty)));
}

/// The list of another file starts at its top.
#[test]
fn another_file_starts_at_the_top_of_its_list() {
    let dir = Folder::new("two-lists");
    let write = |prefix: &str| {
        let mut f = fixture::Fixture::new(prefix);
        for i in 0..200 {
            f.add(fixture::Decl {
                name: format!("{prefix}_{i:03}"),
                kind: "theorem",
                root: i == 0,
                ..fixture::Decl::default()
            });
        }
        dir.write(&format!("{prefix}.db"), &f)
    };
    let (first, second) = (write("first"), write("second"));
    let mut ui = Driver::new("en", Some(&first), false, vec2(1360.0, 860.0));
    ui.click_text(t(Key::WayBackbone));
    assert!(ui.shows("first_003"));
    ui.wheel(pos2(100.0, 600.0), 8);
    assert!(!ui.shows("first_003"));
    ui.drop_file(&second);
    if !ui.shows("second_003") {
        ui.click_text(t(Key::WayBackbone));
    }
    assert!(ui.shows("second_003"), "{:?}", ui.texts);
}

/// The keyboard reaches a name under the visible part of a long reading.
#[test]
fn the_keyboard_reaches_a_name_out_of_sight() {
    let dir = Folder::new("far-link");
    let mut f = fixture::Fixture::new("far-link");
    let far = "Une ligne de plus.\n\n".repeat(80) + "Enfin `Seed 3`.";
    for (name, kind, fr) in [("T.main", "theorem", Some(far)), ("T.Seed", "def", None)] {
        f.add(fixture::Decl {
            name: name.into(),
            kind,
            root: name == "T.main",
            fr,
            ..fixture::Decl::default()
        });
    }
    f.link("T.main", &["*T.Seed"]);
    let file = dir.write("far.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    assert!(!ui.shows("Enfin"));
    let reached = (0..60).any(|_| {
        ui.key(KeyCode::Tab, Modifiers::NONE);
        ui.shows("Enfin")
    });
    assert!(reached);
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("T.Seed"));
}

/// A name of the proof inside a reading opens its declaration, wherever the line breaks.
#[test]
fn a_name_in_a_reading_is_a_link() {
    let dir = Folder::new("reading-links");
    let mut f = fixture::Fixture::new("links");
    let long = "Une hypothèse assez longue pour que la ligne soit coupée au moins une fois, ";
    for (name, kind, fr) in [
        (
            "Theory.main",
            "theorem",
            format!("{long}puis `¬Crossing.Rule 3` et `Set.Finite`."),
        ),
        (
            "Theory.Crossing.Rule",
            "def",
            "`Crossing.Rule n` signifie : `Seed n`.".to_owned(),
        ),
        (
            "Theory.Seed",
            "def",
            "`Seed n` signifie : `0 < n`.".to_owned(),
        ),
        ("Set.Finite", "def", String::new()),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind,
            root: name == "Theory.main",
            external: name == "Set.Finite",
            fr: (!fr.is_empty()).then_some(fr),
            ..fixture::Decl::default()
        });
    }
    f.link(
        "Theory.main",
        &["*Theory.Crossing.Rule", "*Set.Finite", "Theory.Seed"],
    );
    f.link("Theory.Crossing.Rule", &["*Theory.Seed"]);
    let file = dir.write("links.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    // `name` where the text that starts with `start` holds it.
    let place = |ui: &Driver, start: &str, name: &str| -> Pos2 {
        let found = ui.placed.iter().find(|(text, _)| text.starts_with(start));
        let (text, marks) = found.unwrap_or_else(|| panic!("{start}"));
        let at = text[..text.find(name).unwrap()].chars().count();
        marks[at + name.chars().count() / 2]
    };
    let to = place(&ui, "Une hypothèse", "Crossing.Rule");
    ui.click(to);
    assert!(ui.selected("Theory.Crossing.Rule"));
    // Its own name leads nowhere.
    let own = place(&ui, "Crossing.Rule n", "Crossing.Rule");
    ui.click(own);
    assert!(ui.selected("Theory.Crossing.Rule"));
    let to = place(&ui, "Crossing.Rule n", "Seed");
    ui.click(to);
    assert!(ui.selected("Theory.Seed"));
    for _ in 0..2 {
        ui.key(KeyCode::ArrowLeft, Modifiers::ALT);
    }
    let to = place(&ui, "Une hypothèse", "Set.Finite");
    ui.hover(to);
    assert!(ui.shows(t(Key::KindDefinition)));
    ui.click(to);
    assert!(ui.selected("Set.Finite"));
}

/// `μHE[2]` or `hu` says nothing to a reader who does not know Lean.
#[test]
fn signs_and_names_of_conditions_have_a_tooltip() {
    let dir = Folder::new("signs");
    let mut f = fixture::Fixture::new("signs");
    let tree = r#"{"binders":[{"n":"u","ty":"Space","bi":"explicit","cls":"obj"},
        {"n":"hu","ty":"‖u‖ = 1","bi":"explicit","cls":"prop","p":{"t":"atom","s":"‖u‖ = 1"}}],
        "concl":{"t":"atom","s":"μHE[2] (area u) = |⟪u, u⟫| + ‖u‖"},
        "signs":{"‖":"Size.norm","μHE[":"Measure.scaled"," = ":"Same.as","⟪":null,"|":"Gone.abs"}}"#;
    let doc = |doc: &str| Some(doc.to_owned());
    for (name, doc) in [
        ("Theory.main", None),
        ("Size.norm", doc("the size of `x`.\n\nNot in the tooltip.")),
        ("Measure.scaled", doc("Measure `μHE[d]` of dimension `d`.")),
        ("Same.as", None),
        ("Space.area", doc("Area of a shape.")),
    ] {
        let root = name == "Theory.main";
        f.add(fixture::Decl {
            name: name.into(),
            kind: if root { "theorem" } else { "def" },
            root,
            external: !root,
            doc,
            statement: root.then(|| {
                "theorem Theory.main (u : Space) (hu : ‖u‖ =\n    1) :\n  μHE[2] (Space.area u) = 0"
                    .to_owned()
            }),
            source: root.then(|| "theorem main (hu : ‖v‖ = 1) := by simp".to_owned()),
            fr: root.then(|| {
                "On suppose :\n- (`hu`) `‖u‖ = 1`\nAlors `μHE[2] (area u) = |⟪u, u⟫| + ‖u‖`."
                    .to_owned()
            }),
            tree: root.then(|| tree.to_owned()),
            ..fixture::Decl::default()
        });
    }
    f.link(
        "Theory.main",
        &["*Size.norm", "*Measure.scaled", "*Same.as", "*Space.area"],
    );
    let file = dir.write("signs.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    // Place of `piece` in the label that starts with `start`.
    let place = |ui: &Driver, start: &str, piece: &str| -> Pos2 {
        let found = ui.placed.iter().find(|(text, _)| text.starts_with(start));
        let (text, marks) = found.unwrap_or_else(|| panic!("{start}"));
        // A line break has no place.
        let before = text[..text.find(piece).unwrap()].chars();
        let at = before.filter(|c| *c != '\n').count();
        marks[at + piece.chars().count() / 2]
    };
    let away = pos2(5.0, 855.0);
    let hint = t(Key::ConditionHintH);
    let note = t(Key::LibraryDocNote);
    for (start, piece, shown) in [
        ("Alors", "μHE[", "Measure.scaled"),
        ("Alors", "‖", "Size.norm"),
        ("Alors", " = ", "Same.as"),
        ("(hu)", "hu", hint),
        ("theorem Theory", "hu", hint),
        ("theorem Theory", "μHE[", "Measure.scaled"),
        ("theorem Theory", "Space.area", "Area of a shape."),
    ] {
        ui.hover(away);
        assert!(!ui.shows(hint) && !ui.shows(note), "{start} {piece}");
        let count = |ui: &Driver| ui.texts.iter().filter(|(text, _)| text == shown).count();
        let before = count(&ui);
        let to = place(&ui, start, piece);
        ui.hover(to);
        assert_eq!(count(&ui), before + 1, "{start} {piece}");
        assert_eq!(
            ui.shows(note),
            ![hint, "Same.as"].contains(&shown),
            "{piece}"
        );
        assert!(!ui.shows("Not in the tooltip."));
        // A click leaves the reader where they are.
        ui.click(to);
        assert!(ui.selected("Theory.main"), "{piece}");
    }
    // Several meanings, a constant that is not in the file, a variable, a digit.
    for (start, piece) in [
        ("Alors", "⟪"),
        ("Alors", "|"),
        ("Alors", "a u)"),
        ("Alors", "[2]"),
        ("theorem Theory", "u"),
    ] {
        ui.hover(away);
        let before = ui.texts.len();
        let to = place(&ui, start, piece);
        ui.hover(to);
        assert_eq!(ui.texts.len(), before, "{piece}");
    }
    // The text of the author: nothing tells what its signs stand for.
    ui.click_text(t(Key::SourceTitle));
    let to = place(&ui, "theorem main", "‖");
    ui.hover(to);
    assert!(!ui.shows(note));
}

/// The names say nothing about the subject: the comments do.
#[test]
fn the_search_reads_the_comments() {
    let dir = Folder::new("comments");
    let mut f = fixture::Fixture::new("comments");
    for (name, doc) in [
        ("T.main", None),
        ("T.step1", Some("The area of a covering.")),
        (
            "T.step2",
            Some("Every ring has a\n  **width**, seen from the side."),
        ),
        ("T.width_pos", None),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "T.main",
            doc: doc.map(str::to_owned),
            ..fixture::Decl::default()
        });
    }
    f.link("T.main", &["T.step1", "T.step2", "T.width_pos"]);
    f.add(fixture::Decl {
        name: "T.small".into(),
        kind: "theorem",
        ..fixture::Decl::default()
    });
    f.link("T.step1", &["T.small"]);
    for name in ["T.step1", "T.small"] {
        f.get(name).module = "T.Birds".into();
    }
    f.files = vec![("T.Birds".into(), "# Birds\n\nWhy pigeons matter.".into())];
    let file = dir.write("comments.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    // No name fits: the comments come up alone, the whole word first.
    ui.search("ring");
    assert!(ui.shows("In the names (0)") && ui.shows("In the comments (2)"));
    let place = |ui: &Driver, word: &str| {
        let found = ui.texts.iter().find(|(text, _)| text.contains(word));
        found.unwrap_or_else(|| panic!("{word}")).1.center()
    };
    let whole = place(&ui, "Every ring has a **width**, seen");
    assert!(whole.y < place(&ui, "The area of a covering.").y);
    ui.click(whole);
    assert!(ui.selected("T.step2"));
    // A name fits: the names first, the comments one key away.
    // The sheet on the right shows the comment too.
    ui.select("T.main");
    ui.search("width");
    assert!(!ui.shows("Every ring has"));
    ui.key(KeyCode::Tab, Modifiers::NONE);
    assert!(ui.shows("Every ring has"));
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("T.step2"));
    // The choice does not stay for the next search.
    ui.search("width");
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("T.width_pos"));
    // The text of a file opens its heaviest step. Tab goes round the three lists.
    ui.select("T.main");
    ui.search("pigeons");
    assert!(ui.shows("In the files (1)") && ui.shows("Why pigeons matter."));
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("T.step1"));
    ui.search("width");
    for _ in 0..3 {
        ui.key(KeyCode::Tab, Modifiers::NONE);
    }
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("T.width_pos"));
    ui.search("zz");
    ui.click_text("In the comments (0)");
    assert!(ui.shows(&tf(Key::SearchCommentsShort, &[("n", &3)])));
    assert!(ui.cut.is_empty(), "{:?}", ui.cut);
}

/// The library says "less-equal" of `⊆`: foldout has its own words for such a sign.
#[test]
fn a_sign_in_the_body_of_a_definition_has_a_tooltip() {
    let dir = Folder::new("body");
    let mut f = fixture::Fixture::new("body");
    let tree = r#"{"binders":[{"n":"s","ty":"Set","bi":"explicit","cls":"obj"}],
        "value":"s ⊆ half ∧ s ≤ s","signs":{" ⊆ ":"LE.le"," ≤ ":"Order.le"," ∧ ":"Both.and"}}"#;
    for (name, doc) in [
        ("Theory.inside", None),
        ("LE.le", Some("The less-equal relation.")),
        ("Order.le", Some("The less-equal relation.")),
        ("Both.and", Some("Both.")),
    ] {
        let root = name == "Theory.inside";
        f.add(fixture::Decl {
            name: name.into(),
            kind: "def",
            root,
            external: !root,
            doc: doc.map(str::to_owned),
            statement: root.then(|| "def Theory.inside (s : Set) : Prop".to_owned()),
            value: root.then(|| "s ⊆ half ∧ s ≤ s".to_owned()),
            tree: root.then(|| tree.to_owned()),
            ..fixture::Decl::default()
        });
    }
    f.link("Theory.inside", &["LE.le", "Order.le", "Both.and"]);
    let file = dir.write("body.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, vec2(1360.0, 860.0));
    let (own, library) = (t(Key::SignSubset), "The less-equal relation.");
    for (piece, shown) in [("⊆", own), ("∧", "Both."), ("≤", library), ("half", "")] {
        ui.hover(pos2(5.0, 855.0));
        for text in [own, library, "Both."] {
            assert!(!ui.shows(text), "{piece}");
        }
        let body = ui.placed.iter().find(|(text, _)| text.starts_with("s ⊆"));
        let (text, marks) = body.expect("the body");
        let at = text[..text.find(piece).unwrap()].chars().count();
        let to = marks[at];
        ui.hover(to);
        for text in [own, library, "Both."] {
            assert_eq!(ui.shows(text), text == shown, "{piece}");
        }
    }
    assert!(!ui.shows(t(Key::LibraryDocNote)));
}

/// The link gives what is left, and the end of a cut list says so.
#[test]
fn a_long_list_of_terms_says_how_long_it_is() {
    let dir = Folder::new("terms");
    let write = |count: usize| {
        let mut f = fixture::Fixture::new("terms");
        let mut add = |name: &str, kind: &'static str| {
            f.add(fixture::Decl {
                name: name.into(),
                kind,
                root: name == "P.main",
                ..fixture::Decl::default()
            });
        };
        add("P.main", "theorem");
        add("P.first", "def");
        let names: Vec<String> = (0..count).map(|i| format!("P.d{i:03}")).collect();
        names.iter().for_each(|name| add(name, "def"));
        f.link("P.main", &["*P.first"]);
        let used: Vec<&str> = names.iter().map(String::as_str).collect();
        f.link("P.first", &used);
        dir.write(&format!("{count}.db"), &f)
    };
    let tall = vec2(1920.0, 6000.0);
    for (count, link) in [
        // One line for each term: thirteen fit under the first one.
        (30, "Expliquer 12 termes de plus (il en reste 17)"),
        (80, "Expliquer 12 termes de plus (il en reste plus de 46)"),
    ] {
        let mut ui = Driver::new("fr", Some(&write(count)), false, tall);
        assert!(!ui.shows(t(Key::TermsCut)));
        // The copy says the same: how many are left, or that nobody knows.
        let explained = |copy: &str| copy.matches("\n### ").count();
        let copy = ui.copy_all(false);
        assert_eq!(explained(&copy), 14);
        let left = match count {
            30 => "\n17 autres termes ne sont pas expliqués ici.\n",
            _ => "\nPlus de 46 autres termes ne sont pas expliqués ici.\n",
        };
        assert!(copy.contains(left), "{copy}");
        let copy = ui.copy_all(true);
        assert_eq!(explained(&copy), (count + 1).min(60));
        assert!(!copy.contains("expliqués ici"));
        assert_eq!(copy.contains(t(Key::TermsCut)), count == 80);
        ui.click_text(link);
        while let Some((next, _)) = ui
            .texts
            .iter()
            .find(|(text, _)| text.starts_with("Expliquer"))
        {
            let next = next.clone();
            ui.click_text(&next);
        }
        assert_eq!(ui.shows(t(Key::TermsCut)), count == 80, "{count}");
    }
}

/// "abc" is in the namespace of every name of the proof: a row shows what matched.
#[test]
fn a_search_result_shows_the_text_that_was_typed() {
    let dir = Folder::new("matched");
    let mut f = fixture::Fixture::new("matched");
    for name in ["Theory.ABC.abc", "Theory.ABC.Seed", "Theory.ABC.abc.bound"] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "Theory.ABC.abc",
            ..fixture::Decl::default()
        });
    }
    f.link(
        "Theory.ABC.abc",
        &["Theory.ABC.Seed", "Theory.ABC.abc.bound"],
    );
    let file = dir.write("matched.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    let window = Rect::from_min_max(pos2(640.0, 60.0), pos2(1280.0, 800.0));
    ui.search("abc");
    assert!(ui.at("Theory.ABC.Seed", window).is_some());
    assert!(ui.at("abc.bound", window).is_some());
    ui.key(KeyCode::Escape, Modifiers::NONE);
    ui.search("seed");
    assert!(ui.at("Seed", window).is_some(), "short when that is enough");
}

/// Two private declarations of the same name, in two files.
#[test]
fn homonyms_never_look_the_same() {
    let dir = Folder::new("homonyms");
    let mut f = fixture::Fixture::new("homonyms");
    let twin = |module: &str| format!("_private.{module}.0.Theory.ABC.Cost.aspect");
    let twins = [twin("Theory.ABC.Cost.Final"), twin("Theory.ABC.Cost.Tail")];
    for (name, module) in [
        ("Theory.ABC.abc", "Theory.ABC.Main"),
        (&twins[0], "Theory.ABC.Cost.Final"),
        (&twins[1], "Theory.ABC.Cost.Tail"),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "Theory.ABC.abc",
            module: module.into(),
            ..fixture::Decl::default()
        });
    }
    f.link("Theory.ABC.abc", &[&twins[0], &twins[1]]);
    let file = dir.write("homonyms.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    let count = |ui: &Driver, text: &str, from: f32, to: f32| {
        let texts = ui.texts.iter();
        texts
            .filter(|(shown, rect)| shown == text && (from..to).contains(&rect.left()))
            .count()
    };
    let canvas = ui.canvas();
    ui.click_marker("abc", false);
    for module in ["Cost.Final", "Cost.Tail"] {
        assert_eq!(
            count(&ui, module, 0.0, canvas.left()),
            1,
            "outline: {module}"
        );
        assert_eq!(
            count(&ui, module, canvas.right(), 1920.0),
            1,
            "list: {module}"
        );
        let node = format!("Theorem · {module}");
        assert_eq!(count(&ui, &node, canvas.left(), canvas.right()), 1);
    }
    ui.search("aspect");
    assert_eq!(count(&ui, "Cost.Final", 640.0, 1280.0), 1);
    ui.key(KeyCode::Enter, Modifiers::NONE);
    assert!(ui.selected("Theory.ABC.Cost.aspect"));
    let place = "Module Theory.ABC.Cost.Final";
    let top = ui.texts.iter().find(|(text, _)| text == place);
    let mut kind = ui
        .texts
        .iter()
        .filter(|(text, rect)| text == "Theorem" && rect.left() > canvas.right());
    assert!(
        top.expect(place).1.top() < kind.next_back().unwrap().1.top(),
        "in the title"
    );
}

/// A node gives its size in full or not at all, next to a long file name too.
#[test]
fn the_number_under_a_node_is_never_cut() {
    let dir = Folder::new("notes");
    let mut f = fixture::Fixture::new("notes");
    let far = "Transcendence.Tensor.Diagonal.Patch";
    let twin = |module: &str| format!("_private.{module}.0.Theory.ABC.aspect");
    let twins = [twin("Theory.ABC.Tail"), twin(far)];
    for (name, module) in [
        ("Theory.ABC.abc", "Theory.ABC.Main"),
        (&twins[0], "Theory.ABC.Tail"),
        (&twins[1], far),
        ("Theory.ABC.below", "Theory.ABC.Main"),
        ("Theory.ABC.beside", "Theory.ABC.Main"),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "Theory.ABC.abc",
            module: module.into(),
            ..fixture::Decl::default()
        });
    }
    f.link("Theory.ABC.abc", &[&twins[0], &twins[1]]);
    // Each one has a step of its own.
    f.link(&twins[0], &["Theory.ABC.beside"]);
    f.link(&twins[1], &["Theory.ABC.below"]);
    let file = dir.write("notes.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.click_marker("abc", false);
    let canvas = ui.canvas();
    let notes = ui
        .texts
        .iter()
        .filter(|(text, rect)| text.starts_with("Theorem · ") && canvas.contains(rect.center()));
    let notes: Vec<&str> = notes.map(|(text, _)| text.as_str()).collect();
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(
        notes.contains(&"Theorem · 1 step of its own · Tail"),
        "{notes:?}"
    );
    // The file goes before the size: it tells the two nodes apart.
    let long = notes.iter().find(|note| note.ends_with("Patch"));
    let long = long.unwrap_or_else(|| panic!("{notes:?}"));
    assert!(long.starts_with("Theorem · …"), "{long}");
    assert!(ui.cut.is_empty(), "{:?}", ui.cut);
}

/// The file may be gone or damaged after it was opened: an error, never an empty list.
#[test]
fn a_list_that_cannot_be_read_says_so() {
    let dir = Folder::new("gone");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    std::fs::remove_file(&file).unwrap();
    for tab in LISTS {
        ui.click_text(t(tab));
        assert!(ui.shows(t(Key::ErrorNotFound)), "{tab:?}");
        assert!(!ui.shows(t(Key::WayEmpty)) && !ui.shows(t(Key::WayTwinsEmpty)));
    }
}

/// A graph without statement hashes was never compared with the library.
#[test]
fn a_file_without_hashes_makes_no_claim_about_the_library() {
    let dir = Folder::new("hashes");
    let mut f = fixture::small();
    let decl = f.get("Primes.exists_prime_factor");
    (decl.twin, decl.hash) = (None, None);
    let file = dir.write("small.db", &f);
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.click_text(t(Key::WayTwins));
    assert!(ui.shows(t(Key::WayTwinsUnknown)));
    assert!(!ui.shows(t(Key::WayTwinsEmpty)));
}

/// As a reader does it: the window opens empty, then the letters come.
#[test]
fn the_search_uses_the_height_of_the_window() {
    let dir = Folder::new("height");
    let file = dir.write("medium.db", &fixture::large(600, 4000));
    for (size, least) in [
        (LARGE, 28),
        (vec2(1360.0, 860.0), 20),
        (vec2(1000.0, 700.0), 14),
    ] {
        let mut ui = Driver::new("fr", Some(&file), false, size);
        ui.key(KeyCode::F, Modifiers::COMMAND);
        for letter in ["n", "o", "r", "m"] {
            ui.frame(vec![Event::Text(letter.into())]);
        }
        ui.rest();
        let left = size.x / 2.0 - 310.0;
        let rows = ui.texts.iter().filter(|(text, rect)| {
            text.contains("norm_") && (rect.left() - left).abs() < 60.0 && rect.bottom() < size.y
        });
        let rows = rows.count();
        assert!(rows >= least, "{size}: {rows} rows");

        // More names than the list holds: it says so.
        let count = ui.texts.iter().find(|(text, _)| text.contains("affichés"));
        let (count, _) = count.expect("a count");
        assert!(count.ends_with("les 60 premiers sont affichés"), "{count}");
        assert!(ui.cut.iter().all(|(text, _)| !text.contains("noms")));
    }
}

#[test]
fn a_whole_result_is_a_plain_count() {
    let dir = Folder::new("count");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.search("euclidnumber");
    assert!(ui.texts.iter().any(|(text, _)| text == "4 names"));
}

/// The proof may come from the library: a notion is never said to be its own.
#[test]
fn a_definition_is_named_by_its_kind_alone() {
    let dir = Folder::new("kind");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.select("Primes.IsThreeMod");
    assert!(ui.details().contains(&"Définition"), "{:?}", ui.details());
}

/// An axiom is accepted, not verified.
#[test]
fn a_library_axiom_is_not_called_verified() {
    let dir = Folder::new("axiom");
    let file = dir.write("small.db", &fixture::small());
    for lang in ["en", "fr"] {
        let mut ui = Driver::new(lang, Some(&file), false, LARGE);
        ui.select("propext");
        assert!(ui.shows(t(Key::HintAxiom)));
        assert!(!ui.shows(t(Key::DetailsLibraryStop)));
    }
}

/// No text points to a statement that the file does not hold.
#[test]
fn a_missing_statement_is_not_the_reference() {
    let dir = Folder::new("nostatement");
    let mut f = fixture::small();
    f.meta(&[("about", "Primes never end.")]);
    f.get("Nat.mul_mod").statement = None;
    let whole = dir.write("whole.db", &f);
    f.get("Primes.infinite_primes_three_mod_four").statement = None;
    let bare = dir.write("bare.db", &f);
    let reference = |ui: &Driver| {
        let texts = ui.details().into_iter();
        texts
            .filter(|text| text.contains(t(Key::StatementReference)))
            .count()
    };

    let mut ui = Driver::new("en", Some(&whole), false, LARGE);
    assert_eq!(reference(&ui), 2, "presentation and reading");
    ui.select("Nat.add_mod");
    assert!(ui.shows(t(Key::ListNoReading)));
    assert_eq!(reference(&ui), 1);
    ui.select("Nat.mul_mod");
    assert!(ui.shows(t(Key::ListNoReading)) && ui.shows(t(Key::StatementNone)));
    assert_eq!(reference(&ui), 0);
    drop(ui);

    let ui = Driver::new("en", Some(&bare), false, LARGE);
    assert!(ui.shows(t(Key::AboutNote)) && ui.shows(t(Key::ReadingAuto)));
    assert_eq!(reference(&ui), 0);
}

/// A type and its constructor use each other: the page of the second one says why.
#[test]
fn a_constructor_belongs_to_its_type() {
    let dir = Folder::new("constructor");
    let file = dir.write("small.db", &fixture::small());
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    ui.select("Primes.Factorisation.mk");
    assert!(ui.shows("Fait partie de la définition de Factorisation."));
    ui.select("Exists.intro");
    assert!(ui.shows("Fait partie de la définition de Exists."));
    ui.select("Primes.Factorisation");
    assert!(!ui.shows("Fait partie de la définition"));
}

/// Lean adds an instance to a statement by itself: the printed text does not name it.
#[test]
fn an_instance_is_not_marked_as_part_of_the_statement() {
    let dir = Folder::new("instance");
    let mut f = fixture::small();
    f.link(
        "Primes.exists_prime_factor",
        &["*Primes.decidableIsThreeMod", "*Primes.IsThreeMod"],
    );
    let file = dir.write("small.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, vec2(1920.0, 2600.0));
    ui.select("Primes.exists_prime_factor");
    let details = ui.details();
    assert!(details.contains(&"decidableIsThreeMod"));
    let marks = details
        .iter()
        .filter(|text| **text == t(Key::ListInStatement));
    assert_eq!(marks.count(), 1, "the definition only");
}

/// The program that made the file ran, whatever the proof is worth.
#[test]
fn an_unfinished_proof_is_never_called_checked() {
    let dir = Folder::new("unfinished");
    let mut f = fixture::small();
    f.get("Primes.infinite_primes_three_mod_four").axioms =
        Some("[\"propext\",\"sorryAx\"]".into());
    let file = dir.write("small.db", &f);
    for (lang, word) in [("en", "hecked"), ("fr", "érifié")] {
        let mut ui = Driver::new(lang, Some(&file), false, LARGE);
        let steps = ui
            .texts
            .iter()
            .find(|(text, rect)| rect.top() < 40.0 && text.starts_with("30 "));
        let at = steps.expect("size of the proof").1.center();
        ui.hover(at);
        assert!(ui.shows("4.27.0") && ui.shows(t(Key::AxiomsSorry)));
        assert!(!ui.shows(word), "{lang}");
    }
}

/// In a narrow window a fact is whole or left out: "repose sur 1…" is a false number.
#[test]
fn numbers_of_the_lists_are_never_cut() {
    let dir = Folder::new("narrow");
    let file = dir.write("medium.db", &fixture::large(600, 4000));
    for size in [vec2(1000.0, 700.0), vec2(820.0, 540.0), vec2(1360.0, 860.0)] {
        let mut ui = Driver::new("fr", Some(&file), false, size);
        for (tab, fact) in [
            (Key::WayPivotal, "sert à "),
            (Key::WayDefinitions, "l’utilise"),
        ] {
            ui.click_text(t(tab));
            assert!(ui.shows(fact), "{size}: {tab:?}");
            for (text, painted) in &ui.cut {
                // The namespace may be cut: it is a name, and the tooltip holds it.
                let facts = text.split(" · Part").next().unwrap();
                let whole = painted.starts_with(facts) || !text.contains(fact);
                assert!(whole, "{size}: {painted}");
            }
        }
        ui.click_text(t(Key::WayPivotal));
        let left = |ui: &Driver, text: &str| {
            let found = ui
                .texts
                .iter()
                .find(|(t, rect)| t.starts_with(text) && rect.left() < 330.0);
            found.map(|(_, rect)| rect.center())
        };
        let row = left(&ui, "sert à ").unwrap();
        if size.x < 1100.0 {
            assert!(
                !ui.texts
                    .iter()
                    .any(|(text, _)| text.contains("repose sur "))
            );
        }
        ui.hover(row);
        assert!(ui.shows("repose sur "), "{size}: the tooltip has the rest");
    }
}

/// A card that does not open says why.
#[test]
fn the_start_screen_tells_failures_apart() {
    let dir = Folder::new("failures");
    let mut newer = fixture::small();
    newer.version = "2".into();
    dir.write("newer.db", &newer);
    dir.write("whole.db", &fixture::small());
    let bytes = std::fs::read(dir.0.join("whole.db")).unwrap();
    std::fs::write(dir.0.join("cut.db"), &bytes[..bytes.len() / 2]).unwrap();
    std::fs::write(dir.0.join("text.db"), "not a database").unwrap();
    let options = Options {
        samples: Some(dir.0.clone()),
        ..Options::default()
    };
    let mut ui = Driver::with("fr", Settings::default(), options, LARGE);
    let start = std::time::Instant::now();
    while !ui.shows("text.db") && start.elapsed().as_secs() < 10 {
        ui.rest();
    }
    let count = |key: Key| ui.texts.iter().filter(|(text, _)| text == t(key)).count();
    assert_eq!((count(Key::StartBroken), count(Key::StartVersion)), (2, 1));
    let screen = Rect::from_min_size(Pos2::ZERO, LARGE);
    for (name, reason) in [
        ("newer.db", "la version 2 du format"),
        ("cut.db", t(Key::ErrorDamaged)),
        ("text.db", t(Key::ErrorNotDatabase)),
    ] {
        let at = ui.at(name, screen).unwrap().center();
        ui.hover(at);
        assert!(ui.shows(reason), "{name}");
    }
}

/// What a proof shows, in the words of a person: on its card, then beside its main theorem.
#[test]
fn the_presentation_shows_on_the_card_and_in_the_details() {
    let dir = Folder::new("cards");
    let mut told = fixture::small();
    told.meta(&[
        ("title.fr", "Nombres premiers"),
        ("about", "Primes never end."),
        ("about.fr", "La liste ne finit jamais."),
    ]);
    dir.write("told.db", &told);
    dir.write("bare.db", &fixture::large(60, 90));
    std::fs::write(dir.0.join("broken.db"), "not a database").unwrap();
    let options = Options {
        samples: Some(dir.0.clone()),
        ..Options::default()
    };
    let mut ui = Driver::with("en", Settings::default(), options, LARGE);
    let start = std::time::Instant::now();
    while !ui.shows("Load check") && start.elapsed().as_secs() < 10 {
        ui.rest();
    }
    assert!(ui.shows("Primes of the form 4k + 3") && ui.shows("Primes never end."));
    assert!(ui.shows(t(Key::StartBroken)));
    ui.click_text("English");
    ui.click_text("Français");
    assert!(ui.shows("Nombres premiers") && ui.shows("La liste ne finit jamais."));

    ui.click_text("Nombres premiers");
    assert!(ui.selected("Primes.infinite_primes_three_mod_four"));
    let details = ui.details();
    let place = |name: &str| details.iter().position(|text| *text == name);
    let about = place("La liste ne finit jamais.").expect("presentation");
    assert!(about < place(t(Key::ReadingTitle)).unwrap(), "comes first");
    assert!(ui.shows(t(Key::AboutNote)));

    // Other steps are not what the presentation is about.
    ui.click_marker(ROOT, false);
    ui.click_marker("exists_new_prime_factor", false);
    assert!(!ui.shows(t(Key::AboutTitle)));
}

/// Whole texts of the English catalogue must not show in French, and the other way round.
#[test]
fn no_text_of_the_other_language() {
    let dir = Folder::new("mixed");
    let file = dir.write("small.db", &fixture::small());
    let all: Vec<Lang> = Lang::all().collect();
    for lang in &all {
        let mut ui = Driver::new(lang.code(), Some(&file), false, LARGE);
        let mut seen = ui.texts.clone();
        ui.click_marker(ROOT, false);
        for tab in LISTS {
            ui.click_text(t(tab));
            seen.extend(ui.texts.iter().cloned());
        }
        ui.click_text(t(Key::LegendTitle));
        seen.extend(ui.texts.iter().cloned());
        for other in all.iter().filter(|other| *other != lang) {
            for key in Key::ALL {
                let foreign = other.t(*key);
                if foreign.chars().count() < 5 || Key::ALL.iter().any(|k| lang.t(*k) == foreign) {
                    continue;
                }
                let found = seen.iter().any(|(text, _)| text == foreign);
                assert!(!found, "{}: {key:?} shows {foreign}", lang.code());
            }
        }
    }
}

/// Random clicks, keys, drags and wheel turns on every kind of file.
#[test]
fn random_use_never_panics() {
    let dir = Folder::new("random");
    let mut no_root = fixture::small();
    no_root.decls.iter_mut().for_each(|d| d.root = false);
    let files = [
        dir.write("small.db", &fixture::small()),
        dir.write("odd.db", &fixture::odd()),
        dir.write("none.db", &no_root),
        dir.write("medium.db", &fixture::large(600, 4000)),
    ];
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below.max(1) as u64) as usize
    };
    // Low: each step draws many frames, and a debug build is slow.
    const STEPS: usize = 90;
    let mut opened = 0;
    for (i, file) in files.iter().enumerate() {
        for (lang, dark, size) in [("en", false, LARGE), ("fr", true, vec2(820.0, 540.0))] {
            let mut ui = Driver::new(lang, Some(file), dark, size);
            for _ in 0..STEPS {
                let count = ui.texts.len();
                let at = if count > 0 && random(4) > 0 {
                    let rect = ui.texts[random(count)].1;
                    // Often on the right end, where the markers are.
                    if random(2) == 0 {
                        rect.center()
                    } else {
                        rect.left_center() + vec2(190.0, 8.0)
                    }
                } else {
                    pos2(
                        random(size.x as usize) as f32,
                        random(size.y as usize) as f32,
                    )
                };
                match random(12) {
                    0 => ui.frame(vec![
                        Event::PointerMoved(at),
                        Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Line,
                            delta: vec2(0.0, random(9) as f32 - 4.0),
                            phase: egui::TouchPhase::Move,
                            source: egui::MouseWheelSource::Wheel,
                            modifiers: Modifiers::NONE,
                        },
                    ]),
                    1 => ui.key(KeyCode::ArrowLeft, Modifiers::ALT),
                    2 => ui.key(KeyCode::ArrowRight, Modifiers::ALT),
                    3 => {
                        ui.key(KeyCode::F, Modifiers::COMMAND);
                        let text = ["mod", "é%_", "\\", "zz", "a b"][random(5)];
                        ui.frame(vec![Event::Text(text.into())]);
                    }
                    4 => ui.key(KeyCode::Escape, Modifiers::NONE),
                    5 => ui.key(KeyCode::Enter, Modifiers::NONE),
                    6 => {
                        ui.press(at, PointerButton::Primary);
                        ui.press(at, PointerButton::Primary);
                    }
                    _ => ui.press(at, PointerButton::Primary),
                }
                for (_, rect) in &ui.texts {
                    assert!(rect.min.x.is_finite() && rect.min.y.is_finite(), "file {i}");
                }
            }
            ui.rest();
            opened += 1;
        }
    }
    assert_eq!(opened, 8);
}

#[test]
fn both_themes_draw_the_start_screen() {
    for theme in [Theme::Light, Theme::Dark] {
        let ui = Driver::new("fr", None, theme == Theme::Dark, vec2(1000.0, 700.0));
        assert!(ui.shows(t(Key::StartOpen)));
    }
}

/// Load check: `cargo test --release --test ui -- --ignored --nocapture frames`.
/// Time to build one frame on a file of 60,000 declarations, without the graphics card.
#[test]
#[ignore = "builds a file of 60,000 declarations"]
fn frames_stay_short_on_a_large_file() {
    let dir = Folder::new("frames");
    let file = dir.write("large.db", &fixture::large(60_000, 500_000));
    let mut ui = Driver::new("fr", Some(&file), false, LARGE);
    let root = ui.canvas().center();
    let worst = |ui: &mut Driver, label: &str| {
        let mut spent: Vec<_> = (0..40)
            .map(|_| {
                let start = std::time::Instant::now();
                ui.frame(vec![Event::PointerMoved(root)]);
                start.elapsed()
            })
            .collect();
        spent.sort();
        println!(
            "{label:<24} median {:?}, longest {:?}",
            spent[20], spent[39]
        );
        assert!(spent[39].as_millis() < 100, "{label}: {:?}", spent[39]);
    };
    worst(&mut ui, "root alone");
    let at = ui
        .texts
        .iter()
        .find(|(text, rect)| text.contains(t(Key::KindMain)) && ui.canvas().contains(rect.min));
    let at = at.map(|(_, rect)| rect.left_center()).expect("the root");
    ui.press(at + vec2(190.0, -8.0), PointerButton::Primary);
    worst(&mut ui, "root unfolded");
    // Each click adds a page of nodes.
    for _ in 0..6 {
        let more = ui.texts.iter().find(|(text, rect)| {
            text.starts_with("+ ") && text.contains("autres") && rect.left() < 1460.0
        });
        let Some(at) = more.map(|(_, rect)| rect.center()) else {
            break;
        };
        ui.press(at, PointerButton::Primary);
        ui.rest();
    }
    worst(&mut ui, "root and more");
    let nodes = ui
        .texts
        .iter()
        .filter(|(text, _)| text.contains("Théorème"));
    println!("nodes on screen: {}", nodes.count());
}

/// Two columns must stay readable: a narrow canvas has no map.
#[test]
fn a_narrow_window_has_no_map() {
    let dir = Folder::new("narrow");
    let file = dir.write("medium.db", &fixture::large(200, 1200));
    for (size, expected) in [(vec2(820.0, 540.0), false), (vec2(1360.0, 860.0), true)] {
        let mut ui = Driver::new("en", Some(&file), false, size);
        let texts = ui.texts.iter().map(|(text, _)| text.clone());
        let mut buttons = texts.filter(|t| t.starts_with("Unfold all ("));
        let button = buttons.next().unwrap();
        drop(buttons);
        ui.click_text(&button);
        ui.hover(map_of(&ui).right_bottom());
        assert_eq!(ui.shows(t(Key::MapHint)), expected, "{size}");
    }
}

/// What the selected step uses and what uses it, near or far, stand out. The rest is pale.
#[test]
fn a_selection_brings_out_its_cluster() {
    let dir = Folder::new("cluster");
    let mut f = fixture::Fixture::new("Cluster");
    for name in ["main", "left", "right", "deep", "shared", "aside"] {
        f.add(fixture::Decl {
            name: format!("C.{name}_step"),
            kind: "theorem",
            root: name == "main",
            ..fixture::Decl::default()
        });
    }
    f.link("C.main_step", &["C.left_step", "C.right_step"]);
    f.link("C.left_step", &["C.deep_step", "C.shared_step"]);
    f.link("C.right_step", &["C.shared_step", "C.aside_step"]);
    let file = dir.write("cluster.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    let texts = ui.texts.iter().map(|(text, _)| text.clone());
    let mut buttons = texts.filter(|t| t.starts_with("Unfold all ("));
    let button = buttons.next().unwrap();
    drop(buttons);
    ui.click_text(&button);
    let pale = |ui: &Driver| {
        let names = ui.faded.iter().filter(|text| text.ends_with("_step"));
        let mut names: Vec<_> = names.cloned().collect();
        names.sort();
        names
    };
    assert!(pale(&ui).is_empty(), "the main theorem is linked to all");
    let click = |ui: &mut Driver, name: &str| {
        let at = ui.node(name).unwrap().center();
        ui.click(at);
        // A step under the pointer is never pale.
        ui.hover(pos2(2.0, 2.0));
    };
    click(&mut ui, "deep_step");
    assert_eq!(pale(&ui), ["aside_step", "right_step", "shared_step"]);
    click(&mut ui, "shared_step");
    assert_eq!(pale(&ui), ["aside_step", "deep_step"]);

    // An empty place gives all back, and keeps the sheet. The same step again: its cluster.
    let empty = ui.canvas().left_bottom() + vec2(20.0, -30.0);
    ui.click(empty);
    assert!(pale(&ui).is_empty());
    assert!(ui.selected("C.shared_step"));
    click(&mut ui, "shared_step");
    assert_eq!(pale(&ui), ["aside_step", "deep_step"]);
    // The click that closes the legend does only that.
    ui.click_text(t(Key::LegendTitle));
    ui.click(empty);
    assert!(!ui.shows(t(Key::LegendPale)), "closed");
    assert_eq!(pale(&ui), ["aside_step", "deep_step"]);
    ui.click_text(t(Key::CopySheet));
    ui.click(empty);
    assert_eq!(pale(&ui), ["aside_step", "deep_step"]);
    // From a list too.
    ui.click(empty);
    ui.select("C.deep_step");
    ui.hover(pos2(2.0, 2.0));
    assert_eq!(pale(&ui), ["aside_step", "right_step", "shared_step"]);
}

/// The steps of a proof, in words. A name of the author hides the step of the same name.
#[test]
fn a_proof_is_read_step_by_step() {
    let dir = Folder::new("proof");
    let mut f = fixture::Fixture::new("Steps");
    for name in ["main", "helper", "hidden"] {
        f.add(fixture::Decl {
            name: format!("S.{name}"),
            kind: "theorem",
            root: name == "main",
            ..fixture::Decl::default()
        });
    }
    f.link("S.main", &["S.helper", "S.hidden"]);
    f.get("S.main").source = Some(
        "theorem main : P := by\n  obtain ⟨hidden, h⟩ := id hidden\n  exact helper".to_owned(),
    );
    let file = dir.write("proof.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    ui.select("S.main");
    assert!(ui.shows(t(Key::ProofTitle)) && ui.shows(t(Key::ProofNote)));
    assert!(ui.shows("gives exactly what is to prove"));
    let place = |ui: &Driver, word: &str| {
        let line = ui.texts.iter().rev().find(|(text, _)| text.contains(word));
        line.unwrap_or_else(|| panic!("{word}")).1.left_center()
    };
    // Start of the last line: `helper`.
    let at = place(&ui, "gives exactly what is to prove") + vec2(18.0, 0.0);
    ui.click(at);
    assert!(ui.selected("S.helper"));
    ui.select("S.helper");
    assert!(!ui.shows(t(Key::ProofTitle)), "no text, no section");
}

/// `main` to `s5`, each one a line that names the next.
fn chain() -> fixture::Fixture {
    let mut f = fixture::Fixture::new("Chain");
    let names = ["main", "s1", "s2", "s3", "s4", "s5"];
    for name in names {
        f.add(fixture::Decl {
            name: format!("S.{name}"),
            kind: "theorem",
            root: name == "main",
            ..fixture::Decl::default()
        });
    }
    for pair in names.windows(2) {
        f.link(&format!("S.{}", pair[0]), &[&format!("S.{}", pair[1])]);
        let source = format!("theorem {} : P :=\n  {} h", pair[0], pair[1]);
        f.get(&format!("S.{}", pair[0])).source = Some(source);
    }
    f
}

/// A box, closed at first. Never more than three proofs, and it stops at the first with steps.
#[test]
fn a_proof_of_one_line_can_be_followed() {
    let dir = Folder::new("follow");
    let mut f = chain();
    let long = dir.write("long.db", &f);
    f.get("S.s2").source = Some("theorem s2 : P := by\n  intro z\n  exact s3 z".into());
    let short = dir.write("short.db", &f);
    for (file, last, hidden) in [(&long, "s4", "s5 h h"), (&short, "s3 z", "s4 h")] {
        let mut ui = Driver::new("en", Some(file), false, LARGE);
        ui.select("S.main");
        let panel = |ui: &Driver, word: &str| {
            let right = ui.canvas().right();
            let mut texts = ui.texts.iter();
            texts.any(|(text, rect)| rect.left() > right && text.contains(word))
        };
        assert!(panel(&ui, "s1 h") && !panel(&ui, "s2 h"));
        ui.click_text(t(Key::ProofFollow));
        assert!(panel(&ui, "s2 h") && panel(&ui, last));
        assert!(!panel(&ui, hidden));
        // The choice stays from one step to the next.
        ui.select("S.s1");
        assert!(panel(&ui, last));
        assert!(ui.cut.is_empty(), "{:?}", ui.cut);
    }
}

/// Two main theorems: each one has its part. A library entry shown under another step too.
#[test]
fn a_cluster_among_several_theorems_and_the_library() {
    let dir = Folder::new("roots");
    let mut f = fixture::Fixture::new("Roots");
    for name in ["first", "second", "under_first", "under_second"] {
        f.add(fixture::Decl {
            name: format!("C.{name}_step"),
            kind: "theorem",
            root: !name.starts_with("under"),
            ..fixture::Decl::default()
        });
    }
    for name in ["Nat.common_step", "Nat.other_step"] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            external: true,
            ..fixture::Decl::default()
        });
    }
    f.link(
        "C.first_step",
        &["C.under_first_step", "Nat.common_step", "Nat.other_step"],
    );
    f.link("C.second_step", &["C.under_second_step", "Nat.common_step"]);
    let file = dir.write("roots.db", &f);
    let mut ui = Driver::new("en", Some(&file), false, LARGE);
    let pale = |ui: &Driver| {
        let names = ui.faded.iter().filter(|text| text.ends_with("_step"));
        let mut names: Vec<_> = names.cloned().collect();
        names.sort();
        names
    };
    assert!(pale(&ui).is_empty(), "nothing chosen yet");
    ui.click_marker("first_step", false);
    ui.click_marker("Library: 2", true);
    ui.click_marker("second_step", false);
    ui.hover(pos2(2.0, 2.0));
    assert_eq!(
        pale(&ui),
        ["Nat.other_step", "first_step", "under_first_step"]
    );
}
