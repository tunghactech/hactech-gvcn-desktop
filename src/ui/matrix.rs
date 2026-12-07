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
                RichText::new("Sổ Chuyên cần & Sổ Điểm cả lớp theo từng Môn học")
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
            ui.selectable_value(mode, MatrixCellMode::AttendanceOnly, "Sổ Chuyên cần");
            ui.selectable_value(mode, MatrixCellMode::ScoreOnly, "Sổ Điểm cả lớp");
            ui.selectable_value(mode, MatrixCellMode::Both, "Xem cả hai");
            ui.checkbox(only_risk, "Chỉ hiện em cần chú ý");
        });
        ui.label(
            RichText::new("Bấm vào bất kỳ ô nào để mở Hồ sơ nhanh của sinh viên đó cho đúng môn học đang xem.")
                .size(11.5)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);

        let mat = &data.matrix;
        if mat.subjects.is_empty() || mat.rows.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu bảng tổng hợp lớp.").color(TEXT_MUTED));
            return;
        }

        let q = search_text.trim().to_lowercase();
        let filtered_rows: Vec<_> = mat
            .rows
            .iter()
            .filter(|r| {
                if *only_risk && r.alert_level == "normal" {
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

        let col_stu_w = 205.0;
        let col_cell_w = 122.0;
        let col_sum_w = 105.0;
        let row_h = 36.0;

        ScrollArea::horizontal()
            .id_salt("matrix_h_scroll")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    draw_hdr_cell(ui, "Sinh viên", col_stu_w, 40.0);
                    for (idx, sname) in mat.subjects.iter().enumerate() {
                        let tot = mat.subject_totals.get(idx).copied().unwrap_or(0);
                        let short: String = sname.chars().take(16).collect();
                        let lbl = if sname.chars().count() > 16 {
                            format!("{}…\n({} buổi)", short, tot)
                        } else {
                            format!("{}\n({} buổi)", sname, tot)
                        };
                        draw_hdr_cell(ui, &lbl, col_cell_w, 40.0);
                    }
                    draw_hdr_cell(ui, "Tổng hợp\nĐi học | ĐTB", col_sum_w, 40.0);
                });

                ui.add_space(3.0);

                ScrollArea::vertical()
                    .id_salt("matrix_v_scroll")
                    .max_height(550.0)
                    .show(ui, |ui| {
                        for row in filtered_rows {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;

                                let (afg, abg) = theme::alert_colors(&row.alert_level);
                                let status_vn = match row.alert_level.as_str() {
                                    "critical" => "Báo động đỏ",
                                    "warning" => "Cần nhắc nhở",
                                    "notice" => "Nghỉ ít",
                                    _ => "Đi học tốt",
                                };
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
                                let bar = egui::Rect::from_min_size(rect.min, Vec2::new(4.0, row_h));
                                ui.painter().rect_filled(bar, Rounding::same(2.0), afg);

                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 5.0),
                                    egui::Align2::LEFT_TOP,
                                    &row.name,
                                    egui::FontId::proportional(12.5),
                                    TEXT_MAIN,
                                );
                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 20.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{} • {}", row.code, status_vn),
                                    egui::FontId::proportional(10.5),
                                    afg,
                                );
                                if resp.clicked() {
                                    actions.push(UiAction::OpenInspector(row.student_id, None));
                                }

                                for cell in &row.cells {
                                    let (c_bg, c_fg) = match mode {
                                        MatrixCellMode::ScoreOnly => {
                                            let sc_v = cell.final_score.or(cell.midterm_score);
                                            if !cell.passed || sc_v.map(|v| v < 5.0).unwrap_or(false) {
                                                (DANGER_BG, DANGER)
                                            } else if sc_v.map(|v| v >= 7.0).unwrap_or(false) {
                                                (SUCCESS_BG, SUCCESS)
                                            } else if sc_v.is_some() {
                                                (WARN_BG, WARN)
                                            } else {
                                                (Color32::from_rgb(0xF8, 0xFA, 0xFC), TEXT_MUTED)
                                            }
                                        }
                                        _ => {
                                            if cell.is_ban_risk {
                                                (DANGER_BG, DANGER)
                                            } else if cell.is_near_ban {
                                                (WARN_BG, WARN)
                                            } else if cell.num_absences > 0 {
                                                (Color32::from_rgb(0xF8, 0xFA, 0xFC), TEXT_MAIN)
                                            } else {
                                                (SUCCESS_BG, SUCCESS)
                                            }
                                        }
                                    };

                                    let att_txt = if cell.total_schedules == 0 {
                                        "Chưa học".to_string()
                                    } else if cell.is_ban_risk {
                                        format!("Cấm thi ({}/{})", cell.num_absences, cell.total_schedules)
                                    } else if cell.is_near_ban {
                                        format!("Sắp cấm ({}/{})", cell.num_absences, cell.total_schedules)
                                    } else if cell.num_absences == 0 {
                                        "Đi đủ".to_string()
                                    } else {
                                        format!("Nghỉ {} buổi", cell.num_absences)
                                    };

                                    let score_txt = match (cell.final_score, cell.midterm_score) {
                                        (Some(f), _) => format!("Cuối kỳ: {:.1}", f),
                                        (None, Some(m)) => format!("Giữa kỳ: {:.1}", m),
                                        _ => "Chưa có điểm".to_string(),
                                    };

                                    let label = match mode {
                                        MatrixCellMode::AttendanceOnly => att_txt,
                                        MatrixCellMode::ScoreOnly => score_txt,
                                        MatrixCellMode::Both => format!("{}\n{}", att_txt, score_txt),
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
                                        egui::FontId::proportional(11.5),
                                        c_fg,
                                    );
                                    if cresp.clicked() {
                                        actions.push(UiAction::OpenInspector(
                                            row.student_id,
                                            Some(cell.subject_name.clone()),
                                        ));
                                    }
                                    cresp.on_hover_text(format!(
                                        "{} — Môn {}\nNghỉ: {}/{} buổi ({:.1}%)\nGiữa kỳ: {} | Cuối kỳ: {}",
                                        row.name,
                                        cell.subject_name,
                                        cell.num_absences,
                                        cell.total_schedules,
                                        cell.absence_rate,
                                        cell.midterm_score.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "Chưa có".into()),
                                        cell.final_score.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "Chưa có".into()),
                                    ));
                                }

                                let (srect, _) = ui.allocate_exact_size(
                                    Vec2::new(col_sum_w, row_h),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(srect, Rounding::same(4.0), abg);
                                ui.painter().text(
                                    srect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{:.0}% | ĐTB {:.1}", row.attendance_rate, row.avg_score),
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
        egui::FontId::proportional(11.5),
        Color32::WHITE,
    );
}
