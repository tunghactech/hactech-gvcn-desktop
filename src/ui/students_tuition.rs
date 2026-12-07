use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};

use crate::models::ClassFullAnalytics;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

pub fn render_students_tuition(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    search_text: &mut String,
    alert_filter: &mut String,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "Danh sách Sinh viên & Quản lý Học phí (Tháng {})",
                    data.dashboard.selected_month
                ))
                .size(15.0)
                .strong()
                .color(BRAND),
            );
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(search_text)
                    .hint_text("Tìm Mã SV, tên, SĐT, môn...")
                    .desired_width(210.0),
            );
            egui::ComboBox::from_id_salt("stu_alert_filter")
                .selected_text(match alert_filter.as_str() {
                    "risk" => "Cảnh báo & Báo động đỏ",
                    "critical" => "Chỉ Báo động đỏ",
                    "unpaid" => "Chưa đóng / Xin rút HP",
                    "normal" => "Đi học đầy đủ",
                    _ => "Tất cả Sinh viên",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(alert_filter, "all".to_string(), "Tất cả sinh viên");
                    ui.selectable_value(alert_filter, "risk".to_string(), "Cần chú ý & Báo động đỏ");
                    ui.selectable_value(alert_filter, "critical".to_string(), "Chỉ Báo động đỏ (Cấm thi)");
                    ui.selectable_value(alert_filter, "unpaid".to_string(), "Chưa đóng / Xin rút học phí");
                    ui.selectable_value(alert_filter, "normal".to_string(), "Đi học đầy đủ");
                });
            let only_unpaid = alert_filter.as_str() == "unpaid";
            if ui.selectable_label(only_unpaid, "Lọc nhanh: Chưa đóng học phí").clicked() {
                *alert_filter = if only_unpaid { "all".to_string() } else { "unpaid".to_string() };
            }
        });
        ui.add_space(6.0);

        let q = search_text.trim().to_lowercase();
        let filtered: Vec<_> = data
            .dashboard
            .students
            .iter()
            .filter(|st| {
                match alert_filter.as_str() {
                    "risk" if st.alert_level != "critical" && st.alert_level != "warning" => return false,
                    "critical" if st.alert_level != "critical" => return false,
                    "unpaid" if st.tuition_status != "unpaid" && st.tuition_status != "withdrawing" => return false,
                    "normal" if st.alert_level != "normal" => return false,
                    _ => {}
                }
                if !q.is_empty() {
                    let hay = format!(
                        "{} {} {} {} {} {}",
                        st.code, st.name, st.phone, st.father_phone, st.mother_phone, st.missed_subjects_summary
                    )
                    .to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .collect();

        TableBuilder::new(ui)
            .id_salt("students_tuition_tbl")
            .striped(true)
            .resizable(true)
            .max_scroll_height(560.0)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(85.0))
            .column(Column::initial(160.0))
            .column(Column::initial(130.0))
            .column(Column::initial(80.0))
            .column(Column::initial(100.0))
            .column(Column::initial(195.0))
            .column(Column::remainder().at_least(120.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Mã SV"); });
                h.col(|ui| { ui.strong("Họ và tên"); });
                h.col(|ui| { ui.strong("Nghỉ học (Cả kỳ)"); });
                h.col(|ui| { ui.strong("Điểm TB"); });
                h.col(|ui| { ui.strong("Học phí tháng"); });
                h.col(|ui| { ui.strong("Cập nhật nhanh học phí"); });
                h.col(|ui| { ui.strong("Trạng thái & Hồ sơ"); });
            })
            .body(|mut body| {
                for st in filtered {
                    body.row(30.0, |mut row| {
                        row.col(|ui| { ui.strong(&st.code); });
                        row.col(|ui| {
                            if ui.link(RichText::new(&st.name).color(BRAND).strong()).clicked() {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                        });
                        row.col(|ui| {
                            ui.label(format!(
                                "Nghỉ {}/{} buổi ({:.0}%)",
                                st.absent_semester, st.taught_schedules, st.attendance_rate
                            ));
                        });
                        row.col(|ui| {
                            if st.avg_score > 0.0 {
                                ui.strong(format!("{:.1}", st.avg_score));
                            } else {
                                ui.label(RichText::new("—").color(TEXT_MUTED));
                            }
                        });
                        row.col(|ui| {
                            let (fg, bg) = match st.tuition_status.as_str() {
                                "paid" => (SUCCESS, SUCCESS_BG),
                                "unpaid" => (WARN, WARN_BG),
                                "withdrawing" => (DANGER, DANGER_BG),
                                _ => (INFO, INFO_BG),
                            };
                            theme::badge(ui, &st.tuition_label, fg, bg);
                        });
                        row.col(|ui| {
                            if ui.small_button("Đã nộp").clicked() {
                                actions.push(UiAction::UpdateTuition(st.id, "paid".into(), String::new()));
                            }
                            if ui.small_button("Chưa").clicked() {
                                actions.push(UiAction::UpdateTuition(
                                    st.id,
                                    "unpaid".into(),
                                    "Chưa hoàn thành học phí tháng".into(),
                                ));
                            }
                            if ui.small_button("Rút HP").clicked() {
                                actions.push(UiAction::UpdateTuition(
                                    st.id,
                                    "withdrawing".into(),
                                    "Xin rút học phí / Bảo lưu".into(),
                                ));
                            }
                        });
                        row.col(|ui| {
                            let (fg, bg) = theme::alert_colors(&st.alert_level);
                            theme::badge(ui, &st.alert_label, fg, bg);
                            if ui.small_button("Hồ sơ").clicked() {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                        });
                    });
                }
            });
    });
}
