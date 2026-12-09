use super::app::App;
use super::theme::*;
use super::w::*;
use crate::proj::Out;
use crate::units::{len, vol, Cap, Dim, Len, Vol};
use eframe::egui::{self, Align2, FontId, Pos2, Rect, RichText, Stroke, Ui, Vec2};

fn lrow(ui: &mut Ui, i: usize, name: &str, d: &mut Dim, s: Option<f64>, cu: &mut Len) {
    lbl(ui, name);
    ui.horizontal(|ui| dim(ui, ("bu", i), d, 4));
    match s {
        Some(v) => {
            if sug(ui, len(v, Len::In, d.u), 4) {
                d.v = len(v, Len::In, d.u);
            }
        }
        None => {
            val(ui, "", FAINT);
        }
    }
    ui.horizontal(|ui| {
        conv(ui, len(d.inch(), Len::In, *cu), 4);
        len_unit(ui, ("bc", i), cu);
    });
    ui.end_row();
}

fn vrow(ui: &mut Ui, i: usize, name: &str, c: &mut Cap, s: f64, cu: &mut Vol) {
    lbl(ui, name);
    ui.horizontal(|ui| cap(ui, ("vu", i), c, 3));
    if sug(ui, vol(s, Vol::Cid, c.u), 3) {
        c.v = vol(s, Vol::Cid, c.u);
    }
    ui.horizontal(|ui| {
        conv(ui, c.cid() * cu.per_cid(), 3);
        vol_unit(ui, ("vc", i), cu);
    });
    ui.end_row();
}

pub fn show(a: &mut App, ui: &mut Ui, o: &Out) {
    let bo = &o.block;
    let l = bo.disp * Vol::L.per_cid();
    tiles(
        ui,
        vec![
            ("Displacement", fix(l, 3), "L", Some(format!("{:.1} ci  ·  {:.0} cc", bo.disp, bo.disp * crate::units::CC_PER_CID))),
            ("Per cylinder", fix(bo.per * crate::units::CC_PER_CID, 1), "cc", Some(format!("{:.2} ci", bo.per))),
            ("Compression", fix(bo.cr, 2), ": 1", Some(format!("target {}:1", trim(a.p.block.want_cr, 2)))),
            ("Deck height", fix(bo.deck, 4), "in", Some(format!("{:.2} mm", bo.deck * 25.4))),
        ],
    );
    ui.add_space(12.0);

    let right = 330.0;
    let left = ui.available_width() - right - 12.0;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(left);
            card(ui, "Block & rotating assembly", |ui| {
                let b = &mut a.p.block;
                let s = bo.sug.clone();
                let lc = &mut a.lconv;
                let vc = &mut a.vconv;
                egui::Grid::new("block").num_columns(4).spacing([22.0, 5.0]).striped(true).show(ui, |ui| {
                    head(ui, "PARAMETER");
                    head(ui, "VALUE");
                    head(ui, "SUGGESTED");
                    head(ui, "CONVERSION");
                    ui.end_row();
                    lrow(ui, 0, "Bore", &mut b.bore, Some(s.bore), &mut lc[0]);
                    lrow(ui, 1, "Stroke", &mut b.stroke, Some(s.stroke), &mut lc[1]);
                    lrow(ui, 2, "Gasket bore", &mut b.gbore, Some(s.gbore), &mut lc[2]);
                    lrow(ui, 3, "Gasket thickness", &mut b.gthk, Some(s.gthk), &mut lc[3]);
                    lrow(ui, 4, "Piston to deck", &mut b.p2d, Some(s.p2d), &mut lc[4]);
                    lrow(ui, 5, "Compression height", &mut b.comph, Some(s.comph), &mut lc[5]);
                    lrow(ui, 6, "Wrist pin diameter", &mut b.pin, None, &mut lc[6]);
                    lrow(ui, 7, "Rod length", &mut b.rod, Some(s.rod), &mut lc[7]);
                    lrow(ui, 8, "Rod journal", &mut b.rodj, None, &mut lc[8]);
                    lrow(ui, 9, "Rod journal width", &mut b.rodjw, None, &mut lc[9]);
                    lrow(ui, 10, "Main journal", &mut b.mainj, None, &mut lc[10]);
                    lrow(ui, 11, "Main journal width", &mut b.mainjw, None, &mut lc[11]);
                    lrow(ui, 12, "Bore spacing", &mut b.bspace, Some(s.bspace), &mut lc[12]);
                    lrow(ui, 13, "Deck height", &mut b.deck, Some(s.deck), &mut lc[13]);
                    vrow(ui, 0, "Chamber volume", &mut b.chamber, s.chamber, &mut vc[0]);
                    vrow(ui, 1, "Piston volume", &mut b.piston, s.piston, &mut vc[1]);

                    lbl(ui, "Bank angle");
                    ui.horizontal(|ui| {
                        num(ui, &mut b.bank, 1);
                        unit_tag(ui, "deg");
                    });
                    if sug(ui, s.bank, 0) {
                        b.bank = s.bank;
                    }
                    ui.horizontal(|ui| {
                        conv(ui, b.bank.to_radians(), 5);
                        unit_tag(ui, "rad");
                    });
                    ui.end_row();

                    lbl(ui, "Banks");
                    int(ui, &mut b.banks, 1, 4);
                    if sug(ui, s.banks as f64, 0) {
                        b.banks = s.banks;
                    }
                    val(ui, "", FAINT);
                    ui.end_row();

                    lbl(ui, "Cylinders");
                    int(ui, &mut b.cyl, 1, 24);
                    val(ui, "", FAINT);
                    val(ui, "", FAINT);
                    ui.end_row();
                });
            });
        });

        ui.vertical(|ui| {
            ui.set_width(right);
            card(ui, "Targets", |ui| {
                let b = &mut a.p.block;
                grid(ui, "tgt", |ui| {
                    row(ui, "Displacement", |ui| cap(ui, "want", &mut b.want, 3));
                    row(ui, "Compression", |ui| {
                        num(ui, &mut b.want_cr, 2);
                        unit_tag(ui, ": 1");
                    });
                });
                ui.add_space(2.0);
                hint(ui, "Suggested values solve back from these targets.");
            });
            ui.add_space(10.0);
            card(ui, "Actual", |ui| {
                let c = crate::units::CC_PER_CID;
                grid(ui, "act", |ui| {
                    orow(ui, "Displacement", bo.disp * c / 1000.0, 4, "L");
                    orow(ui, "", bo.disp, 2, "ci");
                    orow(ui, "Per cylinder", bo.per * c / 1000.0, 4, "L");
                    orow(ui, "Clearance volume", bo.clear * c, 2, "cc");
                    orow(ui, "Compression", bo.cr, 3, ": 1");
                    orow(ui, "Deck height", bo.deck, 4, "in");
                });
            });
            ui.add_space(10.0);
            card(ui, "Deck stack", |ui| stack(ui, a, o));
        });
    });
}

fn stack(ui: &mut Ui, a: &App, o: &Out) {
    let b = &a.p.block;
    let segs = [
        ("½ stroke", b.stroke.inch() / 2.0, BRONZE),
        ("Rod length", b.rod.inch(), rgb(122, 96, 70)),
        ("Compression height", b.comph.inch(), rgb(40, 128, 120)),
        ("Piston to deck", b.p2d.inch(), TEAL),
    ];
    let total = o.block.deck;
    let want = b.deck.inch();
    let (r, p) = sense_none(ui, Vec2::new(ui.available_width(), 30.0));
    let bar = Rect::from_min_size(r.rect.min + Vec2::new(0.0, 6.0), Vec2::new(r.rect.width(), 14.0));
    p.rect_filled(bar, 2.0, FIELD);
    let sc = bar.width() / total.max(want).max(1e-6) as f32;
    let mut x = bar.left();
    for (_, v, c) in segs {
        let w = v.max(0.0) as f32 * sc;
        p.rect_filled(Rect::from_min_size(Pos2::new(x, bar.top()), Vec2::new(w, bar.height())), 0.0, c);
        x += w;
        if w > 0.5 {
            p.line_segment([Pos2::new(x, bar.top()), Pos2::new(x, bar.bottom())], Stroke::new(1.0, CARD));
        }
    }
    let wx = bar.left() + want as f32 * sc;
    p.line_segment([Pos2::new(wx, bar.top() - 5.0), Pos2::new(wx, bar.bottom() + 5.0)], Stroke::new(1.5, SUG));
    p.text(Pos2::new(bar.left(), bar.bottom() + 3.0), Align2::LEFT_TOP, "crank", FontId::proportional(9.5), FAINT);
    p.text(Pos2::new(wx, bar.bottom() + 3.0), Align2::RIGHT_TOP, "deck", FontId::proportional(9.5), SUG);
    ui.add_space(4.0);
    egui::Grid::new("stack").num_columns(3).spacing([10.0, 4.0]).show(ui, |ui| {
        for (n, v, c) in segs {
            let (r, p) = sense_none(ui, Vec2::new(10.0, 10.0));
            p.rect_filled(r.rect, 2.0, c);
            lbl(ui, n);
            out(ui, v, 4);
            ui.end_row();
        }
        ui.label("");
        lbl(ui, "Stack");
        out(ui, total, 4);
        ui.end_row();
        ui.label("");
        lbl(ui, "Block deck");
        val(ui, fix(want, 4), IN);
        ui.end_row();
    });
    let d = total - want;
    if d.abs() > 1e-4 {
        ui.label(RichText::new(format!("Stack is {:+.4} in from the block deck", d)).color(SUG).size(11.5));
    }
}

fn rgb(r: u8, g: u8, b: u8) -> egui::Color32 {
    egui::Color32::from_rgb(r, g, b)
}
