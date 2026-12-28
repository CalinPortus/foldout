// No console window behind the program.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::time::Duration;

use eframe::egui;
use foldout_viewer::i18n::{self, Key, t, tf};
use foldout_viewer::icon;
use foldout_viewer::options::Options;
use foldout_viewer::settings::{self, Settings};
use foldout_viewer::store;
use foldout_viewer::ui::App;

fn main() {
    let options = Options::parse(std::env::args().skip(1));
    let check = options.screenshot.is_some();
    // A check run leaves no trace in the user's folder.
    let settings = if check && !options.keep_settings {
        Settings::default()
    } else {
        Settings::of_user()
    };
    let system: Vec<String> = sys_locale::get_locales().collect();
    i18n::set_current(settings::choose_lang(
        options.lang.as_deref(),
        settings.lang(),
        &system,
    ));
    show_panics(check);
    std::thread::spawn(|| store::remove_old_copies(&std::env::temp_dir()));
    if check {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(40));
            eprintln!("check run stopped: no picture after 40 s");
            std::process::exit(3);
        });
    }

    let size = options.size.unwrap_or([1360.0, 860.0]);
    // The window of a check run is measured in pixels.
    let scale = options.scale.filter(|_| check).unwrap_or(1.0);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(t(Key::AppName))
        .with_inner_size(size.map(|side| side * scale))
        .with_drag_and_drop(true)
        .with_icon(window_icon());
    if check {
        viewport = viewport.with_active(false);
    } else {
        viewport = viewport.with_min_inner_size([820.0, 540.0]);
    }
    let native = eframe::NativeOptions {
        viewport,
        centered: !check,
        ..eframe::NativeOptions::default()
    };
    let result = eframe::run_native(
        "foldout",
        native,
        Box::new(move |cc| {
            if check {
                // The same picture, whatever the scale of the display.
                cc.egui_ctx.set_pixels_per_point(scale);
            }
            Ok(Box::new(App::new(&cc.egui_ctx, settings, options)))
        }),
    );
    if let Err(error) = result {
        let detail = error.to_string();
        eprintln!("{detail}");
        if !check {
            message(tf(Key::ErrorWindow, &[("detail", &detail)]));
        }
        std::process::exit(1);
    }
}

/// Without a console, a panic would close the window in silence.
fn show_panics(check: bool) {
    std::panic::set_hook(Box::new(move |info| {
        let detail = format!("foldout {}\n{info}", env!("CARGO_PKG_VERSION"));
        eprintln!("{detail}");
        if !check {
            message(tf(Key::ErrorPanic, &[("detail", &detail)]));
        }
        std::process::exit(101);
    }));
}

/// On its own thread: the loop of the message box must not re-enter the window that failed.
fn message(text: String) {
    let _ = std::thread::spawn(move || {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(t(Key::ErrorPanicTitle))
            .set_description(text)
            .show();
    })
    .join();
}

fn window_icon() -> egui::IconData {
    const SIZE: u32 = 64;
    egui::IconData {
        rgba: icon::rgba(SIZE),
        width: SIZE,
        height: SIZE,
    }
}
