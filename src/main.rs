#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use downrust::demo;

fn main() -> eframe::Result {
    let args = match demo::parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("downrust: {e}");
            std::process::exit(2);
        }
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("downrust")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("bundled icon"))
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([860.0, 560.0]),
        persist_window: args.demo.is_none(),
        ..Default::default()
    };
    eframe::run_native("downrust", options, Box::new(|cc| Ok(Box::new(downrust::app::App::new(cc, args)))))
}
