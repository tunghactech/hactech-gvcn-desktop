use anyhow::{anyhow, Result};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};
use std::collections::HashMap;

use crate::analytics::{build_dashboard_payload, role_label, tuition_label};
use crate::db::Database;
use crate::qlgg::today_vn;

fn make_formats() -> (Format, Format, Format, Format, Format, Format, Format, Format) {
    let f_title = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(14)
        .set_bold()
        .set_font_color(Color::RGB(0x800020));

    let f_sub = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_italic()
        .set_font_color(Color::RGB(0x334155));

    let f_hdr = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x800020))
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap()
        .set_border(FormatBorder::Thin);

    let f_reg = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_border(FormatBorder::Thin);

    let f_bold = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_bold()
        .set_border(FormatBorder::Thin);

    let f_red = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_background_color(Color::RGB(0xFEE2E2))
        .set_border(FormatBorder::Thin);

    let f_yel = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_background_color(Color::RGB(0xFEF3C7))
        .set_border(FormatBorder::Thin);

    let f_grn = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_background_color(Color::RGB(0xDCFCE7))
        .set_border(FormatBorder::Thin);

    (f_title, f_sub, f_hdr, f_reg, f_bold, f_red, f_yel, f_grn)
}

/// Xuất Báo cáo Tổng hợp theo Kỳ lọc (Ngày / Tuần / Tháng / Học kỳ / Tùy chỉnh)
pub fn export_period_excel(
    db: &Database,
    class_id: i64,
    date_mode: &str,
    month_code: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Result<(String, Vec<u8>)> {
    let data = build_dashboard_payload(db, Some(class_id), date_mode, month_code, date_from, date_to)?;
    let cls = data
        .selected_class
        .as_ref()
        .ok_or_else(|| anyhow!("Không tìm thấy lớp GVCN để xuất báo cáo."))?;

    let mut wb = Workbook::new();
    let (f_title, f_sub, f_hdr, f_reg, f_bold, f_red, f_yel, f_grn) = make_formats();

    // Sheet 1: TONG_QUAN_LOP
    let ws1 = wb.add_worksheet();
    ws1.set_name("TONG_QUAN_LOP")?;
    ws1.write_string_with_format(
        0,
        0,
        &format!("BÁO CÁO TỔNG QUÁT TÌNH HÌNH LỚP {}", cls.name.to_uppercase()),
        &f_title,
    )?;
    ws1.write_string_with_format(
        1,
        0,
        &format!(
            "GVCN: {} ({}) | Kỳ báo cáo: {} ({} – {})",
            cls.teacher_name, cls.teacher_phone, data.period.label, data.period.date_from_vn, data.period.date_to_vn
        ),
        &f_sub,
    )?;

    ws1.write_string_with_format(3, 0, "CHỈ TIÊU TỔNG HỢP LỚP", &f_hdr)?;
    ws1.write_string_with_format(3, 1, "GIÁ TRỊ", &f_hdr)?;

    let kpi = &data.kpi;
    let kpi_rows: Vec<(String, String)> = vec![
        ("Sĩ số lớp".into(), kpi.student_count.to_string()),
        ("Số SV đi học đầy đủ 100%".into(), kpi.perfect_count.to_string()),
        ("Số SV phát sinh nghỉ không phép (trong kỳ lọc)".into(), kpi.period_absent_students.to_string()),
        ("Tổng lượt vắng không phép (trong kỳ lọc)".into(), kpi.period_absent_turns.to_string()),
        ("Tổng lượt vắng có phép (trong kỳ lọc)".into(), kpi.period_excused_turns.to_string()),
        ("Tổng lượt đi muộn (trong kỳ lọc)".into(), kpi.period_late_turns.to_string()),
        ("Số SV Báo động đỏ (Cấm thi ≥20% / ≥10b / Rút HP)".into(), kpi.critical_count.to_string()),
        ("Số SV Cảnh báo (≥3 buổi / Chưa nộp HP)".into(), kpi.warning_count.to_string()),
        (
            format!("Tỷ lệ hoàn thành học phí tháng {}", data.selected_month),
            format!("{}/{} SV ({:.1}%)", kpi.tuition_paid_count, kpi.student_count, kpi.tuition_paid_rate),
        ),
        ("Ý kiến / Phản ánh đang theo dõi".into(), kpi.open_feedback_count.to_string()),
    ];
    for (idx, (lbl, val)) in kpi_rows.iter().enumerate() {
        let r = (4 + idx) as u32;
        ws1.write_string_with_format(r, 0, lbl, &f_reg)?;
        ws1.write_string_with_format(r, 1, val, &f_bold)?;
    }

    ws1.write_string_with_format(3, 3, "MÔN HỌC VẮNG TRONG KỲ LỌC", &f_hdr)?;
    ws1.write_string_with_format(3, 4, "SỐ LƯỢT VẮNG", &f_hdr)?;
    ws1.write_string_with_format(3, 5, "SỐ SV VẮNG", &f_hdr)?;
    for (idx, sub) in data.by_subject.iter().enumerate() {
        let r = (4 + idx) as u32;
        ws1.write_string_with_format(r, 3, &sub.subject_name, &f_reg)?;
        ws1.write_number_with_format(r, 4, sub.absent_turns as f64, &f_reg)?;
        ws1.write_number_with_format(r, 5, sub.student_count as f64, &f_reg)?;
    }
    ws1.set_column_width(0, 48)?;
    ws1.set_column_width(1, 24)?;
    ws1.set_column_width(3, 36)?;
    ws1.set_column_width(4, 16)?;
    ws1.set_column_width(5, 14)?;

    // Sheet 2: CHI_TIET_SINH_VIEN
    let ws2 = wb.add_worksheet();
    ws2.set_name("CHI_TIET_SINH_VIEN")?;
    ws2.write_string_with_format(
        0,
        0,
        &format!("BẢNG THEO DÕI CHUYÊN CẦN, ĐIỂM & HỌC PHÍ SINH VIÊN - {}", cls.name),
        &f_title,
    )?;
    ws2.write_string_with_format(
        1,
        0,
        &format!("Khoảng lọc: {} | Tháng học phí: {}", data.period.label, data.selected_month),
        &f_sub,
    )?;

    let headers2 = [
        "STT", "Mã SV", "Họ và tên", "Chức vụ", "SĐT SV", "SĐT Phụ huynh",
        "Vắng KP (Kỳ lọc)", "Có phép", "Đi muộn", "Tổng vắng cả kỳ",
        "Chuyên cần (%)", "Vắng môn cao nhất (%)", "Môn vắng / Nguy cơ cấm thi",
        "Điểm TB", "Tình trạng học phí", "Ghi chú HP", "Mức cảnh báo",
    ];
    for (ci, h) in headers2.iter().enumerate() {
        ws2.write_string_with_format(3, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in data.students.iter().enumerate() {
        let r = (4 + idx) as u32;
        let fmt = match st.alert_level.as_str() {
            "critical" => &f_red,
            "warning" => &f_yel,
            "normal" => &f_grn,
            _ => &f_reg,
        };
        let missed = if !st.ban_risk_subjects.is_empty() {
            &st.ban_risk_subjects
        } else if !st.period_missed_subjects.is_empty() {
            &st.period_missed_subjects
        } else {
            &st.missed_subjects_summary
        };
        ws2.write_number_with_format(r, 0, (idx + 1) as f64, fmt)?;
        ws2.write_string_with_format(r, 1, &st.code, fmt)?;
        ws2.write_string_with_format(r, 2, &st.name, fmt)?;
        ws2.write_string_with_format(r, 3, &st.role_label, fmt)?;
        ws2.write_string_with_format(r, 4, &st.phone, fmt)?;
        ws2.write_string_with_format(r, 5, &st.primary_parent_phone, fmt)?;
        ws2.write_number_with_format(r, 6, st.period_absent as f64, fmt)?;
        ws2.write_number_with_format(r, 7, st.period_excused as f64, fmt)?;
        ws2.write_number_with_format(r, 8, st.period_late as f64, fmt)?;
        ws2.write_number_with_format(r, 9, st.absent_semester as f64, fmt)?;
        ws2.write_number_with_format(r, 10, st.attendance_rate, fmt)?;
        ws2.write_number_with_format(r, 11, st.max_subject_absence_rate, fmt)?;
        ws2.write_string_with_format(r, 12, missed, fmt)?;
        ws2.write_number_with_format(r, 13, st.avg_score, fmt)?;
        ws2.write_string_with_format(r, 14, &st.tuition_label, fmt)?;
        ws2.write_string_with_format(r, 15, &st.tuition_reason, fmt)?;
        ws2.write_string_with_format(r, 16, &st.alert_label, fmt)?;
    }
    let widths2 = [6, 13, 24, 13, 14, 15, 13, 10, 10, 14, 14, 18, 36, 10, 16, 24, 22];
    for (ci, w) in widths2.iter().enumerate() {
        ws2.set_column_width(ci as u16, *w as f64)?;
    }

    // Sheet 3: NHAT_KY_NGHI_HOC
    let ws3 = wb.add_worksheet();
    ws3.set_name("NHAT_KY_NGHI_HOC")?;
    ws3.write_string_with_format(
        0,
        0,
        &format!(
            "NHẬT KÝ CHI TIẾT ĐIỂM DANH VẮNG / CÓ PHÉP / MUỘN ({} – {})",
            data.period.date_from_vn, data.period.date_to_vn
        ),
        &f_title,
    )?;
    let h3 = ["STT", "Ngày học", "Mã SV", "Họ và tên", "Môn học", "Tiết học", "Giảng viên", "Trạng thái"];
    for (ci, h) in h3.iter().enumerate() {
        ws3.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, ln) in data.attendance_lines.iter().enumerate() {
        let r = (3 + idx) as u32;
        ws3.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws3.write_string_with_format(r, 1, &ln.date_vn, &f_reg)?;
        ws3.write_string_with_format(r, 2, &ln.student_code, &f_reg)?;
        ws3.write_string_with_format(r, 3, &ln.student_name, &f_reg)?;
        ws3.write_string_with_format(r, 4, &ln.subject_name, &f_reg)?;
        ws3.write_string_with_format(r, 5, &ln.period_text, &f_reg)?;
        ws3.write_string_with_format(r, 6, &ln.lecturer, &f_reg)?;
        ws3.write_string_with_format(r, 7, &ln.status_label, &f_reg)?;
    }
    for (ci, w) in [6, 14, 13, 24, 30, 18, 24, 14].iter().enumerate() {
        ws3.set_column_width(ci as u16, *w as f64)?;
    }

    // Sheet 4: TINH_HINH_HOC_PHI
    let ws4 = wb.add_worksheet();
    ws4.set_name("TINH_HINH_HOC_PHI")?;
    ws4.write_string_with_format(
        0,
        0,
        &format!("TÌNH HÌNH ĐÓNG HỌC PHÍ THÁNG {} - {}", data.selected_month, cls.name),
        &f_title,
    )?;
    let h4 = ["STT", "Mã SV", "Họ và tên", "SĐT Phụ huynh", "Tình trạng học phí", "Lý do / Ghi chú", "Đã liên hệ PH"];
    for (ci, h) in h4.iter().enumerate() {
        ws4.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in data.students.iter().enumerate() {
        let r = (3 + idx) as u32;
        ws4.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws4.write_string_with_format(r, 1, &st.code, &f_reg)?;
        ws4.write_string_with_format(r, 2, &st.name, &f_reg)?;
        ws4.write_string_with_format(r, 3, &st.primary_parent_phone, &f_reg)?;
        ws4.write_string_with_format(r, 4, &st.tuition_label, &f_reg)?;
        ws4.write_string_with_format(r, 5, &st.tuition_reason, &f_reg)?;
        ws4.write_string_with_format(r, 6, if st.parent_contacted { "Đã liên hệ" } else { "Chưa" }, &f_reg)?;
    }
    for (ci, w) in [6, 13, 24, 16, 18, 38, 15].iter().enumerate() {
        ws4.set_column_width(ci as u16, *w as f64)?;
    }

    let raw = wb.save_to_buffer()?;
    let safe_cls = cls.name.replace(' ', "_");
    let fname = format!("Bao_Cao_GVCN_{}_{}_{}.xlsx", safe_cls, date_mode, data.period.date_from);
    Ok((fname, raw))
}

/// Xuất Báo cáo Hàng tháng / Sổ tay GVCN chuẩn mẫu Trường (BM 00 - BM 07)
pub fn export_bm00_07_monthly_excel(
    db: &Database,
    class_id: i64,
    month_code: Option<&str>,
) -> Result<(String, Vec<u8>)> {
    let cls = db
        .get_class(class_id)?
        .ok_or_else(|| anyhow!("Không tìm thấy lớp GVCN."))?;
    let target_month = month_code
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| today_vn().format("%Y-%m").to_string());

    let dash = build_dashboard_payload(db, Some(class_id), "month", Some(&target_month), None, None)?;
    let stus = db.list_students_by_class(class_id)?;
    let all_att = db.list_all_attendance_by_class(class_id)?;
    let all_tuitions = db.list_all_tuitions_by_class(class_id)?;
    let contact_logs = db.list_contact_logs(class_id, None)?;
    let conducts = db.list_conduct_records(class_id, None)?;
    let meetings = db.list_meeting_records(class_id)?;
    let info_changes = db.list_info_changes(class_id)?;
    let all_scores = db.list_scores_by_class(class_id)?;

    let mut wb = Workbook::new();
    let (f_title, f_sub, f_hdr, f_reg, f_bold, f_red, f_yel, f_grn) = make_formats();

    // 1. TRANG_CHU (BM 00)
    let ws_tc = wb.add_worksheet();
    ws_tc.set_name("TRANG_CHU")?;
    ws_tc.write_string_with_format(0, 0, "TRƯỜNG CAO ĐẲNG NGHỀ BÁCH KHOA HÀ NỘI (HACTECH)", &f_title)?;
    ws_tc.write_string_with_format(1, 0, "SỔ TAY GIÁO VIÊN CHỦ NHIỆM & BÁO CÁO HÀNG THÁNG (BM 00 - BM 07)", &f_title)?;
    ws_tc.write_string_with_format(2, 0, &format!("Tháng báo cáo: {} | Xuất ngày: {}", target_month, today_vn().format("%d/%m/%Y")), &f_sub)?;

    let tc_info = [
        ("Khóa học", cls.course_name.as_str()),
        ("Lớp chủ nhiệm", cls.name.as_str()),
        ("Niên khóa / Năm học", cls.academic_year.as_str()),
        ("Giáo viên chủ nhiệm", cls.teacher_name.as_str()),
        ("SĐT GVCN", cls.teacher_phone.as_str()),
        ("GV đồng chủ nhiệm", cls.co_teacher_name.as_str()),
    ];
    for (idx, (k, v)) in tc_info.iter().enumerate() {
        let r = (4 + idx) as u32;
        ws_tc.write_string_with_format(r, 0, *k, &f_bold)?;
        ws_tc.write_string_with_format(r, 1, *v, &f_reg)?;
    }

    let kpi = &dash.kpi;
    ws_tc.write_string_with_format(11, 0, "THỐNG KÊ TỔNG QUAN THÁNG BÁO CÁO", &f_hdr)?;
    ws_tc.write_string_with_format(11, 1, "SỐ LIỆU", &f_hdr)?;
    let tc_kpis = [
        ("Tổng sĩ số sinh viên".to_string(), kpi.student_count.to_string()),
        ("Đi học đầy đủ 100%".to_string(), kpi.perfect_count.to_string()),
        ("Báo động đỏ (Cấm thi ≥20% / ≥10b / Rút HP)".to_string(), kpi.critical_count.to_string()),
        ("Cảnh báo (≥3 buổi / Chưa nộp HP)".to_string(), kpi.warning_count.to_string()),
        (format!("Tổng lượt vắng không phép tháng {}", target_month), kpi.period_absent_turns.to_string()),
        (format!("Tỷ lệ hoàn thành học phí tháng {}", target_month), format!("{}/{} ({:.1}%)", kpi.tuition_paid_count, kpi.student_count, kpi.tuition_paid_rate)),
        ("Số lượt liên hệ PH / Phản ánh".to_string(), contact_logs.len().to_string()),
        ("Số biên bản họp lớp / SHL".to_string(), meetings.len().to_string()),
    ];
    for (idx, (k, v)) in tc_kpis.iter().enumerate() {
        let r = (12 + idx) as u32;
        ws_tc.write_string_with_format(r, 0, k, &f_reg)?;
        ws_tc.write_string_with_format(r, 1, v, &f_bold)?;
    }
    ws_tc.set_column_width(0, 44)?;
    ws_tc.set_column_width(1, 34)?;

    // 2. DS_SV (BM 01)
    let ws_sv = wb.add_worksheet();
    ws_sv.set_name("DS_SV")?;
    ws_sv.write_string_with_format(0, 0, &format!("DANH SÁCH SINH VIÊN LỚP {} (BM 01)", cls.name), &f_title)?;
    let h_sv = [
        "STT", "Mã SV", "Họ và tên", "Ngày sinh", "Giới tính", "Lớp",
        "SĐT SV", "Email trường", "Họ tên Bố", "SĐT Bố", "Họ tên Mẹ", "SĐT Mẹ",
        "Địa chỉ", "Chức vụ / Ghi chú",
    ];
    for (ci, h) in h_sv.iter().enumerate() {
        ws_sv.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in stus.iter().enumerate() {
        let r = (3 + idx) as u32;
        let email = if !st.student_email.is_empty() { &st.student_email } else { &st.email };
        let note_col = if st.class_role != "student" {
            role_label(&st.class_role).to_string()
        } else if !st.family_note.is_empty() {
            st.family_note.clone()
        } else {
            st.note.clone()
        };
        ws_sv.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_sv.write_string_with_format(r, 1, &st.code, &f_reg)?;
        ws_sv.write_string_with_format(r, 2, &st.name, &f_reg)?;
        ws_sv.write_string_with_format(r, 3, &st.birthday, &f_reg)?;
        ws_sv.write_string_with_format(r, 4, if st.gender == "female" { "Nữ" } else { "Nam" }, &f_reg)?;
        ws_sv.write_string_with_format(r, 5, &cls.name, &f_reg)?;
        ws_sv.write_string_with_format(r, 6, &st.phone, &f_reg)?;
        ws_sv.write_string_with_format(r, 7, email, &f_reg)?;
        ws_sv.write_string_with_format(r, 8, &st.father_name, &f_reg)?;
        ws_sv.write_string_with_format(r, 9, &st.father_phone, &f_reg)?;
        ws_sv.write_string_with_format(r, 10, &st.mother_name, &f_reg)?;
        ws_sv.write_string_with_format(r, 11, &st.mother_phone, &f_reg)?;
        ws_sv.write_string_with_format(r, 12, &st.address, &f_reg)?;
        ws_sv.write_string_with_format(r, 13, &note_col, &f_reg)?;
    }
    for (ci, w) in [6, 13, 24, 13, 10, 14, 14, 24, 22, 14, 22, 14, 28, 24].iter().enumerate() {
        ws_sv.set_column_width(ci as u16, *w as f64)?;
    }

    // 3. DS_CBL (BM 02)
    let ws_cbl = wb.add_worksheet();
    ws_cbl.set_name("DS_CBL")?;
    ws_cbl.write_string_with_format(0, 0, &format!("DANH SÁCH BAN CÁN SỰ LỚP {} (BM 02)", cls.name), &f_title)?;
    let h_cbl = ["STT", "Năm học", "Họ và tên", "Mã SV", "Chức vụ", "Số điện thoại", "Ghi chú"];
    for (ci, h) in h_cbl.iter().enumerate() {
        ws_cbl.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    let mut cbl_idx = 0u32;
    for st in stus.iter().filter(|s| s.class_role != "student") {
        let r = 3 + cbl_idx;
        ws_cbl.write_number_with_format(r, 0, (cbl_idx + 1) as f64, &f_reg)?;
        ws_cbl.write_string_with_format(r, 1, &cls.academic_year, &f_reg)?;
        ws_cbl.write_string_with_format(r, 2, &st.name, &f_reg)?;
        ws_cbl.write_string_with_format(r, 3, &st.code, &f_reg)?;
        ws_cbl.write_string_with_format(r, 4, role_label(&st.class_role), &f_reg)?;
        ws_cbl.write_string_with_format(r, 5, &st.phone, &f_reg)?;
        ws_cbl.write_string_with_format(r, 6, &st.note, &f_reg)?;
        cbl_idx += 1;
    }
    for (ci, w) in [6, 14, 24, 14, 18, 16, 26].iter().enumerate() {
        ws_cbl.set_column_width(ci as u16, *w as f64)?;
    }

    // 4. BC_NGHI_HOC_HOC_PHI (BM 03 - Báo cáo hàng tháng)
    let ws_bc = wb.add_worksheet();
    ws_bc.set_name("BC_NGHI_HOC_HOC_PHI")?;
    ws_bc.write_string_with_format(
        0,
        0,
        &format!("BÁO CÁO TÌNH HÌNH NGHỈ HỌC & HỌC PHÍ THÁNG {} - LỚP {}", target_month, cls.name),
        &f_title,
    )?;

    let mut abs_by_stu_month: HashMap<i64, HashMap<String, i32>> = HashMap::new();
    for ln in &all_att {
        if ln.status == "absent" && ln.month_code == target_month {
            *abs_by_stu_month
                .entry(ln.student_id)
                .or_default()
                .entry(ln.subject_name.clone())
                .or_insert(0) += 1;
        }
    }
    let tuition_map: HashMap<(String, i64), _> = all_tuitions
        .iter()
        .map(|t| ((t.month_code.clone(), t.student_id), t))
        .collect();

    let h_bc = [
        "STT", "Tháng", "Họ và tên", "Mã SV", "Số buổi nghỉ tháng",
        "Chi tiết môn nghỉ trong tháng", "Tổng vắng cả kỳ", "Học phí tháng",
        "Lý do chưa nộp HP", "Liên hệ phụ huynh", "SĐT Phụ huynh",
        "Mức độ cảnh báo", "Ghi chú trao đổi PH",
    ];
    for (ci, h) in h_bc.iter().enumerate() {
        ws_bc.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in stus.iter().enumerate() {
        let r = (3 + idx) as u32;
        let sub_map = abs_by_stu_month.get(&st.id);
        let abs_cnt: i32 = sub_map.map(|m| m.values().sum()).unwrap_or(0);
        let subj_str = if let Some(m) = sub_map {
            let mut v: Vec<_> = m.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1));
            format!(
                "Vắng {}b: {}",
                abs_cnt,
                v.into_iter()
                    .map(|(k, c)| format!("{} ({})", k, c))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        } else {
            "Đi học đầy đủ".to_string()
        };

        let t_rec = tuition_map.get(&(target_month.clone(), st.id));
        let t_status = t_rec
            .map(|t| t.status.as_str())
            .unwrap_or(st.current_tuition_status.as_str());
        let t_reason = t_rec
            .map(|t| if !t.reason.is_empty() { t.reason.as_str() } else { t.note.as_str() })
            .unwrap_or(st.tuition_note.as_str());

        let is_warn = abs_cnt >= 3 || t_status == "unpaid" || t_status == "withdrawing" || st.has_ban_risk;
        let fmt = if st.has_ban_risk || st.absent_count >= 10 || t_status == "withdrawing" {
            &f_red
        } else if is_warn {
            &f_yel
        } else if abs_cnt == 0 {
            &f_grn
        } else {
            &f_reg
        };

        let p_phone = if !st.father_phone.is_empty() { &st.father_phone } else { &st.mother_phone };
        let lh_txt = if st.parent_contacted || abs_cnt >= 3 {
            "Đã liên hệ PH"
        } else if abs_cnt > 0 {
            "Nhắc trực tiếp"
        } else {
            "—"
        };
        let warn_txt = if st.has_ban_risk {
            "🔴 Báo động đỏ (Cấm thi)"
        } else if is_warn {
            "⚠ Cần chú ý"
        } else {
            "Bình thường"
        };

        ws_bc.write_number_with_format(r, 0, (idx + 1) as f64, fmt)?;
        ws_bc.write_string_with_format(r, 1, &target_month, fmt)?;
        ws_bc.write_string_with_format(r, 2, &st.name, fmt)?;
        ws_bc.write_string_with_format(r, 3, &st.code, fmt)?;
        ws_bc.write_number_with_format(r, 4, abs_cnt as f64, fmt)?;
        ws_bc.write_string_with_format(r, 5, &subj_str, fmt)?;
        ws_bc.write_number_with_format(r, 6, st.absent_count as f64, fmt)?;
        ws_bc.write_string_with_format(r, 7, tuition_label(t_status), fmt)?;
        ws_bc.write_string_with_format(r, 8, t_reason, fmt)?;
        ws_bc.write_string_with_format(r, 9, lh_txt, fmt)?;
        ws_bc.write_string_with_format(r, 10, p_phone, fmt)?;
        ws_bc.write_string_with_format(r, 11, warn_txt, fmt)?;
        ws_bc.write_string_with_format(r, 12, &st.last_contact_note, fmt)?;
    }
    for (ci, w) in [6, 11, 24, 13, 14, 34, 14, 15, 24, 16, 15, 22, 28].iter().enumerate() {
        ws_bc.set_column_width(ci as u16, *w as f64)?;
    }

    // 5. BC_VP_KT (BM 04)
    let ws_vp = wb.add_worksheet();
    ws_vp.set_name("BC_VP_KT")?;
    ws_vp.write_string_with_format(0, 0, &format!("VI PHẠM & KHEN THƯỞNG LỚP {} (BM 04)", cls.name), &f_title)?;
    let h_vp = ["STT", "Ngày", "Họ và tên", "Mã SV", "Loại", "Nội dung / Lý do", "Hình thức xử lý", "Liên hệ PH", "Ghi chú"];
    for (ci, h) in h_vp.iter().enumerate() {
        ws_vp.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, rec) in conducts.iter().enumerate() {
        let r = (3 + idx) as u32;
        ws_vp.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_vp.write_string_with_format(r, 1, &rec.date_vn, &f_reg)?;
        ws_vp.write_string_with_format(r, 2, &rec.student_name, &f_reg)?;
        ws_vp.write_string_with_format(r, 3, &rec.student_code, &f_reg)?;
        ws_vp.write_string_with_format(r, 4, if rec.record_type == "reward" { "Khen thưởng" } else { "Vi phạm" }, &f_reg)?;
        ws_vp.write_string_with_format(r, 5, &rec.reason, &f_reg)?;
        ws_vp.write_string_with_format(r, 6, &rec.action_taken, &f_reg)?;
        ws_vp.write_string_with_format(
            r,
            7,
            match rec.parent_contacted.as_str() {
                "yes" => "Đã liên hệ",
                "no" => "Chưa liên hệ",
                _ => "Không cần",
            },
            &f_reg,
        )?;
        ws_vp.write_string_with_format(r, 8, &rec.note, &f_reg)?;
    }
    for (ci, w) in [6, 13, 24, 13, 14, 34, 24, 14, 24].iter().enumerate() {
        ws_vp.set_column_width(ci as u16, *w as f64)?;
    }

    // 6. PHAN_ANH (BM 07)
    let ws_pa = wb.add_worksheet();
    ws_pa.set_name("PHAN_ANH")?;
    ws_pa.write_string_with_format(0, 0, &format!("NHẬT KÝ LIÊN HỆ PHỤ HUYNH & PHẢN ÁNH LỚP {} (BM 07)", cls.name), &f_title)?;
    let h_pa = ["STT", "Ngày", "Nguồn", "Người trao đổi", "Sinh viên", "Nội dung trao đổi / Phản ánh", "Trạng thái", "Kết quả / Ghi chú"];
    for (ci, h) in h_pa.iter().enumerate() {
        ws_pa.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, log) in contact_logs.iter().enumerate() {
        let r = (3 + idx) as u32;
        let src_lbl = match log.source.as_str() {
            "parent" => "Phụ huynh",
            "student" => "Sinh viên",
            "teacher" => "Giáo viên",
            _ => "GVCN",
        };
        ws_pa.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_pa.write_string_with_format(r, 1, &log.date_vn, &f_reg)?;
        ws_pa.write_string_with_format(r, 2, src_lbl, &f_reg)?;
        ws_pa.write_string_with_format(r, 3, &log.reporter_name, &f_reg)?;
        ws_pa.write_string_with_format(r, 4, &log.student_name, &f_reg)?;
        ws_pa.write_string_with_format(r, 5, &log.content, &f_reg)?;
        ws_pa.write_string_with_format(r, 6, if log.state == "resolved" { "Đã xử lý" } else { "Đang theo dõi" }, &f_reg)?;
        ws_pa.write_string_with_format(r, 7, &log.note, &f_reg)?;
    }
    for (ci, w) in [6, 13, 14, 20, 22, 42, 16, 26].iter().enumerate() {
        ws_pa.set_column_width(ci as u16, *w as f64)?;
    }

    // 7. BB_HOP_LOP
    let ws_bb = wb.add_worksheet();
    ws_bb.set_name("BB_HOP_LOP")?;
    ws_bb.write_string_with_format(0, 0, &format!("BIÊN BẢN HỌP LỚP / SINH HOẠT LỚP {}", cls.name), &f_title)?;
    let h_bb = ["STT", "Ngày họp", "Địa điểm", "Thành phần", "Nội dung chính", "Ý kiến sinh viên", "Thời gian", "Chủ tọa", "Ghi chú"];
    for (ci, h) in h_bb.iter().enumerate() {
        ws_bb.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, mt) in meetings.iter().enumerate() {
        let r = (3 + idx) as u32;
        ws_bb.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_bb.write_string_with_format(r, 1, &mt.date_vn, &f_reg)?;
        ws_bb.write_string_with_format(r, 2, &mt.location, &f_reg)?;
        ws_bb.write_string_with_format(r, 3, &mt.participants, &f_reg)?;
        ws_bb.write_string_with_format(r, 4, &mt.content, &f_reg)?;
        ws_bb.write_string_with_format(r, 5, &mt.student_opinions, &f_reg)?;
        ws_bb.write_string_with_format(r, 6, &mt.duration, &f_reg)?;
        ws_bb.write_string_with_format(r, 7, &mt.chair_name, &f_reg)?;
        ws_bb.write_string_with_format(r, 8, &mt.note, &f_reg)?;
    }
    for (ci, w) in [6, 13, 16, 22, 38, 28, 16, 18, 22].iter().enumerate() {
        ws_bb.set_column_width(ci as u16, *w as f64)?;
    }

    // 8. TT_THAY_DOI
    let ws_tt = wb.add_worksheet();
    ws_tt.set_name("TT_THAY_DOI")?;
    ws_tt.write_string_with_format(0, 0, &format!("THAY ĐỔI THÔNG TIN SINH VIÊN LỚP {}", cls.name), &f_title)?;
    let h_tt = ["STT", "Ngày", "Họ và tên", "Mã SV", "Thông tin cũ", "Thông tin mới", "Ghi chú"];
    for (ci, h) in h_tt.iter().enumerate() {
        ws_tt.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, chg) in info_changes.iter().enumerate() {
        let r = (3 + idx) as u32;
        ws_tt.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_tt.write_string_with_format(r, 1, &chg.date_vn, &f_reg)?;
        ws_tt.write_string_with_format(r, 2, &chg.student_name, &f_reg)?;
        ws_tt.write_string_with_format(r, 3, &chg.student_code, &f_reg)?;
        ws_tt.write_string_with_format(r, 4, &chg.old_info, &f_reg)?;
        ws_tt.write_string_with_format(r, 5, &chg.new_info, &f_reg)?;
        ws_tt.write_string_with_format(r, 6, &chg.note, &f_reg)?;
    }
    for (ci, w) in [6, 13, 24, 13, 28, 28, 24].iter().enumerate() {
        ws_tt.set_column_width(ci as u16, *w as f64)?;
    }

    // 9. TONG_HOP_DIEM
    let ws_sc = wb.add_worksheet();
    ws_sc.set_name("TONG_HOP_DIEM")?;
    ws_sc.write_string_with_format(0, 0, &format!("TỔNG HỢP ĐIỂM GIỮA KỲ & CUỐI KỲ LỚP {}", cls.name), &f_title)?;
    let stu_map: HashMap<i64, (&str, &str)> = stus
        .iter()
        .map(|s| (s.id, (s.code.as_str(), s.name.as_str())))
        .collect();
    let h_sc = ["STT", "Mã SV", "Họ và tên", "Mã môn", "Tên môn học", "GK LT", "GK TH", "CK LT", "CK TH", "Tổng kết", "Thi lại"];
    for (ci, h) in h_sc.iter().enumerate() {
        ws_sc.write_string_with_format(2, ci as u16, *h, &f_hdr)?;
    }
    for (idx, sc) in all_scores.iter().enumerate() {
        let r = (3 + idx) as u32;
        let (scode, sname) = stu_map.get(&sc.student_id).copied().unwrap_or(("", ""));
        ws_sc.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_sc.write_string_with_format(r, 1, scode, &f_reg)?;
        ws_sc.write_string_with_format(r, 2, sname, &f_reg)?;
        ws_sc.write_string_with_format(r, 3, &sc.subject_code, &f_reg)?;
        ws_sc.write_string_with_format(r, 4, &sc.subject_name, &f_reg)?;
        if let Some(v) = sc.midterm_theory_score { ws_sc.write_number_with_format(r, 5, v, &f_reg)?; } else { ws_sc.write_string_with_format(r, 5, "-", &f_reg)?; }
        if let Some(v) = sc.midterm_practice_score { ws_sc.write_number_with_format(r, 6, v, &f_reg)?; } else { ws_sc.write_string_with_format(r, 6, "-", &f_reg)?; }
        if let Some(v) = sc.theoretical_score { ws_sc.write_number_with_format(r, 7, v, &f_reg)?; } else { ws_sc.write_string_with_format(r, 7, "-", &f_reg)?; }
        if let Some(v) = sc.practical_score { ws_sc.write_number_with_format(r, 8, v, &f_reg)?; } else { ws_sc.write_string_with_format(r, 8, "-", &f_reg)?; }
        if let Some(v) = sc.subject_score { ws_sc.write_number_with_format(r, 9, v, &f_reg)?; } else { ws_sc.write_string_with_format(r, 9, "-", &f_reg)?; }
        ws_sc.write_number_with_format(r, 10, sc.num_retesting as f64, &f_reg)?;
    }
    for (ci, w) in [6, 13, 24, 12, 30, 9, 9, 9, 9, 11, 9].iter().enumerate() {
        ws_sc.set_column_width(ci as u16, *w as f64)?;
    }

    let raw = wb.save_to_buffer()?;
    let safe_cls = cls.name.replace(' ', "_");
    let fname = format!("So_Tay_GVCN_BM00_07_{}_{}.xlsx", safe_cls, target_month);
    Ok((fname, raw))
}
