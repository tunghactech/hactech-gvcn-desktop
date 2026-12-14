use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, Frame, Margin, RichText, Rounding, Stroke, Style, Ui, Vec2, Visuals};

// Bảng màu Clean Academic Enterprise v3.0 + Nhận diện HACTECH
pub const BRAND: Color32 = Color32::from_rgb(0x8B, 0x15, 0x38);
pub const BRAND_SOFT: Color32 = Color32::from_rgb(0xFD, 0xF2, 0xF4);
pub const BG_APP: Color32 = Color32::from_rgb(0xF4, 0xF6, 0xF9);
pub const BG_CARD: Color32 = Color32::WHITE;
pub const BG_SIDEBAR: Color32 = Color32::WHITE;
pub const BORDER: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0);
pub const TEXT_MAIN: Color32 = Color32::from_rgb(0x0F, 0x17, 0x2A);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B);

pub const DANGER: Color32 = Color32::from_rgb(0xB9, 0x1C, 0x1C);
pub const DANGER_BG: Color32 = Color32::from_rgb(0xFE, 0xF2, 0xF2);
pub const WARN: Color32 = Color32::from_rgb(0xB4, 0x53, 0x09);
pub const WARN_BG: Color32 = Color32::from_rgb(0xFF, 0xFB, 0xEB);
pub const SUCCESS: Color32 = Color32::from_rgb(0x15, 0x80, 0x3D);
pub const SUCCESS_BG: Color32 = Color32::from_rgb(0xEC, 0xFD, 0xF5);
pub const INFO: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);
pub const INFO_BG: Color32 = Color32::from_rgb(0xEF, 0xF6, 0xFF);

const EMBEDDED_VI_FONT: &[u8] = include_bytes!("../../assets/fonts/font_vi.ttf");

pub fn setup_fonts_and_style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    // Ưu tiên font hệ thống Windows / macOS, fallback font Tiếng Việt nhúng sẵn
    #[allow(unused_mut)]
    let mut loaded_sys_font = false;
    #[cfg(target_os = "windows")]
    {
        if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            fonts
                .font_data
                .insert("vi_primary".to_owned(), FontData::from_owned(bytes));
            loaded_sys_font = true;
        }
    }
    #[cfg(target_os = "macos")]
    {
        for mac_font in [
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(mac_font) {
                fonts
                    .font_data
                    .insert("vi_primary".to_owned(), FontData::from_owned(bytes));
                loaded_sys_font = true;
                break;
            }
        }
    }
    if !loaded_sys_font {
        fonts.font_data.insert(
            "vi_primary".to_owned(),
            FontData::from_static(EMBEDDED_VI_FONT),
        );
    }

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, "vi_primary".to_owned());
    }
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.insert(0, "vi_primary".to_owned());
    }
    ctx.set_fonts(fonts);

    let mut style = Style::default();
    let mut visuals = Visuals::light();
    visuals.panel_fill = BG_APP;
    visuals.window_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    visuals.widgets.inactive.bg_fill = Color32::WHITE;
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xF1, 0xF5, 0xF9);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0xCB, 0xD5, 0xE1));
    visuals.widgets.inactive.rounding = Rounding::same(6.0);
    visuals.widgets.hovered.bg_fill = BRAND_SOFT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BRAND);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);
    visuals.widgets.active.bg_fill = BRAND;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(6.0);
    visuals.selection.bg_fill = BRAND;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    ctx.set_style(style);
}

pub fn card_frame() -> Frame {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
}

#[allow(dead_code)]
pub fn kpi_card(
    ui: &mut Ui,
    title: &str,
    value: &str,
    subtitle: &str,
    accent: Color32,
) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_min_height(74.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(4.0, 52.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, Rounding::same(2.0), accent);
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).size(11.5).color(TEXT_MUTED).strong());
                    ui.label(RichText::new(value).size(22.0).color(accent).strong());
                    ui.label(RichText::new(subtitle).size(11.0).color(TEXT_MUTED));
                });
            });
        });
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::none()
        .fill(bg)
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::symmetric(7.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(fg).strong());
        });
}

pub fn progress_bar(ui: &mut Ui, ratio: f32, width: f32, height: f32, fill: Color32) {
    let clamped = ratio.clamp(0.0, 1.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let track = Color32::from_rgb(0xE2, 0xE8, 0xF0);
    let r = Rounding::same((height * 0.5).min(6.0));
    ui.painter().rect_filled(rect, r, track);
    if clamped > 0.0 {
        let fw = (rect.width() * clamped).max(height.min(rect.width()));
        let fill_rect = egui::Rect::from_min_size(rect.min, Vec2::new(fw, rect.height()));
        ui.painter().rect_filled(fill_rect, r, fill);
    }
}

pub fn segmented_bar(ui: &mut Ui, segments: &[(f32, Color32)], width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let track = Color32::from_rgb(0xE2, 0xE8, 0xF0);
    let r = Rounding::same((height * 0.5).min(6.0));
    ui.painter().rect_filled(rect, r, track);

    let total: f32 = segments.iter().map(|(v, _)| (*v).max(0.0)).sum();
    if total <= 0.0 {
        return;
    }
    let mut x = rect.min.x;
    let non_zero: Vec<(f32, Color32)> = segments
        .iter()
        .copied()
        .filter(|(v, _)| *v > 0.0)
        .collect();
    for (idx, (val, col)) in non_zero.iter().enumerate() {
        let seg_w = if idx + 1 == non_zero.len() {
            (rect.max.x - x).max(0.0)
        } else {
            rect.width() * (*val / total)
        };
        if seg_w > 0.5 {
            let seg_rect = egui::Rect::from_min_size(egui::pos2(x, rect.min.y), Vec2::new(seg_w, rect.height()));
            ui.painter().rect_filled(seg_rect, Rounding::same(2.0), *col);
        }
        x += seg_w;
    }
}

pub fn avatar_circle(ui: &mut Ui, initials: &str, diameter: f32, bg: Color32, fg: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), diameter * 0.5, bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        initials,
        egui::FontId::proportional((diameter * 0.36).max(12.0)),
        fg,
    );
}

pub fn alert_colors(level: &str) -> (Color32, Color32) {
    match level {
        "critical" => (DANGER, DANGER_BG),
        "warning" => (WARN, WARN_BG),
        "notice" => (INFO, INFO_BG),
        _ => (SUCCESS, SUCCESS_BG),
    }
}

pub fn primary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(BRAND)
}

pub fn secondary_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(TEXT_MAIN).strong())
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0_f32, BORDER))
}
