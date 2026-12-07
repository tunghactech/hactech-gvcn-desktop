use egui::{Color32, RichText, Rounding, Sense, Ui, Vec2};
use egui_extras::{Column, TableBuilder};
use egui_plot::{Bar, BarChart, Line, Plot, PlotPoints};

use crate::models::ClassFullAnalytics;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

pub fn render_temporal(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    subtab: &mut usize,
    selected_day_iso: &mut Option<String>,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Trục Thời gian — Theo dõi Đi học theo Ngày / Tuần / Tháng / Học kỳ")
                    .size(15.0)
                    .strong()
                    .color(BRAND),
            );
            ui.separator();
            ui.selectable_value(subtab, 0, "Heatmap theo Ngày");
            ui.selectable_value(subtab, 1, "Xu hướng theo Tuần");
            ui.selectable_value(subtab, 2, "Xu hướng theo Tháng");
            ui.selectable_value(
                subtab,
                3,
                format!("Nghỉ liên tiếp ({})", data.temporal.streaks.len()),
            );
        });
    });

    ui.add_space(8.0);

    match *subtab {
        0 => render_day_heatmap(ui, data, selected_day_iso, actions),
        1 => render_trend_view(
            ui,
            "Biểu đồ Chuyên cần & Lượt vắng theo từng Tuần trong Học kỳ",
            &data.temporal.weekly_trend,
            "trend_week_plot",
        ),
        2 => render_trend_view(
            ui,
            "Biểu đồ Chuyên cần & Lượt vắng theo từng Tháng",
            &data.temporal.monthly_trend,
            "trend_month_plot",
        ),
        _ => render_streaks(ui, data, actions),
    }
}

fn render_day_heatmap(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    selected_day_iso: &mut Option<String>,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Lưới mật độ vắng theo Ngày học (bấm vào từng ngày để xem chi tiết bên dưới)")
                    .size(13.5)
                    .strong(),
            );
            ui.separator();
            theme::badge(ui, "0–1 lượt: Xanh", SUCCESS, SUCCESS_BG);
            theme::badge(ui, "2–4 lượt: Vàng", WARN, WARN_BG);
            theme::badge(ui, "≥5 lượt: Đỏ", DANGER, DANGER_BG);
        });
        ui.add_space(8.0);

        if data.temporal.days.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu điểm danh theo ngày.").color(TEXT_MUTED));
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for day in data.temporal.days.iter().take(60) {
                let is_sel = selected_day_iso.as_deref() == Some(day.date.as_str());
                let (fg, bg) = if day.absent_count >= 5 {
                    (DANGER, DANGER_BG)
                } else if day.absent_count >= 2 {
                    (WARN, WARN_BG)
                } else {
                    (SUCCESS, SUCCESS_BG)
                };
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(78.0, 44.0), Sense::click());
                ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
                ui.painter().rect_stroke(
                    rect,
                    Rounding::same(6.0),
                    egui::Stroke::new(if is_sel { 2.2_f32 } else { 0.8_f32 }, if is_sel { BRAND } else { BORDER }),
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
                    format!("Vắng: {}", day.absent_count),
                    egui::FontId::proportional(11.5),
                    fg,
                );
                if resp.clicked() {
                    *selected_day_iso = Some(day.date.clone());
                }
            }
        });
    });

    ui.add_space(10.0);

    // Chi tiết ngày đang chọn
    if let Some(day) = data
        .temporal
        .days
        .iter()
        .find(|d| Some(d.date.as_str()) == selected_day_iso.as_deref())
        .or_else(|| data.temporal.days.first())
    {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "Chi tiết ngày {} ({}) — Vắng KP: {} | Có phép: {} | Đi muộn: {} | Có mặt: {}",
                    day.date_vn, day.weekday, day.absent_count, day.excused_count, day.late_count, day.present_count
                ))
                .size(14.0)
                .strong()
                .color(BRAND),
            );
            ui.add_space(6.0);

            if day.lines.is_empty() {
                ui.label(RichText::new("Ngày này cả lớp đi học đầy đủ, không có lượt vắng/muộn!").color(SUCCESS));
                return;
            }

            TableBuilder::new(ui)
                .id_salt("day_detail_tbl")
                .striped(true)
                .max_scroll_height(280.0)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::initial(85.0))
                .column(Column::initial(170.0))
                .column(Column::remainder().at_least(160.0))
                .column(Column::initial(110.0))
                .column(Column::initial(145.0))
                .column(Column::initial(95.0))
                .header(24.0, |mut h| {
                    h.col(|ui| { ui.strong("Mã SV"); });
                    h.col(|ui| { ui.strong("Họ và tên"); });
                    h.col(|ui| { ui.strong("Môn học"); });
                    h.col(|ui| { ui.strong("Tiết học"); });
                    h.col(|ui| { ui.strong("Giảng viên"); });
                    h.col(|ui| { ui.strong("Trạng thái"); });
                })
                .body(|mut body| {
                    for ln in &day.lines {
                        body.row(26.0, |mut row| {
                            row.col(|ui| { ui.label(&ln.student_code); });
                            row.col(|ui| {
                                if ui.link(RichText::new(&ln.student_name).color(BRAND).strong()).clicked() {
                                    actions.push(UiAction::OpenInspector(
                                        ln.student_id,
                                        Some(ln.subject_name.clone()),
                                    ));
                                }
                            });
                            row.col(|ui| { ui.label(&ln.subject_name); });
                            row.col(|ui| { ui.label(&ln.period_text); });
                            row.col(|ui| { ui.label(&ln.lecturer); });
                            row.col(|ui| {
                                let (fg, bg) = match ln.status.as_str() {
                                    "absent" => (DANGER, DANGER_BG),
                                    "excused" => (INFO, INFO_BG),
                                    _ => (WARN, WARN_BG),
                                };
                                theme::badge(ui, &ln.status_label, fg, bg);
                            });
                        });
                    }
                });
        });
    }
}

fn render_trend_view(
    ui: &mut Ui,
    title: &str,
    points: &[crate::models::ClassTrendPoint],
    plot_id: &str,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(RichText::new(title).size(14.0).strong().color(TEXT_MAIN));
        ui.add_space(6.0);
        if points.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu xu hướng.").color(TEXT_MUTED));
            return;
        }

        let labels: Vec<String> = points.iter().map(|p| p.label.clone()).collect();
        let cc_pts: Vec<[f64; 2]> = points
            .iter()
            .enumerate()
            .map(|(i, p)| [i as f64, p.attendance_rate])
            .collect();
        let abs_bars: Vec<Bar> = points
            .iter()
            .enumerate()
            .map(|(i, p)| Bar::new(i as f64, p.absent_turns as f64).fill(Color32::from_rgb(0xFC, 0xA5, 0xA5)))
            .collect();

        ui.columns(2, |cols| {
            cols[0].label(RichText::new("Tỷ lệ Chuyên cần (%)").strong().color(BRAND));
            let l1 = labels.clone();
            Plot::new(format!("{}_cc", plot_id))
                .height(220.0)
                .include_y(60.0)
                .include_y(102.0)
                .x_axis_formatter(move |m, _| l1.get(m.value.round() as usize).cloned().unwrap_or_default())
                .show(&mut cols[0], |pui| {
                    pui.line(Line::new(PlotPoints::from(cc_pts)).color(BRAND).width(2.5_f32));
                });

            cols[1].label(RichText::new("Tổng lượt vắng không phép").strong().color(DANGER));
            let l2 = labels.clone();
            Plot::new(format!("{}_abs", plot_id))
                .height(220.0)
                .x_axis_formatter(move |m, _| l2.get(m.value.round() as usize).cloned().unwrap_or_default())
                .show(&mut cols[1], |pui| {
                    pui.bar_chart(BarChart::new(abs_bars).width(0.55));
                });
        });

        ui.add_space(10.0);
        TableBuilder::new(ui)
            .id_salt(format!("{}_tbl", plot_id))
            .striped(true)
            .max_scroll_height(220.0)
            .column(Column::initial(130.0))
            .column(Column::initial(120.0))
            .column(Column::initial(120.0))
            .column(Column::remainder())
            .header(24.0, |mut h| {
                h.col(|ui| { ui.strong("Mốc thời gian"); });
                h.col(|ui| { ui.strong("Tỷ lệ CC (%)"); });
                h.col(|ui| { ui.strong("Lượt vắng KP"); });
                h.col(|ui| { ui.strong("Lượt đi học / Phép"); });
            })
            .body(|mut body| {
                for p in points.iter().rev() {
                    body.row(24.0, |mut row| {
                        row.col(|ui| { ui.strong(&p.label); });
                        row.col(|ui| { ui.label(format!("{:.1}%", p.attendance_rate)); });
                        row.col(|ui| { ui.label(RichText::new(format!("{}", p.absent_turns)).color(DANGER).strong()); });
                        row.col(|ui| { ui.label(format!("{}", p.present_turns)); });
                    });
                }
            });
    });
}

fn render_streaks(ui: &mut Ui, data: &ClassFullAnalytics, actions: &mut Vec<UiAction>) {
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Cảnh báo sớm: Sinh viên đang có chuỗi ngày nghỉ liên tiếp (≥ 2 ngày)")
                .size(14.0)
                .strong()
                .color(DANGER),
        );
        ui.add_space(6.0);
        if data.temporal.streaks.is_empty() {
            ui.label(RichText::new("Không có sinh viên nào nghỉ liên tiếp ≥ 2 ngày gần đây.").color(SUCCESS));
            return;
        }
        TableBuilder::new(ui)
            .id_salt("streaks_tbl")
            .striped(true)
            .column(Column::initial(90.0))
            .column(Column::initial(175.0))
            .column(Column::initial(110.0))
            .column(Column::initial(110.0))
            .column(Column::remainder())
            .column(Column::initial(85.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Mã SV"); });
                h.col(|ui| { ui.strong("Họ và tên"); });
                h.col(|ui| { ui.strong("Chuỗi nghỉ"); });
                h.col(|ui| { ui.strong("Ngày gần nhất"); });
                h.col(|ui| { ui.strong("Các môn đã bỏ"); });
                h.col(|ui| { ui.strong("Hồ sơ"); });
            })
            .body(|mut body| {
                for s in &data.temporal.streaks {
                    body.row(28.0, |mut row| {
                        row.col(|ui| { ui.strong(&s.code); });
                        row.col(|ui| { ui.strong(&s.name); });
                        row.col(|ui| {
                            let (fg, bg) = if s.streak_days >= 3 { (DANGER, DANGER_BG) } else { (WARN, WARN_BG) };
                            theme::badge(ui, &format!("{} ngày liền", s.streak_days), fg, bg);
                        });
                        row.col(|ui| { ui.label(&s.last_absent_date); });
                        row.col(|ui| { ui.label(&s.subjects); });
                        row.col(|ui| {
                            if ui.small_button("Xem 360°").clicked() {
                                actions.push(UiAction::OpenInspector(s.student_id, None));
                            }
                        });
                    });
                }
            });
    });
}
