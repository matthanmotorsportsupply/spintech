use super::theme::*;
use crate::units::{Cap, Dim, Len, Vol};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Response, RichText, Sense, Stroke, Ui, Vec2,
};

pub fn trim(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let s = format!("{:.*}", d, v);
    if s.contains('.') {
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if s == "-0" { "0".into() } else { s.into() }
    } else {
        s
    }
}

pub fn fix(v: f64, d: usize) -> String {
    if v.is_finite() { format!("{:.*}", d, v) } else { "—".into() }
}

pub fn card<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 12 })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if !title.is_empty() {
                ui.label(RichText::new(title.to_uppercase()).size(10.5).color(DIM).family(bold()));
                ui.add_space(4.0);
            }
            add(ui)
        })
        .inner
}

pub fn lbl(ui: &mut Ui, s: &str) -> Response {
    ui.label(RichText::new(s).color(LBL))
}

pub fn head(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(10.5).color(FAINT).family(bold()));
}

pub fn num(ui: &mut Ui, v: &mut f64, d: usize) -> Response {
    num_w(ui, v, d, 84.0)
}

pub fn num_w(ui: &mut Ui, v: &mut f64, d: usize, w: f32) -> Response {
    let speed = (v.abs() * 0.002).max(10f64.powi(-(d as i32)));
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(IN);
        ui.style_mut().override_font_id = Some(mono(12.5));
        ui.add_sized(
            [w, 22.0],
            egui::DragValue::new(v).speed(speed).custom_formatter(move |x, _| trim(x, d)),
        )
    })
    .inner
}

pub fn int(ui: &mut Ui, v: &mut u32, lo: u32, hi: u32) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(IN);
        ui.style_mut().override_font_id = Some(mono(12.5));
        ui.add_sized([84.0, 22.0], egui::DragValue::new(v).speed(0.05).range(lo..=hi))
    })
    .inner
}

// blank means none
pub fn opt(ui: &mut Ui, id: impl egui::AsIdSalt, v: &mut Option<f64>, w: f32) -> Response {
    let id = ui.scope_id().with(id);
    let mut s: String = ui
        .data_mut(|m| m.get_temp::<String>(id))
        .unwrap_or_else(|| v.map(|x| trim(x, 4)).unwrap_or_default());
    let r = ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(IN);
        ui.add_sized(
            [w, 22.0],
            egui::TextEdit::singleline(&mut s).font(mono(12.5)).hint_text(RichText::new("—").color(FAINT)),
        )
    });
    let r = r.inner;
    if r.has_focus() {
        ui.data_mut(|m| m.insert_temp(id, s.clone()));
        let t = s.trim();
        *v = if t.is_empty() { None } else { t.parse().ok().or(*v) };
    } else {
        ui.data_mut(|m| m.remove::<String>(id));
    }
    r
}

pub fn len_unit(ui: &mut Ui, id: impl egui::AsIdSalt, u: &mut Len) -> bool {
    let mut ch = false;
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(UNIT);
        egui::ComboBox::from_id_salt(id).width(52.0).selected_text(u.tag()).show_ui(ui, |ui| {
            for x in Len::ALL {
                ch |= ui.selectable_value(u, x, x.tag()).changed();
            }
        });
    });
    ch
}

pub fn vol_unit(ui: &mut Ui, id: impl egui::AsIdSalt, u: &mut Vol) -> bool {
    let mut ch = false;
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(UNIT);
        egui::ComboBox::from_id_salt(id).width(52.0).selected_text(u.tag()).show_ui(ui, |ui| {
            for x in Vol::ALL {
                ch |= ui.selectable_value(u, x, x.tag()).changed();
            }
        });
    });
    ch
}

pub fn unit_tag(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).color(UNIT).size(12.0));
}

// unit change converts the value
pub fn dim(ui: &mut Ui, id: impl egui::AsIdSalt, d: &mut Dim, dec: usize) {
    num(ui, &mut d.v, dec);
    let old = d.u;
    if len_unit(ui, id, &mut d.u) {
        d.v = crate::units::len(d.v, old, d.u);
    }
}

pub fn cap(ui: &mut Ui, id: impl egui::AsIdSalt, c: &mut Cap, dec: usize) {
    num(ui, &mut c.v, dec);
    let old = c.u;
    if vol_unit(ui, id, &mut c.u) {
        c.v = crate::units::vol(c.v, old, c.u);
    }
}

pub fn val(ui: &mut Ui, s: impl Into<String>, c: Color32) -> Response {
    ui.label(RichText::new(s.into()).font(mono(12.5)).color(c))
}

pub fn out(ui: &mut Ui, v: f64, d: usize) -> Response {
    val(ui, fix(v, d), OUT)
}

pub fn conv(ui: &mut Ui, v: f64, d: usize) -> Response {
    val(ui, fix(v, d), CONV)
}

pub fn sug(ui: &mut Ui, v: f64, d: usize) -> bool {
    if !v.is_finite() {
        val(ui, "—", FAINT);
        return false;
    }
    let r = ui.add(
        egui::Button::new(RichText::new(fix(v, d)).font(mono(12.5)).color(SUG))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(0.0, 22.0)),
    );
    let r = r.on_hover_text("Use this value");
    if r.hovered() {
        ui.painter().line_segment(
            [r.rect.left_bottom() + egui::vec2(10.0, -4.0), r.rect.right_bottom() + egui::vec2(-10.0, -4.0)],
            Stroke::new(1.0, SUG),
        );
    }
    r.clicked()
}

pub fn row(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui)) {
    lbl(ui, name);
    ui.horizontal(add);
    ui.end_row();
}

pub fn orow(ui: &mut Ui, name: &str, v: f64, d: usize, unit: &str) {
    lbl(ui, name);
    ui.horizontal(|ui| {
        out(ui, v, d);
        if !unit.is_empty() {
            ui.label(RichText::new(unit).color(DIM).size(11.5));
        }
    });
    ui.end_row();
}

pub fn grid(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([18.0, 6.0]).min_col_width(10.0).show(ui, add);
}

pub fn tile(ui: &mut Ui, w: f32, cap: &str, v: String, unit: &str, sub: Option<String>) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 10 })
        .show(ui, |ui| {
            ui.set_width(w - 30.0);
            ui.vertical(|ui| {
            ui.label(RichText::new(cap.to_uppercase()).size(10.0).color(DIM).family(bold()));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(v).font(mono(24.0)).color(OUT));
                ui.with_layout(Layout::left_to_right(Align::Max), |ui| {
                    ui.label(RichText::new(unit).color(DIM).size(12.0));
                });
            });
            match sub {
                Some(s) => ui.label(RichText::new(s).color(FAINT).size(11.0)),
                None => ui.label(RichText::new(" ").size(11.0)),
            };
            });
        });
}

pub fn tiles(ui: &mut Ui, items: Vec<(&str, String, &str, Option<String>)>) {
    let n = items.len() as f32;
    let gap = 10.0;
    let w = ((ui.available_width() - gap * (n - 1.0)) / n).floor();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (c, v, u, s) in items {
            tile(ui, w, c, v, u, s);
        }
    });
}

pub fn seg<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, opts: &[(T, &str)]) {
    Frame::new()
        .fill(FIELD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, s) in opts {
                    let on = *cur == *v;
                    let b = egui::Button::new(RichText::new(*s).color(if on { TEXT } else { DIM }))
                        .fill(if on { BRONZE } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(3))
                        .min_size(Vec2::new(0.0, 22.0));
                    if ui.add(b).clicked() {
                        *cur = *v;
                    }
                }
            });
        });
}

pub fn btn(ui: &mut Ui, s: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(s).color(TEXT))
            .fill(FIELD)
            .stroke(Stroke::new(1.0, LINE_HI))
            .min_size(Vec2::new(0.0, 24.0)),
    )
}

pub fn hint(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).color(FAINT).size(11.0));
}

pub fn sense_none(ui: &mut Ui, size: Vec2) -> (Response, egui::Painter) {
    ui.allocate_painter(size, Sense::hover())
}
