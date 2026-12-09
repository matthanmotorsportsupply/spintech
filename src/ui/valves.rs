use super::app::{App, VTab};
use super::theme::*;
use super::w::*;
use crate::proj::Out;
use crate::units::Dim;
use crate::valve::{Mat, Seat, Side, Valve, ValveOut};
use eframe::egui::{self, Align2, FontId, Pos2, RichText, Shape, Stroke, Ui, Vec2};

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    seg(ui, &mut a.vtab, &[(VTab::In, "Intake valve"), (VTab::Ex, "Exhaust valve"), (VTab::Seats, "Seats")]);
    ui.add_space(10.0);
    let ctx = ui.ctx().clone();
    match a.vtab {
        VTab::In => valve(ui, &ctx, &mut a.p.vin, &o.vin, Side::In),
        VTab::Ex => valve(ui, &ctx, &mut a.p.vex, &o.vex, Side::Ex),
        VTab::Seats => seats(ui, &mut a.p.sin, &mut a.p.sex),
    }
}

fn drow(ui: &mut Ui, id: &str, name: &str, d: &mut Dim) {
    lbl(ui, name);
    ui.horizontal(|ui| dim(ui, id, d, 4));
    conv(ui, d.mm(), 4);
    conv(ui, d.inch(), 5);
    ui.end_row();
}

fn arow(ui: &mut Ui, name: &str, v: &mut f64) {
    lbl(ui, name);
    ui.horizontal(|ui| {
        num(ui, v, 2);
        unit_tag(ui, "deg");
    });
    conv(ui, v.to_radians(), 5);
    val(ui, "rad", FAINT);
    ui.end_row();
}

fn mat(ui: &mut Ui, id: &str, m: &mut Mat) {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(IN);
        egui::ComboBox::from_id_salt(id).width(110.0).selected_text(m.tag()).show_ui(ui, |ui| {
            for x in Mat::ALL {
                ui.selectable_value(m, x, x.tag());
            }
        });
    });
}

fn valve(ui: &mut Ui, ctx: &egui::Context, v: &mut Valve, vo: &ValveOut, side: Side) {
    tiles(
        ui,
        vec![
            ("Net volume", fix(vo.vol, 1), "mm³", Some(format!("{:.4} in³", vo.vol / 16387.064))),
            ("Calculated mass", fix(vo.calc, 2), "g", Some(format!("{} at {} g/mm³", v.mat.tag(), v.mat.rho()))),
            ("Valve mass used", fix(vo.mass, 2), "g", Some(if v.use_ovr { "override".into() } else { "calculated".into() })),
            ("With retainer + locks", fix(vo.total, 2), "g", None),
        ],
    );
    ui.add_space(12.0);

    let lw = 520.0;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(lw);
            card(ui, "Geometry", |ui| {
                egui::Grid::new("vg").num_columns(4).striped(true).spacing([20.0, 5.0]).show(ui, |ui| {
                    head(ui, "PARAMETER");
                    head(ui, "VALUE");
                    head(ui, "MM");
                    head(ui, "IN");
                    ui.end_row();
                    drow(ui, "oal", "Overall length", &mut v.oal);
                    drow(ui, "hd", "Head diameter", &mut v.head);
                    drow(ui, "sd", "Stem diameter", &mut v.stem);
                    drow(ui, "tl", "Tip length", &mut v.tip);
                    drow(ui, "gr", "Groove radius", &mut v.groove);
                    drow(ui, "cl", "Cut length", &mut v.cutl);
                    drow(ui, "cd", "Cut diameter", &mut v.cutd);
                    drow(ui, "dd", "Dish diameter", &mut v.dishd);
                    drow(ui, "dh", "Dish depth", &mut v.dishh);
                    drow(ui, "rd", "Underhead radius", &mut v.rad);
                    drow(ui, "mg", "Margin", &mut v.margin);
                    drow(ui, "sw", "Seat width", &mut v.seatw);
                    drow(ui, "bw", "Back width", &mut v.backw);
                    arow(ui, "Seat angle", &mut v.seat_a);
                    arow(ui, "Back angle", &mut v.back_a);
                    arow(ui, "Back angle 2", &mut v.back_a2);
                });
            });
            ui.add_space(10.0);
            card(ui, "Material & hardware", |ui| {
                grid(ui, "vm", |ui| {
                    row(ui, "Material", |ui| {
                        mat(ui, "mat", &mut v.mat);
                        val(ui, format!("{} g/mm³", v.mat.rho()), CONV);
                    });
                    row(ui, "Retainer", |ui| {
                        num(ui, &mut v.ret, 2);
                        unit_tag(ui, "g");
                    });
                    row(ui, "Locks (2) + lash cap", |ui| {
                        num(ui, &mut v.locks, 2);
                        unit_tag(ui, "g");
                    });
                    row(ui, "Valve weight", |ui| {
                        seg(ui, &mut v.use_ovr, &[(false, "Calculated"), (true, "Override")]);
                    });
                    row(ui, "Override weight", |ui| {
                        num(ui, &mut v.ovr, 2);
                        unit_tag(ui, "g");
                    });
                });
            });
        });

        ui.vertical(|ui| {
            card(ui, "Profile", |ui| draw(ui, v, side));
            ui.add_space(10.0);
            card(ui, "Volume build-up", |ui| {
                egui::Grid::new("vb").striped(true).spacing([24.0, 4.0]).show(ui, |ui| {
                    head(ui, "FEATURE");
                    head(ui, "");
                    head(ui, "MM³");
                    ui.end_row();
                    for p in &vo.parts {
                        lbl(ui, p.name);
                        val(ui, if p.add { "+" } else { "−" }, if p.add { OUT } else { UNIT });
                        out(ui, p.v, 2);
                        ui.end_row();
                    }
                    lbl(ui, "Net");
                    val(ui, "=", DIM);
                    val(ui, fix(vo.vol, 2), SUG);
                    ui.end_row();
                });
            });
            ui.add_space(10.0);
            card(ui, "Fusion 360", |ui| {
                hint(ui, "User parameters in mm and degrees, ready for import.");
                ui.horizontal(|ui| {
                    if btn(ui, "Export parameters").clicked() {
                        let name = if side == Side::In { "intake_valve.csv" } else { "exhaust_valve.csv" };
                        if let Some(f) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(name).save_file() {
                            let _ = std::fs::write(f, v.fusion());
                        }
                    }
                    if btn(ui, "Copy").clicked() {
                        ctx.copy_text(v.fusion());
                    }
                });
            });
        });
    });
}

fn draw(ui: &mut Ui, v: &Valve, side: Side) {
    let (head, margin, sw, bw) = (v.head.mm(), v.margin.mm(), v.seatw.mm(), v.backw.mm());
    let (stem, r, oal, cl, cd) = (v.stem.mm(), v.rad.mm(), v.oal.mm(), v.cutl.mm(), v.cutd.mm());
    let (a1, a2) = (v.back_a.to_radians(), v.back_a2.to_radians());
    let s45 = 45f64.to_radians().sin();
    let ds = head - 2.0 * sw * 45f64.to_radians().cos();

    let mut pts: Vec<(f64, f64)> = vec![(0.0, head / 2.0), (margin, head / 2.0)];
    let mut z = margin + sw * s45;
    pts.push((z, ds / 2.0));
    match side {
        Side::In => {
            let db = ds - 2.0 * bw * a1.cos();
            let dt = stem + 2.0 * r * (1.0 - a2.sin());
            z += bw * a1.sin();
            pts.push((z, db / 2.0));
            z += (db - dt) / 2.0 * a2.tan();
            pts.push((z, dt / 2.0));
            let zf = z + r * a2.cos();
            for k in 1..=8 {
                let t = k as f64 / 8.0;
                let e = 1.0 - (1.0 - t).powi(2);
                pts.push((z + (zf - z) * t, dt / 2.0 + (stem / 2.0 - dt / 2.0) * e));
            }
            z = zf;
        }
        Side::Ex => {
            z += (ds - stem) / 2.0 * a1.tan();
            pts.push((z, stem / 2.0));
        }
    }
    let zc = (oal - cl).max(z);
    pts.push((zc, stem / 2.0));
    pts.push((zc, cd / 2.0));
    pts.push((oal, cd / 2.0));

    let h = 170.0;
    let (resp, p) = sense_none(ui, Vec2::new(ui.available_width(), h + 30.0));
    let rect = resp.rect.shrink2(Vec2::new(16.0, 12.0));
    let sc = ((rect.width() as f64 - 20.0) / oal.max(1.0)).min((h as f64 - 10.0) / head.max(1.0)) as f32;
    let x0 = rect.left() + 10.0;
    let cy = rect.top() + h / 2.0;
    let map = |z: f64, r: f64| Pos2::new(x0 + z as f32 * sc, cy - r as f32 * sc);
    let mut outline: Vec<Pos2> = pts.iter().map(|&(z, r)| map(z, r)).collect();
    outline.extend(pts.iter().rev().map(|&(z, r)| map(z, -r)));
    outline.push(map(0.0, head / 2.0));

    let dash = Stroke::new(1.0, LINE_HI);
    p.extend(Shape::dashed_line(&[map(-2.0, 0.0), map(oal + 2.0, 0.0)], dash, 6.0, 4.0));
    p.add(Shape::line(outline, Stroke::new(1.6, BRONZE_HI)));

    let dd = v.dishd.mm() / 2.0;
    let dh = v.dishh.mm();
    if dd > 0.0 && dh > 0.0 {
        let dish: Vec<Pos2> = (0..=16)
            .map(|k| {
                let y = -dd + 2.0 * dd * k as f64 / 16.0;
                map(dh * (1.0 - (y / dd).powi(2)), y)
            })
            .collect();
        p.add(Shape::line(dish, Stroke::new(1.0, TEAL)));
    }

    let by = cy + (head / 2.0) as f32 * sc + 18.0;
    let l = map(0.0, 0.0).x;
    let rr = map(oal, 0.0).x;
    p.line_segment([Pos2::new(l, by), Pos2::new(rr, by)], Stroke::new(1.0, DIM));
    for x in [l, rr] {
        p.line_segment([Pos2::new(x, by - 4.0), Pos2::new(x, by + 4.0)], Stroke::new(1.0, DIM));
    }
    p.text(
        Pos2::new((l + rr) / 2.0, by - 2.0),
        Align2::CENTER_BOTTOM,
        format!("{oal:.2} mm"),
        FontId::monospace(10.5),
        CONV,
    );
    p.text(
        map(0.0, head / 2.0) + Vec2::new(4.0, -4.0),
        Align2::LEFT_BOTTOM,
        format!("Ø{head:.2}"),
        FontId::monospace(10.5),
        CONV,
    );
}

fn srow(ui: &mut Ui, id: &str, name: &str, a: &mut Dim, b: &mut Dim) {
    lbl(ui, name);
    ui.horizontal(|ui| dim(ui, ("si", id), a, 4));
    conv(ui, a.mm(), 4);
    conv(ui, a.inch(), 5);
    ui.horizontal(|ui| dim(ui, ("se", id), b, 4));
    conv(ui, b.mm(), 4);
    conv(ui, b.inch(), 5);
    ui.end_row();
}

fn sarow(ui: &mut Ui, name: &str, a: &mut f64, b: &mut f64) {
    lbl(ui, name);
    for v in [a, b] {
        ui.horizontal(|ui| {
            num(ui, v, 2);
            unit_tag(ui, "deg");
        });
        conv(ui, v.to_radians(), 5);
        val(ui, "rad", FAINT);
    }
    ui.end_row();
}

fn seats(ui: &mut Ui, i: &mut Seat, e: &mut Seat) {
    card(ui, "Seat geometry", |ui| {
        egui::Grid::new("sg").num_columns(7).striped(true).spacing([18.0, 5.0]).show(ui, |ui| {
            for h in ["PARAMETER", "INTAKE", "MM", "IN", "EXHAUST", "MM", "IN"] {
                head(ui, h);
            }
            ui.end_row();
            srow(ui, "oal", "Overall length", &mut i.oal, &mut e.oal);
            srow(ui, "hd", "Head diameter", &mut i.head, &mut e.head);
            srow(ui, "mg", "Margin", &mut i.margin, &mut e.margin);
            srow(ui, "tl", "Tip length", &mut i.tip, &mut e.tip);
            srow(ui, "rd", "Radius", &mut i.rad, &mut e.rad);
            sarow(ui, "Seat angle", &mut i.seat_a, &mut e.seat_a);
            sarow(ui, "Back angle", &mut i.back_a, &mut e.back_a);
            sarow(ui, "Back angle 2", &mut i.back_a2, &mut e.back_a2);
            srow(ui, "sw", "Seat width", &mut i.seatw, &mut e.seatw);
            srow(ui, "bw", "Back width", &mut i.backw, &mut e.backw);
            srow(ui, "dd", "Dish diameter", &mut i.dishd, &mut e.dishd);
            srow(ui, "dh", "Dish depth", &mut i.dishh, &mut e.dishh);
            srow(ui, "gr", "Groove radius", &mut i.groove, &mut e.groove);
            srow(ui, "cl", "Cut length", &mut i.cutl, &mut e.cutl);
            srow(ui, "cd", "Cut diameter", &mut i.cutd, &mut e.cutd);
            srow(ui, "sd", "Stem diameter", &mut i.stem, &mut e.stem);
            lbl(ui, "Material");
            mat(ui, "smi", &mut i.mat);
            conv(ui, i.mat.rho(), 4);
            val(ui, "g/mm³", FAINT);
            mat(ui, "sme", &mut e.mat);
            conv(ui, e.mat.rho(), 4);
            val(ui, "g/mm³", FAINT);
            ui.end_row();
        });
    });
    let _ = RichText::new("");
}
