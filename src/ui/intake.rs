use super::app::App;
use super::theme::*;
use super::w::*;
use crate::proj::Out;
use crate::tract::{Lift, Stn};
use eframe::egui::{self, RichText, Ui};
use egui_plot::{Corner, Legend, Line, Plot, PlotPoints};

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    let t = &o.tract;
    tiles(
        ui,
        vec![
            ("Runner length", fix(t.len, 2), "in", None),
            ("Min CSA", fix(t.min, 4), "in²", Some(format!("choke at {} in", trim(t.choke, 2)))),
            ("Max CSA", fix(t.max, 4), "in²", None),
            ("Taper", fix(t.taper * 100.0, 2), "%", Some(format!("{:.2}° · {:.3} %/in", t.angle, t.rate * 100.0))),
            ("Peak Mach", fix(t.stns.iter().map(|s| s.mach).fold(0.0, f64::max), 4), "", Some(format!("at {:.0} rpm", a.p.tract.rpm))),
        ],
    );
    ui.add_space(12.0);

    ui.horizontal_top(|ui| {
        let w = 340.0;
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Operating point", |ui| {
                let tr = &mut a.p.tract;
                grid(ui, "op", |ui| {
                    row(ui, "Engine speed", |ui| {
                        num(ui, &mut tr.rpm, 0);
                        unit_tag(ui, "rpm");
                    });
                    row(ui, "Speed of sound", |ui| {
                        num(ui, &mut tr.sos, 1);
                        unit_tag(ui, "ft/s");
                    });
                    orow(ui, "Piston area", t.pa, 4, "in²");
                    orow(ui, "Mean piston speed", t.mps, 2, "ft/s");
                });
            });
        });
        ui.vertical(|ui| {
            card(ui, "", |ui| {
                let csa: PlotPoints = a.p.tract.stns.iter().zip(&t.stns).map(|(s, r)| [s.x, r.csa]).collect();
                let m: PlotPoints = a.p.tract.stns.iter().zip(&t.stns).map(|(s, r)| [s.x, r.mach * 10.0]).collect();
                Plot::new("tr")
                    .height(150.0)
                    .legend(Legend::default().position(Corner::RightTop).background_alpha(0.0))
                    .allow_scroll(false)
                    .allow_drag(false)
                    .allow_zoom(false)
                    .allow_boxed_zoom(false)
                    .include_y(0.0)
                    .x_axis_label(RichText::new("station in").color(DIM).size(11.0))
                    .show(ui, |p| {
                        p.line(Line::new("CSA  in²", csa).color(BRONZE_HI).width(2.0));
                        p.line(Line::new("Mach × 10", m).color(TEAL).width(2.0));
                    });
            });
        });
    });
    ui.add_space(12.0);

    card(ui, "Runner stations", |ui| {
        let tr = &mut a.p.tract;
        let mut del = None;
        egui::ScrollArea::horizontal().id_salt("stx").show(ui, |ui| {
            egui::Grid::new("stn").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                for h in [
                    "STATION IN", "SECTION", "H", "W", "R TL", "R TR", "R BL", "R BR", "CSA OVERRIDE", "DEDUCT", "NET CSA",
                    "ACTIVE CSA", "PERIMETER", "DH", "FT/S", "MACH", "",
                ] {
                    head(ui, h);
                }
                ui.end_row();
                for (i, (s, r)) in tr.stns.iter_mut().zip(&t.stns).enumerate() {
                    num_w(ui, &mut s.x, 3, 58.0);
                    ui.scope(|ui| {
                        ui.visuals_mut().override_text_color = Some(LBL);
                        ui.add_sized([92.0, 22.0], egui::TextEdit::singleline(&mut s.tag));
                    });
                    num_w(ui, &mut s.h, 3, 54.0);
                    num_w(ui, &mut s.w, 3, 54.0);
                    for k in 0..4 {
                        num_w(ui, &mut s.r[k], 3, 46.0);
                    }
                    opt(ui, ("ov", i), &mut s.ovr, 70.0);
                    out(ui, r.ded, 4);
                    out(ui, r.net, 4);
                    val(ui, fix(r.csa, 4), if s.ovr.is_some() { SUG } else { OUT });
                    out(ui, r.per, 4);
                    out(ui, r.dh, 4);
                    out(ui, r.vel, 1);
                    out(ui, r.mach, 4);
                    if ui.small_button(RichText::new("×").size(15.0).color(FAINT)).on_hover_text("Remove station").clicked() {
                        del = Some(i);
                    }
                    ui.end_row();
                }
            });
        });
        if let Some(i) = del {
            tr.stns.remove(i);
        }
        ui.add_space(4.0);
        if btn(ui, "Add station").clicked() {
            let n = tr.stns.last().cloned().map(|mut s| {
                s.x += 0.5;
                s.ovr = None;
                s
            });
            tr.stns.push(n.unwrap_or(Stn { x: 0.0, tag: "Runner".into(), h: 1.0, w: 1.0, r: [0.0; 4], ovr: None }));
        }
        hint(ui, "Leave override blank to use the rounded-rectangle CSA.");
    });
    ui.add_space(12.0);

    ui.horizontal_top(|ui| {
        let w = 340.0;
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Flow bench setup", |ui| {
                let tr = &mut a.p.tract;
                grid(ui, "fb", |ui| {
                    row(ui, "Valve diameter", |ui| {
                        num(ui, &mut tr.od, 4);
                        unit_tag(ui, "in");
                    });
                    row(ui, "Stem diameter", |ui| {
                        num(ui, &mut tr.stem, 4);
                        unit_tag(ui, "in");
                    });
                    row(ui, "Throat diameter", |ui| {
                        num(ui, &mut tr.throat, 4);
                        unit_tag(ui, "in");
                    });
                    row(ui, "Seat angle", |ui| {
                        num(ui, &mut tr.seat_a, 1);
                        unit_tag(ui, "deg");
                    });
                    row(ui, "Cd", |ui| {
                        num(ui, &mut tr.cd, 3);
                    });
                    row(ui, "Flow constant (calc)", |ui| {
                        num(ui, &mut tr.k_calc, 2);
                    });
                    row(ui, "Flow constant (theory)", |ui| {
                        num(ui, &mut tr.k_theo, 2);
                    });
                    orow(ui, "Net throat flow area", t.net_throat, 4, "in²");
                    orow(ui, "Throat area", t.lifts.first().map(|l| l.throat).unwrap_or(0.0), 4, "in²");
                });
            });
        });
        ui.vertical(|ui| {
            card(ui, "Flow bench", |ui| {
                let tr = &mut a.p.tract;
                let mut del = None;
                egui::Grid::new("fl").striped(true).spacing([14.0, 3.0]).show(ui, |ui| {
                    for h in ["LIFT IN", "CURTAIN IN²", "MIN AREA", "CALC CFM", "THEORY CFM", "TESTED CFM", "CD", "Δ CALC", "Δ THEORY", ""] {
                        head(ui, h);
                    }
                    ui.end_row();
                    for (i, (l, r)) in tr.lifts.iter_mut().zip(&t.lifts).enumerate() {
                        num_w(ui, &mut l.l, 3, 60.0);
                        out(ui, r.curtain, 4);
                        out(ui, r.min, 4);
                        out(ui, r.calc, 2);
                        out(ui, r.theo, 2);
                        opt(ui, ("ft", i), &mut l.test, 70.0);
                        let p = |ui: &mut Ui, v: Option<f64>, pct: bool| match v {
                            Some(x) if pct => out(ui, x * 100.0, 1),
                            Some(x) => out(ui, x, 3),
                            None => val(ui, "—", FAINT),
                        };
                        p(ui, r.cd, false);
                        p(ui, r.d_calc, true);
                        p(ui, r.d_theo, true);
                        if ui.small_button(RichText::new("×").size(15.0).color(FAINT)).clicked() {
                            del = Some(i);
                        }
                        ui.end_row();
                    }
                });
                if let Some(i) = del {
                    tr.lifts.remove(i);
                }
                ui.add_space(4.0);
                if btn(ui, "Add lift").clicked() {
                    let l = tr.lifts.last().map(|l| l.l + 0.05).unwrap_or(0.05);
                    tr.lifts.push(Lift { l, test: None });
                }
                hint(ui, "Δ columns are percent. Enter tested CFM from the bench to get the real Cd.");
            });
        });
    });
}
