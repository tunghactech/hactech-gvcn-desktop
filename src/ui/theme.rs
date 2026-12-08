use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, Frame, Margin, RichText, Rounding, Stroke, Style, Ui, Vec2, Visuals};

// Bảng màu Windows 11 Fluent Light + Nhận diện HACTECH
pub const BRAND: Color32 = Color32::from_rgb(0x80, 0x00, 0x20);
pub const BRAND_SOFT: Color32 = Color32::from_rgb(0xFD, 0xF2, 0xF4);
pub const BG_APP: Color32 = Color32::from_rgb(0xF3, 0xF4, 0xF6);
pub const BG_CARD: Color32 = Color32::WHITE;
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0xF8, 0xFA, 0xFC);
pub const BORDER: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0);
pub const TEXT_MAIN: Color32 = Color32::from_rgb(0x0F, 0x17, 0x2A);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B);

pub const DANGER: Color32 = Color32::from_rgb(0xB9, 0x1C, 0x1C);
pub const DANGER_BG: Color32 = Color32::from_rgb(0xFE, 0xE2, 0xE2);
pub const WARN: Color32 = Color32::from_rgb(0xB4, 0x53, 0x09);
pub const WARN_BG: Color32 = Color32::from_rgb(0xFE, 0xF3, 0xC7);
pub const SUCCESS: Color32 = Color32::from_rgb(0x15, 0x80, 0x3D);
pub const SUCCESS_BG: Color32 = Color32::from_rgb(0xDC, 0xFC, 0xE7);
pub const INFO: Color32 = Color32::from_rgb(0x03, 0x69, 0xA1);
pub const INFO_BG: Color32 = Color32::from_rgb(0xE0, 0xF2, 0xFE);

const EMBEDDED_VI_FONT: &[u8] = include_bytes!("../../assets/fonts/font_vi.ttf");

pub fn setup_fonts_and_style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    // Ưu tiên Segoe UI có sẵn trên Windows 10/11, fallback font Tiếng Việt nhúng sẵn
    #[allow(unused_mut)]
    let mut loaded_win_font = false;
    #[cfg(target_os = "windows")]
    {
        if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            fonts
                .font_data
                .insert("vi_primary".to_owned(), FontData::from_owned(bytes));
            loaded_win_font = true;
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
                loaded_win_font = true;
                break;
            }
        }
    }
    if !loaded_win_font {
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
