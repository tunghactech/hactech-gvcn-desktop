use egui::{Color32, RichText, Ui};
use egui_extras::{Column, TableBuilder};
use egui_plot::{Bar, BarChart, Plot};

use crate::models::ClassFullAnalytics;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

pub fn render_subjects(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    selected_idx: &mut usize,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(format!(
                "Tình hình Đi học & Điểm số theo từng Môn học ({} môn)",
                data.subjects.len()
            ))
            .size(15.0)
            .strong()
            .color(BRAND),
        );
        ui.label(
            RichText::new("Bấm vào tên môn học bất kỳ để xem phân bố điểm (Giỏi / Khá / Trung bình / Chưa đạt) và danh sách sinh viên của môn đó.")
                .size(11.5)
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);

        if data.subjects.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu môn học trong học kỳ này.").color(TEXT_MUTED));
            return;
        }

        // Gọn xuống 6 cột rõ nghĩa bằng tiếng Việt
        TableBuilder::new(ui)
            .id_salt("subjects_master_tbl")
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::remainder().at_least(210.0))
            .column(Column::initial(85.0))
            .column(Column::initial(110.0))
            .column(Column::initial(180.0))
            .column(Column::initial(155.0))
            .column(Column::initial(100.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Tên môn học"); });
                h.col(|ui| { ui.strong("Số buổi"); });
                h.col(|ui| { ui.strong("Tỷ lệ đi học"); });
                h.col(|ui| { ui.strong("Cảnh báo nghỉ học"); });
                h.col(|ui| { ui.strong("Điểm TB (Giữa / Cuối kỳ)"); });
                h.col(|ui| { ui.strong("Dưới 5 điểm"); });
            })
            .body(|mut body| {
                for (idx, sub) in data.subjects.iter().enumerate() {
                    let is_sel = *selected_idx == idx;
                    body.row(30.0, |mut row| {
                        row.col(|ui| {
                            let lbl = if is_sel {
                                RichText::new(format!("▶ {}", sub.subject_name))
                                    .strong()
                                    .color(BRAND)
                            } else {
                                RichText::new(&sub.subject_name).strong().color(TEXT_MAIN)
                            };
                            if ui.selectable_label(is_sel, lbl).clicked() {
                                *selected_idx = idx;
                            }
                        });
                        row.col(|ui| {
                            ui.label(format!("{} buổi", sub.max_schedules));
                        });
                        row.col(|ui| {
                            let col = if sub.class_attendance_rate < 85.0 {
                                DANGER
                            } else if sub.class_attendance_rate < 92.0 {
                                WARN
                            } else {
                                SUCCESS
                            };
                            ui.label(
                                RichText::new(format!("{:.1}%", sub.class_attendance_rate))
                                    .strong()
                                    .color(col),
                            );
                        });
                        row.col(|ui| {
                            if sub.ban_risk_count > 0 {
                                theme::badge(
                                    ui,
                                    &format!("{} em cấm thi", sub.ban_risk_count),
                                    DANGER,
                                    DANGER_BG,
                                );
                            }
                            if sub.near_ban_count > 0 {
                                theme::badge(
                                    ui,
                                    &format!("{} em sắp cấm thi", sub.near_ban_count),
                                    WARN,
                                    WARN_BG,
                                );
                            }
                            if sub.ban_risk_count == 0 && sub.near_ban_count == 0 {
                                ui.label(RichText::new("Ổn định").color(SUCCESS).size(12.0));
                            }
                        });
                        row.col(|ui| {
                            let mt = sub
                                .avg_midterm
                                .map(|v| format!("{:.1}", v))
                                .unwrap_or_else(|| "Chưa có".into());
                            let fin = sub
                                .avg_final
                                .map(|v| format!("{:.1}", v))
                                .unwrap_or_else(|| "Chưa có".into());
                            ui.label(format!("GK: {} | CK: {}", mt, fin));
                        });
                        row.col(|ui| {
                            if sub.fail_count > 0 {
                                theme::badge(ui, &format!("{} em", sub.fail_count), DANGER, DANGER_BG);
                            } else {
                                ui.label(RichText::new("0 em").color(TEXT_MUTED));
                            }
                        });
                    });
                }
            });
    });

    ui.add_space(10.0);

    if let Some(sub) = data.subjects.get(*selected_idx) {
        ui.columns(2, |cols| {
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.set_min_height(260.0);
                ui.label(
                    RichText::new(format!("Phân bố điểm môn: {}", sub.subject_name))
                        .size(14.0)
                        .strong()
                        .color(TEXT_MAIN),
                );
                ui.label(
                    RichText::new(format!(
                        "Chưa đạt (<5): {} em  •  Trung bình (5–6.9): {} em  •  Khá (7–8.4): {} em  •  Giỏi (8.5–10): {} em",
                        sub.dist_lt5, sub.dist_5_69, sub.dist_7_84, sub.dist_85_10
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.add_space(6.0);

                let bars = vec![
                    Bar::new(0.0, sub.dist_lt5 as f64).name("Chưa đạt (<5)").fill(DANGER),
                    Bar::new(1.0, sub.dist_5_69 as f64).name("Trung bình").fill(WARN),
                    Bar::new(2.0, sub.dist_7_84 as f64).name("Khá").fill(INFO),
                    Bar::new(3.0, sub.dist_85_10 as f64).name("Giỏi").fill(SUCCESS),
                ];
                Plot::new("subject_score_hist")
                    .height(195.0)
                    .allow_drag(false)
                    .allow_zoom(false)
                    .x_axis_formatter(|mark, _range| match mark.value.round() as i32 {
                        0 => "Chưa đạt (<5)".to_string(),
                        1 => "Trung bình".to_string(),
                        2 => "Khá (7–8.4)".to_string(),
                        3 => "Giỏi (≥8.5)".to_string(),
                        _ => String::new(),
                    })
                    .show(ui, |plot_ui| {
                        plot_ui.bar_chart(BarChart::new(bars).width(0.55));
                    });
            });

            theme::card_frame().show(&mut cols[1], |ui| {
                ui.set_min_height(260.0);
                ui.label(
                    RichText::new(format!(
                        "Danh sách sinh viên môn {} ({} em — xếp vắng nhiều lên đầu)",
                        sub.subject_name,
                        sub.students.len()
                    ))
                    .size(14.0)
                    .strong()
                    .color(TEXT_MAIN),
                );
                ui.add_space(4.0);

                TableBuilder::new(ui)
                    .id_salt("subject_students_tbl")
                    .striped(true)
                    .max_scroll_height(210.0)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::initial(80.0))
                    .column(Column::remainder().at_least(130.0))
                    .column(Column::initial(115.0))
                    .column(Column::initial(60.0))
                    .column(Column::initial(60.0))
                    .header(24.0, |mut h| {
                        h.col(|ui| { ui.strong("Mã SV"); });
                        h.col(|ui| { ui.strong("Họ và tên"); });
                        h.col(|ui| { ui.strong("Số buổi nghỉ"); });
                        h.col(|ui| { ui.strong("Giữa kỳ"); });
                        h.col(|ui| { ui.strong("Cuối kỳ"); });
                    })
                    .body(|mut body| {
                        for st in &sub.students {
                            body.row(26.0, |mut row| {
                                row.col(|ui| { ui.label(&st.student_code); });
                                row.col(|ui| {
                                    if ui
                                        .link(RichText::new(&st.student_name).color(BRAND).strong())
                                        .clicked()
                                    {
                                        actions.push(UiAction::OpenInspector(
                                            st.student_id,
                                            Some(sub.subject_name.clone()),
                                        ));
                                    }
                                });
                                row.col(|ui| {
                                    let txt = if st.num_absences == 0 {
                                        "Đi đủ".to_string()
                                    } else {
                                        format!(
                                            "Nghỉ {}/{} ({:.0}%)",
                                            st.num_absences, st.total_schedules, st.absence_rate
                                        )
                                    };
                                    if st.is_ban_risk {
                                        theme::badge(ui, &txt, DANGER, DANGER_BG);
                                    } else if st.is_near_ban {
                                        theme::badge(ui, &txt, WARN, WARN_BG);
                                    } else {
                                        ui.label(
                                            RichText::new(txt).size(11.5).color(if st.num_absences > 0 {
                                                TEXT_MAIN
                                            } else {
                                                SUCCESS
                                            }),
                                        );
                                    }
                                });
                                row.col(|ui| {
                                    let mt = st
                                        .midterm_t
                                        .or(st.midterm_p)
                                        .map(|v| format!("{:.1}", v))
                                        .unwrap_or_else(|| "—".into());
                                    ui.label(mt);
                                });
                                row.col(|ui| {
                                    let fin = st
                                        .final_score
                                        .map(|v| format!("{:.1}", v))
                                        .unwrap_or_else(|| "—".into());
                                    let col = if !st.passed {
                                        DANGER
                                    } else if st.final_score.unwrap_or(0.0) >= 7.0 {
                                        SUCCESS
                                    } else {
                                        Color32::from_rgb(0x33, 0x41, 0x55)
                                    };
                                    ui.label(RichText::new(fin).strong().color(col));
                                });
                            });
                        }
                    });
            });
        });
    }
}
