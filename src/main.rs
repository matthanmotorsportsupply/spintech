#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod block;
mod cam;
mod dyno;
mod port;
mod proj;
mod pulse;
mod tract;
mod ui;
mod units;
mod upd;
mod valve;
#[cfg(test)]
mod tests;

use eframe::egui;

fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon256.png")).unwrap_or_default()
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SpinTech")
            .with_app_id("spintech")
            .with_inner_size([1480.0, 920.0])
            .with_min_inner_size([1180.0, 720.0])
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native("SpinTech", opts, Box::new(|cc| Ok(Box::new(ui::app::App::new(cc)))))
}
