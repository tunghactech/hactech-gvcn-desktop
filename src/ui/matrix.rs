use egui::{Color32, RichText, Rounding, ScrollArea, Sense, Ui, Vec2};

use crate::models::ClassFullAnalytics;
use crate::ui::theme::{self, *};
use crate::ui::{MatrixCellMode, UiAction};

pub fn render_matrix(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    search_text: &mut String,
    mode: &mut MatrixCellMode,
    only_risk: &mut bool,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Ma trận Lớp: Sinh viên × Môn học")
                    .size(15.0)
                    .strong()
                    .color(BRAND),
            );
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(search_text)
                    .hint_text("Tìm Mã SV hoặc Họ tên...")
                    .desired_width(180.0),
            );
            ui.selectable_value(mode, MatrixCellMode::Both, "Vắng + Điểm");
            ui.selectable_value(mode, MatrixCellMode::AttendanceOnly, "Chỉ Chuyên cần");
            ui.selectable_value(mode, MatrixCellMode::ScoreOnly, "Chỉ Điểm");
            ui.checkbox(only_risk, "Chỉ hiện SV có rủi ro");
        });
        ui.label(
            RichText::new("Bấm vào bất kỳ ô (Sinh viên × Môn học) nào để mở chi tiết các buổi vắng & bảng điểm môn đó ở Inspector bên phải.")
                .size(11.5)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);

        let mat = &data.matrix;
        if mat.subjects.is_empty() || mat.rows.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu ma trận Sinh viên × Môn học.").color(TEXT_MUTED));
            return;
        }

        let q = search_text.trim().to_lowercase();
        let filtered_rows: Vec<_> = mat
            .rows
            .iter()
            .filter(|r| {
                if *only_risk && r.alert_level == "normal" && r.risk_score < 20 {
                    return false;
                }
                if !q.is_empty()
                    && !r.code.to_lowercase().contains(&q)
                    && !r.name.to_lowercase().contains(&q)
                {
                    return false;
                }
                true
            })
            .collect();

        let col_stu_w = 195.0;
        let col_cell_w = 112.0;
        let col_sum_w = 88.0;
        let row_h = 34.0;

        ScrollArea::horizontal()
            .id_salt("matrix_h_scroll")
            .show(ui, |ui| {
                // Header row
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    draw_hdr_cell(ui, "Sinh viên (Mã / Tên)", col_stu_w, 38.0);
                    for (idx, sname) in mat.subjects.iter().enumerate() {
                        let tot = mat.subject_totals.get(idx).copied().unwrap_or(0);
                        let short: String = sname.chars().take(15).collect();
                        let lbl = if sname.chars().count() > 15 {
                            format!("{}…\n({}b)", short, tot)
                        } else {
                            format!("{}\n({}b)", sname, tot)
                        };
                        draw_hdr_cell(ui, &lbl, col_cell_w, 38.0);
                    }
                    draw_hdr_cell(ui, "Tổng hợp\nCC% | ĐTB", col_sum_w, 38.0);
                });

                ui.add_space(3.0);

                // Body rows
                ScrollArea::vertical()
                    .id_salt("matrix_v_scroll")
                    .max_height(560.0)
                    .show(ui, |ui| {
                        for row in filtered_rows {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;

                                // Ô Sinh viên
                                let (afg, abg) = theme::alert_colors(&row.alert_level);
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(col_stu_w, row_h),
                                    Sense::click(),
                                );
                                let bg = if resp.hovered() { BRAND_SOFT } else { Color32::WHITE };
                                ui.painter().rect_filled(rect, Rounding::same(4.0), bg);
                                ui.painter().rect_stroke(
                                    rect,
                                    Rounding::same(4.0),
                                    egui::Stroke::new(0.8_f32, BORDER),
                                );
                                // Thanh màu mức cảnh báo bên trái
                                let bar = egui::Rect::from_min_size(
                                    rect.min,
                                    Vec2::new(4.0, row_h),
                                );
                                ui.painter().rect_filled(bar, Rounding::same(2.0), afg);

                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 5.0),
                                    egui::Align2::LEFT_TOP,
                                    &row.name,
                                    egui::FontId::proportional(12.0),
                                    TEXT_MAIN,
                                );
                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 19.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{} • Rủi ro: {}", row.code, row.risk_score),
                                    egui::FontId::proportional(10.5),
                                    TEXT_MUTED,
                                );
                                if resp.clicked() {
                                    actions.push(UiAction::OpenInspector(row.student_id, None));
                                }

                                // Các ô Môn học
                                for cell in &row.cells {
                                    let (c_bg, c_fg) = if cell.is_ban_risk {
                                        (DANGER_BG, DANGER)
                                    } else if cell.is_near_ban {
                                        (WARN_BG, WARN)
                                    } else if cell.num_absences > 0 {
                                        (Color32::from_rgb(0xF8, 0xFA, 0xFC), TEXT_MAIN)
                                    } else if !cell.passed {
                                        (DANGER_BG, DANGER)
                                    } else {
                                        (SUCCESS_BG, SUCCESS)
                                    };

                                    let score_txt = match (cell.final_score, cell.midterm_score) {
                                        (Some(f), _) => format!("CK {:.1}", f),
                                        (None, Some(m)) => format!("GK {:.1}", m),
                                        _ => "—".to_string(),
                                    };
                                    let att_txt = if cell.total_schedules > 0 {
                                        format!("{}b ({:.0}%)", cell.num_absences, cell.absence_rate)
                                    } else {
                                        "—".to_string()
                                    };
                                    let label = match mode {
                                        MatrixCellMode::Both => format!("{}\n{}", att_txt, score_txt),
                                        MatrixCellMode::AttendanceOnly => att_txt,
                                        MatrixCellMode::ScoreOnly => score_txt,
                                    };

                                    let (crect, cresp) = ui.allocate_exact_size(
                                        Vec2::new(col_cell_w, row_h),
                                        Sense::click(),
                                    );
                                    ui.painter().rect_filled(
                                        crect,
                                        Rounding::same(4.0),
                                        if cresp.hovered() { BRAND_SOFT } else { c_bg },
                                    );
                                    ui.painter().rect_stroke(
                                        crect,
                                        Rounding::same(4.0),
                                        egui::Stroke::new(
                                            if cresp.hovered() { 1.4_f32 } else { 0.6_f32 },
                                            if cresp.hovered() { BRAND } else { BORDER },
                                        ),
                                    );
                                    ui.painter().text(
                                        crect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        label,
                                        egui::FontId::proportional(11.0),
                                        c_fg,
                                    );
                                    if cresp.clicked() {
                                        actions.push(UiAction::OpenInspector(
                                            row.student_id,
                                            Some(cell.subject_name.clone()),
                                        ));
                                    }
                                    cresp.on_hover_text(format!(
                                        "{} — {}\nVắng: {}/{} buổi ({:.1}%)\nGK: {} | CK: {}",
                                        row.name,
                                        cell.subject_name,
                                        cell.num_absences,
                                        cell.total_schedules,
                                        cell.absence_rate,
                                        cell.midterm_score.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "-".into()),
                                        cell.final_score.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "-".into()),
                                    ));
                                }

                                // Ô Tổng hợp cuối hàng
                                let (srect, _) = ui.allocate_exact_size(
                                    Vec2::new(col_sum_w, row_h),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(srect, Rounding::same(4.0), abg);
                                ui.painter().text(
                                    srect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{:.0}% | {:.1}", row.attendance_rate, row.avg_score),
                                    egui::FontId::proportional(11.5),
                                    afg,
                                );
                            });
                            ui.add_space(2.0);
                        }
                    });
            });
    });
}

fn draw_hdr_cell(ui: &mut Ui, text: &str, w: f32, h: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().rect_filled(rect, Rounding::same(4.0), BRAND);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(11.0),
        Color32::WHITE,
    );
}
