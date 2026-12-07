use egui::{Color32, RichText, Rounding, ScrollArea, Stroke, Ui};
use egui_extras::{Column, TableBuilder};

use crate::models::{ClassFullAnalytics, StudentRowDto};
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

fn build_student_conclusion(st: &StudentRowDto, streak: i32) -> (String, Color32, Color32) {
    if st.study_status == "withdrawing" || st.tuition_status == "withdrawing" {
        return (
            "Đang làm thủ tục xin rút học phí / bảo lưu".to_string(),
            DANGER,
            DANGER_BG,
        );
    }
    if st.has_ban_risk {
        return (
            format!("Nguy cơ cấm thi: {}", st.ban_risk_subjects),
            DANGER,
            DANGER_BG,
        );
    }
    if streak >= 3 {
        return (
            format!("Nghỉ liền {} ngày học gần đây — cần gọi gia đình ngay", streak),
            DANGER,
            DANGER_BG,
        );
    }
    if st.absent_semester >= 10 {
        return (
            format!("Đã nghỉ {} buổi từ đầu kỳ (rất nhiều)", st.absent_semester),
            DANGER,
            DANGER_BG,
        );
    }
    if st.max_subject_absence_rate >= 15.0 {
        return (
            format!(
                "Sắp chạm ngưỡng cấm thi ({:.0}%) — nhắc đi học đủ",
                st.max_subject_absence_rate
            ),
            WARN,
            WARN_BG,
        );
    }
    if streak >= 2 {
        return (
            format!("Nghỉ liên tiếp {} ngày gần đây", streak),
            WARN,
            WARN_BG,
        );
    }
    if st.tuition_status == "unpaid" {
        return (
            format!("Chưa đóng học phí ({})", if st.tuition_reason.is_empty() { "chưa có lý do" } else { &st.tuition_reason }),
            WARN,
            WARN_BG,
        );
    }
    if st.absent_semester >= 3 {
        return (
            format!("Đã nghỉ {} buổi trong kỳ: {}", st.absent_semester, st.missed_subjects_summary),
            WARN,
            WARN_BG,
        );
    }
    (
        "Đi học ổn định".to_string(),
        SUCCESS,
        SUCCESS_BG,
    )
}

pub fn render_overview(ui: &mut Ui, data: &ClassFullAnalytics, actions: &mut Vec<UiAction>) {
    let k = &data.dashboard.kpi;

    // Hàng 1: 5 thẻ tổng quan bằng tiếng Việt rõ ràng
    ui.columns(5, |cols| {
        theme::kpi_card(
            &mut cols[0],
            "Sĩ số cả lớp",
            &format!("{} sinh viên", k.student_count),
            &format!("Đi học đủ 100%: {} em", k.perfect_count),
            TEXT_MAIN,
        );
        theme::kpi_card(
            &mut cols[1],
            "Tỷ lệ đi học của lớp",
            &format!("{:.1}%", data.class_attendance_rate),
            &format!(
                "Kỳ đang xem: {} lượt vắng ({} em)",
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
            "Cần gọi phụ huynh ngay",
            &format!("{} em", k.critical_count),
            "Sắp/đã cấm thi ≥20% hoặc rút học phí",
            DANGER,
        );
        theme::kpi_card(
            &mut cols[3],
            "Sắp chạm ngưỡng cấm thi",
            &format!("{} em", data.near_ban_count),
            &format!("Tổng số em cần nhắc nhở: {} em", k.warning_count),
            WARN,
        );
        theme::kpi_card(
            &mut cols[4],
            &format!("Học phí tháng {}", data.dashboard.selected_month),
            &format!("{}/{} em", k.tuition_paid_count, k.student_count),
            &format!(
                "Chưa đóng / Rút: {} em • Điểm TB: {:.1}",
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

    // Hàng 2: So sánh 4 tuần gần nhất (dễ đọc hơn biểu đồ zigzag) + Việc cần xử lý hôm nay
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.set_min_height(185.0);
            ui.label(
                RichText::new("Tình hình đi học 4 tuần gần nhất")
                    .size(14.0)
                    .strong()
                    .color(TEXT_MAIN),
            );
            ui.label(
                RichText::new("Giúp thầy/cô thấy ngay tuần này lớp đi học tốt hơn hay kém hơn tuần trước.")
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
            ui.add_space(8.0);

            let weeks = &data.temporal.weekly_trend;
            if weeks.is_empty() {
                ui.label(RichText::new("Chưa có dữ liệu điểm danh theo tuần.").color(TEXT_MUTED));
            } else {
                let start = weeks.len().saturating_sub(4);
                let recent = &weeks[start..];
                for (i, w) in recent.iter().enumerate() {
                    let prev_rate = if i > 0 {
                        Some(recent[i - 1].attendance_rate)
                    } else if start > 0 {
                        Some(weeks[start - 1].attendance_rate)
                    } else {
                        None
                    };
                    let diff_txt = match prev_rate {
                        Some(pr) => {
                            let d = w.attendance_rate - pr;
                            if d > 0.2 {
                                (format!("Tăng +{:.1}% so tuần trước", d), SUCCESS)
                            } else if d < -0.2 {
                                (format!("Giảm {:.1}% so tuần trước", d), DANGER)
                            } else {
                                ("Ổn định so tuần trước".to_string(), TEXT_MUTED)
                            }
                        }
                        None => ("Tuần đầu ghi nhận".to_string(), TEXT_MUTED),
                    };
                    egui::Frame::none()
                        .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
                        .stroke(Stroke::new(0.8_f32, BORDER))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.strong(&w.label);
                                ui.label(
                                    RichText::new(format!("• Đi học: {:.1}%", w.attendance_rate))
                                        .strong()
                                        .color(if w.attendance_rate >= 90.0 { SUCCESS } else { WARN }),
                                );
                                ui.label(
                                    RichText::new(format!("(Vắng {} lượt)", w.absent_turns))
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(diff_txt.0).size(11.5).color(diff_txt.1).strong(),
                                        );
                                    },
                                );
                            });
                        });
                    ui.add_space(4.0);
                }
            }
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.set_min_height(185.0);
            ui.label(
                RichText::new(format!(
                    "Việc cần xử lý hôm nay ({} việc)",
                    data.inbox.len()
                ))
                .size(14.0)
                .strong()
                .color(BRAND),
            );
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_salt("overview_inbox")
                .max_height(148.0)
                .show(ui, |ui| {
                    if data.inbox.is_empty() {
                        ui.label(
                            RichText::new("Tốt lắm! Hôm nay chưa có vấn đề khẩn cấp nào cần xử lý.")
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
                                .rounding(Rounding::same(6.0))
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
                                                    if ui.small_button("Xem hồ sơ").clicked() {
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

    // Hàng 3: Danh sách sinh viên cần chú ý (bỏ số rủi ro 0/100, viết câu kết luận rõ ràng)
    theme::card_frame().show(ui, |ui| {
        let mut risky: Vec<_> = data
            .dashboard
            .students
            .iter()
            .filter(|s| {
                s.alert_level == "critical"
                    || s.alert_level == "warning"
                    || *data.student_streaks.get(&s.id).unwrap_or(&0) >= 2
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
                    "Sinh viên cần chú ý & Liên hệ Phụ huynh ({} em)",
                    risky.len()
                ))
                .size(14.0)
                .strong()
                .color(DANGER),
            );
            ui.label(
                RichText::new("(Bấm vào tên sinh viên để mở Hồ sơ nhanh và mẫu tin nhắn gửi Phụ huynh)")
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
        ui.add_space(6.0);

        if risky.is_empty() {
            ui.label(
                RichText::new("Cả lớp đang đi học đều, không có em nào ở mức cảnh báo.")
                    .color(SUCCESS),
            );
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(88.0))
            .column(Column::initial(165.0))
            .column(Column::initial(185.0))
            .column(Column::remainder().at_least(210.0))
            .column(Column::initial(185.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Mã SV"); });
                h.col(|ui| { ui.strong("Họ và tên"); });
                h.col(|ui| { ui.strong("Tình hình nghỉ học"); });
                h.col(|ui| { ui.strong("Vấn đề chính cần lưu ý"); });
                h.col(|ui| { ui.strong("Liên hệ nhanh"); });
            })
            .body(|mut body| {
                for st in risky {
                    let streak = *data.student_streaks.get(&st.id).unwrap_or(&0);
                    let (conclusion, fg, bg) = build_student_conclusion(st, streak);
                    body.row(32.0, |mut row| {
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
                            let txt = if st.absent_today > 0 {
                                format!(
                                    "Hôm nay nghỉ {} • Cả kỳ: {} buổi",
                                    st.absent_today, st.absent_semester
                                )
                            } else {
                                format!(
                                    "Tháng này: {} • Cả kỳ: {} buổi",
                                    st.absent_month, st.absent_semester
                                )
                            };
                            ui.label(
                                RichText::new(txt)
                                    .size(12.0)
                                    .color(if st.absent_today > 0 { DANGER } else { TEXT_MAIN }),
                            );
                        });
                        row.col(|ui| {
                            theme::badge(ui, &conclusion, fg, bg);
                        });
                        row.col(|ui| {
                            if ui.small_button("Hồ sơ").clicked() {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                            if !st.zalo_url.is_empty() && ui.small_button("Nhắn Zalo").clicked() {
                                let _ = open::that(&st.zalo_url);
                            }
                            if ui.small_button("Chép tin").clicked() {
                                actions.push(UiAction::CopyText(st.zalo_message.clone()));
                            }
                        });
                    });
                }
            });
    });
}
