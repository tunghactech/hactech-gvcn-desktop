use egui::{Color32, RichText, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2};
use egui_extras::{Column, TableBuilder};

use crate::db::Database;
use crate::models::{
    ClassFullAnalytics, ScoreRowDto, SelectedClassDto, StudentDetailPayload, StudentRowDto,
    SubjectStat,
};
use crate::parent_scripts::{self, PARENT_TEMPLATES};
use crate::qlgg::today_vn;
use crate::ui::theme::{self, *};
use crate::ui::{Screen, UiAction};

#[derive(Default)]
pub struct InspectorEditState {
    pub editing: bool,
    pub show_all_lines: bool,
    pub father_name: String,
    pub father_phone: String,
    pub mother_name: String,
    pub mother_phone: String,
    pub family_note: String,
    pub class_role: String,
    pub study_status: String,
    pub note: String,
    pub quick_log_text: String,
    pub selected_reason_id: String,
}

impl InspectorEditState {
    pub fn load_from(&mut self, p: &StudentRowDto) {
        self.editing = false;
        self.show_all_lines = false;
        self.father_name = p.father_name.clone();
        self.father_phone = p.father_phone.clone();
        self.mother_name = p.mother_name.clone();
        self.mother_phone = p.mother_phone.clone();
        self.family_note = p.family_note.clone();
        self.class_role = p.class_role.clone();
        self.study_status = p.study_status.clone();
        self.note = p.note.clone();
        self.quick_log_text.clear();
        self.selected_reason_id = parent_scripts::suggest_template_id(p).to_string();
    }
}

#[derive(Default)]
pub struct Student360State {
    pub search_text: String,
    pub filter: String,      // "all" | "critical" | "warning" | "unpaid" | "perfect"
    pub timeline_tab: usize, // 0: Tất cả, 1: Vắng gần đây, 2: Nhật ký PH, 3: Vi phạm/KT
    pub edit: InspectorEditState,
}

#[derive(Debug, Clone)]
pub struct UnifiedSubjectRow {
    pub subject_name: String,
    pub total_schedules: i32,
    pub num_absences: i32,
    pub absence_rate: f64,
    pub is_ban_risk: bool,
    pub is_near_ban: bool,
    pub midterm_t: Option<f64>,
    pub midterm_p: Option<f64>,
    pub final_t: Option<f64>,
    pub final_p: Option<f64>,
    pub subject_score: Option<f64>,
    pub passed: bool,
    pub score_status: String,
}

/// Hợp nhất danh sách chuyên cần theo môn và bảng điểm GK/CK thành 1 bảng duy nhất theo từng môn học.
pub fn merge_student_subjects(
    att: &[SubjectStat],
    scores: &[ScoreRowDto],
) -> Vec<UnifiedSubjectRow> {
    let mut rows: Vec<UnifiedSubjectRow> = att
        .iter()
        .map(|a| UnifiedSubjectRow {
            subject_name: a.subject_name.clone(),
            total_schedules: a.total_schedules,
            num_absences: a.num_absences,
            absence_rate: a.absence_rate,
            is_ban_risk: a.is_ban_risk,
            is_near_ban: !a.is_ban_risk && a.absence_rate >= 15.0,
            midterm_t: None,
            midterm_p: None,
            final_t: None,
            final_p: None,
            subject_score: None,
            passed: true,
            score_status: String::new(),
        })
        .collect();

    for sc in scores {
        let passed = sc.passed_theory
            && sc.passed_practice
            && sc.subject_score.map(|v| v >= 5.0).unwrap_or(true);
        if let Some(existing) = rows.iter_mut().find(|r| {
            r.subject_name.trim().eq_ignore_ascii_case(sc.subject_name.trim())
        }) {
            existing.midterm_t = sc.midterm_theory_score;
            existing.midterm_p = sc.midterm_practice_score;
            existing.final_t = sc.theoretical_score;
            existing.final_p = sc.practical_score;
            existing.subject_score = sc.subject_score;
            existing.passed = passed;
            existing.score_status = sc.status_label.clone();
        } else {
            rows.push(UnifiedSubjectRow {
                subject_name: sc.subject_name.clone(),
                total_schedules: 0,
                num_absences: 0,
                absence_rate: 0.0,
                is_ban_risk: false,
                is_near_ban: false,
                midterm_t: sc.midterm_theory_score,
                midterm_p: sc.midterm_practice_score,
                final_t: sc.theoretical_score,
                final_p: sc.practical_score,
                subject_score: sc.subject_score,
                passed,
                score_status: sc.status_label.clone(),
            });
        }
    }

    rows.sort_by(|a, b| {
        b.is_ban_risk
            .cmp(&a.is_ban_risk)
            .then_with(|| b.is_near_ban.cmp(&a.is_near_ban))
            .then_with(|| a.passed.cmp(&b.passed))
            .then_with(|| b.num_absences.cmp(&a.num_absences))
            .then_with(|| a.subject_name.cmp(&b.subject_name))
    });
    rows
}

#[allow(clippy::too_many_arguments)]
pub fn render_student_360(
    ui: &mut Ui,
    db: &Database,
    data: &ClassFullAnalytics,
    detail: Option<&StudentDetailPayload>,
    focus_subject: &Option<String>,
    state: &mut Student360State,
    actions: &mut Vec<UiAction>,
) {
    let class_id = data
        .dashboard
        .selected_class
        .as_ref()
        .map(|c| c.id)
        .unwrap_or(0);
    let selected_class = data.dashboard.selected_class.as_ref();
    let selected_month = &data.dashboard.selected_month;
    let current_sid = detail.map(|d| d.profile.id).unwrap_or(0);

    if state.filter.is_empty() {
        state.filter = "all".to_string();
    }

    let total_h = ui.available_height().max(520.0);
    let master_w = 290.0_f32;
    let detail_w = (ui.available_width() - master_w - 12.0).max(460.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;

        // ===================== CỘT TRÁI: DANH SÁCH LỚP =====================
        let left_outer = ui.allocate_ui_with_layout(
            Vec2::new(master_w, total_h - 4.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_width(master_w - 22.0);
                        ui.set_min_height(total_h - 26.0);
                        ui.set_max_height(total_h - 26.0);
                        ui.vertical(|ui| {
                            let q = state.search_text.trim().to_lowercase();
                            let filtered: Vec<&StudentRowDto> = data
                                .dashboard
                                .students
                                .iter()
                                .filter(|st| {
                                    match state.filter.as_str() {
                                        "critical" if st.alert_level != "critical" => return false,
                                        "warning" if st.alert_level != "warning" && st.alert_level != "critical" => {
                                            return false
                                        }
                                        "unpaid"
                                            if st.tuition_status != "unpaid"
                                                && st.tuition_status != "withdrawing" =>
                                        {
                                            return false
                                        }
                                        "perfect" if st.absent_semester > 0 => return false,
                                        _ => {}
                                    }
                                    if !q.is_empty() {
                                        let hay = format!(
                                            "{} {} {} {} {}",
                                            st.code, st.name, st.phone, st.father_phone, st.mother_phone
                                        )
                                        .to_lowercase();
                                        if !hay.contains(&q) {
                                            return false;
                                        }
                                    }
                                    true
                                })
                                .collect();

                            let cur_idx = filtered.iter().position(|s| s.id == current_sid);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("Danh sách ({} SV)", filtered.len()))
                                        .size(13.5)
                                        .strong()
                                        .color(TEXT_MAIN),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let has_next = cur_idx
                                        .map(|idx| idx + 1 < filtered.len())
                                        .unwrap_or(!filtered.is_empty());
                                    if ui
                                        .add_enabled(has_next, egui::Button::new("Tiếp →").small())
                                        .clicked()
                                    {
                                        let next_idx = cur_idx.map(|i| i + 1).unwrap_or(0);
                                        if let Some(next_st) = filtered.get(next_idx) {
                                            actions.push(UiAction::OpenInspector(next_st.id, None));
                                        }
                                    }
                                    let has_prev = cur_idx.map(|idx| idx > 0).unwrap_or(false);
                                    if ui
                                        .add_enabled(has_prev, egui::Button::new("← Trước").small())
                                        .clicked()
                                    {
                                        if let Some(idx) = cur_idx {
                                            if idx > 0 {
                                                actions.push(UiAction::OpenInspector(filtered[idx - 1].id, None));
                                            }
                                        }
                                    }
                                });
                            });

                            ui.add_space(6.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut state.search_text)
                                    .hint_text("Tìm tên, Mã SV, SĐT...")
                                    .desired_width(master_w - 28.0),
                            );
                            ui.add_space(5.0);

                            let filter_resp = ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                let cnt_all = data.dashboard.students.len();
                                let cnt_red = data
                                    .dashboard
                                    .students
                                    .iter()
                                    .filter(|s| s.alert_level == "critical")
                                    .count();
                                let cnt_warn = data
                                    .dashboard
                                    .students
                                    .iter()
                                    .filter(|s| s.alert_level == "warning" || s.alert_level == "critical")
                                    .count();
                                let cnt_unpaid = data
                                    .dashboard
                                    .students
                                    .iter()
                                    .filter(|s| s.tuition_status == "unpaid" || s.tuition_status == "withdrawing")
                                    .count();
                                let cnt_perf = data
                                    .dashboard
                                    .students
                                    .iter()
                                    .filter(|s| s.absent_semester == 0)
                                    .count();

                                for (key, lbl) in [
                                    ("all", format!("Tất cả ({})", cnt_all)),
                                    ("critical", format!("Đỏ ({})", cnt_red)),
                                    ("warning", format!("Cần chú ý ({})", cnt_warn)),
                                    ("unpaid", format!("Chưa HP ({})", cnt_unpaid)),
                                    ("perfect", format!("Đủ 100% ({})", cnt_perf)),
                                ] {
                                    let active = state.filter == key;
                                    let btn = egui::Button::new(
                                        RichText::new(lbl)
                                            .size(11.0)
                                            .strong()
                                            .color(if active { Color32::WHITE } else { TEXT_MAIN }),
                                    )
                                    .fill(if active { BRAND } else { BG_APP })
                                    .rounding(Rounding::same(10.0));
                                    if ui.add(btn).clicked() {
                                        state.filter = key.to_string();
                                    }
                                }
                            });
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(
                                    egui::Id::new("stu360_filter_rect"),
                                    filter_resp.response.rect,
                                );
                            });

                            ui.add_space(6.0);
                            ui.separator();

                            ScrollArea::vertical()
                                .id_salt("stu360_master_list")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if filtered.is_empty() {
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new("Không có sinh viên nào khớp bộ lọc.")
                                                .size(12.0)
                                                .color(TEXT_MUTED),
                                        );
                                        return;
                                    }
                                    for (idx, st) in filtered.iter().enumerate() {
                                        let is_sel = st.id == current_sid;
                                        let (afg, _) = theme::alert_colors(&st.alert_level);
                                        let card_h = 54.0_f32;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new((master_w - 34.0).max(200.0), card_h),
                                            Sense::click(),
                                        );
                                        if idx < 2 {
                                            ui.ctx().data_mut(|d| {
                                                d.insert_temp(
                                                    egui::Id::new(format!("stu360_card_{}", idx)),
                                                    rect,
                                                );
                                            });
                                        }
                                        let bg = if is_sel {
                                            BRAND_SOFT
                                        } else if resp.hovered() {
                                            Color32::from_rgb(0xF8, 0xFA, 0xFC)
                                        } else {
                                            Color32::WHITE
                                        };
                                        ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
                                        ui.painter().rect_stroke(
                                            rect,
                                            Rounding::same(6.0),
                                            Stroke::new(
                                                if is_sel { 1.3_f32 } else { 0.8_f32 },
                                                if is_sel { BRAND } else { BORDER },
                                            ),
                                        );
                                        let bar = egui::Rect::from_min_size(rect.min, Vec2::new(4.0, card_h));
                                        ui.painter().rect_filled(bar, Rounding::same(2.0), afg);

                                        let role_suffix = if st.class_role != "student" && !st.role_label.is_empty() {
                                            format!(" ({})", st.role_label)
                                        } else {
                                            String::new()
                                        };
                                        ui.painter().text(
                                            rect.min + Vec2::new(10.0, 7.0),
                                            egui::Align2::LEFT_TOP,
                                            format!("{}{}", st.name, role_suffix),
                                            egui::FontId::proportional(12.5),
                                            if is_sel { BRAND } else { TEXT_MAIN },
                                        );
                                        let score_s = if st.avg_score > 0.0 {
                                            format!("ĐTB {:.1}", st.avg_score)
                                        } else {
                                            "Chưa có điểm".to_string()
                                        };
                                        ui.painter().text(
                                            rect.min + Vec2::new(10.0, 24.0),
                                            egui::Align2::LEFT_TOP,
                                            format!("{} • {} • {}", st.code, score_s, st.tuition_label),
                                            egui::FontId::proportional(10.8),
                                            TEXT_MUTED,
                                        );
                                        ui.painter().text(
                                            rect.min + Vec2::new(10.0, 39.0),
                                            egui::Align2::LEFT_TOP,
                                            format!(
                                                "Chuyên cần: {:.0}% (nghỉ {} buổi)",
                                                st.attendance_rate, st.absent_semester
                                            ),
                                            egui::FontId::proportional(10.8),
                                            afg,
                                        );
                                        if resp.clicked() {
                                            actions.push(UiAction::OpenInspector(st.id, None));
                                        }
                                        ui.add_space(4.0);
                                    }
                                });
                        });
                    });
            },
        );
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("stu360_left_rect"), left_outer.response.rect);
        });

        // ===================== CỘT PHẢI: CHI TIẾT 360° =====================
        let right_outer = ui.allocate_ui_with_layout(
            Vec2::new(detail_w, total_h - 4.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(detail_w);
                ui.set_min_height(total_h - 4.0);
                ui.set_max_height(total_h - 4.0);

                let Some(detail) = detail else {
                    theme::card_frame().show(ui, |ui| {
                        ui.set_width((detail_w - 26.0).max(200.0));
                        ui.label(
                            RichText::new("Chọn một sinh viên ở danh sách bên trái để xem trọn Hồ sơ 360°.")
                                .size(14.0)
                                .strong()
                                .color(TEXT_MUTED),
                        );
                    });
                    return;
                };

                ScrollArea::vertical()
                    .id_salt("stu360_detail_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width((detail_w - 14.0).max(320.0));
                        render_detail_body(
                            ui,
                            db,
                            class_id,
                            selected_class,
                            selected_month,
                            detail,
                            focus_subject,
                            state,
                            actions,
                        );
                    });
            },
        );
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("stu360_detail_rect"), right_outer.response.rect);
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn render_detail_body(
    ui: &mut Ui,
    db: &Database,
    class_id: i64,
    selected_class: Option<&SelectedClassDto>,
    selected_month: &str,
    detail: &StudentDetailPayload,
    focus_subject: &Option<String>,
    state: &mut Student360State,
    actions: &mut Vec<UiAction>,
) {
    let p = &detail.profile;
    let teacher_name = selected_class
        .map(|c| c.teacher_name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("GVCN");

    // 1) HERO CARD ĐỊNH DANH SINH VIÊN
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let initials = extract_initials(&p.name);
            let (afg, abg) = theme::alert_colors(&p.alert_level);
            theme::avatar_circle(ui, &initials, 46.0, abg, afg);

            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&p.name).size(18.0).strong().color(TEXT_MAIN));
                    theme::badge(ui, &p.alert_label, afg, abg);
                    if let Some(sub) = focus_subject {
                        theme::badge(ui, &format!("Môn đang xem: {}", sub), BRAND, BRAND_SOFT);
                    }
                });
                let study_lbl = match p.study_status.as_str() {
                    "withdrawing" => "Đang làm thủ tục rút HP / Bảo lưu",
                    "dropped" => "Đã thôi học",
                    "graduated" => "Đã tốt nghiệp",
                    _ => "Đang theo học",
                };
                ui.label(
                    RichText::new(format!(
                        "Mã SV: {}  •  Chức vụ: {}  •  Lớp: {}  •  Trạng thái: {}",
                        p.code, p.role_label, detail.class_name, study_lbl
                    ))
                    .size(12.0)
                    .color(TEXT_MUTED),
                );
            });
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if !p.father_zalo_url.is_empty()
                && ui.add(theme::secondary_button("Zalo Bố")).clicked()
            {
                let _ = open::that(&p.father_zalo_url);
            }
            if !p.mother_zalo_url.is_empty()
                && ui.add(theme::secondary_button("Zalo Mẹ")).clicked()
            {
                let _ = open::that(&p.mother_zalo_url);
            }
            if ui.add(theme::primary_button("Chép tin mẫu PH")).clicked() {
                let msg = parent_scripts::render_parent_message(
                    &state.edit.selected_reason_id,
                    p,
                    selected_class,
                    selected_month,
                );
                actions.push(UiAction::CopyText(msg));
            }
            if ui.add(theme::secondary_button("Sửa thông tin GĐ")).clicked() {
                state.edit.editing = !state.edit.editing;
            }
        });

        ui.add_space(8.0);
        ui.columns(3, |cols| {
            let cc_col = if p.attendance_rate >= 90.0 {
                SUCCESS
            } else if p.attendance_rate >= 80.0 {
                WARN
            } else {
                DANGER
            };
            hero_stat_pill(
                &mut cols[0],
                "Chuyên cần cả học kỳ",
                &format!("{:.1}%", p.attendance_rate),
                &format!(
                    "Nghỉ {} / {} buổi (Có phép {}, Muộn {})",
                    p.absent_semester, p.taught_schedules, p.excused_semester, p.late_semester
                ),
                cc_col,
            );

            let sc_val = if p.avg_score > 0.0 {
                format!("{:.1} / 10", p.avg_score)
            } else {
                "Chưa có".to_string()
            };
            let sc_col = if p.avg_score >= 7.0 {
                SUCCESS
            } else if p.avg_score >= 5.0 || p.avg_score == 0.0 {
                INFO
            } else {
                DANGER
            };
            hero_stat_pill(
                &mut cols[1],
                "Điểm trung bình học kỳ",
                &sc_val,
                if p.scores_summary.is_empty() {
                    "Chưa có điểm công bố"
                } else {
                    &p.scores_summary
                },
                sc_col,
            );

            let (fee_col, _) = match p.tuition_status.as_str() {
                "paid" => (SUCCESS, SUCCESS_BG),
                "unpaid" => (WARN, WARN_BG),
                "withdrawing" => (DANGER, DANGER_BG),
                _ => (INFO, INFO_BG),
            };
            hero_stat_pill(
                &mut cols[2],
                &format!("Học phí tháng {}", selected_month),
                &p.tuition_label,
                if p.tuition_reason.is_empty() {
                    "Đã hoàn thành nghĩa vụ tháng"
                } else {
                    &p.tuition_reason
                },
                fee_col,
            );
        });
    });

    ui.add_space(10.0);

    // 2) HÀNG 2 CỘT: LÝ LỊCH & GIA ĐÌNH | CHUYÊN CẦN 4 MỐC & LỊCH SỬ HỌC PHÍ
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.set_min_height(255.0);
            ui.label(
                RichText::new("Lý lịch cá nhân & Thông tin Gia đình")
                    .size(14.0)
                    .strong()
                    .color(BRAND),
            );
            ui.add_space(6.0);

            if state.edit.editing {
                egui::Grid::new("stu360_edit_family")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Họ tên Bố:");
                        ui.text_edit_singleline(&mut state.edit.father_name);
                        ui.end_row();
                        ui.label("SĐT Bố:");
                        ui.text_edit_singleline(&mut state.edit.father_phone);
                        ui.end_row();
                        ui.label("Họ tên Mẹ:");
                        ui.text_edit_singleline(&mut state.edit.mother_name);
                        ui.end_row();
                        ui.label("SĐT Mẹ:");
                        ui.text_edit_singleline(&mut state.edit.mother_phone);
                        ui.end_row();
                        ui.label("Chức vụ lớp:");
                        egui::ComboBox::from_id_salt("stu360_role_cb")
                            .selected_text(&state.edit.class_role)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut state.edit.class_role, "student".into(), "Sinh viên");
                                ui.selectable_value(&mut state.edit.class_role, "monitor".into(), "Lớp trưởng");
                                ui.selectable_value(&mut state.edit.class_role, "vice_monitor".into(), "Lớp phó");
                                ui.selectable_value(&mut state.edit.class_role, "secretary".into(), "Bí thư Chi đoàn");
                                ui.selectable_value(&mut state.edit.class_role, "member".into(), "Ban cán sự");
                            });
                        ui.end_row();
                        ui.label("Trạng thái học:");
                        egui::ComboBox::from_id_salt("stu360_status_cb")
                            .selected_text(&state.edit.study_status)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut state.edit.study_status, "studying".into(), "Đang học");
                                ui.selectable_value(&mut state.edit.study_status, "withdrawing".into(), "Xin rút HP / Bảo lưu");
                                ui.selectable_value(&mut state.edit.study_status, "dropped".into(), "Đã thôi học");
                            });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.label("Lưu ý hoàn cảnh gia đình:");
                ui.add(egui::TextEdit::multiline(&mut state.edit.family_note).desired_rows(2));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary_button("Lưu thay đổi")).clicked() {
                        let _ = db.update_student_family_and_role(
                            p.id,
                            &state.edit.father_name,
                            &state.edit.father_phone,
                            &state.edit.mother_name,
                            &state.edit.mother_phone,
                            &state.edit.family_note,
                            Some(&state.edit.class_role),
                            Some(&state.edit.study_status),
                            Some(&state.edit.note),
                        );
                        state.edit.editing = false;
                        actions.push(UiAction::Toast("Đã lưu thông tin gia đình.".into(), false));
                        actions.push(UiAction::ReloadData);
                    }
                    if ui.button("Hủy").clicked() {
                        state.edit.editing = false;
                    }
                });
            } else {
                let gender_vn = match p.gender.as_str() {
                    "male" => "Nam",
                    "female" => "Nữ",
                    other => other,
                };
                let email_show = if !detail.email.is_empty() {
                    &detail.email
                } else {
                    &p.student_email
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Ngày sinh:").color(TEXT_MUTED).size(12.0));
                    ui.strong(or_dash(&p.birthday));
                    ui.separator();
                    ui.label(RichText::new("Giới tính:").color(TEXT_MUTED).size(12.0));
                    ui.strong(or_dash(gender_vn));
                    ui.separator();
                    ui.label(RichText::new("SĐT SV:").color(TEXT_MUTED).size(12.0));
                    ui.strong(or_dash(&p.phone));
                });
                ui.label(
                    RichText::new(format!("Email: {}  •  Nơi sinh: {}", or_dash(email_show), or_dash(&p.place_of_birth)))
                        .size(12.0)
                        .color(TEXT_MAIN),
                );
                ui.label(
                    RichText::new(format!("Địa chỉ: {}", or_dash(&p.address)))
                        .size(12.0)
                        .color(TEXT_MAIN),
                );
                if !detail.high_school.trim().is_empty() {
                    ui.label(
                        RichText::new(format!("Trường THPT: {}  •  Quê quán: {}", detail.high_school, or_dash(&detail.hometown)))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                }

                ui.add_space(6.0);
                egui::Frame::none()
                    .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
                    .stroke(Stroke::new(0.8_f32, BORDER))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Bố:").strong().size(12.0));
                            ui.label(format!(
                                "{} — {}{}",
                                or_dash(&p.father_name),
                                or_dash(&p.father_phone),
                                if p.father_career.trim().is_empty() {
                                    String::new()
                                } else {
                                    format!(" ({})", p.father_career.trim())
                                }
                            ));
                            if !p.father_zalo_url.is_empty() {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Zalo").clicked() {
                                        let _ = open::that(&p.father_zalo_url);
                                    }
                                });
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Mẹ:").strong().size(12.0));
                            ui.label(format!(
                                "{} — {}{}",
                                or_dash(&p.mother_name),
                                or_dash(&p.mother_phone),
                                if p.mother_career.trim().is_empty() {
                                    String::new()
                                } else {
                                    format!(" ({})", p.mother_career.trim())
                                }
                            ));
                            if !p.mother_zalo_url.is_empty() {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Zalo").clicked() {
                                        let _ = open::that(&p.mother_zalo_url);
                                    }
                                });
                            }
                        });
                        if !p.family_note.trim().is_empty() {
                            ui.label(
                                RichText::new(format!("Lưu ý gia đình: {}", p.family_note))
                                    .size(11.5)
                                    .color(WARN)
                                    .strong(),
                            );
                        }
                    });
            }
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.set_min_height(255.0);
            ui.label(
                RichText::new("Chuyên cần 4 mốc thời gian & Học phí các tháng")
                    .size(14.0)
                    .strong()
                    .color(BRAND),
            );
            ui.add_space(6.0);

            ui.columns(2, |c| {
                mini_period_box(
                    &mut c[0],
                    "Hôm nay",
                    detail.periods.today.present,
                    detail.periods.today.absent,
                    detail.periods.today.rate,
                );
                mini_period_box(
                    &mut c[1],
                    "Tuần này",
                    detail.periods.week.present,
                    detail.periods.week.absent,
                    detail.periods.week.rate,
                );
            });
            ui.add_space(5.0);
            ui.columns(2, |c| {
                mini_period_box(
                    &mut c[0],
                    &format!("Tháng {}", selected_month),
                    detail.periods.month.present,
                    detail.periods.month.absent,
                    detail.periods.month.rate,
                );
                mini_period_box(
                    &mut c[1],
                    "Cả học kỳ",
                    detail.periods.semester.present,
                    detail.periods.semester.absent,
                    detail.periods.semester.rate,
                );
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.label(
                RichText::new("Lịch sử Học phí các tháng & Cập nhật nhanh tháng đang chọn:")
                    .size(12.0)
                    .strong()
                    .color(TEXT_MAIN),
            );
            ui.horizontal_wrapped(|ui| {
                if detail.tuitions.is_empty() {
                    ui.label(RichText::new("Chưa có lịch sử học phí các tháng trước.").size(11.5).color(TEXT_MUTED));
                } else {
                    for tu in detail.tuitions.iter().take(6) {
                        let (lbl, fg, bg) = match tu.status.as_str() {
                            "paid" => ("Đã nộp", SUCCESS, SUCCESS_BG),
                            "unpaid" => ("Chưa nộp", WARN, WARN_BG),
                            "withdrawing" => ("Xin rút HP", DANGER, DANGER_BG),
                            _ => ("Miễn giảm", INFO, INFO_BG),
                        };
                        theme::badge(ui, &format!("{}: {}", tu.month_code, lbl), fg, bg);
                    }
                }
            });
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Tháng {}:", selected_month)).size(11.5).color(TEXT_MUTED));
                for (st_key, btn_lbl, reason) in [
                    ("paid", "Đã nộp", ""),
                    ("unpaid", "Chưa nộp", "Chưa hoàn thành học phí tháng"),
                    ("withdrawing", "Xin rút HP", "Xin rút học phí / Bảo lưu"),
                    ("exempt", "Miễn giảm", "Thuộc diện miễn giảm"),
                ] {
                    let is_cur = p.tuition_status == st_key;
                    let btn = egui::Button::new(
                        RichText::new(btn_lbl)
                            .size(11.5)
                            .strong()
                            .color(if is_cur { Color32::WHITE } else { TEXT_MAIN }),
                    )
                    .fill(if is_cur { BRAND } else { BG_APP });
                    if ui.add(btn).clicked() {
                        actions.push(UiAction::UpdateTuition(
                            p.id,
                            st_key.to_string(),
                            reason.to_string(),
                        ));
                    }
                }
            });
        });
    });

    ui.add_space(10.0);

    // 3) BẢNG HỢP NHẤT CHUYÊN CẦN & KẾT QUẢ HỌC TẬP THEO TỪNG MÔN HỌC
    let unified = merge_student_subjects(&detail.subjects_attendance, &detail.scores);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Chuyên cần & Kết quả Học tập theo từng Môn học ({} môn)",
                    unified.len()
                ))
                .size(14.5)
                .strong()
                .color(BRAND),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new("Ngưỡng quy định cấm thi: nghỉ ≥ 20% tổng số buổi học")
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            });
        });
        ui.add_space(6.0);

        if unified.is_empty() {
            ui.label(RichText::new("Chưa có dữ liệu điểm danh hoặc bảng điểm theo môn.").color(TEXT_MUTED));
        } else {
            let tbl_h = ((unified.len() as f32) * 34.0 + 36.0).clamp(140.0, 340.0);
            TableBuilder::new(ui)
                .id_salt("stu360_unified_subj_tbl")
                .striped(true)
                .resizable(true)
                .max_scroll_height(tbl_h)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::remainder().at_least(155.0))
                .column(Column::initial(165.0))
                .column(Column::initial(95.0))
                .column(Column::initial(95.0))
                .column(Column::initial(68.0))
                .column(Column::initial(118.0))
                .header(26.0, |mut h| {
                    h.col(|ui| { ui.strong("Môn học"); });
                    h.col(|ui| { ui.strong("Nghỉ / Tổng buổi & Ngưỡng 20%"); });
                    h.col(|ui| { ui.strong("Giữa kỳ (LT / TH)"); });
                    h.col(|ui| { ui.strong("Cuối kỳ (LT / TH)"); });
                    h.col(|ui| { ui.strong("Tổng kết"); });
                    h.col(|ui| { ui.strong("Đánh giá"); });
                })
                .body(|mut body| {
                    for row_item in &unified {
                        let is_focus = focus_subject
                            .as_deref()
                            .map(|f| f.trim().eq_ignore_ascii_case(row_item.subject_name.trim()))
                            .unwrap_or(false);
                        body.row(32.0, |mut row| {
                            row.col(|ui| {
                                ui.label(
                                    RichText::new(&row_item.subject_name)
                                        .strong()
                                        .color(if is_focus { BRAND } else { TEXT_MAIN }),
                                );
                            });
                            row.col(|ui| {
                                if row_item.total_schedules > 0 {
                                    let fill = if row_item.is_ban_risk {
                                        DANGER
                                    } else if row_item.is_near_ban {
                                        WARN
                                    } else {
                                        SUCCESS
                                    };
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 3.0;
                                        ui.label(
                                            RichText::new(format!(
                                                "Nghỉ {}/{} buổi ({:.1}%)",
                                                row_item.num_absences,
                                                row_item.total_schedules,
                                                row_item.absence_rate
                                            ))
                                            .size(11.5)
                                            .color(fill)
                                            .strong(),
                                        );
                                        // Thanh tiến độ tới ngưỡng cấm thi 20% (20% = đầy 100% thanh)
                                        theme::progress_bar(
                                            ui,
                                            (row_item.absence_rate as f32) / 20.0,
                                            145.0,
                                            5.0,
                                            fill,
                                        );
                                    });
                                } else {
                                    ui.label(RichText::new("Chưa có lịch").color(TEXT_MUTED).size(11.5));
                                }
                            });
                            row.col(|ui| {
                                ui.label(format!("{} / {}", fmt_opt(row_item.midterm_t), fmt_opt(row_item.midterm_p)));
                            });
                            row.col(|ui| {
                                ui.label(format!("{} / {}", fmt_opt(row_item.final_t), fmt_opt(row_item.final_p)));
                            });
                            row.col(|ui| {
                                let txt = fmt_opt(row_item.subject_score);
                                let col = match row_item.subject_score {
                                    Some(v) if v < 5.0 => DANGER,
                                    Some(v) if v >= 8.0 => SUCCESS,
                                    _ => TEXT_MAIN,
                                };
                                ui.label(RichText::new(txt).strong().color(col));
                            });
                            row.col(|ui| {
                                let (lbl, fg, bg) = if row_item.is_ban_risk {
                                    ("Cấm thi ≥20%".to_string(), DANGER, DANGER_BG)
                                } else if row_item.is_near_ban {
                                    (format!("Sắp cấm ({:.0}%)", row_item.absence_rate), WARN, WARN_BG)
                                } else if !row_item.passed || row_item.subject_score.map(|v| v < 5.0).unwrap_or(false) {
                                    ("Chưa đạt (<5.0)".to_string(), DANGER, DANGER_BG)
                                } else if !row_item.score_status.is_empty() {
                                    (row_item.score_status.clone(), SUCCESS, SUCCESS_BG)
                                } else if row_item.num_absences == 0 {
                                    ("Đi học đủ".to_string(), SUCCESS, SUCCESS_BG)
                                } else {
                                    ("Bình thường".to_string(), TEXT_MAIN, BG_APP)
                                };
                                theme::badge(ui, &lbl, fg, bg);
                            });
                        });
                    }
                });
        }
    });

    ui.add_space(10.0);

    // 4) HÀNG DƯỚI 2 CỘT: 12 MẪU TRAO ĐỔI PH | DÒNG THỜI GIAN (TIMELINE)
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.set_min_height(300.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Trao đổi Phụ huynh — 12 mẫu lý do chuẩn")
                        .size(14.0)
                        .strong()
                        .color(BRAND),
                );
                let suggested = parent_scripts::suggest_template_id(p);
                if state.edit.selected_reason_id == suggested {
                    theme::badge(ui, "Gợi ý tự động", INFO, INFO_BG);
                }
            });
            ui.add_space(6.0);

            let cur_tpl = PARENT_TEMPLATES
                .iter()
                .find(|t| t.id == state.edit.selected_reason_id)
                .unwrap_or(&PARENT_TEMPLATES[0]);
            egui::ComboBox::from_id_salt("stu360_reason_tpl")
                .selected_text(format!("[{}] {}", cur_tpl.group, cur_tpl.title))
                .width((ui.available_width() - 8.0).max(220.0))
                .show_ui(ui, |ui| {
                    for tpl in PARENT_TEMPLATES {
                        ui.selectable_value(
                            &mut state.edit.selected_reason_id,
                            tpl.id.to_string(),
                            format!("[{}] {}", tpl.group, tpl.title),
                        );
                    }
                });

            ui.add_space(6.0);
            let generated_msg = parent_scripts::render_parent_message(
                &state.edit.selected_reason_id,
                p,
                selected_class,
                selected_month,
            );
            egui::Frame::none()
                .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
                .stroke(Stroke::new(0.8_f32, BORDER))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::same(9.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&generated_msg).size(12.0).color(TEXT_MAIN));
                });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::primary_button("Chép mẫu gửi Zalo")).clicked() {
                    actions.push(UiAction::CopyText(generated_msg.clone()));
                }
                if ui.add(theme::secondary_button("Lưu vào Nhật ký PH")).clicked() {
                    let today = today_vn().format("%Y-%m-%d").to_string();
                    let _ = db.add_contact_log(
                        class_id,
                        Some(p.id),
                        &today,
                        "gvcn",
                        teacher_name,
                        &p.primary_parent_phone,
                        &format!(
                            "[{}] {}",
                            cur_tpl.title,
                            generated_msg.lines().nth(2).unwrap_or(&generated_msg)
                        ),
                        "resolved",
                        "Đã trao đổi với gia đình theo mẫu GVCN",
                    );
                    actions.push(UiAction::Toast(
                        "Đã ghi vào sổ Nhật ký Phụ huynh (PHAN_ANH).".into(),
                        false,
                    ));
                    actions.push(UiAction::ReloadData);
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.label(RichText::new("Ghi nhanh Nhật ký trao đổi khác:").strong().size(12.0));
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 105.0).max(150.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.edit.quick_log_text)
                        .hint_text("VD: Đã gọi Mẹ nhắc em đi học đủ...")
                        .desired_width(w),
                );
                if ui.add(theme::primary_button("Lưu")).clicked()
                    && !state.edit.quick_log_text.trim().is_empty()
                {
                    let today = today_vn().format("%Y-%m-%d").to_string();
                    let _ = db.add_contact_log(
                        class_id,
                        Some(p.id),
                        &today,
                        "gvcn",
                        teacher_name,
                        &p.primary_parent_phone,
                        state.edit.quick_log_text.trim(),
                        "resolved",
                        "",
                    );
                    state.edit.quick_log_text.clear();
                    actions.push(UiAction::Toast("Đã lưu nhật ký trao đổi phụ huynh.".into(), false));
                    actions.push(UiAction::ReloadData);
                }
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.set_min_height(300.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Dòng thời gian: Điểm danh, Nhật ký PH & Kỷ luật")
                        .size(14.0)
                        .strong()
                        .color(BRAND),
                );
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut state.timeline_tab, 0, "Tất cả");
                ui.selectable_value(
                    &mut state.timeline_tab,
                    1,
                    format!("Buổi học ({})", detail.lines.len()),
                );
                ui.selectable_value(
                    &mut state.timeline_tab,
                    2,
                    format!("Nhật ký PH ({})", detail.contact_logs.len()),
                );
                ui.selectable_value(
                    &mut state.timeline_tab,
                    3,
                    format!("VP / Khen thưởng ({})", detail.conducts.len()),
                );
            });
            ui.separator();

            ScrollArea::vertical()
                .id_salt("stu360_timeline_scroll")
                .max_height(240.0)
                .show(ui, |ui| {
                    let show_att = state.timeline_tab == 0 || state.timeline_tab == 1;
                    let show_logs = state.timeline_tab == 0 || state.timeline_tab == 2;
                    let show_cond = state.timeline_tab == 0 || state.timeline_tab == 3;
                    let mut any_shown = false;

                    if show_logs {
                        for c in &detail.contact_logs {
                            any_shown = true;
                            timeline_item(
                                ui,
                                &format!("{} • Liên hệ PH", c.date_vn),
                                &c.content,
                                if c.note.is_empty() { "Nhật ký GVCN" } else { &c.note },
                                INFO,
                            );
                        }
                    }
                    if show_cond {
                        for cd in &detail.conducts {
                            any_shown = true;
                            let is_rew = cd.record_type == "reward";
                            timeline_item(
                                ui,
                                &format!(
                                    "{} • {}",
                                    cd.date_vn,
                                    if is_rew { "Khen thưởng" } else { "Vi phạm" }
                                ),
                                &cd.reason,
                                &cd.action_taken,
                                if is_rew { SUCCESS } else { DANGER },
                            );
                        }
                    }
                    if show_att {
                        let limit = if state.edit.show_all_lines { 60 } else { 15 };
                        let filtered_lines: Vec<_> = detail
                            .lines
                            .iter()
                            .filter(|ln| {
                                if let Some(sub) = focus_subject {
                                    if state.timeline_tab == 1 && !ln.subject_name.eq_ignore_ascii_case(sub) {
                                        return false;
                                    }
                                }
                                if state.timeline_tab == 0 {
                                    ln.status != "present"
                                } else {
                                    true
                                }
                            })
                            .take(limit)
                            .collect();
                        for ln in filtered_lines {
                            any_shown = true;
                            let col = match ln.status.as_str() {
                                "absent" => DANGER,
                                "excused" => INFO,
                                "late" => WARN,
                                _ => SUCCESS,
                            };
                            timeline_item(
                                ui,
                                &format!("{} ({}) • {}", ln.date_vn, ln.weekday, ln.status_label),
                                &ln.subject_name,
                                &format!("{} — GV: {}", ln.period_text, ln.lecturer),
                                col,
                            );
                        }
                        if detail.lines.len() > 15 {
                            if ui
                                .small_button(if state.edit.show_all_lines {
                                    "Thu gọn bớt"
                                } else {
                                    "Xem thêm lịch sử điểm danh"
                                })
                                .clicked()
                            {
                                state.edit.show_all_lines = !state.edit.show_all_lines;
                            }
                        }
                    }

                    if !any_shown {
                        ui.label(
                            RichText::new("Chưa có sự kiện nào trong mục này.")
                                .size(12.0)
                                .color(TEXT_MUTED),
                        );
                    }
                });
        });
    });

    let _ = actions;
    let _ = Screen::Student360;
}

fn hero_stat_pill(ui: &mut Ui, title: &str, big: &str, sub: &str, col: Color32) {
    egui::Frame::none()
        .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
        .stroke(Stroke::new(0.8_f32, BORDER))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            ui.set_min_height(58.0);
            ui.label(RichText::new(title).size(11.0).color(TEXT_MUTED).strong());
            ui.label(RichText::new(big).size(17.5).color(col).strong());
            ui.label(RichText::new(sub).size(11.0).color(TEXT_MUTED));
        });
}

fn timeline_item(ui: &mut Ui, head: &str, title: &str, sub: &str, accent: Color32) {
    egui::Frame::none()
        .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
        .stroke(Stroke::new(0.6_f32, BORDER))
        .rounding(Rounding::same(5.0))
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(head).size(11.0).color(accent).strong());
            ui.label(RichText::new(title).size(12.0).color(TEXT_MAIN).strong());
            if !sub.trim().is_empty() {
                ui.label(RichText::new(sub).size(11.0).color(TEXT_MUTED));
            }
        });
    ui.add_space(4.0);
}

fn mini_period_box(ui: &mut Ui, title: &str, pres: i32, abs: i32, rate: f64) {
    egui::Frame::none()
        .fill(Color32::from_rgb(0xF8, 0xFA, 0xFC))
        .stroke(Stroke::new(0.8_f32, BORDER))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(11.0).color(TEXT_MUTED).strong());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Đi {}, Vắng {}", pres, abs))
                        .size(11.8)
                        .strong()
                        .color(if abs > 0 { DANGER } else { TEXT_MAIN }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.0}%", rate)).size(12.0).strong().color(BRAND));
                });
            });
        });
}

fn extract_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    match words.len() {
        0 => "SV".to_string(),
        1 => words[0].chars().take(2).collect(),
        n => {
            let a = words[0].chars().next().unwrap_or('S');
            let b = words[n - 1].chars().next().unwrap_or('V');
            format!("{}{}", a, b)
        }
    }
}

fn or_dash(s: &str) -> &str {
    let t = s.trim();
    if t.is_empty() {
        "Chưa cập nhật"
    } else {
        t
    }
}

fn fmt_opt(v: Option<f64>) -> String {
    v.map(|x| format!("{:.1}", x))
        .unwrap_or_else(|| "—".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_student_subjects_combines_attendance_and_scores() {
        let att = vec![SubjectStat {
            student_id: 1,
            class_id: 1,
            semester_id: 1,
            subject_code: "MMT".into(),
            subject_name: "Mạng máy tính".into(),
            total_schedules: 20,
            num_absences: 5,
            absence_rate: 25.0,
            is_ban_risk: true,
        }];
        let scores = vec![
            ScoreRowDto {
                subject_code: "MMT".into(),
                subject_name: "Mạng máy tính".into(),
                midterm_theory_score: Some(5.0),
                midterm_practice_score: Some(6.0),
                midterm_note: String::new(),
                theoretical_score: Some(4.0),
                practical_score: None,
                subject_score: Some(4.5),
                has_final_score: true,
                passed_theory: false,
                passed_practice: true,
                num_retesting: 1,
                status_label: "Chưa đạt".into(),
            },
            ScoreRowDto {
                subject_code: "GDTC".into(),
                subject_name: "Giáo dục thể chất".into(),
                midterm_theory_score: None,
                midterm_practice_score: None,
                midterm_note: String::new(),
                theoretical_score: None,
                practical_score: None,
                subject_score: Some(8.5),
                has_final_score: true,
                passed_theory: true,
                passed_practice: true,
                num_retesting: 0,
                status_label: "Đạt".into(),
            },
        ];

        let merged = merge_student_subjects(&att, &scores);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].subject_name, "Mạng máy tính");
        assert!(merged[0].is_ban_risk);
        assert_eq!(merged[0].subject_score, Some(4.5));
        assert_eq!(merged[1].subject_name, "Giáo dục thể chất");
        assert_eq!(merged[1].subject_score, Some(8.5));
    }
}
