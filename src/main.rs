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
mod valve;
#[cfg(test)]
mod tests;

use eframe::egui;

fn icon() -> egui::IconData {
    let n = 64usize;
    let mut px = vec![0u8; n * n * 4];
    let c = n as f32 / 2.0 - 0.5;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 - c, y as f32 - c);
            let d = (dx * dx + dy * dy).sqrt();
            let a = dy.atan2(dx);
            let i = (y * n + x) * 4;
            let mut col = [0u8; 4];
            let edge = (n as f32 / 2.0 - 2.0 - dx.abs().max(dy.abs())).clamp(0.0, 1.0);
            if edge > 0.0 {
                col = [12, 12, 13, (255.0 * edge) as u8];
            }
            if (d - 22.0).abs() < 2.2 {
                col = [184, 140, 94, 255];
            } else if d < 5.0 {
                col = [184, 140, 94, 255];
            } else if d > 7.0 && d < 18.0 {
                let blade = ((a + d * 0.06) * 7.0 / std::f32::consts::TAU).fract();
                if blade < 0.16 {
                    col = [52, 211, 198, 255];
                }
            }
            px[i..i + 4].copy_from_slice(&col);
        }
    }
    egui::IconData { rgba: px, width: n as u32, height: n as u32 }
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
