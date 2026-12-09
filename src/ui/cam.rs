use super::app::{App, Side};
use super::theme::*;
use super::w::*;
use crate::cam::PTS;
use crate::proj::Out;
use eframe::egui::{self, RichText, Ui};
use egui_plot::{Corner, Legend, Line, LineStyle, Plot, PlotPoints};

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    ui.horizontal(|ui| {
        seg(ui, &mut a.cam, &[(Side::In, "Intake"), (Side::Ex, "Exhaust")]);
    });
    ui.add_space(10.0);

    let (c, co) = match a.cam {
        Side::In => (&mut a.p.cin, &o.cin),
        Side::Ex => (&mut a.p.cex, &o.cex),
    };
    let none = || "—".to_string();
    tiles(
        ui,
        vec![
            ("Max lift", fix(co.max_mm, 3), "mm", Some(format!("{:.4} in", co.max_in))),
            ("Advertised", if co.adv_dur > 0.0 { fix(co.adv_dur, 2) } else { none() }, "deg", Some("at 0.006 in".into())),
            ("Duration", if co.dur50 > 0.0 { fix(co.dur50, 2) } else { none() }, "deg", Some("at 0.050 in".into())),
            ("Centerline", co.cl.map(|v| fix(v, 1)).unwrap_or_else(none), "deg", None),
            (
                "LSA",
                o.lsa.map(|v| fix(v, 1)).unwrap_or_else(none),
                "deg",
                Some(if o.lsa.is_some() { "intake + exhaust".into() } else { "needs both profiles".into() }),
            ),
        ],
    );
    ui.add_space(12.0);

    let lw = 360.0;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(lw);
            card(ui, "Lift table", |ui| {
                ui.horizontal(|ui| {
                    lbl(ui, "Lift unit");
                    let old = c.u;
                    if len_unit(ui, "camu", &mut c.u) {
                        for v in c.lift.iter_mut() {
                            *v = crate::units::len(*v, old, c.u);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if btn(ui, "Paste").on_hover_text("Paste 72 values, 0° to 355°").clicked() {
                            a.paste = Some(String::new());
                        }
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().id_salt("lt").max_height(560.0).show(ui, |ui| {
                    egui::Grid::new("lift").striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
                        head(ui, "DEG");
                        head(ui, "LIFT");
                        head(ui, "MM");
                        head(ui, "IN");
                        head(ui, "NET MM");
                        ui.end_row();
                        for i in 0..PTS {
                            val(ui, format!("{:>3}", i * 5), LBL);
                            num_w(ui, &mut c.lift[i], 4, 64.0);
                            conv(ui, co.mm[i], 3);
                            conv(ui, co.inch[i], 4);
                            out(ui, co.net_mm[i], 3);
                            ui.end_row();
                        }
                    });
                });
            });
        });

        ui.vertical(|ui| {
            card(ui, "", |ui| {
                let g: PlotPoints = co.gross.iter().enumerate().map(|(d, v)| [d as f64, *v]).collect();
                let n: PlotPoints = co.net.iter().enumerate().map(|(d, v)| [d as f64, *v]).collect();
                Plot::new("camp")
                    .height(300.0)
                    .legend(Legend::default().position(Corner::RightTop).background_alpha(0.0))
                    .allow_scroll(false)
                    .allow_drag(false)
                    .allow_zoom(false)
                    .allow_boxed_zoom(false)
                    .include_y(0.0)
                    .include_x(0.0)
                    .include_x(360.0)
                    .x_axis_label(RichText::new("cam deg").color(DIM).size(11.0))
                    .y_axis_label(RichText::new("in").color(DIM).size(11.0))
                    .show(ui, |p| {
                        p.line(Line::new("Cam lift", g).color(LINE_HI).width(1.5).style(LineStyle::dashed_dense()));
                        p.line(Line::new("Net valve lift", n).color(TEAL).width(2.2));
                    });
            });
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                let w = (ui.available_width() - 10.0) / 2.0;
                ui.vertical(|ui| {
                    ui.set_width(w);
                    card(ui, "Setup", |ui| {
                        grid(ui, "cs", |ui| {
                            row(ui, "Advance (+) / retard (−)", |ui| {
                                num(ui, &mut c.adv, 2);
                                unit_tag(ui, "deg");
                            });
                            row(ui, "Rocker ratio", |ui| {
                                num(ui, &mut c.rocker, 3);
                                unit_tag(ui, ": 1");
                            });
                            row(ui, "Test rpm", |ui| {
                                num(ui, &mut c.rpm, 0);
                                unit_tag(ui, "rpm");
                            });
                            row(ui, "Probe angle", |ui| {
                                num(ui, &mut c.probe, 1);
                                unit_tag(ui, "deg");
                            });
                        });
                    });
                    ui.add_space(10.0);
                    card(ui, "At probe angle", |ui| {
                        grid(ui, "cp", |ui| {
                            orow(ui, "VVT advance at test rpm", co.vvt, 2, "deg");
                            orow(ui, "Valve lift", co.probe, 5, "in");
                            orow(ui, "Curtain area", co.curtain, 5, "in²");
                            orow(ui, "Valve lift with VVT", co.probe_vvt, 5, "in");
                            orow(ui, "Curtain area with VVT", co.curtain_vvt, 5, "in²");
                        });
                        hint(ui, "Curtain uses the valve head diameter from Valves.");
                    });
                });
                ui.vertical(|ui| {
                    ui.set_width(w);
                    card(ui, "VVT map", |ui| {
                        egui::Grid::new("vvt").striped(true).spacing([16.0, 3.0]).show(ui, |ui| {
                            head(ui, "RPM");
                            head(ui, "ADVANCE DEG");
                            ui.end_row();
                            for (r, d) in c.vvt.iter_mut() {
                                num(ui, r, 0);
                                num(ui, d, 2);
                                ui.end_row();
                            }
                        });
                        hint(ui, "Uses the row at or below the test rpm.");
                    });
                });
            });
        });
    });

    let mut close = false;
    if let Some(txt) = a.paste.as_mut() {
        egui::Window::new("Paste lift values")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                hint(ui, "One value per 5°, starting at 0°. Spaces, commas, tabs or new lines.");
                ui.add(egui::TextEdit::multiline(txt).desired_rows(12).desired_width(360.0).font(mono(12.0)));
                let vals: Vec<f64> = txt
                    .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == ';')
                    .filter(|s| !s.is_empty())
                    .filter_map(|s| s.parse().ok())
                    .collect();
                ui.horizontal(|ui| {
                    let ok = vals.len() == PTS;
                    ui.label(RichText::new(format!("{} of {PTS}", vals.len())).color(if ok { OUT } else { SUG }).size(11.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(ok, egui::Button::new("Apply")).clicked() {
                            c.lift = vals.clone();
                            close = true;
                        }
                        if btn(ui, "Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            });
    }
    if close {
        a.paste = None;
    }
}
