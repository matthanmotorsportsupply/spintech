use super::app::{mark, App};
use super::theme::*;
use super::w::*;
use crate::upd::{install, open_url, St, VER};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Layout, Margin, Modal, Pos2, Rect, RichText, Stroke, Ui, Vec2,
    ViewportCommand,
};

fn notes(ui: &mut Ui, s: &str) {
    for l in s.lines() {
        let t = l.trim();
        if t.is_empty() {
            ui.add_space(4.0);
        } else if let Some(h) = t.strip_prefix('#') {
            ui.label(RichText::new(h.trim_start_matches('#').trim()).family(bold()).color(TEXT));
        } else if let Some(b) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("•").color(BRONZE_HI));
                ui.add(egui::Label::new(RichText::new(b.replace("**", "")).color(DIM)).wrap());
            });
        } else {
            ui.add(egui::Label::new(RichText::new(t.replace("**", "")).color(DIM)).wrap());
        }
    }
}

fn bar(ui: &mut Ui, f: f32) {
    let (r, p) = ui.allocate_painter(Vec2::new(ui.available_width(), 6.0), egui::Sense::hover());
    p.rect_filled(r.rect, 3.0, FIELD);
    let w = r.rect.width() * f.clamp(0.0, 1.0);
    p.rect_filled(Rect::from_min_size(r.rect.min, Vec2::new(w, 6.0)), 3.0, BRONZE_HI);
    if w > 6.0 {
        p.circle_filled(Pos2::new(r.rect.left() + w - 3.0, r.rect.center().y), 3.0, TEAL);
    }
}

fn mb(b: u64) -> String {
    format!("{:.1} MB", b as f64 / 1_048_576.0)
}

fn primary(ui: &mut Ui, s: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(s).family(bold()).color(TEXT))
            .fill(BRONZE)
            .stroke(Stroke::new(1.0, BRONZE_HI))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(120.0, 30.0)),
    )
    .clicked()
}

fn ghost(ui: &mut Ui, s: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(s).color(DIM))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, LINE_HI))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(90.0, 30.0)),
    )
    .clicked()
}

pub fn show(a: &mut App, ctx: &egui::Context) {
    let st = a.upd.get();
    match &st {
        St::Latest if a.upd.loud() => {
            a.say(ctx, format!("SpinTech {VER} is up to date"));
            a.upd.set(St::Idle);
            return;
        }
        St::Fail(..) if !a.upd.loud() => {
            a.upd.set(St::Idle);
            return;
        }
        St::Avail(_) | St::Down(..) | St::Ready(..) | St::Fail(..) => {}
        _ => return,
    }
    if matches!(st, St::Avail(_)) && !a.upd_open {
        return;
    }

    if let St::Ready(p) = &st {
        match install(p) {
            Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Err(e) => a.upd.set(St::Fail(e, String::new())),
        }
        return;
    }

    Modal::new(Id::unique("upd"))
        .backdrop_color(Color32::from_black_alpha(170))
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, LINE_HI))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(22))
                .shadow(egui::Shadow { offset: [0, 16], blur: 48, spread: 0, color: Color32::from_black_alpha(160) }),
        )
        .show(ctx, |ui| {
            ui.set_width(440.0);
            ui.horizontal(|ui| {
                mark(ui, 40.0);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    let t = match &st {
                        St::Fail(..) => "Update failed",
                        St::Down(..) => "Downloading update",
                        _ => "Update available",
                    };
                    ui.label(RichText::new(t).size(17.0).family(bold()).color(TEXT));
                    if let St::Avail(r) | St::Down(r, ..) = &st {
                        ui.label(
                            RichText::new(format!("SpinTech {}  ·  you have {VER}", r.ver)).color(DIM).size(12.0),
                        );
                    }
                });
            });
            ui.add_space(14.0);

            match &st {
                St::Avail(r) => {
                    if !r.notes.trim().is_empty() {
                        Frame::new()
                            .fill(PANEL)
                            .stroke(Stroke::new(1.0, LINE))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("WHAT'S NEW").size(10.0).family(bold()).color(FAINT));
                                ui.add_space(4.0);
                                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| notes(ui, &r.notes));
                            });
                        ui.add_space(16.0);
                    }
                    let size = r.asset.as_ref().map(|a| mb(a.size)).unwrap_or_default();
                    ui.horizontal(|ui| {
                        hint(ui, &size);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary(ui, "Update now") {
                                a.upd.fetch(r.clone(), ctx);
                            }
                            if ghost(ui, "Skip") {
                                a.upd_open = false;
                            }
                        });
                    });
                }
                St::Down(_, got, total) => {
                    let f = if *total > 0 { *got as f32 / *total as f32 } else { 0.0 };
                    bar(ui, f);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} of {}", mb(*got), mb(*total))).font(mono(11.5)).color(DIM));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{:.0}%", f * 100.0)).font(mono(11.5)).color(OUT));
                        });
                    });
                    ui.add_space(8.0);
                    hint(ui, "SpinTech closes and reopens itself once the update is in. Your build is saved.");
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                St::Fail(e, page) => {
                    ui.add(egui::Label::new(RichText::new(e).color(DIM)).wrap());
                    ui.add_space(16.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !page.is_empty() && primary(ui, "Open download page") {
                            open_url(page);
                        }
                        if ghost(ui, "Close") {
                            a.upd.set(St::Idle);
                            a.upd_open = false;
                        }
                    });
                }
                _ => {}
            }
        });
}
