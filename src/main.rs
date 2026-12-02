#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("downrust")
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "downrust",
        options,
        Box::new(|cc| Ok(Box::new(downrust::app::App::new(cc)))),
    )
}
