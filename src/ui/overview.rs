use egui::{Color32, RichText, Rounding, ScrollArea, Ui, Vec2};
use egui_extras::{Column, TableBuilder};

use crate::models::{ClassFullAnalytics, StudentRowDto};
use crate::ui::theme::{self, *};
use crate::ui::{Screen, UiAction};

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
            format!("Nghỉ liền {} ngày học gần đây — cần gọi gia đình", streak),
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
            format!(
                "Chưa đóng học phí ({})",
                if st.tuition_reason.is_empty() {
                    "chưa có lý do"
                } else {
                    &st.tuition_reason
                }
            ),
            WARN,
            WARN_BG,
        );
    }
    if st.absent_semester >= 3 {
        return (
            format!(
                "Đã nghỉ {} buổi trong kỳ: {}",
                st.absent_semester, st.missed_subjects_summary
            ),
            WARN,
            WARN_BG,
        );
    }
    if st.avg_score > 0.0 && st.avg_score < 5.0 {
        return (
            format!("Điểm TB dưới 5.0 ({:.1}) — cần phụ đạo thêm", st.avg_score),
            WARN,
            WARN_BG,
        );
    }
    ("Đi học ổn định".to_string(), SUCCESS, SUCCESS_BG)
}

pub fn render_overview(
    ui: &mut Ui,
    data: &ClassFullAnalytics,
    search_text: &mut String,
    risk_filter: &mut String,
    actions: &mut Vec<UiAction>,
) {
    let k = &data.dashboard.kpi;
    if risk_filter.is_empty() {
        *risk_filter = "attention".to_string();
    }

    // DẢI THÔNG TIN LỚP HỌC & BAN CÁN SỰ
    theme::card_frame().show(ui, |ui| {
        let cls = data.dashboard.selected_class.as_ref();
        let cls_name = cls.map(|c| c.name.as_str()).unwrap_or("Lớp GVCN");
        let khoa = cls.map(|c| c.course_name.as_str()).unwrap_or("");
        let year = cls.map(|c| c.academic_year.as_str()).unwrap_or("");
        let gvcn = cls.map(|c| c.teacher_name.as_str()).unwrap_or("Chưa cập nhật");

        let bcs: Vec<String> = data
            .dashboard
            .students
            .iter()
            .filter(|s| s.class_role != "student" && !s.role_label.is_empty())
            .take(4)
            .map(|s| format!("{} ({})", s.name, s.role_label))
            .collect();

        let studying_cnt = data
            .dashboard
            .students
            .iter()
            .filter(|s| s.study_status == "studying" || s.study_status.is_empty())
            .count();
        let withdrawing_cnt = data
            .dashboard
            .students
            .iter()
            .filter(|s| s.study_status == "withdrawing" || s.tuition_status == "withdrawing")
            .count();
        let dropped_cnt = data
            .dashboard
            .students
            .iter()
            .filter(|s| s.study_status == "dropped")
            .count();

        ui.horizontal_wrapped(|ui| {
            let mut head = format!("Lớp {}", cls_name);
            if !khoa.is_empty() {
                head.push_str(&format!(" · Khóa {}", khoa));
            }
            if !year.is_empty() {
                head.push_str(&format!(" ({})", year));
            }
            ui.label(RichText::new(head).size(14.5).strong().color(BRAND));
            ui.separator();
            ui.label(RichText::new(format!("GVCN: {}", gvcn)).size(13.0).strong().color(TEXT_MAIN));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                theme::badge(
                    ui,
                    &format!(
                        "{} Đang học • {} Xin rút/Bảo lưu • {} Thôi học",
                        studying_cnt, withdrawing_cnt, dropped_cnt
                    ),
                    TEXT_MAIN,
                    BG_APP,
                );
            });
        });

        let bcs_txt = if bcs.is_empty() {
            "Ban cán sự lớp: Chưa gán chức vụ (bấm vào Hồ sơ sinh viên để gán Lớp trưởng / Lớp phó / Bí thư)".to_string()
        } else {
            format!("Ban cán sự lớp: {}", bcs.join("  •  "))
        };
        ui.label(RichText::new(bcs_txt).size(12.0).color(TEXT_MUTED));
    });

    ui.add_space(10.0);

    // HÀNG 1: 4 THẺ TRỤ CỘT SỨC KHỎE LỚP
    ui.columns(4, |cols| {
        // Thẻ 1: Chuyên cần cả lớp + mini 4 tuần
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(116.0);
            let weeks = &data.temporal.weekly_trend;
            let start = weeks.len().saturating_sub(4);
            let recent = &weeks[start..];
            let delta = if recent.len() >= 2 {
                Some(recent[recent.len() - 1].attendance_rate - recent[recent.len() - 2].attendance_rate)
            } else {
                None
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new("CHUYÊN CẦN CẢ LỚP").size(11.0).strong().color(TEXT_MUTED));
                if let Some(d) = delta {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (lbl, fg, bg) = if d >= 0.2 {
                            (format!("+{:.1}% so tuần trước", d), SUCCESS, SUCCESS_BG)
                        } else if d <= -0.2 {
                            (format!("{:.1}% so tuần trước", d), DANGER, DANGER_BG)
                        } else {
                            ("Ổn định".to_string(), TEXT_MUTED, BG_APP)
                        };
                        theme::badge(ui, &lbl, fg, bg);
                    });
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let cc_col = if data.class_attendance_rate >= 90.0 { SUCCESS } else { WARN };
                ui.label(
                    RichText::new(format!("{:.1}%", data.class_attendance_rate))
                        .size(23.0)
                        .strong()
                        .color(cc_col),
                );
                // Mini 4 cột tuần gần nhất
                if !recent.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::BOTTOM), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (idx, w) in recent.iter().enumerate().rev() {
                            let h_max = 30.0_f32;
                            let h = ((w.attendance_rate as f32 / 100.0).clamp(0.25, 1.0)) * h_max;
                            let (rect, resp) = ui.allocate_exact_size(Vec2::new(12.0, h_max), egui::Sense::hover());
                            let bar_rect = egui::Rect::from_min_max(
                                egui::pos2(rect.min.x, rect.max.y - h),
                                rect.max,
                            );
                            let col = if idx + 1 == recent.len() {
                                BRAND
                            } else {
                                Color32::from_rgb(0xCB, 0xD5, 0xE1)
                            };
                            ui.painter().rect_filled(bar_rect, Rounding::same(3.0), col);
                            resp.on_hover_text(format!("{}: {:.1}% (vắng {} lượt)", w.label, w.attendance_rate, w.absent_turns));
                        }
                    });
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Kỳ đang xem: {} lượt vắng ({} sinh viên)",
                    k.period_absent_turns, k.period_absent_students
                ))
                .size(11.5)
                .color(TEXT_MUTED),
            );
        });

        // Thẻ 2: Học tập & Điểm số cả lớp + phổ điểm 4 mức
        theme::card_frame().show(&mut cols[1], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(116.0);
            ui.label(RichText::new("HỌC TẬP & ĐIỂM SỐ").size(11.0).strong().color(TEXT_MUTED));
            ui.add_space(4.0);
            let scored: Vec<f64> = data
                .dashboard
                .students
                .iter()
                .map(|s| s.avg_score)
                .filter(|v| *v > 0.0)
                .collect();
            let c_gioi = scored.iter().filter(|v| **v >= 8.5).count();
            let c_kha = scored.iter().filter(|v| **v >= 7.0 && **v < 8.5).count();
            let c_tb = scored.iter().filter(|v| **v >= 5.0 && **v < 7.0).count();
            let c_kem = scored.iter().filter(|v| **v < 5.0).count();

            let avg_s = if data.class_avg_score > 0.0 {
                format!("{:.1} / 10", data.class_avg_score)
            } else {
                "Chưa có điểm".to_string()
            };
            ui.label(RichText::new(avg_s).size(22.0).strong().color(TEXT_MAIN));
            ui.add_space(4.0);
            let w = (ui.available_width() - 4.0).max(120.0);
            theme::segmented_bar(
                ui,
                &[
                    (c_gioi as f32, SUCCESS),
                    (c_kha as f32, INFO),
                    (c_tb as f32, WARN),
                    (c_kem as f32, DANGER),
                ],
                w,
                7.0,
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Giỏi: {} • Khá: {} • TB: {} • <5.0: {}",
                    c_gioi, c_kha, c_tb, c_kem
                ))
                .size(11.0)
                .color(TEXT_MUTED),
            );
        });

        // Thẻ 3: Học phí Tháng
        theme::card_frame().show(&mut cols[2], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(116.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("HỌC PHÍ THÁNG {}", data.dashboard.selected_month))
                        .size(11.0)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (fg, bg) = if k.tuition_unpaid_count == 0 {
                        (SUCCESS, SUCCESS_BG)
                    } else {
                        (WARN, WARN_BG)
                    };
                    theme::badge(ui, &format!("{:.0}% đã nộp", k.tuition_paid_rate), fg, bg);
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("{} / {} SV", k.tuition_paid_count, k.student_count))
                    .size(22.0)
                    .strong()
                    .color(if k.tuition_unpaid_count == 0 { SUCCESS } else { TEXT_MAIN }),
            );
            ui.add_space(4.0);
            let w = (ui.available_width() - 4.0).max(120.0);
            theme::progress_bar(
                ui,
                (k.tuition_paid_rate as f32) / 100.0,
                w,
                7.0,
                if k.tuition_unpaid_count == 0 { SUCCESS } else { BRAND },
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Còn {} chưa đóng / rút", k.tuition_unpaid_count))
                        .size(11.5)
                        .color(if k.tuition_unpaid_count > 0 { DANGER } else { TEXT_MUTED }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.link(RichText::new("Quản lý →").size(11.5).color(BRAND)).clicked() {
                        actions.push(UiAction::Navigate(Screen::TuitionNotebook));
                    }
                });
            });
        });

        // Thẻ 4: Mức độ cần quan tâm (bấm để nhảy qua lọc Hồ sơ 360°)
        theme::card_frame().show(&mut cols[3], |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(116.0);
            ui.label(RichText::new("MỨC ĐỘ CẦN QUAN TÂM").size(11.0).strong().color(TEXT_MUTED));
            ui.add_space(4.0);
            let warn_lbl = format!("Sắp cấm: {} · Cần nhắc", data.near_ban_count);
            for (lbl, cnt, fg, bg, flt_key) in [
                ("Báo động đỏ (cấm thi/rút)", k.critical_count, DANGER, DANGER_BG, "critical"),
                (warn_lbl.as_str(), k.warning_count, WARN, WARN_BG, "warning"),
                ("Đi học đủ 100% kỳ", k.perfect_count, SUCCESS, SUCCESS_BG, "perfect"),
            ] {
                let btn = egui::Button::new(
                    RichText::new(format!("{}  ({})", lbl, cnt))
                        .size(11.5)
                        .strong()
                        .color(fg),
                )
                .fill(bg)
                .min_size(Vec2::new(ui.available_width(), 22.0))
                .rounding(Rounding::same(5.0));
                if ui.add(btn).clicked() {
                    actions.push(UiAction::FilterStudents(flt_key.to_string()));
                }
                ui.add_space(2.0);
            }
        });
    });

    ui.add_space(10.0);

    // HÀNG 2: BẢNG TỔNG QUAN TỪNG MÔN HỌC (60%) + VIỆC CẦN XỬ LÝ & KHEN THƯỞNG (40%)
    let avail = ui.available_width();
    let left_w = ((avail - 12.0) * 0.59).max(380.0);
    let right_w = (avail - 12.0 - left_w).max(260.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;

        // Trái: Bảng Tổng quan theo từng Môn học
        let left_outer = ui.allocate_ui_with_layout(
            Vec2::new(left_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width((left_w - 26.0).max(240.0));
                    ui.set_min_height(250.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Tổng quan theo từng Môn học ({} môn)", data.subjects.len()))
                                .size(14.5)
                                .strong()
                                .color(BRAND),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new("Ngưỡng cấm thi: ≥20% buổi học")
                                    .size(11.0)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });
                    ui.add_space(6.0);

                    if data.subjects.is_empty() {
                        ui.label(RichText::new("Chưa có dữ liệu môn học.").color(TEXT_MUTED));
                    } else {
                        TableBuilder::new(ui)
                            .id_salt("overview_subjects_tbl")
                            .striped(true)
                            .max_scroll_height(215.0)
                            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                            .column(Column::remainder().at_least(140.0))
                            .column(Column::initial(120.0))
                            .column(Column::initial(72.0))
                            .column(Column::initial(62.0))
                            .column(Column::initial(55.0))
                            .header(24.0, |mut h| {
                                h.col(|ui| { ui.strong("Môn học"); });
                                h.col(|ui| { ui.strong("Chuyên cần lớp"); });
                                h.col(|ui| { ui.strong("Cấm thi"); });
                                h.col(|ui| { ui.strong("ĐTB môn"); });
                                h.col(|ui| { ui.strong("< 5.0"); });
                            })
                            .body(|mut body| {
                                for sub in &data.subjects {
                                    body.row(30.0, |mut row| {
                                        row.col(|ui| {
                                            ui.label(RichText::new(&sub.subject_name).strong().size(12.0));
                                        });
                                        row.col(|ui| {
                                            let fill = if sub.class_attendance_rate >= 90.0 {
                                                SUCCESS
                                            } else if sub.class_attendance_rate >= 80.0 {
                                                WARN
                                            } else {
                                                DANGER
                                            };
                                            ui.horizontal(|ui| {
                                                theme::progress_bar(
                                                    ui,
                                                    (sub.class_attendance_rate as f32) / 100.0,
                                                    62.0,
                                                    6.0,
                                                    fill,
                                                );
                                                ui.label(
                                                    RichText::new(format!("{:.1}%", sub.class_attendance_rate))
                                                        .size(11.5)
                                                        .strong()
                                                        .color(fill),
                                                );
                                            });
                                        });
                                        row.col(|ui| {
                                            let (fg, bg) = if sub.ban_risk_count > 0 {
                                                (DANGER, DANGER_BG)
                                            } else {
                                                (SUCCESS, SUCCESS_BG)
                                            };
                                            theme::badge(ui, &format!("{} SV", sub.ban_risk_count), fg, bg);
                                        });
                                        row.col(|ui| {
                                            let sc = sub.avg_final.or(sub.avg_midterm);
                                            ui.label(
                                                sc.map(|v| format!("{:.1}", v))
                                                    .unwrap_or_else(|| "—".to_string()),
                                            );
                                        });
                                        row.col(|ui| {
                                            ui.label(
                                                RichText::new(format!("{} SV", sub.fail_count))
                                                    .color(if sub.fail_count > 0 { DANGER } else { TEXT_MUTED }),
                                            );
                                        });
                                    });
                                }
                            });
                    }
                });
            },
        );

        // Phải: Việc cần xử lý hôm nay & Đề xuất Khen thưởng
        let right_outer = ui.allocate_ui_with_layout(
            Vec2::new(right_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.set_width((right_w - 26.0).max(200.0));
                    ui.set_min_height(250.0);
                    ui.label(
                        RichText::new(format!(
                            "Việc cần xử lý hôm nay & Khen thưởng ({} việc)",
                            data.inbox.len()
                        ))
                        .size(14.5)
                        .strong()
                        .color(BRAND),
                    );
                    ui.add_space(6.0);

                    ScrollArea::vertical()
                        .id_salt("overview_inbox_v3")
                        .max_height(212.0)
                        .show(ui, |ui| {
                            if data.inbox.is_empty() {
                                ui.label(
                                    RichText::new("Tốt lắm! Hôm nay chưa có trường hợp khẩn cấp nào.")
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
                                        .inner_margin(egui::Margin::symmetric(9.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        RichText::new(&item.title).strong().color(fg).size(12.2),
                                                    );
                                                    ui.label(
                                                        RichText::new(&item.detail).color(TEXT_MAIN).size(11.3),
                                                    );
                                                });
                                                if let Some(sid) = item.student_id {
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                        |ui| {
                                                            if ui.small_button("Hồ sơ").clicked() {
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

                            if k.perfect_count > 0 {
                                egui::Frame::none()
                                    .fill(SUCCESS_BG)
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(egui::Margin::symmetric(9.0, 6.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Đề xuất tuyên dương: {} sinh viên đi học đủ 100%",
                                                        k.perfect_count
                                                    ))
                                                    .strong()
                                                    .color(SUCCESS)
                                                    .size(12.2),
                                                );
                                                ui.label(
                                                    RichText::new("Nhắc khen ngợi trước lớp hoặc đưa vào sheet BC_VP_KT cuối tháng.")
                                                        .size(11.3)
                                                        .color(TEXT_MAIN),
                                                );
                                            });
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button("Xem DS").clicked() {
                                                    actions.push(UiAction::FilterStudents("perfect".to_string()));
                                                }
                                            });
                                        });
                                    });
                            }
                        });
                });
            },
        );
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("overview_row2_left_rect"), left_outer.response.rect);
            d.insert_temp(egui::Id::new("overview_row2_right_rect"), right_outer.response.rect);
        });
    });

    ui.add_space(10.0);

    // HÀNG 3: DANH SÁCH SINH VIÊN CẦN CHÚ Ý TRONG LỚP
    theme::card_frame().show(ui, |ui| {
        let q = search_text.trim().to_lowercase();
        let mut rows: Vec<&StudentRowDto> = data
            .dashboard
            .students
            .iter()
            .filter(|s| {
                let streak = *data.student_streaks.get(&s.id).unwrap_or(&0);
                match risk_filter.as_str() {
                    "critical" if s.alert_level != "critical" => return false,
                    "attention"
                        if s.alert_level != "critical"
                            && s.alert_level != "warning"
                            && streak < 2 =>
                    {
                        return false
                    }
                    _ => {}
                }
                if !q.is_empty() {
                    let hay = format!("{} {} {}", s.code, s.name, s.missed_subjects_summary).to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .collect();

        rows.sort_by(|a, b| {
            let ra = *data.student_risk_scores.get(&a.id).unwrap_or(&0);
            let rb = *data.student_risk_scores.get(&b.id).unwrap_or(&0);
            rb.cmp(&ra).then_with(|| b.absent_semester.cmp(&a.absent_semester))
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Danh sách Sinh viên cần chú ý ({} em)", rows.len()))
                    .size(14.5)
                    .strong()
                    .color(BRAND),
            );
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(search_text)
                    .hint_text("Tìm tên hoặc Mã SV...")
                    .desired_width(190.0),
            );
            for (fkey, flbl) in [
                ("attention", "Cần chú ý"),
                ("critical", "Chỉ Báo động đỏ"),
                ("all", "Tất cả cả lớp"),
            ] {
                ui.selectable_value(risk_filter, fkey.to_string(), flbl);
            }
        });
        ui.add_space(6.0);

        if rows.is_empty() {
            ui.label(
                RichText::new("Không có sinh viên nào cần chú ý theo bộ lọc hiện tại.")
                    .color(SUCCESS),
            );
            return;
        }

        TableBuilder::new(ui)
            .id_salt("overview_risk_students_tbl")
            .striped(true)
            .resizable(true)
            .max_scroll_height(320.0)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::initial(195.0))
            .column(Column::initial(110.0))
            .column(Column::initial(70.0))
            .column(Column::initial(105.0))
            .column(Column::remainder().at_least(210.0))
            .column(Column::initial(175.0))
            .header(26.0, |mut h| {
                h.col(|ui| { ui.strong("Sinh viên"); });
                h.col(|ui| { ui.strong("Đi học cả kỳ"); });
                h.col(|ui| { ui.strong("ĐTB"); });
                h.col(|ui| { ui.strong("Học phí"); });
                h.col(|ui| { ui.strong("Kết luận tình trạng"); });
                h.col(|ui| { ui.strong("Thao tác"); });
            })
            .body(|mut body| {
                for st in rows {
                    let streak = *data.student_streaks.get(&st.id).unwrap_or(&0);
                    let (conclusion, fg, bg) = build_student_conclusion(st, streak);
                    body.row(32.0, |mut row| {
                        row.col(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                if ui.link(RichText::new(&st.name).strong().color(BRAND)).clicked() {
                                    actions.push(UiAction::OpenInspector(st.id, None));
                                }
                                ui.label(RichText::new(&st.code).size(10.8).color(TEXT_MUTED));
                            });
                        });
                        row.col(|ui| {
                            let cc_col = if st.attendance_rate >= 90.0 {
                                SUCCESS
                            } else if st.attendance_rate >= 80.0 {
                                WARN
                            } else {
                                DANGER
                            };
                            ui.label(
                                RichText::new(format!("{:.0}% (nghỉ {}b)", st.attendance_rate, st.absent_semester))
                                    .size(12.0)
                                    .strong()
                                    .color(cc_col),
                            );
                        });
                        row.col(|ui| {
                            if st.avg_score > 0.0 {
                                ui.strong(format!("{:.1}", st.avg_score));
                            } else {
                                ui.label(RichText::new("—").color(TEXT_MUTED));
                            }
                        });
                        row.col(|ui| {
                            let (tfg, tbg) = match st.tuition_status.as_str() {
                                "paid" => (SUCCESS, SUCCESS_BG),
                                "unpaid" => (WARN, WARN_BG),
                                "withdrawing" => (DANGER, DANGER_BG),
                                _ => (INFO, INFO_BG),
                            };
                            theme::badge(ui, &st.tuition_label, tfg, tbg);
                        });
                        row.col(|ui| {
                            theme::badge(ui, &conclusion, fg, bg);
                        });
                        row.col(|ui| {
                            if ui.add(theme::primary_button("Hồ sơ 360°")).clicked() {
                                actions.push(UiAction::OpenInspector(st.id, None));
                            }
                            if !st.zalo_url.is_empty() && ui.small_button("Zalo").clicked() {
                                let _ = open::that(&st.zalo_url);
                            }
                        });
                    });
                }
            });
    });
}
