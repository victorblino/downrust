//! Design tokens from `design/tokens.css`, mapped onto egui.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x12, 0x13, 0x17);
pub const SURFACE: Color32 = Color32::from_rgb(0x17, 0x18, 0x1d);
pub const FILL_1: Color32 = Color32::from_rgb(0x1f, 0x20, 0x26);
pub const FILL_2: Color32 = Color32::from_rgb(0x27, 0x29, 0x30);
pub const INSET: Color32 = Color32::from_rgb(0x0e, 0x0f, 0x12);
pub const BORDER: Color32 = Color32::from_rgb(0x2d, 0x2f, 0x37);
pub const BORDER_HOVER: Color32 = Color32::from_rgb(0x45, 0x48, 0x54);
pub const DIVIDER: Color32 = Color32::from_rgb(0x21, 0x22, 0x28);

pub const TEXT: Color32 = Color32::from_rgb(0xd6, 0xd8, 0xde);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x8a, 0x8e, 0x99);
pub const TEXT_PLACEHOLDER: Color32 = Color32::from_rgb(0x5c, 0x60, 0x6b);
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x47, 0x4a, 0x53);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(0x10, 0x11, 0x14);

pub const TINT_HOVER: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);
pub const TINT_SELECTED: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
pub const TINT_PRESSED: Color32 = Color32::from_rgba_premultiplied(28, 28, 28, 28);

pub const SUCCESS: Color32 = Color32::from_rgb(0x62, 0xc2, 0x7a);
pub const WARN: Color32 = Color32::from_rgb(0xd8, 0xa5, 0x47);
pub const WARN_BG: Color32 = Color32::from_rgb(0x2a, 0x25, 0x1b);
pub const DANGER: Color32 = Color32::from_rgb(0xe2, 0x64, 0x6c);
pub const INFO: Color32 = Color32::from_rgb(0xc9, 0xb2, 0x6a);

pub const PRIMARY: Color32 = Color32::from_rgb(0x7a, 0xa5, 0xf2);
pub const PRIMARY_HOVER: Color32 = Color32::from_rgb(0x91, 0xb5, 0xf6);
pub const PRIMARY_PRESSED: Color32 = Color32::from_rgb(0x63, 0x90, 0xe0);

pub const TEXT_SMALL: f32 = 11.0;
pub const TEXT_BODY: f32 = 13.0;
pub const TEXT_TITLE: f32 = 15.0;
pub const TEXT_HEADING: f32 = 18.0;

pub const GUTTER: f32 = 12.0;
/// Text line inside modals and dialogs.
pub const MODAL_PAD: f32 = 16.0;
/// Horizontal padding of every button; a borderless button at an edge sits this far outside the text line.
pub const BUTTON_PAD_X: f32 = 8.0;
pub const CONTROL_H: f32 = 26.0;
pub const ROW_H: f32 = 28.0;
pub const RADIUS_SM: u8 = 2;
pub const RADIUS_MD: u8 = 4;
pub const RADIUS_LG: u8 = 6;

/// Font family for the 600 weight (titles and the primary button only).
pub fn strong() -> FontFamily {
    FontFamily::Name("strong".into())
}

/// Filled Phosphor icons (same codepoints as the outline ones in the main chain).
pub fn icons_fill() -> FontFamily {
    FontFamily::Name("icons-fill".into())
}

pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("jbm".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"))));
    fonts
        .font_data
        .insert("jbm-semibold".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-SemiBold.ttf"))));
    fonts.font_data.insert("phosphor".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Phosphor.ttf"))));
    fonts.font_data.insert("phosphor-fill".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Phosphor-Fill.ttf"))));
    // Phosphor icons live in the private-use area, so they can sit right after JetBrains Mono;
    // the default fonts stay as fallbacks for other glyphs it lacks.
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        let chain = fonts.families.entry(family).or_default();
        chain.insert(0, "phosphor".into());
        chain.insert(0, "jbm".into());
    }
    fonts.families.insert(icons_fill(), vec!["phosphor-fill".into()]);
    let mut strong_chain = vec!["jbm-semibold".to_string()];
    strong_chain.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(strong(), strong_chain);
    fonts
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, style);
}

fn style(style: &mut egui::Style) {
    use FontFamily::{Monospace, Proportional};
    style.text_styles = [
        (TextStyle::Small, FontId::new(TEXT_SMALL, Proportional)),
        (TextStyle::Body, FontId::new(TEXT_BODY, Proportional)),
        (TextStyle::Button, FontId::new(TEXT_BODY, Proportional)),
        (TextStyle::Monospace, FontId::new(TEXT_BODY, Monospace)),
        (TextStyle::Heading, FontId::new(TEXT_HEADING, strong())),
    ]
    .into();

    let s = &mut style.spacing;
    s.item_spacing = egui::vec2(8.0, 6.0);
    s.button_padding = egui::vec2(BUTTON_PAD_X, 3.0);
    s.interact_size = egui::vec2(40.0, CONTROL_H);
    s.window_margin = egui::Margin::same(16);
    s.icon_width = 14.0;
    s.icon_width_inner = 8.0;
    s.icon_spacing = 6.0;
    s.scroll.bar_width = 4.0;
    s.scroll.floating = true;

    style.visuals = visuals();
    style.animation_time = 0.12;
}

pub fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    let md = CornerRadius::same(RADIUS_MD);
    v.override_text_color = Some(TEXT);
    v.panel_fill = SURFACE;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, BORDER_HOVER);
    v.window_corner_radius = CornerRadius::same(RADIUS_LG);
    v.menu_corner_radius = CornerRadius::same(RADIUS_LG);
    v.extreme_bg_color = INSET;
    v.faint_bg_color = FILL_1;
    v.hyperlink_color = PRIMARY;
    v.warn_fg_color = WARN;
    v.error_fg_color = DANGER;
    v.selection.bg_fill = PRIMARY.linear_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, PRIMARY);
    v.text_cursor.stroke = Stroke::new(1.5, PRIMARY);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.noninteractive.corner_radius = md;

    w.inactive.bg_fill = INSET;
    w.inactive.weak_bg_fill = FILL_2;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = md;
    w.inactive.expansion = 0.0;

    // Bordered pieces: hover only lightens the border.
    w.hovered.bg_fill = INSET;
    w.hovered.weak_bg_fill = FILL_2;
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER_HOVER);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.corner_radius = md;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = INSET;
    w.active.weak_bg_fill = FILL_1;
    w.active.bg_stroke = Stroke::new(1.0, PRIMARY);
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.corner_radius = md;
    w.active.expansion = 0.0;

    w.open.bg_fill = INSET;
    w.open.weak_bg_fill = FILL_2;
    w.open.bg_stroke = Stroke::new(1.0, BORDER_HOVER);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = md;
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_put_jetbrains_mono_first_and_keep_fallbacks() {
        let f = fonts();
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let chain = &f.families[&family];
            assert_eq!(chain[0], "jbm");
            assert!(chain.len() > 1, "fallback fonts must stay for missing glyphs");
        }
        assert_eq!(f.families[&strong()][0], "jbm-semibold");
    }

    /// Every text glyph and icon the UI draws must exist in the font chain.
    #[test]
    fn ui_glyphs_exist() {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts());
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
        for g in ["‖", "▸", "▾", "↗", "×", "✓", "…", "·", "—", "–", "ã", "ç", "é"] {
            let ok = ctx.fonts_mut(|f| f.has_glyphs(&FontId::proportional(TEXT_BODY), g));
            assert!(ok, "missing glyph {g}");
        }
        for g in crate::ui::icons::ALL {
            assert!(
                ctx.fonts_mut(|f| f.has_glyphs(&FontId::proportional(TEXT_BODY), g)),
                "missing icon {:x}",
                g.chars().next().unwrap() as u32
            );
        }
        assert!(ctx.fonts_mut(|f| f.has_glyphs(&FontId::new(TEXT_BODY, icons_fill()), crate::ui::icons::STAR)));
    }

    #[test]
    fn visuals_follow_tokens() {
        let v = visuals();
        assert!(v.dark_mode);
        assert_eq!(v.extreme_bg_color, INSET);
        assert_eq!(v.widgets.hovered.bg_stroke.color, BORDER_HOVER);
        assert_eq!(v.widgets.hovered.weak_bg_fill, v.widgets.inactive.weak_bg_fill);
    }
}
