use super::app::App;
use super::theme::*;
use super::w::*;
use crate::proj::Out;
use eframe::egui::{Align2, FontId, Pos2, Rect, Stroke, Ui, Vec2};

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    let po = &o.port;
    tiles(
        ui,
        vec![
            ("Mean gas speed", fix(po.gas, 1), "ft/s", Some(format!("{:.1} m/s", po.gas * 0.3048))),
            ("Mach", fix(po.mach, 4), "", None),
            ("Mean piston speed", fix(po.mps, 2), "ft/s", Some(format!("{:.0} ft/min", po.mps * 60.0))),
            ("Venturi area", fix(po.vena, 4), "in²", Some(format!("Ø{:.4} in", po.vd))),
        ],
    );
    ui.add_space(12.0);
    ui.horizontal_top(|ui| {
        let w = (ui.available_width() - 12.0) / 2.0;
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Inputs", |ui| {
                let p = &mut a.p.port;
                grid(ui, "pi", |ui| {
                    row(ui, "Engine speed", |ui| {
                        num(ui, &mut p.rpm, 0);
                        unit_tag(ui, "rpm");
                    });
                    row(ui, "Valve diameter", |ui| {
                        num(ui, &mut p.vdia, 4);
                        unit_tag(ui, "in");
                    });
                    row(ui, "Valves per cylinder", |ui| {
                        int(ui, &mut p.n, 1, 6);
                    });
                    row(ui, "Throat", |ui| {
                        num(ui, &mut p.pct, 3);
                        unit_tag(ui, "× equiv. dia");
                    });
                    row(ui, "Speed of sound", |ui| {
                        num(ui, &mut p.sos, 3);
                        unit_tag(ui, "ft/s");
                    });
                });
                hint(ui, "Bore and stroke come from Engine.");
            });
        });
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Results", |ui| {
                grid(ui, "po", |ui| {
                    orow(ui, "Bore", a.p.block.bore.inch(), 4, "in");
                    orow(ui, "Stroke", a.p.block.stroke.inch(), 4, "in");
                    orow(ui, "Piston area", po.pa, 4, "in²");
                    orow(ui, "Total valve area", po.va, 4, "in²");
                    orow(ui, "Equivalent diameter", po.eqd, 4, "in");
                    orow(ui, "Venturi diameter", po.vd, 4, "in");
                    orow(ui, "Venturi area", po.vena, 4, "in²");
                    orow(ui, "Mean piston speed", po.mps, 2, "ft/s");
                    orow(ui, "Mean gas speed", po.gas, 2, "ft/s");
                    orow(ui, "Mach", po.mach, 4, "");
                });
            });
        });
    });
    ui.add_space(12.0);
    card(ui, "Mach", |ui| {
        let (r, p) = sense_none(ui, Vec2::new(ui.available_width(), 44.0));
        let bar = Rect::from_min_size(r.rect.min + Vec2::new(0.0, 8.0), Vec2::new(r.rect.width(), 8.0));
        p.rect_filled(bar, 4.0, FIELD);
        let x = |m: f64| bar.left() + bar.width() * (m.clamp(0.0, 1.0) as f32);
        let fill = Rect::from_min_max(bar.min, Pos2::new(x(po.mach), bar.max.y));
        p.rect_filled(fill, 4.0, if po.mach > 0.6 { SUG } else { TEAL });
        p.line_segment([Pos2::new(x(0.6), bar.top() - 4.0), Pos2::new(x(0.6), bar.bottom() + 4.0)], Stroke::new(1.0, SUG));
        p.text(
            Pos2::new(x(0.6), bar.bottom() + 6.0),
            Align2::CENTER_TOP,
            "0.6 choke onset in dyno model",
            FontId::proportional(10.5),
            DIM,
        );
        for (m, s) in [(0.0, "0"), (1.0, "1.0")] {
            p.text(Pos2::new(x(m), bar.bottom() + 6.0), if m == 0.0 { Align2::LEFT_TOP } else { Align2::RIGHT_TOP }, s, FontId::monospace(10.0), FAINT);
        }
    });
}
