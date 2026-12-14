use egui::{Color32, RichText, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2};

use crate::models::ClassFullAnalytics;
use crate::ui::temporal;
use crate::ui::theme::{self, *};
use crate::ui::{MatrixCellMode, UiAction};

#[allow(clippy::too_many_arguments)]
pub fn render_matrix_timeline(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    subtab: &mut usize,
    temporal_subtab: &mut usize,
    search_text: &mut String,
    mode: &mut MatrixCellMode,
    only_risk: &mut bool,
    selected_day_iso: &mut Option<String>,
    actions: &mut Vec<UiAction>,
) {
    // Thanh tab con của Phần 3
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let subj_cnt = data.matrix.subjects.len();
            let stu_cnt = data.matrix.rows.len();
            for (idx, lbl) in [
                (
                    0usize,
                    format!("Ma trận Chuyên cần & Điểm cả lớp ({} SV × {} Môn)", stu_cnt, subj_cnt),
                ),
                (
                    1usize,
                    format!(
                        "Lịch điểm danh Ngày – Tuần – Tháng & Biểu đồ ({} ngày)",
                        data.temporal.days.len()
                    ),
                ),
            ] {
                let active = *subtab == idx;
                let btn = egui::Button::new(
                    RichText::new(lbl)
                        .size(13.0)
                        .strong()
                        .color(if active { Color32::WHITE } else { TEXT_MAIN }),
                )
                .fill(if active { BRAND } else { BG_APP })
                .rounding(Rounding::same(6.0));
                if ui.add(btn).clicked() {
                    *subtab = idx;
                }
            }
        });
    });

    ui.add_space(8.0);

    if *subtab == 1 {
        temporal::render_temporal(ui, data, temporal_subtab, selected_day_iso, actions);
        return;
    }

    render_matrix_body(ui, data, search_text, mode, only_risk, actions);

    ui.add_space(10.0);

    // HÀNG DƯỚI: XEM NHANH LỊCH THEO NGÀY (60%) + CẢNH BÁO NGHỈ LIÊN TIẾP (40%)
    let avail = ui.available_width();
    let left_w = ((avail - 12.0) * 0.59).max(380.0);
    let right_w = (avail - 12.0 - left_w).max(260.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;

        // Trái: Bản đồ chuyên cần các ngày gần nhất
        let left_outer = ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width((left_w - 26.0).max(240.0));
                    ui.set_min_height(215.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Bản đồ chuyên cần theo Ngày gần nhất")
                                .size(14.0)
                                .strong()
                                .color(BRAND),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Xem đầy đủ 60 ngày & Biểu đồ →").clicked() {
                                *subtab = 1;
                            }
                        });
                    });
                    ui.add_space(6.0);

                    if data.temporal.days.is_empty() {
                        ui.label(RichText::new("Chưa có dữ liệu điểm danh theo ngày.").color(TEXT_MUTED));
                        return;
                    }

                    ui.horizontal_wrapped(|ui| {
                        for day in data.temporal.days.iter().take(18) {
                            let is_sel = selected_day_iso.as_deref() == Some(day.date.as_str());
                            let (fg, bg) = if day.absent_count >= 5 {
                                (DANGER, DANGER_BG)
                            } else if day.absent_count >= 2 {
                                (WARN, WARN_BG)
                            } else {
                                (SUCCESS, SUCCESS_BG)
                            };
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(82.0, 42.0), Sense::click());
                            ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
                            ui.painter().rect_stroke(
                                rect,
                                Rounding::same(6.0),
                                Stroke::new(if is_sel { 2.0_f32 } else { 0.8_f32 }, if is_sel { BRAND } else { BORDER }),
                            );
                            let short_d: String = day.date_vn.chars().take(5).collect();
                            ui.painter().text(
                                rect.min + Vec2::new(6.0, 5.0),
                                egui::Align2::LEFT_TOP,
                                format!("{} {}", day.weekday, short_d),
                                egui::FontId::proportional(11.0),
                                TEXT_MAIN,
                            );
                            ui.painter().text(
                                rect.min + Vec2::new(6.0, 22.0),
                                egui::Align2::LEFT_TOP,
                                format!("{} vắng", day.absent_count),
                                egui::FontId::proportional(11.5),
                                fg,
                            );
                            if resp.clicked() {
                                *selected_day_iso = Some(day.date.clone());
                            }
                        }
                    });

                    if let Some(day) = data
                        .temporal
                        .days
                        .iter()
                        .find(|d| Some(d.date.as_str()) == selected_day_iso.as_deref())
                        .or_else(|| data.temporal.days.first())
                    {
                        ui.add_space(6.0);
                        ui.separator();
                        let mut absent_names: Vec<String> = Vec::new();
                        for ln in day.lines.iter().filter(|l| l.status == "absent" || l.status == "excused") {
                            let entry = format!("{} ({})", ln.student_name, ln.subject_name);
                            if !absent_names.contains(&entry) {
                                absent_names.push(entry);
                            }
                        }
                        if absent_names.is_empty() {
                            ui.label(
                                RichText::new(format!("Ngày {} ({}): Cả lớp đi học đầy đủ!", day.date_vn, day.weekday))
                                    .size(12.0)
                                    .color(SUCCESS),
                            );
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "Ngày {} ({}) — Vắng {} lượt: {}",
                                    day.date_vn,
                                    day.weekday,
                                    day.absent_count,
                                    absent_names.into_iter().take(6).collect::<Vec<_>>().join(", ")
                                ))
                                .size(12.0)
                                .color(TEXT_MAIN),
                            );
                        }
                    }
                });
            },
        );

        // Phải: Cảnh báo Nghỉ nhiều ngày liên tiếp
        let right_outer = ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width((right_w - 26.0).max(200.0));
                    ui.set_min_height(215.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Nghỉ nhiều ngày liên tiếp ({} em)",
                                data.temporal.streaks.len()
                            ))
                            .size(14.0)
                            .strong()
                            .color(DANGER),
                        );
                    });
                    ui.add_space(6.0);

                    ScrollArea::vertical()
                        .id_salt("matrix_streaks_preview")
                        .max_height(175.0)
                        .show(ui, |ui| {
                            if data.temporal.streaks.is_empty() {
                                ui.label(
                                    RichText::new("Không có sinh viên nào nghỉ liền ≥ 2 ngày gần đây.")
                                        .size(12.0)
                                        .color(SUCCESS),
                                );
                                return;
                            }
                            for s in &data.temporal.streaks {
                                let (fg, bg) = if s.streak_days >= 3 {
                                    (DANGER, DANGER_BG)
                                } else {
                                    (WARN, WARN_BG)
                                };
                                egui::Frame::none()
                                    .fill(bg)
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} ({}) — Nghỉ {} ngày liền",
                                                        s.name, s.code, s.streak_days
                                                    ))
                                                    .size(12.0)
                                                    .strong()
                                                    .color(fg),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Gần nhất: {} • Môn: {}",
                                                        s.last_absent_date, s.subjects
                                                    ))
                                                    .size(11.0)
                                                    .color(TEXT_MAIN),
                                                );
                                            });
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button("Hồ sơ").clicked() {
                                                    actions.push(UiAction::OpenInspector(s.student_id, None));
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(4.0);
                            }
                        });
                });
            },
        );
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("matrix_row2_left_rect"), left_outer.response.rect);
            d.insert_temp(egui::Id::new("matrix_row2_right_rect"), right_outer.response.rect);
        });
    });
}

fn render_matrix_body(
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
            ui.selectable_value(mode, MatrixCellMode::AttendanceOnly, "Chuyên cần");
            ui.selectable_value(mode, MatrixCellMode::ScoreOnly, "Điểm số");
            ui.selectable_value(mode, MatrixCellMode::Both, "Kết hợp cả 2");
            ui.checkbox(only_risk, "Chỉ hiện SV cần chú ý");
        });
        ui.horizontal_wrapped(|ui| {
            theme::badge(ui, "Đi đủ", SUCCESS, SUCCESS_BG);
            theme::badge(ui, "Nghỉ ít", TEXT_MAIN, BG_APP);
            theme::badge(ui, "Sắp cấm 15–19%", WARN, WARN_BG);
            theme::badge(ui, "Cấm thi ≥20% / <5.0đ", DANGER, DANGER_BG);
            ui.label(
                RichText::new("• Nhấp vào bất kỳ ô nào để mở Hồ sơ 360° đúng môn đó.")
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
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
        let col_cell_w = 128.0;
        let col_sum_w = 110.0;
        let row_h = if *mode == MatrixCellMode::Both {
            42.0
        } else {
            34.0
        };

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
                    .max_height(380.0)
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
                                    Stroke::new(0.8_f32, BORDER),
                                );
                                let bar = egui::Rect::from_min_size(rect.min, Vec2::new(4.0, row_h));
                                ui.painter().rect_filled(bar, Rounding::same(2.0), afg);

                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 6.0),
                                    egui::Align2::LEFT_TOP,
                                    &row.name,
                                    egui::FontId::proportional(12.5),
                                    TEXT_MAIN,
                                );
                                ui.painter().text(
                                    rect.min + Vec2::new(9.0, 22.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{} • {}", row.code, status_vn),
                                    egui::FontId::proportional(10.5),
                                    afg,
                                );
                                if resp.clicked() {
                                    actions.push(UiAction::OpenInspector(row.student_id, None));
                                }

                                for cell in &row.cells {
                                    let fail_score = !cell.passed
                                        || cell.final_score.or(cell.midterm_score).map(|v| v < 5.0).unwrap_or(false);
                                    let (c_bg, c_fg) = match mode {
                                        MatrixCellMode::ScoreOnly => {
                                            let sc_v = cell.final_score.or(cell.midterm_score);
                                            if fail_score {
                                                (DANGER_BG, DANGER)
                                            } else if sc_v.map(|v| v >= 7.0).unwrap_or(false) {
                                                (SUCCESS_BG, SUCCESS)
                                            } else if sc_v.is_some() {
                                                (WARN_BG, WARN)
                                            } else {
                                                (Color32::from_rgb(0xF8, 0xFA, 0xFC), TEXT_MUTED)
                                            }
                                        }
                                        MatrixCellMode::Both => {
                                            if cell.is_ban_risk || fail_score {
                                                (DANGER_BG, DANGER)
                                            } else if cell.is_near_ban {
                                                (WARN_BG, WARN)
                                            } else if cell.num_absences > 0 {
                                                (Color32::from_rgb(0xF8, 0xFA, 0xFC), TEXT_MAIN)
                                            } else {
                                                (SUCCESS_BG, SUCCESS)
                                            }
                                        }
                                        MatrixCellMode::AttendanceOnly => {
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
                                        format!("Nghỉ {}b", cell.num_absences)
                                    };

                                    let score_txt = match (cell.final_score, cell.midterm_score) {
                                        (Some(f), _) => format!("CK {:.1}", f),
                                        (None, Some(m)) => format!("GK {:.1}", m),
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
                                        Stroke::new(
                                            if cresp.hovered() { 1.4_f32 } else { 0.6_f32 },
                                            if cresp.hovered() { BRAND } else { BORDER },
                                        ),
                                    );
                                    ui.painter().text(
                                        crect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        label,
                                        egui::FontId::proportional(11.3),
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
