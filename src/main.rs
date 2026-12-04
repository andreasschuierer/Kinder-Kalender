#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod export;
mod holidays;
mod model;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Kinder Kalender")
        .with_inner_size([1440.0, 920.0])
        .with_min_inner_size([1100.0, 700.0]);

    let mut options = eframe::NativeOptions::default();
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(eframe::egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|b| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                b.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    options.viewport = viewport;

    eframe::run_native(
        "Kinder Kalender",
        options,
        Box::new(move |cc| Ok(Box::new(app::KinderApp::new(cc, screenshot)))),
    )
}
