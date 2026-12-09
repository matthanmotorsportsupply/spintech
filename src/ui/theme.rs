use eframe::egui::{
    self, Color32 as C, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle,
    Theme, Visuals,
};
use std::sync::Arc;

pub const BG: C = C::from_rgb(10, 10, 11);
pub const PANEL: C = C::from_rgb(15, 16, 17);
pub const CARD: C = C::from_rgb(20, 21, 23);
pub const FIELD: C = C::from_rgb(27, 29, 32);
pub const LINE: C = C::from_rgb(36, 38, 42);
pub const LINE_HI: C = C::from_rgb(52, 55, 60);
pub const TEXT: C = C::from_rgb(236, 233, 228);
pub const DIM: C = C::from_rgb(140, 136, 129);
pub const FAINT: C = C::from_rgb(88, 86, 82);
pub const BRONZE: C = C::from_rgb(96, 70, 45);
pub const BRONZE_HI: C = C::from_rgb(184, 140, 94);
pub const TEAL: C = C::from_rgb(52, 211, 198);

// sheet colour code
pub const IN: C = C::from_rgb(64, 214, 232);
pub const UNIT: C = C::from_rgb(240, 90, 90);
pub const LBL: C = C::from_rgb(208, 146, 216);
pub const CONV: C = C::from_rgb(235, 203, 80);
pub const OUT: C = C::from_rgb(78, 214, 132);
pub const SUG: C = C::from_rgb(246, 162, 64);

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let add = |f: &mut FontDefinitions, k: &str, b: &'static [u8]| {
        f.font_data.insert(k.into(), Arc::new(FontData::from_static(b)));
    };
    add(&mut f, "inter", include_bytes!("../../assets/fonts/Inter-Regular.ttf"));
    add(&mut f, "inter_b", include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut f, "jbm", include_bytes!("../../assets/fonts/JetBrainsMono-Medium.ttf"));
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "inter".into());
    f.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "jbm".into());
    let mut b = vec!["inter_b".to_string()];
    b.extend(f.families[&FontFamily::Proportional].iter().skip(1).cloned());
    f.families.insert(bold(), b);
    ctx.set_fonts(f);

    ctx.set_theme(Theme::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.window_stroke = Stroke::new(1.0, LINE_HI);
    v.window_corner_radius = CornerRadius::same(6);
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: C::from_black_alpha(140) };
    v.popup_shadow = Shadow { offset: [0, 4], blur: 12, spread: 0, color: C::from_black_alpha(120) };
    v.menu_corner_radius = CornerRadius::same(4);
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = C::from_rgb(18, 19, 21);
    v.override_text_color = None;
    v.hyperlink_color = BRONZE_HI;
    v.selection.bg_fill = BRONZE;
    v.selection.stroke = Stroke::new(1.0, BRONZE_HI);
    v.warn_fg_color = SUG;
    v.error_fg_color = UNIT;

    let r = CornerRadius::same(3);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = CARD;
    w.noninteractive.weak_bg_fill = CARD;
    w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = r;
    for (s, bg, line, fg) in [
        (&mut w.inactive, FIELD, LINE, TEXT),
        (&mut w.hovered, C::from_rgb(33, 35, 39), LINE_HI, TEXT),
        (&mut w.active, C::from_rgb(38, 40, 45), BRONZE_HI, TEXT),
        (&mut w.open, C::from_rgb(33, 35, 39), LINE_HI, TEXT),
    ] {
        s.bg_fill = bg;
        s.weak_bg_fill = bg;
        s.bg_stroke = Stroke::new(1.0, line);
        s.fg_stroke = Stroke::new(1.0, fg);
        s.corner_radius = r;
        s.expansion = 0.0;
    }
    ctx.set_visuals_of(Theme::Dark, v);

    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(17.0, bold())),
            (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
            (TextStyle::Monospace, mono(12.5)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.interact_size = egui::vec2(40.0, 24.0);
        s.spacing.menu_margin = Margin::same(6);
        s.spacing.combo_width = 64.0;
        s.spacing.scroll.bar_width = 6.0;
        s.spacing.scroll.floating = true;
        s.interaction.selectable_labels = false;
    });
}
