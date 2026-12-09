use super::theme::*;
use super::w::*;
use crate::proj::{Out, Proj};
use crate::units::{Len, Vol};
use crate::upd::{St, Upd};
use eframe::egui::{
    self, text::LayoutJob, Align, CentralPanel, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin, Modifiers,
    Panel, Pos2, RichText, ScrollArea, Sense, Stroke, TextFormat, Ui, Vec2,
};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Page {
    Engine,
    Dyno,
    Cam,
    Intake,
    Valves,
    Port,
}

const PAGES: [(Page, &str, &str); 6] = [
    (Page::Engine, "Engine", "Block, rotating assembly, CR"),
    (Page::Dyno, "Dyno", "Power and torque sweep"),
    (Page::Cam, "Cam", "Lift profile, duration, VVT"),
    (Page::Intake, "Intake", "Runner, tuning, flow bench"),
    (Page::Valves, "Valves", "Valve and seat geometry"),
    (Page::Port, "Gas Speed", "Mean gas speed at the valves"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    In,
    Ex,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VTab {
    In,
    Ex,
    Seats,
}

pub struct App {
    pub p: Proj,
    pub path: Option<PathBuf>,
    pub page: Page,
    pub lconv: Vec<Len>,
    pub vconv: Vec<Vol>,
    pub cam: Side,
    pub vtab: VTab,
    pub paste: Option<String>,
    toast: Option<(String, f64)>,
    pub upd: Upd,
    pub upd_open: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install(&cc.egui_ctx);
        let mut a = Self {
            p: Proj::default(),
            path: None,
            page: Page::Engine,
            lconv: vec![Len::In; 16],
            vconv: vec![Vol::Cid; 4],
            cam: Side::In,
            vtab: VTab::In,
            paste: None,
            toast: None,
            upd: Upd::new(),
            upd_open: true,
        };
        a.upd.check(&cc.egui_ctx, false);
        if let Some(s) = cc.storage {
            if let Some(p) = eframe::get_value::<Proj>(s, "proj") {
                a.p = p;
            }
            if let Some(pg) = eframe::get_value::<Page>(s, "page") {
                a.page = pg;
            }
            a.path = eframe::get_value::<Option<PathBuf>>(s, "path").flatten();
        }
        a
    }

    pub fn say(&mut self, ctx: &egui::Context, s: impl Into<String>) {
        self.toast = Some((s.into(), ctx.input(|i| i.time) + 2.5));
    }

    fn open(&mut self, ctx: &egui::Context) {
        let Some(f) = rfd::FileDialog::new().add_filter("SpinTech build", &["spin", "json"]).pick_file() else {
            return;
        };
        match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<Proj>(&s).map_err(|e| e.to_string())) {
            Ok(p) => {
                self.p = p;
                self.say(ctx, format!("Opened {}", f.file_name().unwrap_or_default().to_string_lossy()));
                self.path = Some(f);
            }
            Err(e) => self.say(ctx, format!("Couldn't open: {e}")),
        }
    }

    fn save(&mut self, ctx: &egui::Context, ask: bool) {
        let f = match (&self.path, ask) {
            (Some(p), false) => p.clone(),
            _ => {
                let Some(f) = rfd::FileDialog::new()
                    .add_filter("SpinTech build", &["spin"])
                    .set_file_name(format!("{}.spin", self.p.name))
                    .save_file()
                else {
                    return;
                };
                f
            }
        };
        match serde_json::to_string_pretty(&self.p).map_err(|e| e.to_string()).and_then(|s| std::fs::write(&f, s).map_err(|e| e.to_string())) {
            Ok(_) => {
                self.say(ctx, format!("Saved {}", f.file_name().unwrap_or_default().to_string_lossy()));
                self.path = Some(f);
            }
            Err(e) => self.say(ctx, format!("Couldn't save: {e}")),
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let k = |m, key| ctx.input_mut(|i| i.consume_key(m, key));
        if k(Modifiers::COMMAND | Modifiers::SHIFT, Key::S) {
            self.save(ctx, true);
        } else if k(Modifiers::COMMAND, Key::S) {
            self.save(ctx, false);
        }
        if k(Modifiers::COMMAND, Key::O) {
            self.open(ctx);
        }
        for (i, (pg, _, _)) in PAGES.iter().enumerate() {
            let key = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6][i];
            if k(Modifiers::COMMAND, key) {
                self.page = *pg;
            }
        }
    }

    fn bar(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(4.0);
            mark(ui, 22.0);
            ui.add_space(2.0);
            let mut j = LayoutJob::default();
            j.append(
                "SPINTECH",
                0.0,
                TextFormat { font_id: FontId::new(14.0, bold()), color: TEXT, extra_letter_spacing: 2.6, ..Default::default() },
            );
            ui.label(j);
            let (r, p) = ui.allocate_painter(Vec2::new(32.0, 16.0), Sense::hover());
            p.rect_stroke(r.rect, CornerRadius::same(2), Stroke::new(1.0, BRONZE), egui::StrokeKind::Inside);
            p.text(r.rect.center(), egui::Align2::CENTER_CENTER, "MMS", FontId::new(9.5, bold()), BRONZE_HI);

            ui.add_space(16.0);
            let (r, p) = ui.allocate_painter(Vec2::new(1.0, 20.0), Sense::hover());
            p.rect_filled(r.rect, 0.0, LINE_HI);
            ui.add_space(8.0);
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                ui.add(
                    egui::TextEdit::singleline(&mut self.p.name)
                        .desired_width(260.0)
                        .font(FontId::new(13.5, bold()))
                        .text_color(TEXT)
                        .frame(Frame::NONE),
                )
                .on_hover_text("Build name");
            });
            if let Some(p) = &self.path {
                hint(ui, &p.file_name().unwrap_or_default().to_string_lossy());
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(4.0);
                let ctx = ui.ctx().clone();
                if btn(ui, "Save as").on_hover_text("Ctrl+Shift+S").clicked() {
                    self.save(&ctx, true);
                }
                if btn(ui, "Save").on_hover_text("Ctrl+S").clicked() {
                    self.save(&ctx, false);
                }
                if btn(ui, "Open").on_hover_text("Ctrl+O").clicked() {
                    self.open(&ctx);
                }
                if btn(ui, "New").on_hover_text("Start from the default build").clicked() {
                    self.p = Proj::default();
                    self.path = None;
                    self.say(&ctx, "New build");
                }
            });
        });
    }

    fn nav(&mut self, ui: &mut Ui) {
        ui.add_space(14.0);
        for (i, (pg, name, desc)) in PAGES.iter().enumerate() {
            let on = self.page == *pg;
            let (r, p) = ui.allocate_painter(Vec2::new(ui.available_width(), 46.0), Sense::click());
            let rect = r.rect;
            if on {
                p.rect_filled(rect, 0.0, Color32::from_rgb(22, 22, 23));
                p.rect_filled(egui::Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height())), 0.0, BRONZE_HI);
            } else if r.hovered() {
                p.rect_filled(rect, 0.0, Color32::from_rgb(19, 20, 21));
            }
            let x = rect.left() + 18.0;
            p.text(
                Pos2::new(x, rect.top() + 9.0),
                egui::Align2::LEFT_TOP,
                name,
                FontId::new(13.5, if on { bold() } else { egui::FontFamily::Proportional }),
                if on { TEXT } else { Color32::from_rgb(196, 192, 186) },
            );
            p.text(Pos2::new(x, rect.top() + 27.0), egui::Align2::LEFT_TOP, *desc, FontId::proportional(10.5), FAINT);
            p.text(
                Pos2::new(rect.right() - 14.0, rect.top() + 10.0),
                egui::Align2::RIGHT_TOP,
                format!("{}", i + 1),
                mono(10.0),
                if on { BRONZE_HI } else { LINE_HI },
            );
            if r.clicked() {
                self.page = *pg;
            }
            r.on_hover_cursor(egui::CursorIcon::PointingHand);
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                let busy = matches!(self.upd.get(), St::Checking);
                let t = if busy { "checking…".to_string() } else { format!("v{}", env!("CARGO_PKG_VERSION")) };
                let r = ui.add(
                    egui::Label::new(RichText::new(t).font(mono(10.0)).color(FAINT)).sense(Sense::click()),
                );
                if r.on_hover_text("Check for updates").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.upd_open = true;
                    let ctx = ui.ctx().clone();
                    self.upd.check(&ctx, true);
                }
            });
            if let St::Avail(r) = self.upd.get() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    let b = egui::Button::new(RichText::new(format!("Update to {}", r.ver)).size(11.5).color(TEXT))
                        .fill(BRONZE)
                        .stroke(Stroke::new(1.0, BRONZE_HI))
                        .corner_radius(CornerRadius::same(10));
                    if ui.add(b).clicked() {
                        self.upd_open = true;
                    }
                });
                ui.add_space(6.0);
            }
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                ui.label(RichText::new("Matthan Motorsport Supply").size(10.5).color(FAINT));
            });
        });
    }

    fn status(&mut self, ui: &mut Ui, o: &Out) {
        ui.horizontal_centered(|ui| {
            ui.add_space(10.0);
            let item = |ui: &mut Ui, k: &str, v: String| {
                ui.label(RichText::new(k).size(10.5).color(FAINT).family(bold()));
                ui.label(RichText::new(v).font(mono(11.5)).color(OUT));
                ui.add_space(14.0);
            };
            item(ui, "DISP", format!("{:.3} L", o.block.disp * crate::units::CC_PER_CID / 1000.0));
            item(ui, "CR", format!("{:.2}:1", o.block.cr));
            if let Some((hp, rpm)) = o.dyno.peak_hp {
                item(ui, "PEAK", format!("{hp:.1} hp @ {rpm:.0}"));
            }
            if let Some((tq, rpm)) = o.dyno.peak_tq {
                item(ui, "TORQUE", format!("{tq:.1} lb-ft @ {rpm:.0}"));
            }
            item(ui, "HELMHOLTZ", format!("{:.0} rpm", o.pulse.h_rpm));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(10.0);
                let now = ui.ctx().input(|i| i.time);
                if let Some((s, t)) = &self.toast {
                    if now < *t {
                        ui.label(RichText::new(s).size(11.5).color(BRONZE_HI));
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                        return;
                    }
                }
                for (c, s) in [(SUG, "Suggested"), (CONV, "Conversion"), (OUT, "Output"), (UNIT, "Unit"), (IN, "Input")] {
                    ui.label(RichText::new(s).size(10.5).color(DIM));
                    let (r, p) = ui.allocate_painter(Vec2::splat(8.0), Sense::hover());
                    p.circle_filled(r.rect.center(), 3.0, c);
                    ui.add_space(6.0);
                }
            });
        });
    }
}

pub fn mark(ui: &mut Ui, s: f32) {
    let (r, p) = ui.allocate_painter(Vec2::splat(s), Sense::hover());
    let c = r.rect.center();
    let rad = s * 0.44;
    p.circle_stroke(c, rad, Stroke::new(1.6, BRONZE_HI));
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        let a2 = a + 0.75;
        let p0 = c + Vec2::angled(a) * rad * 0.28;
        let p1 = c + Vec2::angled(a2) * rad * 0.78;
        p.line_segment([p0, p1], Stroke::new(1.3, TEAL));
    }
    p.circle_filled(c, rad * 0.2, BRONZE_HI);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _f: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keys(&ctx);
        let o = self.p.run();

        Panel::top("bar")
            .exact_size(48.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 0)).stroke(Stroke::new(1.0, LINE)))
            .show(ui, |ui| self.bar(ui));
        Panel::bottom("status")
            .exact_size(28.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(BG).stroke(Stroke::new(1.0, LINE)))
            .show(ui, |ui| self.status(ui, &o));
        Panel::left("nav")
            .exact_size(200.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(PANEL).stroke(Stroke::new(1.0, LINE)))
            .show(ui, |ui| self.nav(ui));
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin { left: 22, right: 22, top: 18, bottom: 12 }))
            .show(ui, |ui| {
                let (t, d) = PAGES.iter().find(|x| x.0 == self.page).map(|x| (x.1, x.2)).unwrap();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t).size(20.0).family(bold()).color(TEXT));
                    ui.add_space(6.0);
                    ui.with_layout(Layout::left_to_right(Align::Max), |ui| {
                        ui.label(RichText::new(d).color(DIM).size(12.0));
                    });
                });
                ui.add_space(12.0);
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    match self.page {
                        Page::Engine => super::engine::show(self, ui, &o),
                        Page::Dyno => super::dyno::show(self, ui, &o),
                        Page::Cam => super::cam::show(self, ui, &o),
                        Page::Intake => super::intake::show(self, ui, &o),
                        Page::Valves => super::valves::show(self, ui, &o),
                        Page::Port => super::port::show(self, ui, &o),
                    }
                    ui.add_space(20.0);
                });
            });
        super::upd::show(self, &ctx);
    }

    fn save(&mut self, s: &mut dyn eframe::Storage) {
        eframe::set_value(s, "proj", &self.p);
        eframe::set_value(s, "page", &self.page);
        eframe::set_value(s, "path", &self.path);
    }

    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }
}
