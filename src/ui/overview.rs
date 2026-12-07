use egui::{Color32, RichText, ScrollArea, Ui};
use egui_extras::{Column, TableBuilder};
use egui_plot::{Line, Plot, PlotPoints};

use crate::models::ClassFullAnalytics;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

pub fn render_overview(ui: &mut Ui, data: &ClassFullAnalytics, actions: &mut Vec<UiAction>) {
    let k = &data.dashboard.kpi;

    // 5 Thẻ KPI tổng quan
    ui.columns(5, |cols| {
        theme::kpi_card(
            &mut cols[0],
            "Sĩ số Lớp",
            &format!("{} SV", k.student_count),
            &format!("Đi đủ 100%: {} SV", k.perfect_count),
            TEXT_MAIN,
        );
        theme::kpi_card(
            &mut cols[1],
            "Chuyên cần Lớp",
            &format!("{:.1}%", data.class_attendance_rate),
            &format!(
                "Kỳ lọc: {} lượt vắng ({} SV)",
                k.period_absent_turns, k.period_absent_students
            ),
            if data.class_attendance_rate >= 90.0 {
                SUCCESS
            } else {
                WARN
            },
        );
        theme::kpi_card(
            &mut cols[2],
            "Báo động đỏ (Cấm thi)",
            &format!("{} SV", k.critical_count),
            "Vắng ≥10b / Môn ≥20% / Rút HP",
            DANGER,
        );
        theme::kpi_card(
            &mut cols[3],
            "Cận ngưỡng 15–19%",
            &format!("{} SV", data.near_ban_count),
            &format!("Cảnh báo chung: {} SV", k.warning_count),
            WARN,
        );
        theme::kpi_card(
            &mut cols[4],
            &format!("Học phí ({})", data.dashboard.selected_month),
            &format!("{:.1}%", k.tuition_paid_rate),
            &format!(
                "Chưa nộp/Rút: {} SV • ĐTB: {:.1}",
                k.tuition_unpaid_count, data.class_avg_score
            ),
            if k.tuition_unpaid_count == 0 {
                SUCCESS
            } else {
                INFO
            },
        );
    });

    ui.add_space(10.0);

    // Hàng 2: Biểu đồ xu hướng chuyên cần theo Tuần (trái) + Hàng đợi việc cần làm hôm nay (phải)
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.set_min_height(190.0);
            ui.label(
                RichText::new("Xu hướng Tỷ lệ Chuyên cần cả lớp theo Tuần (%)")
                    .size(14.0)
                    .strong()
                    .color(TEXT_MAIN),
            );
            let pts: Vec<[f64; 2]> = data
                .temporal
                .weekly_trend
                .iter()
                .enumerate()
                .map(|(i, p)| [i as f64, p.attendance_rate])
                .collect();
            if pts.is_empty() {
                ui.add_space(40.0);
                ui.label(RichText::new("Chưa có dữ liệu điểm danh theo tuần.").color(TEXT_MUTED));
            } else {
                let labels: Vec<String> = data
                    .temporal
                    .weekly_trend
                    .iter()
                    .map(|p| p.label.clone())
                    .collect();
                Plot::new("overview_weekly_cc")
                    .height(155.0)
                    .include_y(60.0)
                    .include_y(102.0)
                    .allow_drag(false)
                    .allow_zoom(false)
                    .x_axis_formatter(move |mark, _range| {
                        let idx = mark.value.round() as usize;
                        labels.get(idx).cloned().unwrap_or_default()
                    })
                    .show(ui, |plot_ui| {
                        let line = Line::new(PlotPoints::from(pts))
                            .name("Chuyên cần (%)")
                            .color(BRAND)
                            .width(2.5_f32);
                        plot_ui.line(line);
                    });
            }
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.set_min_height(190.0);
            ui.label(
                RichText::new(format!(
                    "Hàng đợi Việc cần làm & Cảnh báo sớm ({})",
                    data.inbox.len()
                ))
                .size(14.0)
                .strong()
                .color(BRAND),
            );
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_salt("overview_inbox")
                .max_height(155.0)
                .show(ui, |ui| {
                    if data.inbox.is_empty() {
                        ui.label(
                            RichText::new("Tuyệt vời! Không có cảnh báo khẩn cấp nào hôm nay.")
                                .color(SUCCESS),
                        );
                    } else {
                        for item in &data.inbox {
                            let (fg, bg) = match item.severity.as_str() {
                                "critical" => (DANGER, DANGER_BG),
                                "warning" => (WARN, WARN_BG),
                                _ => (INFO, INFO_BG),
                            };
                            egui::Frame::none()
                                .fill(bg)
                                .rounding(egui::Rounding::same(6.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&item.title).strong().color(fg).size(12.5),
                                            );
                                            ui.label(
                                                RichText::new(&item.detail).color(TEXT_MAIN).size(11.5),
                                            );
                                        });
                                        if let Some(sid) = item.student_id {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Xem 360°").clicked() {
                                                        actions.push(UiAction::OpenInspector(sid, None));
                                                    }
                                                },
                                            );
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    }
                });
        });
    });

    ui.add_space(10.0);

    // Hàng 3: Top Sinh viên Rủi ro cao nhất
    theme::card_frame().show(ui, |ui| {
        let mut risky: Vec<_> = data
            .dashboard
            .students
            .iter()
            .filter(|s| {
                s.alert_level == "critical"
                    || s.alert_level == "warning"
                    || *data.student_risk_scores.get(&s.id).unwrap_or(&0) >= 35
            })
            .collect();
        risky.sort_by(|a, b| {
            let ra = *data.student_risk_scores.get(&a.id).unwrap_or(&0);
            let rb = *data.student_risk_scores.get(&b.id).unwrap_or(&0);
            rb.cmp(&ra).then_with(|| b.absent_semester.cmp(&a.absent_semester))
        });

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Sinh viên Trọng điểm Cần theo dõi & Liên hệ Phụ huynh ({} SV)",
                    risky.len()
                ))
                .size(14.0)
                .strong()
                .color(DANGER),
            );
            ui.label(
                RichText::new("(Bấm vào tên hoặc nút 360° để mở Inspector bên phải)")
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
        ui.add_space(6.0);

        if risky.is_empty() {
            ui.label(
                RichText::new("Không có sinh viên nào ở mức Cảnh báo hoặc Báo động đỏ.")
                    .color(SUCCESS),
            );
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(85.0).at_least(75.0))
            .column(Column::initial(165.0).at_least(130.0))
            .column(Column::initial(72.0))
            .column(Column::initial(155.0))
            .column(Column::remainder().at_least(160.0))
            .column(Column::initial(175.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Mã SV"); });
                h.col(|ui| { ui.strong("Họ và tên"); });
                h.col(|ui| { ui.strong("Rủi ro"); });
                h.col(|ui| { ui.strong("Vắng (HN/Tuần/Tháng/Kỳ)"); });
                h.col(|ui| { ui.strong("Môn báo động / Lý do"); });
                h.col(|ui| { ui.strong("Thao tác nhanh"); });
            })
            .body(|mut body| {
                for st in risky {
                    let risk = *data.student_risk_scores.get(&st.id).unwrap_or(&0);
                    let streak = *data.student_streaks.get(&st.id).unwrap_or(&0);
                    body.row(30.0, |mut row| {
                        row.col(|ui| {
                            ui.label(RichText::new(&st.code).strong());
                        });
                        row.col(|ui| {
                            if ui
                                .link(RichText::new(&st.name).strong().color(BRAND))
                                .clicked()
                            {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                        });
                        row.col(|ui| {
                            let (fg, bg) = if risk >= 70 || st.alert_level == "critical" {
                                (DANGER, DANGER_BG)
                            } else {
                                (WARN, WARN_BG)
                            };
                            theme::badge(ui, &format!("{}/100", risk), fg, bg);
                        });
                        row.col(|ui| {
                            let txt = format!(
                                "{} / {} / {} / {}b ({:.0}%)",
                                st.absent_today,
                                st.absent_week,
                                st.absent_month,
                                st.absent_semester,
                                st.attendance_rate
                            );
                            ui.label(RichText::new(txt).size(12.0));
                        });
                        row.col(|ui| {
                            let mut info = if !st.ban_risk_subjects.is_empty() {
                                st.ban_risk_subjects.clone()
                            } else {
                                st.missed_subjects_summary.clone()
                            };
                            if streak >= 2 {
                                info = format!("[Nghỉ {} ngày liền] {}", streak, info);
                            }
                            let col = if st.has_ban_risk || streak >= 3 {
                                DANGER
                            } else {
                                Color32::from_rgb(0x47, 0x55, 0x69)
                            };
                            ui.label(RichText::new(info).size(11.5).color(col));
                        });
                        row.col(|ui| {
                            if ui.small_button("360°").clicked() {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                            if !st.zalo_url.is_empty() && ui.small_button("Zalo").clicked() {
                                let _ = open::that(&st.zalo_url);
                            }
                            if ui.small_button("Copy tin").clicked() {
                                actions.push(UiAction::CopyText(st.zalo_message.clone()));
                            }
                        });
                    });
                }
            });
    });
}
