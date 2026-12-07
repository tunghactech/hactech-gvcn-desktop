use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};

use crate::db::Database;
use crate::models::ClassFullAnalytics;
use crate::qlgg::today_vn;
use crate::ui::theme::{self, *};
use crate::ui::UiAction;

#[derive(Default)]
pub struct NotebookForms {
    // Contact log
    pub log_student_id: Option<i64>,
    pub log_source: String,
    pub log_content: String,
    pub log_note: String,
    pub log_state: String,
    // Conduct
    pub cd_student_id: i64,
    pub cd_type: String,
    pub cd_reason: String,
    pub cd_action: String,
    // Meeting
    pub mt_date: String,
    pub mt_location: String,
    pub mt_content: String,
    pub mt_opinions: String,
    // Info change
    pub ic_student_id: i64,
    pub ic_old: String,
    pub ic_new: String,
    pub ic_note: String,
}

pub fn render_notebook(
    ui: &mut Ui,
    db: &Database,
    data: &ClassFullAnalytics,
    subtab: &mut usize,
    form: &mut NotebookForms,
    actions: &mut Vec<UiAction>,
) {
    let cid = match &data.dashboard.selected_class {
        Some(c) => c.id,
        None => return,
    };
    let teacher_name = data
        .dashboard
        .selected_class
        .as_ref()
        .map(|c| c.teacher_name.as_str())
        .unwrap_or("GVCN");

    if form.log_source.is_empty() {
        form.log_source = "gvcn".to_string();
        form.log_state = "resolved".to_string();
        form.cd_type = "violation".to_string();
        form.mt_date = today_vn().format("%Y-%m-%d").to_string();
    }
    if form.cd_student_id == 0 {
        if let Some(first) = data.dashboard.students.first() {
            form.cd_student_id = first.id;
            form.ic_student_id = first.id;
        }
    }

    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(format!(
                "Checklist hoàn thiện Sổ tay GVCN Tháng {} (BM 00 – BM 07)",
                data.dashboard.selected_month
            ))
            .size(14.5)
            .strong()
            .color(BRAND),
        );
        ui.add_space(4.0);
        let k = &data.dashboard.kpi;
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                &format!("✓ Danh sách lớp: {} sinh viên", k.student_count),
                SUCCESS,
                SUCCESS_BG,
            );
            if k.tuition_unpaid_count == 0 {
                theme::badge(ui, "✓ Học phí tháng: Đã hoàn thành 100%", SUCCESS, SUCCESS_BG);
            } else {
                theme::badge(
                    ui,
                    &format!("! Học phí tháng: Còn {} em chưa đóng", k.tuition_unpaid_count),
                    WARN,
                    WARN_BG,
                );
            }
            if !data.dashboard.contact_logs.is_empty() {
                theme::badge(
                    ui,
                    &format!("✓ Nhật ký gọi phụ huynh: {} lượt", data.dashboard.contact_logs.len()),
                    SUCCESS,
                    SUCCESS_BG,
                );
            } else {
                theme::badge(ui, "! Nhật ký gọi phụ huynh: Chưa ghi lượt nào", WARN, WARN_BG);
            }
            if !data.dashboard.meeting_records.is_empty() {
                theme::badge(
                    ui,
                    &format!("✓ Biên bản họp lớp: {} buổi", data.dashboard.meeting_records.len()),
                    SUCCESS,
                    SUCCESS_BG,
                );
            } else {
                theme::badge(ui, "! Biên bản họp lớp: Chưa nhập", DANGER, DANGER_BG);
            }
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                subtab,
                0,
                format!("Nhật ký gọi Phụ huynh ({})", data.dashboard.contact_logs.len()),
            );
            ui.selectable_value(
                subtab,
                1,
                format!("Vi phạm – Khen thưởng ({})", data.dashboard.conduct_records.len()),
            );
            ui.selectable_value(
                subtab,
                2,
                format!("Biên bản Họp lớp ({})", data.dashboard.meeting_records.len()),
            );
            ui.selectable_value(
                subtab,
                3,
                format!("Thay đổi thông tin SV ({})", data.dashboard.info_changes.len()),
            );
        });
    });

    ui.add_space(8.0);

    match *subtab {
        0 => render_contact_logs(ui, db, cid, teacher_name, data, form, actions),
        1 => render_conducts(ui, db, cid, data, form, actions),
        2 => render_meetings(ui, db, cid, teacher_name, data, form, actions),
        _ => render_info_changes(ui, db, cid, data, form, actions),
    }
}

fn render_contact_logs(
    ui: &mut Ui,
    db: &Database,
    cid: i64,
    teacher_name: &str,
    data: &ClassFullAnalytics,
    form: &mut NotebookForms,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(RichText::new("Thêm mới Nhật ký Liên hệ Phụ huynh / Phản ánh (PHAN_ANH)").strong());
        ui.horizontal_wrapped(|ui| {
            let sel_lbl = form
                .log_student_id
                .and_then(|id| data.dashboard.students.iter().find(|s| s.id == id))
                .map(|s| format!("{} - {}", s.code, s.name))
                .unwrap_or_else(|| "-- Toàn lớp --".to_string());
            egui::ComboBox::from_id_salt("nb_log_stu")
                .selected_text(sel_lbl)
                .width(190.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.log_student_id, None, "-- Toàn lớp --");
                    for s in &data.dashboard.students {
                        ui.selectable_value(
                            &mut form.log_student_id,
                            Some(s.id),
                            format!("{} - {}", s.code, s.name),
                        );
                    }
                });
            ui.add(
                egui::TextEdit::singleline(&mut form.log_content)
                    .hint_text("Nội dung trao đổi / phản ánh...")
                    .desired_width(280.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut form.log_note)
                    .hint_text("Kết quả / Ghi chú")
                    .desired_width(170.0),
            );
            if ui.add(theme::primary_button("+ Lưu nhật ký")).clicked() {
                if !form.log_content.trim().is_empty() {
                    let today = today_vn().format("%Y-%m-%d").to_string();
                    let _ = db.add_contact_log(
                        cid,
                        form.log_student_id,
                        &today,
                        &form.log_source,
                        teacher_name,
                        "",
                        form.log_content.trim(),
                        &form.log_state,
                        form.log_note.trim(),
                    );
                    form.log_content.clear();
                    form.log_note.clear();
                    actions.push(UiAction::Toast("Đã thêm nhật ký liên hệ PH.".into(), false));
                    actions.push(UiAction::ReloadData);
                }
            }
        });
        ui.add_space(8.0);

        TableBuilder::new(ui)
            .id_salt("nb_log_tbl")
            .striped(true)
            .max_scroll_height(420.0)
            .column(Column::initial(90.0))
            .column(Column::initial(150.0))
            .column(Column::remainder().at_least(220.0))
            .column(Column::initial(95.0))
            .column(Column::initial(55.0))
            .header(24.0, |mut h| {
                h.col(|ui| { ui.strong("Ngày"); });
                h.col(|ui| { ui.strong("Sinh viên"); });
                h.col(|ui| { ui.strong("Nội dung & Kết quả"); });
                h.col(|ui| { ui.strong("Trạng thái"); });
                h.col(|ui| { ui.strong("Xóa"); });
            })
            .body(|mut body| {
                for c in &data.dashboard.contact_logs {
                    body.row(28.0, |mut row| {
                        row.col(|ui| { ui.label(&c.date_vn); });
                        row.col(|ui| { ui.strong(&c.student_name); });
                        row.col(|ui| {
                            let txt = if c.note.is_empty() {
                                c.content.clone()
                            } else {
                                format!("{} → {}", c.content, c.note)
                            };
                            ui.label(txt);
                        });
                        row.col(|ui| {
                            let (fg, bg) = if c.state == "resolved" { (SUCCESS, SUCCESS_BG) } else { (WARN, WARN_BG) };
                            theme::badge(ui, if c.state == "resolved" { "Đã XL" } else { "Theo dõi" }, fg, bg);
                        });
                        row.col(|ui| {
                            if ui.small_button("Xóa").clicked() {
                                let _ = db.delete_contact_log(c.id);
                                actions.push(UiAction::ReloadData);
                            }
                        });
                    });
                }
            });
    });
}

fn render_conducts(
    ui: &mut Ui,
    db: &Database,
    cid: i64,
    data: &ClassFullAnalytics,
    form: &mut NotebookForms,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(RichText::new("Ghi nhận Vi phạm & Khen thưởng (BC_VP_KT - BM 04)").strong());
        ui.horizontal_wrapped(|ui| {
            let sel_lbl = data
                .dashboard
                .students
                .iter()
                .find(|s| s.id == form.cd_student_id)
                .map(|s| format!("{} - {}", s.code, s.name))
                .unwrap_or_else(|| "Chọn SV".into());
            egui::ComboBox::from_id_salt("nb_cd_stu")
                .selected_text(sel_lbl)
                .width(185.0)
                .show_ui(ui, |ui| {
                    for s in &data.dashboard.students {
                        ui.selectable_value(&mut form.cd_student_id, s.id, format!("{} - {}", s.code, s.name));
                    }
                });
            ui.selectable_value(&mut form.cd_type, "violation".to_string(), "Vi phạm");
            ui.selectable_value(&mut form.cd_type, "reward".to_string(), "Khen thưởng");
            ui.add(egui::TextEdit::singleline(&mut form.cd_reason).hint_text("Lý do / Nội dung...").desired_width(220.0));
            ui.add(egui::TextEdit::singleline(&mut form.cd_action).hint_text("Hình thức xử lý").desired_width(150.0));
            if ui.add(theme::primary_button("+ Thêm")).clicked() && !form.cd_reason.trim().is_empty() && form.cd_student_id > 0 {
                let today = today_vn().format("%Y-%m-%d").to_string();
                let _ = db.add_conduct_record(cid, form.cd_student_id, &today, &form.cd_type, form.cd_reason.trim(), form.cd_action.trim(), "yes", "");
                form.cd_reason.clear();
                form.cd_action.clear();
                actions.push(UiAction::Toast("Đã lưu ghi nhận VP/KT.".into(), false));
                actions.push(UiAction::ReloadData);
            }
        });
        ui.add_space(8.0);

        TableBuilder::new(ui)
            .id_salt("nb_cd_tbl")
            .striped(true)
            .max_scroll_height(420.0)
            .column(Column::initial(90.0))
            .column(Column::initial(155.0))
            .column(Column::initial(100.0))
            .column(Column::remainder())
            .column(Column::initial(55.0))
            .header(24.0, |mut h| {
                h.col(|ui| { ui.strong("Ngày"); });
                h.col(|ui| { ui.strong("Sinh viên"); });
                h.col(|ui| { ui.strong("Loại"); });
                h.col(|ui| { ui.strong("Nội dung & Xử lý"); });
                h.col(|ui| { ui.strong("Xóa"); });
            })
            .body(|mut body| {
                for r in &data.dashboard.conduct_records {
                    body.row(28.0, |mut row| {
                        row.col(|ui| { ui.label(&r.date_vn); });
                        row.col(|ui| { ui.strong(&r.student_name); });
                        row.col(|ui| {
                            let (fg, bg) = if r.record_type == "reward" { (SUCCESS, SUCCESS_BG) } else { (DANGER, DANGER_BG) };
                            theme::badge(ui, if r.record_type == "reward" { "Khen thưởng" } else { "Vi phạm" }, fg, bg);
                        });
                        row.col(|ui| { ui.label(format!("{} ({})", r.reason, r.action_taken)); });
                        row.col(|ui| {
                            if ui.small_button("Xóa").clicked() {
                                let _ = db.delete_conduct_record(r.id);
                                actions.push(UiAction::ReloadData);
                            }
                        });
                    });
                }
            });
    });
}

fn render_meetings(
    ui: &mut Ui,
    db: &Database,
    cid: i64,
    teacher_name: &str,
    data: &ClassFullAnalytics,
    form: &mut NotebookForms,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(RichText::new("Biên bản Họp lớp & Sinh hoạt lớp (BB_HOP_LOP)").strong());
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut form.mt_date).hint_text("YYYY-MM-DD").desired_width(105.0));
            ui.add(egui::TextEdit::singleline(&mut form.mt_location).hint_text("Phòng / Địa điểm").desired_width(130.0));
            ui.add(egui::TextEdit::singleline(&mut form.mt_content).hint_text("Nội dung chính buổi họp...").desired_width(260.0));
            ui.add(egui::TextEdit::singleline(&mut form.mt_opinions).hint_text("Ý kiến sinh viên").desired_width(180.0));
            if ui.add(theme::primary_button("+ Lưu biên bản")).clicked() && !form.mt_content.trim().is_empty() {
                let _ = db.add_meeting_record(
                    cid,
                    form.mt_date.trim(),
                    form.mt_location.trim(),
                    "GVCN + Tập thể lớp",
                    form.mt_content.trim(),
                    form.mt_opinions.trim(),
                    "09h00 - 10h00",
                    teacher_name,
                    "",
                );
                form.mt_content.clear();
                form.mt_opinions.clear();
                actions.push(UiAction::Toast("Đã lưu biên bản họp lớp.".into(), false));
                actions.push(UiAction::ReloadData);
            }
        });
        ui.add_space(8.0);

        TableBuilder::new(ui)
            .id_salt("nb_mt_tbl")
            .striped(true)
            .max_scroll_height(420.0)
            .column(Column::initial(95.0))
            .column(Column::initial(120.0))
            .column(Column::remainder())
            .column(Column::initial(55.0))
            .header(24.0, |mut h| {
                h.col(|ui| { ui.strong("Ngày họp"); });
                h.col(|ui| { ui.strong("Phòng"); });
                h.col(|ui| { ui.strong("Nội dung & Ý kiến SV"); });
                h.col(|ui| { ui.strong("Xóa"); });
            })
            .body(|mut body| {
                for m in &data.dashboard.meeting_records {
                    body.row(28.0, |mut row| {
                        row.col(|ui| { ui.label(&m.date_vn); });
                        row.col(|ui| { ui.label(&m.location); });
                        row.col(|ui| { ui.label(format!("{} | Ý kiến SV: {}", m.content, m.student_opinions)); });
                        row.col(|ui| {
                            if ui.small_button("Xóa").clicked() {
                                let _ = db.delete_meeting_record(m.id);
                                actions.push(UiAction::ReloadData);
                            }
                        });
                    });
                }
            });
    });
}

fn render_info_changes(
    ui: &mut Ui,
    db: &Database,
    cid: i64,
    data: &ClassFullAnalytics,
    form: &mut NotebookForms,
    actions: &mut Vec<UiAction>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(RichText::new("Thay đổi Thông tin Sinh viên (TT_THAY_DOI)").strong());
        ui.horizontal_wrapped(|ui| {
            let sel_lbl = data
                .dashboard
                .students
                .iter()
                .find(|s| s.id == form.ic_student_id)
                .map(|s| format!("{} - {}", s.code, s.name))
                .unwrap_or_else(|| "Chọn SV".into());
            egui::ComboBox::from_id_salt("nb_ic_stu")
                .selected_text(sel_lbl)
                .width(185.0)
                .show_ui(ui, |ui| {
                    for s in &data.dashboard.students {
                        ui.selectable_value(&mut form.ic_student_id, s.id, format!("{} - {}", s.code, s.name));
                    }
                });
            ui.add(egui::TextEdit::singleline(&mut form.ic_old).hint_text("Thông tin cũ").desired_width(160.0));
            ui.add(egui::TextEdit::singleline(&mut form.ic_new).hint_text("Thông tin mới").desired_width(160.0));
            ui.add(egui::TextEdit::singleline(&mut form.ic_note).hint_text("Ghi chú").desired_width(140.0));
            if ui.add(theme::primary_button("+ Lưu")).clicked() && !form.ic_new.trim().is_empty() && form.ic_student_id > 0 {
                let today = today_vn().format("%Y-%m-%d").to_string();
                let _ = db.add_info_change(cid, form.ic_student_id, &today, form.ic_old.trim(), form.ic_new.trim(), form.ic_note.trim());
                form.ic_old.clear();
                form.ic_new.clear();
                form.ic_note.clear();
                actions.push(UiAction::Toast("Đã lưu thay đổi thông tin SV.".into(), false));
                actions.push(UiAction::ReloadData);
            }
        });
        ui.add_space(8.0);

        TableBuilder::new(ui)
            .id_salt("nb_ic_tbl")
            .striped(true)
            .max_scroll_height(420.0)
            .column(Column::initial(90.0))
            .column(Column::initial(155.0))
            .column(Column::remainder())
            .column(Column::initial(55.0))
            .header(24.0, |mut h| {
                h.col(|ui| { ui.strong("Ngày"); });
                h.col(|ui| { ui.strong("Sinh viên"); });
                h.col(|ui| { ui.strong("Cũ → Mới"); });
                h.col(|ui| { ui.strong("Xóa"); });
            })
            .body(|mut body| {
                for ic in &data.dashboard.info_changes {
                    body.row(26.0, |mut row| {
                        row.col(|ui| { ui.label(&ic.date_vn); });
                        row.col(|ui| { ui.strong(&ic.student_name); });
                        row.col(|ui| { ui.label(format!("{} → {}", ic.old_info, ic.new_info)); });
                        row.col(|ui| {
                            if ui.small_button("Xóa").clicked() {
                                let _ = db.delete_info_change(ic.id);
                                actions.push(UiAction::ReloadData);
                            }
                        });
                    });
                }
            });
    });
}
