use super::app::App;
use super::theme::*;
use super::w::*;
use crate::proj::Out;
use eframe::egui::{self, Color32, RichText, Ui};
use egui_plot::{Corner, Legend, Line, Plot, PlotPoint, PlotPoints, Text, VLine};

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    let d = &o.dyno;
    let pk = |x: Option<(f64, f64)>| x.map(|(v, r)| (fix(v, 1), Some(format!("@ {r:.0} rpm")))).unwrap_or(("—".into(), None));
    let (hp, hps) = pk(d.peak_hp);
    let (tq, tqs) = pk(d.peak_tq);
    let ve = d.rows.iter().max_by(|a, b| a.ve.total_cmp(&b.ve));
    tiles(
        ui,
        vec![
            ("Peak power", hp, "hp", hps),
            ("Peak torque", tq, "lb-ft", tqs),
            ("Peak VE", ve.map(|r| fix(r.ve * 100.0, 1)).unwrap_or("—".into()), "%", ve.map(|r| format!("@ {:.0} rpm", r.rpm))),
            ("Helmholtz", fix(o.pulse.h_rpm, 0), "rpm", Some(format!("{:.1} Hz", o.pulse.hz))),
        ],
    );
    ui.add_space(12.0);

    card(ui, "", |ui| {
        let hp: PlotPoints = d.rows.iter().map(|r| [r.rpm, r.hp]).collect();
        let tq: PlotPoints = d.rows.iter().map(|r| [r.rpm, r.tq]).collect();
        let marks = [(o.pulse.h_rpm, "Helmholtz"), (o.pulse.h2, "2nd"), (o.pulse.h3, "3rd"), (o.pulse.h4, "4th")];
        let (lo, hi) = (a.p.dyno.lo, a.p.dyno.hi);
        let top = d.rows.iter().map(|r| r.hp.max(r.tq)).fold(0.0, f64::max) * 1.06;
        Plot::new("pull")
            .height(340.0)
            .legend(Legend::default().position(Corner::LeftTop).background_alpha(0.0))
            .allow_scroll(false)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_boxed_zoom(false)
            .include_y(0.0)
            .x_axis_label(RichText::new("rpm").color(DIM).size(11.0))
            .label_formatter(|p| {
                let pos = match p {
                    egui_plot::HoverPosition::NearDataPoint { plot_name, position, .. } => {
                        return Some(format!("{plot_name}\n{:.1} @ {:.0} rpm", position.y, position.x));
                    }
                    egui_plot::HoverPosition::Elsewhere { position } => position,
                };
                Some(format!("{:.0} rpm", pos.x))
            })
            .show(ui, |p| {
                for (r, n) in marks {
                    if r.is_finite() && r >= lo && r <= hi {
                        p.vline(VLine::new("", r).color(Color32::from_rgba_unmultiplied(184, 140, 94, 70)).width(1.0));
                        p.text(
                            Text::new("", PlotPoint::new(r, top), RichText::new(n).size(10.0).color(BRONZE_HI))
                                .anchor(egui::Align2::LEFT_TOP),
                        );
                    }
                }
                p.line(Line::new("Power  hp", hp).color(BRONZE_HI).width(2.2));
                p.line(Line::new("Torque  lb-ft", tq).color(TEAL).width(2.2));
            });
    });
    ui.add_space(12.0);

    ui.horizontal_top(|ui| {
        let w = (ui.available_width() - 12.0) / 2.0;
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Sweep & combustion", |ui| {
                let dy = &mut a.p.dyno;
                grid(ui, "dy", |ui| {
                    row(ui, "Start", |ui| {
                        num(ui, &mut dy.lo, 0);
                        unit_tag(ui, "rpm");
                    });
                    row(ui, "End", |ui| {
                        num(ui, &mut dy.hi, 0);
                        unit_tag(ui, "rpm");
                    });
                    row(ui, "Step", |ui| {
                        num(ui, &mut dy.step, 0);
                        unit_tag(ui, "rpm");
                    });
                    row(ui, "Speed of sound", |ui| {
                        num(ui, &mut dy.sos, 1);
                        unit_tag(ui, "ft/s");
                    });
                    row(ui, "Air density", |ui| {
                        num(ui, &mut dy.rho, 6);
                        unit_tag(ui, "g/cc");
                    });
                    row(ui, "Fuel / air ratio", |ui| {
                        num(ui, &mut dy.far, 4);
                    });
                    row(ui, "IMEP at 100% VE", |ui| {
                        num(ui, &mut dy.imep, 1);
                        unit_tag(ui, "psi");
                    });
                });
                ui.add_space(4.0);
                hint(ui, "Bore, stroke and displacement come from Engine. Runner CSA comes from Intake.");
            });
        });
        ui.vertical(|ui| {
            ui.set_width(w);
            card(ui, "Pulse tuning", |ui| {
                let pt = &mut a.p.pulse;
                let po = &o.pulse;
                ui.columns(2, |c| {
                    grid(&mut c[0], "pt", |ui| {
                        row(ui, "Intake air temp", |ui| {
                            num(ui, &mut pt.iat, 1);
                            unit_tag(ui, "°F");
                        });
                        row(ui, "Rev factor", |ui| {
                            num(ui, &mut pt.rev, 2);
                        });
                        row(ui, "Eff. intake duration", |ui| {
                            num(ui, &mut pt.ecd, 1);
                            unit_tag(ui, "deg");
                        });
                        row(ui, "Gamma", |ui| {
                            num(ui, &mut pt.gamma, 3);
                        });
                        row(ui, "Trapping efficiency", |ui| {
                            num(ui, &mut pt.trap, 3);
                        });
                        orow(ui, "Air temp", po.tk, 2, "K");
                        orow(ui, "Speed of sound", po.c_ms, 2, "m/s");
                        orow(ui, "", po.c_fts, 2, "ft/s");
                    });
                    grid(&mut c[1], "pto", |ui| {
                        orow(ui, "Runner length", po.l, 3, "in");
                        orow(ui, "Mean Dh", po.dh, 4, "in");
                        orow(ui, "Effective length", po.leff, 4, "in");
                        orow(ui, "Mean runner CSA", po.csa, 4, "in²");
                        orow(ui, "Swept volume", po.vcyl, 3, "ci");
                        orow(ui, "Helmholtz", po.hz, 2, "Hz");
                        orow(ui, "", po.h_rpm, 0, "rpm");
                        orow(ui, "2nd harmonic", po.h2, 0, "rpm");
                        orow(ui, "3rd harmonic", po.h3, 0, "rpm");
                        orow(ui, "4th harmonic", po.h4, 0, "rpm");
                        orow(ui, "Mean runner Mach", po.mach, 4, "");
                        orow(ui, "Ram boost ratio", po.ram, 5, "");
                        orow(ui, "VE inertial mult.", po.ve, 5, "");
                    });
                });
            });
        });
    });
    ui.add_space(12.0);

    card(ui, "Sweep data", |ui| {
        egui::ScrollArea::horizontal().id_salt("dyx").show(ui, |ui| {
            egui::Grid::new("dyt").striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
                for h in [
                    "RPM", "PISTON FT/MIN", "PORT FT/S", "MACH Z", "CHOKE", "VE %", "AIR G/CYL", "FUEL G/CYL", "IMEP", "FMEP",
                    "BMEP", "TORQUE", "HP",
                ] {
                    head(ui, h);
                }
                ui.end_row();
                let best = d.peak_hp.map(|x| x.1);
                for r in &d.rows {
                    let c = if Some(r.rpm) == best { SUG } else { OUT };
                    val(ui, fix(r.rpm, 0), IN);
                    for (v, dd) in [
                        (r.mps, 1),
                        (r.vel, 2),
                        (r.z, 4),
                        (r.choke, 3),
                        (r.ve * 100.0, 2),
                        (r.air, 4),
                        (r.fuel, 5),
                        (r.imep, 1),
                        (r.fmep, 1),
                        (r.bmep, 1),
                        (r.tq, 1),
                    ] {
                        out(ui, v, dd);
                    }
                    val(ui, fix(r.hp, 1), c);
                    ui.end_row();
                }
            });
        });
    });
}
