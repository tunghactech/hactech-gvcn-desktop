use egui::{Color32, RichText, ScrollArea, Ui};

use crate::db::Database;
use crate::models::{StudentDetailPayload, StudentRowDto};
use crate::qlgg::today_vn;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

#[derive(Default)]
pub struct InspectorEditState {
    pub editing: bool,
    pub father_name: String,
    pub father_phone: String,
    pub mother_name: String,
    pub mother_phone: String,
    pub family_note: String,
    pub class_role: String,
    pub study_status: String,
    pub note: String,
    pub quick_log_text: String,
}

impl InspectorEditState {
    pub fn load_from(&mut self, p: &StudentRowDto) {
        self.editing = false;
        self.father_name = p.father_name.clone();
        self.father_phone = p.father_phone.clone();
        self.mother_name = p.mother_name.clone();
        self.mother_phone = p.mother_phone.clone();
        self.family_note = p.family_note.clone();
        self.class_role = p.class_role.clone();
        self.study_status = p.study_status.clone();
        self.note = p.note.clone();
        self.quick_log_text.clear();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_inspector(
    ui: &mut Ui,
    db: &Database,
    class_id: i64,
    teacher_name: &str,
    detail: &StudentDetailPayload,
    focus_subject: &Option<String>,
    tab: &mut usize,
    edit: &mut InspectorEditState,
    close_req: &mut bool,
    actions: &mut Vec<UiAction>,
) {
    let p = &detail.profile;

    // Header
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(&p.name).size(16.0).strong().color(BRAND));
            ui.label(
                RichText::new(format!("{} • {} • {}", p.code, p.role_label, detail.class_name))
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
            if ui.small_button("Đóng ✕").clicked() {
                *close_req = true;
            }
        });
    });

    ui.horizontal_wrapped(|ui| {
        let (fg, bg) = theme::alert_colors(&p.alert_level);
        theme::badge(ui, &p.alert_label, fg, bg);
        theme::badge(ui, &format!("ĐTB: {:.1}", p.avg_score), INFO, INFO_BG);
        if let Some(sub) = focus_subject {
            theme::badge(ui, &format!("Môn: {}", sub), BRAND, BRAND_SOFT);
        }
    });

    ui.add_space(6.0);

    // Quick Zalo & Copy bar
    ui.horizontal_wrapped(|ui| {
        if !p.father_zalo_url.is_empty() && ui.small_button("Zalo Bố").clicked() {
            let _ = open::that(&p.father_zalo_url);
        }
        if !p.mother_zalo_url.is_empty() && ui.small_button("Zalo Mẹ").clicked() {
            let _ = open::that(&p.mother_zalo_url);
        }
        if ui.small_button("Copy tin Zalo").clicked() {
            actions.push(UiAction::CopyText(p.zalo_message.clone()));
        }
        if !edit.editing && ui.small_button("Sửa GĐ/Chức vụ").clicked() {
            edit.editing = true;
        }
    });

    ui.separator();

    // 4-Period Attendance mini cards
    ui.columns(2, |cols| {
        mini_period_box(&mut cols[0], "Hôm nay", detail.periods.today.present, detail.periods.today.absent, detail.periods.today.rate);
        mini_period_box(&mut cols[1], "Tuần này", detail.periods.week.present, detail.periods.week.absent, detail.periods.week.rate);
    });
    ui.add_space(4.0);
    ui.columns(2, |cols| {
        mini_period_box(&mut cols[0], "Tháng này", detail.periods.month.present, detail.periods.month.absent, detail.periods.month.rate);
        mini_period_box(&mut cols[1], "Cả học kỳ", detail.periods.semester.present, detail.periods.semester.absent, detail.periods.semester.rate);
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.selectable_value(tab, 0, "Điểm danh");
        ui.selectable_value(tab, 1, format!("Điểm ({})", detail.scores.len()));
        ui.selectable_value(tab, 2, "Gia đình & PH");
    });
    ui.separator();

    ScrollArea::vertical()
        .id_salt("inspector_body_scroll")
        .show(ui, |ui| match *tab {
            0 => {
                // Vắng theo môn
                ui.label(RichText::new("Tỷ lệ vắng theo Môn (Ngưỡng 20% cấm thi)").strong().size(12.5));
                for sa in &detail.subjects_attendance {
                    let is_focus = focus_subject.as_deref() == Some(sa.subject_name.as_str());
                    let col = if sa.is_ban_risk {
                        DANGER
                    } else if sa.absence_rate >= 15.0 {
                        WARN
                    } else {
                        TEXT_MAIN
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&sa.subject_name)
                                .size(11.5)
                                .strong()
                                .color(if is_focus { BRAND } else { TEXT_MAIN }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}/{} ({:.0}%)", sa.num_absences, sa.total_schedules, sa.absence_rate))
                                    .size(11.5)
                                    .strong()
                                    .color(col),
                            );
                        });
                    });
                }
                ui.add_space(8.0);
                ui.separator();
                ui.label(
                    RichText::new(if let Some(sub) = focus_subject {
                        format!("Các buổi học môn {}", sub)
                    } else {
                        "Nhật ký điểm danh gần nhất".to_string()
                    })
                    .strong()
                    .size(12.5),
                );
                let mut shown = 0usize;
                for ln in &detail.lines {
                    if let Some(sub) = focus_subject {
                        if &ln.subject_name != sub {
                            continue;
                        }
                    }
                    if shown >= 40 {
                        break;
                    }
                    shown += 1;
                    let col = match ln.status.as_str() {
                        "absent" => DANGER,
                        "excused" => INFO,
                        "late" => WARN,
                        _ => SUCCESS,
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} {}", ln.date_vn, ln.weekday)).size(11.0).color(TEXT_MUTED));
                        ui.label(RichText::new(&ln.subject_name).size(11.5));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(&ln.status_label).size(11.0).strong().color(col));
                        });
                    });
                }
            }
            1 => {
                ui.label(RichText::new("Bảng điểm Giữa kỳ & Cuối kỳ").strong().size(12.5));
                ui.add_space(4.0);
                if detail.scores.is_empty() {
                    ui.label(RichText::new("Chưa có điểm công bố trên QLGG.").color(TEXT_MUTED));
                } else {
                    for sc in &detail.scores {
                        egui::Frame::none()
                            .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
                            .rounding(egui::Rounding::same(6.0))
                            .inner_margin(egui::Margin::same(6.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(&sc.subject_name).strong().size(12.0));
                                ui.label(
                                    RichText::new(format!(
                                        "GK LT: {} | GK TH: {}  •  CK LT: {} | CK TH: {}  •  TK: {}",
                                        fmt_opt(sc.midterm_theory_score),
                                        fmt_opt(sc.midterm_practice_score),
                                        fmt_opt(sc.theoretical_score),
                                        fmt_opt(sc.practical_score),
                                        fmt_opt(sc.subject_score),
                                    ))
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                                );
                            });
                        ui.add_space(4.0);
                    }
                }
            }
            _ => {
                if edit.editing {
                    ui.label(RichText::new("Chỉnh sửa Hồ sơ Gia đình & Chức vụ").strong().color(BRAND));
                    ui.label("Họ tên Bố:");
                    ui.text_edit_singleline(&mut edit.father_name);
                    ui.label("SĐT Bố:");
                    ui.text_edit_singleline(&mut edit.father_phone);
                    ui.label("Họ tên Mẹ:");
                    ui.text_edit_singleline(&mut edit.mother_name);
                    ui.label("SĐT Mẹ:");
                    ui.text_edit_singleline(&mut edit.mother_phone);
                    ui.label("Chức vụ lớp:");
                    egui::ComboBox::from_id_salt("ins_role_cb")
                        .selected_text(&edit.class_role)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut edit.class_role, "student".into(), "Sinh viên");
                            ui.selectable_value(&mut edit.class_role, "monitor".into(), "Lớp trưởng");
                            ui.selectable_value(&mut edit.class_role, "vice_monitor".into(), "Lớp phó");
                            ui.selectable_value(&mut edit.class_role, "secretary".into(), "Bí thư Chi đoàn");
                            ui.selectable_value(&mut edit.class_role, "member".into(), "Ban cán sự");
                        });
                    ui.label("Ghi chú hoàn cảnh gia đình:");
                    ui.text_edit_multiline(&mut edit.family_note);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary_button("Lưu thay đổi")).clicked() {
                            let _ = db.update_student_family_and_role(
                                p.id,
                                &edit.father_name,
                                &edit.father_phone,
                                &edit.mother_name,
                                &edit.mother_phone,
                                &edit.family_note,
                                Some(&edit.class_role),
                                Some(&edit.study_status),
                                Some(&edit.note),
                            );
                            edit.editing = false;
                            actions.push(UiAction::Toast("Đã lưu thông tin gia đình.".into(), false));
                            actions.push(UiAction::ReloadData);
                        }
                        if ui.button("Hủy").clicked() {
                            edit.editing = false;
                        }
                    });
                } else {
                    ui.label(RichText::new("Thông tin Gia đình & Liên hệ").strong().size(12.5));
                    ui.label(format!("SĐT SV: {}", p.phone));
                    ui.label(format!("Bố: {} — {}", p.father_name, p.father_phone));
                    ui.label(format!("Mẹ: {} — {}", p.mother_name, p.mother_phone));
                    ui.label(format!("Địa chỉ: {}", p.address));
                    if !p.family_note.is_empty() {
                        ui.label(RichText::new(format!("Lưu ý: {}", p.family_note)).color(WARN).strong());
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new("Ghi nhanh Nhật ký Liên hệ PH").strong().size(12.5));
                ui.text_edit_singleline(&mut edit.quick_log_text);
                if ui.add(theme::primary_button("Lưu nhật ký PH")).clicked() && !edit.quick_log_text.trim().is_empty() {
                    let today = today_vn().format("%Y-%m-%d").to_string();
                    let _ = db.add_contact_log(
                        class_id,
                        Some(p.id),
                        &today,
                        "gvcn",
                        teacher_name,
                        &p.primary_parent_phone,
                        edit.quick_log_text.trim(),
                        "resolved",
                        "",
                    );
                    edit.quick_log_text.clear();
                    actions.push(UiAction::Toast("Đã lưu nhật ký liên hệ PH.".into(), false));
                    actions.push(UiAction::ReloadData);
                }

                ui.add_space(6.0);
                for c in &detail.contact_logs {
                    ui.label(RichText::new(format!("• [{}] {}", c.date_vn, c.content)).size(11.5));
                }
            }
        });
}

fn mini_period_box(ui: &mut Ui, title: &str, pres: i32, abs: i32, rate: f64) {
    egui::Frame::none()
        .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
        .stroke(egui::Stroke::new(0.8_f32, BORDER))
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(10.5).color(TEXT_MUTED).strong());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("CM:{} V:{}", pres, abs)).size(12.0).strong().color(if abs > 0 { DANGER } else { TEXT_MAIN }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.0}%", rate)).size(11.5).strong().color(BRAND));
                });
            });
        });
}

fn fmt_opt(v: Option<f64>) -> String {
    v.map(|x| format!("{:.1}", x)).unwrap_or_else(|| "-".to_string())
}
