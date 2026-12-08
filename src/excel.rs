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

/// Xuất Báo cáo Tháng GVCN chuẩn đúng 11 sheet theo form mẫu SharePoint Trường HACTECH (BM 00 - BM 07)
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

    let hk_label = "I";
    let mut wb = Workbook::new();
    let (f_title, f_sub, f_hdr, f_reg, f_bold, f_red, f_yel, f_grn) = make_formats();

    let f_org = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_bold();
    let f_bm = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_bold()
        .set_font_color(Color::RGB(0x800020))
        .set_align(FormatAlign::Right);
    let f_sec = Format::new()
        .set_font_name("Times New Roman")
        .set_font_size(11)
        .set_bold()
        .set_background_color(Color::RGB(0xE2, 0xE8, 0xF0))
        .set_border(FormatBorder::Thin);

    let write_school_header = |ws: &mut rust_xlsxwriter::Worksheet, bm_code: &str, title: &str, right_col: u16| -> Result<()> {
        ws.write_string_with_format(0, 0, "TRƯỜNG CĐN BÁCH KHOA HÀ NỘI", &f_org)?;
        ws.write_string_with_format(0, right_col, bm_code, &f_bm)?;
        ws.write_string_with_format(1, 0, "PHÒNG ĐÀO TẠO & QUẢN LÝ SINH VIÊN", &f_sub)?;
        ws.write_string_with_format(3, 0, "BÁO CÁO CÔNG TÁC GIÁO VIÊN CHỦ NHIỆM", &f_title)?;
        ws.write_string_with_format(4, 0, title, &f_title)?;
        Ok(())
    };

    // 1. TRANG_CHU
    let ws_tc = wb.add_worksheet();
    ws_tc.set_name("TRANG_CHU")?;
    ws_tc.write_string_with_format(0, 0, "BÁO CÁO CÔNG TÁC GIÁO VIÊN CHỦ NHIỆM", &f_title)?;
    ws_tc.write_string_with_format(
        2,
        0,
        "TRƯỜNG CAO ĐẲNG NGHỀ BÁCH KHOA HÀ NỘI  ·  PHÒNG ĐÀO TẠO & QUẢN LÝ SINH VIÊN",
        &f_sub,
    )?;
    ws_tc.write_string_with_format(4, 0, "THÔNG TIN CHUNG", &f_hdr)?;
    ws_tc.write_string_with_format(5, 0, "Khóa", &f_bold)?;
    ws_tc.write_string_with_format(5, 1, &cls.course_name, &f_reg)?;
    ws_tc.write_string_with_format(5, 4, "Lớp", &f_bold)?;
    ws_tc.write_string_with_format(5, 5, &cls.short_name, &f_reg)?;
    ws_tc.write_string_with_format(6, 0, "GVCN 1", &f_bold)?;
    ws_tc.write_string_with_format(6, 1, &cls.teacher_name, &f_reg)?;
    ws_tc.write_string_with_format(6, 4, "SĐT GVCN 1", &f_bold)?;
    ws_tc.write_string_with_format(6, 5, &cls.teacher_phone, &f_reg)?;
    ws_tc.write_string_with_format(7, 0, "GVCN 2", &f_bold)?;
    ws_tc.write_string_with_format(7, 1, &cls.co_teacher_name, &f_reg)?;
    ws_tc.write_string_with_format(7, 4, "SĐT GVCN 2", &f_bold)?;
    ws_tc.write_string_with_format(7, 5, &cls.co_teacher_phone, &f_reg)?;
    ws_tc.write_string_with_format(8, 0, "Học kỳ hiện tại", &f_bold)?;
    ws_tc.write_string_with_format(8, 1, hk_label, &f_reg)?;
    ws_tc.write_string_with_format(8, 4, "Năm học", &f_bold)?;
    ws_tc.write_string_with_format(8, 5, &cls.academic_year, &f_reg)?;

    let kpi = &dash.kpi;
    ws_tc.write_string_with_format(10, 0, &format!("SỐ LIỆU TỔNG QUAN (Tháng báo cáo: {} — Xuất ngày {})", target_month, today_vn().format("%d/%m/%Y")), &f_hdr)?;
    let tc_cards: [(&str, String); 8] = [
        ("Tổng số sinh viên", format!("{} SV", kpi.student_count)),
        ("Đi học đầy đủ 100%", format!("{} SV", kpi.perfect_count)),
        ("Lượt SV nghỉ học (tháng lọc)", format!("{} lượt ({} SV)", kpi.period_absent_turns, kpi.period_absent_students)),
        ("SV Báo động đỏ (Cấm thi ≥20%)", format!("{} SV", kpi.critical_count)),
        ("Tỷ lệ học phí đã nộp", format!("{}/{} ({:.1}%)", kpi.tuition_paid_count, kpi.student_count, kpi.tuition_paid_rate)),
        ("Phản ánh / Liên hệ PH", format!("{} lượt ({} chưa XL)", contact_logs.len(), kpi.open_feedback_count)),
        ("Số buổi họp lớp ghi nhận", format!("{} buổi", meetings.len())),
        ("SV thay đổi thông tin", format!("{} trường hợp", info_changes.len())),
    ];
    for (i, (lbl, val)) in tc_cards.iter().enumerate() {
        let row = if i < 4 { 11 } else { 14 };
        let col = ((i % 4) * 2) as u16;
        ws_tc.write_string_with_format(row, col, *lbl, &f_sec)?;
        ws_tc.write_string_with_format(row + 1, col, val, &f_bold)?;
    }
    for (ci, w) in [22, 22, 22, 14, 22, 22, 22, 16].iter().enumerate() {
        ws_tc.set_column_width(ci as u16, *w as f64)?;
    }

    // 2. DS_SV (14 cột chuẩn form SharePoint)
    let ws_sv = wb.add_worksheet();
    ws_sv.set_name("DS_SV")?;
    ws_sv.write_string_with_format(0, 0, &format!("DANH SÁCH SINH VIÊN LỚP {} (DỮ LIỆU GỐC)", cls.name), &f_title)?;
    ws_sv.write_string_with_format(1, 0, "Dữ liệu đồng bộ trực tiếp từ hệ thống Quản lý Giảng dạy (QLGG HACTECH).", &f_sub)?;
    let h_sv = [
        "STT", "Mã SV", "Họ và tên", "Ngày sinh", "Giới tính", "Lớp",
        "SĐT sinh viên", "Email sinh viên", "Họ tên bố", "SĐT bố",
        "Họ tên mẹ", "SĐT mẹ", "Địa chỉ", "Ghi chú",
    ];
    for (ci, h) in h_sv.iter().enumerate() {
        ws_sv.write_string_with_format(3, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in stus.iter().enumerate() {
        let r = (4 + idx) as u32;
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
    for (ci, w) in [6, 13, 24, 13, 10, 14, 14, 24, 22, 14, 22, 14, 30, 24].iter().enumerate() {
        ws_sv.set_column_width(ci as u16, *w as f64)?;
    }

    // 3. DANH_MUC_CV (BM 00)
    let ws_cv = wb.add_worksheet();
    ws_cv.set_name("DANH_MUC_CV")?;
    write_school_header(ws_cv, "BM 00", "DANH MỤC CÔNG VIỆC VÀ ĐÁNH GIÁ NHIỆM VỤ GVCN", 8)?;
    let h_cv = [
        "STT", "Nhóm nhiệm vụ & Nội dung chi tiết", "Thời gian thực hiện thực tế",
        "Thời gian thực hiện theo quy chế", "Đơn vị phối hợp", "Biểu mẫu & Hạn nộp",
        "Điểm tối đa", "Điểm đánh giá (P.ĐT&QLSV)", "Ghi chú",
    ];
    for (ci, h) in h_cv.iter().enumerate() {
        ws_cv.write_string_with_format(5, ci as u16, *h, &f_hdr)?;
    }
    let cv_rows: &[(&str, &str, &str, &str, &str, f64, bool)] = &[
        ("I", "NHIỆM VỤ ĐẦU HỌC KỲ", "", "", "", 33.0, true),
        ("1", "Bầu hoặc kiện toàn Ban cán sự lớp", "2 tuần đầu học kỳ", "Phòng ĐT&QLSV", "BM 01 (DS_CBL)", 5.0, false),
        ("2", "Thông báo thời khóa biểu, lịch thi, lịch học", "Đầu học kỳ/phát sinh", "Phòng ĐT&QLSV", "", 3.0, false),
        ("3", "Cập nhật thông tin cá nhân SV (địa chỉ, SĐT PH...)", "3 tuần đầu/phát sinh", "Phòng ĐT&QLSV", "BM 02 (DS_SV)", 5.0, false),
        ("4", "Đăng ký lịch sinh hoạt lớp (tối thiểu 2 buổi/HK)", "2 tuần đầu học kỳ", "Phòng ĐT&QLSV", "BM 03 (DK_SHL)", 5.0, false),
        ("5", "Cập nhật danh sách giảng viên giảng dạy lớp", "2 tuần đầu học kỳ", "Khoa, P.ĐT&QLSV", "BM 04 (DS_GV)", 5.0, false),
        ("6", "Phổ biến quy chế, chương trình đào tạo", "Tháng đầu tiên", "Phòng ĐT&QLSV", "BM 05 (BB_HOP_LOP)", 5.0, false),
        ("7", "Hướng dẫn làm hồ sơ chế độ chính sách", "3 tuần đầu/phát sinh", "Phòng ĐT&QLSV", "BM 05 (BB_HOP_LOP)", 5.0, false),
        ("II", "NHIỆM VỤ THƯỜNG XUYÊN", "", "", "", 55.0, true),
        ("8", "Theo dõi chuyên cần, nghỉ học và tình hình học phí hàng tháng", "Hàng tháng", "Khoa, P.ĐT&QLSV", "BM 06-07 (BC_NGHI_HOC_HOC_PHI)", 20.0, false),
        ("9", "Báo cáo vi phạm kỷ luật & đề xuất khen thưởng", "Hàng tháng/phát sinh", "Khoa, P.ĐT&QLSV", "BM 07-2/3 (BC_VP_KT)", 15.0, false),
        ("10", "Tổng hợp ý kiến phản ánh của PH, SV, GV bộ môn", "Hàng tháng/phát sinh", "Khoa, P.ĐT&QLSV", "BM 07-4/5/6 (PHAN_ANH)", 10.0, false),
        ("11", "Tổ chức sinh hoạt lớp định kỳ và ghi biên bản họp lớp", "Định kỳ hàng tháng", "Tập thể lớp", "BM 05 (BB_HOP_LOP)", 10.0, false),
        ("III", "NHIỆM VỤ CUỐI HỌC KỲ", "", "", "", 12.0, true),
        ("12", "Tổng kết học kỳ, đánh giá điểm rèn luyện và hoàn thiện sổ tay GVCN", "Cuối học kỳ", "Khoa, P.ĐT&QLSV", "Nộp tổng hợp cuối kỳ", 12.0, false),
    ];
    for (idx, (stt, nd, qc, dv, bm, pt, is_sec)) in cv_rows.iter().enumerate() {
        let r = (6 + idx) as u32;
        let fmt = if *is_sec { &f_sec } else { &f_reg };
        ws_cv.write_string_with_format(r, 0, *stt, fmt)?;
        ws_cv.write_string_with_format(r, 1, *nd, fmt)?;
        ws_cv.write_string_with_format(r, 2, if *is_sec { "" } else { "Đã cập nhật" }, fmt)?;
        ws_cv.write_string_with_format(r, 3, *qc, fmt)?;
        ws_cv.write_string_with_format(r, 4, *dv, fmt)?;
        ws_cv.write_string_with_format(r, 5, *bm, fmt)?;
        ws_cv.write_number_with_format(r, 6, *pt, fmt)?;
        ws_cv.write_string_with_format(r, 7, "", fmt)?;
        ws_cv.write_string_with_format(r, 8, "", fmt)?;
    }
    for (ci, w) in [6, 44, 18, 22, 18, 26, 12, 16, 20].iter().enumerate() {
        ws_cv.set_column_width(ci as u16, *w as f64)?;
    }

    // 4. DS_CBL (BM 01)
    let ws_cbl = wb.add_worksheet();
    ws_cbl.set_name("DS_CBL")?;
    write_school_header(ws_cbl, "BM 01", "DANH SÁCH BAN CÁN SỰ LỚP", 6)?;
    let h_cbl = ["TT", "Học kỳ", "Họ và tên", "Mã SV", "Chức vụ", "SĐT", "Ghi chú"];
    for (ci, h) in h_cbl.iter().enumerate() {
        ws_cbl.write_string_with_format(8, ci as u16, *h, &f_hdr)?;
    }
    for (idx, st) in stus.iter().filter(|s| s.class_role != "student").enumerate() {
        let r = (9 + idx) as u32;
        ws_cbl.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_cbl.write_string_with_format(r, 1, hk_label, &f_reg)?;
        ws_cbl.write_string_with_format(r, 2, &st.name, &f_reg)?;
        ws_cbl.write_string_with_format(r, 3, &st.code, &f_reg)?;
        ws_cbl.write_string_with_format(r, 4, role_label(&st.class_role), &f_reg)?;
        ws_cbl.write_string_with_format(r, 5, &st.phone, &f_reg)?;
        ws_cbl.write_string_with_format(r, 6, &st.note, &f_reg)?;
    }
    for (ci, w) in [6, 10, 24, 14, 18, 16, 26].iter().enumerate() {
        ws_cbl.set_column_width(ci as u16, *w as f64)?;
    }

    // 5. DS_GV (BM 04 — Tự động trích xuất từ dữ liệu giảng dạy của lớp)
    let ws_gv = wb.add_worksheet();
    ws_gv.set_name("DS_GV")?;
    write_school_header(ws_gv, "BM 04", "DANH SÁCH GIẢNG VIÊN GIẢNG DẠY LỚP", 5)?;
    let h_gv = ["TT", "Học kỳ", "Họ và tên GV", "SĐT", "Môn giảng dạy", "Hình thức / Ghi chú"];
    for (ci, h) in h_gv.iter().enumerate() {
        ws_gv.write_string_with_format(8, ci as u16, *h, &f_hdr)?;
    }
    let mut gv_subjects: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for ln in &all_att {
        if !ln.lecturer.trim().is_empty() && !ln.subject_name.trim().is_empty() {
            gv_subjects
                .entry(ln.lecturer.trim().to_string())
                .or_default()
                .insert(ln.subject_name.trim().to_string());
        }
    }
    for (idx, (gv_name, subjs)) in gv_subjects.iter().enumerate() {
        let r = (9 + idx) as u32;
        let subj_joined = subjs.iter().cloned().collect::<Vec<_>>().join(" & ");
        let phone = if gv_name.eq_ignore_ascii_case(&cls.teacher_name) {
            cls.teacher_phone.as_str()
        } else {
            ""
        };
        ws_gv.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_gv.write_string_with_format(r, 1, hk_label, &f_reg)?;
        ws_gv.write_string_with_format(r, 2, gv_name, &f_reg)?;
        ws_gv.write_string_with_format(r, 3, phone, &f_reg)?;
        ws_gv.write_string_with_format(r, 4, &subj_joined, &f_reg)?;
        ws_gv.write_string_with_format(r, 5, "LT + TH", &f_reg)?;
    }
    for (ci, w) in [6, 10, 26, 15, 38, 18].iter().enumerate() {
        ws_gv.set_column_width(ci as u16, *w as f64)?;
    }

    // 6. DK_SHL (BM 03)
    let ws_shl = wb.add_worksheet();
    ws_shl.set_name("DK_SHL")?;
    write_school_header(ws_shl, "BM 03", "ĐĂNG KÝ LỊCH SINH HOẠT LỚP", 4)?;
    let h_shl = ["TT", "Ngày thực hiện / Dự kiến", "Nội dung sinh hoạt lớp", "Hình thức", "Trạng thái"];
    for (ci, h) in h_shl.iter().enumerate() {
        ws_shl.write_string_with_format(8, ci as u16, *h, &f_hdr)?;
    }
    for (idx, mt) in meetings.iter().enumerate() {
        let r = (9 + idx) as u32;
        ws_shl.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_shl.write_string_with_format(r, 1, &mt.date_vn, &f_reg)?;
        ws_shl.write_string_with_format(r, 2, &mt.content, &f_reg)?;
        ws_shl.write_string_with_format(r, 3, "Offline", &f_reg)?;
        ws_shl.write_string_with_format(r, 4, "Đã thực hiện", &f_grn)?;
    }
    for (ci, w) in [6, 18, 46, 14, 16].iter().enumerate() {
        ws_shl.set_column_width(ci as u16, *w as f64)?;
    }

    // 7. BB_HOP_LOP (BM 05)
    let ws_bb = wb.add_worksheet();
    ws_bb.set_name("BB_HOP_LOP")?;
    write_school_header(ws_bb, "BM 05", "NHẬT KÝ BIÊN BẢN HỌP LỚP", 9)?;
    let h_bb = [
        "TT", "Học kỳ", "Ngày họp", "Địa điểm", "Thành phần tham dự",
        "Nội dung họp", "Ý kiến sinh viên", "Giờ kết thúc", "Thư ký", "Chủ tọa",
    ];
    for (ci, h) in h_bb.iter().enumerate() {
        ws_bb.write_string_with_format(8, ci as u16, *h, &f_hdr)?;
    }
    for (idx, mt) in meetings.iter().enumerate() {
        let r = (9 + idx) as u32;
        ws_bb.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_bb.write_string_with_format(r, 1, hk_label, &f_reg)?;
        ws_bb.write_string_with_format(r, 2, &mt.date_vn, &f_reg)?;
        ws_bb.write_string_with_format(r, 3, &mt.location, &f_reg)?;
        ws_bb.write_string_with_format(r, 4, &mt.participants, &f_reg)?;
        ws_bb.write_string_with_format(r, 5, &mt.content, &f_reg)?;
        ws_bb.write_string_with_format(r, 6, &mt.student_opinions, &f_reg)?;
        ws_bb.write_string_with_format(r, 7, &mt.duration, &f_reg)?;
        ws_bb.write_string_with_format(r, 8, &mt.note, &f_reg)?;
        ws_bb.write_string_with_format(r, 9, &mt.chair_name, &f_reg)?;
    }
    for (ci, w) in [6, 9, 13, 16, 22, 38, 28, 14, 16, 18].iter().enumerate() {
        ws_bb.set_column_width(ci as u16, *w as f64)?;
    }

    // 8. TT_THAY_DOI (BM 02)
    let ws_tt = wb.add_worksheet();
    ws_tt.set_name("TT_THAY_DOI")?;
    write_school_header(ws_tt, "BM 02", "DANH SÁCH SINH VIÊN THAY ĐỔI THÔNG TIN", 6)?;
    let h_tt = ["TT", "Học kỳ", "Họ và tên", "Mã SV", "Thông tin cũ (địa chỉ, SĐT...)", "Thông tin mới", "Ghi chú"];
    for (ci, h) in h_tt.iter().enumerate() {
        ws_tt.write_string_with_format(8, ci as u16, *h, &f_hdr)?;
    }
    for (idx, chg) in info_changes.iter().enumerate() {
        let r = (9 + idx) as u32;
        ws_tt.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_tt.write_string_with_format(r, 1, hk_label, &f_reg)?;
        ws_tt.write_string_with_format(r, 2, &chg.student_name, &f_reg)?;
        ws_tt.write_string_with_format(r, 3, &chg.student_code, &f_reg)?;
        ws_tt.write_string_with_format(r, 4, &chg.old_info, &f_reg)?;
        ws_tt.write_string_with_format(r, 5, &chg.new_info, &f_reg)?;
        ws_tt.write_string_with_format(r, 6, &chg.note, &f_reg)?;
    }
    for (ci, w) in [6, 9, 24, 13, 28, 28, 24].iter().enumerate() {
        ws_tt.set_column_width(ci as u16, *w as f64)?;
    }

    // 9. BC_NGHI_HOC_HOC_PHI (BM 06-07 — Đúng 13 cột form mẫu SharePoint)
    let ws_bc = wb.add_worksheet();
    ws_bc.set_name("BC_NGHI_HOC_HOC_PHI")?;
    write_school_header(ws_bc, "BM 06-07", "BÁO CÁO SINH VIÊN NGHỈ HỌC & TÌNH HÌNH HỌC PHÍ", 12)?;
    let h_bc = [
        "TT", "Học kỳ", "Tháng", "Họ và tên", "Mã SV", "Số buổi nghỉ",
        "Lý do nghỉ học", "Tình trạng học phí", "Lý do chưa nộp học phí",
        "Đã liên hệ PH", "SĐT phụ huynh", "Mức độ cảnh báo", "Ghi chú",
    ];
    for (ci, h) in h_bc.iter().enumerate() {
        ws_bc.write_string_with_format(9, ci as u16, *h, &f_hdr)?;
    }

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

    let month_short = target_month
        .split('-')
        .nth(1)
        .and_then(|m| m.parse::<u32>().ok())
        .map(|m| format!("Tháng {}", m))
        .unwrap_or_else(|| target_month.clone());

    ws_bc.write_string_with_format(10, 0, "THÁNG:", &f_sec)?;
    ws_bc.write_string_with_format(10, 2, &month_short, &f_sec)?;
    ws_bc.write_string_with_format(
        10,
        3,
        &format!("Tổng SV nghỉ trong tháng: {} em ({} lượt)", kpi.period_absent_students, kpi.period_absent_turns),
        &f_sec,
    )?;
    ws_bc.write_string_with_format(
        10,
        7,
        &format!("SV chưa nộp / rút học phí: {} em", kpi.tuition_unpaid_count),
        &f_sec,
    )?;

    for (idx, st) in stus.iter().enumerate() {
        let r = (11 + idx) as u32;
        let sub_map = abs_by_stu_month.get(&st.id);
        let abs_cnt: i32 = sub_map.map(|m| m.values().sum()).unwrap_or(0);
        let reason_str = if let Some(m) = sub_map {
            let mut v: Vec<_> = m.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1));
            format!(
                "Nghỉ {} buổi ({})",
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
            "Báo động đỏ (Cấm thi)"
        } else if is_warn {
            "Cần chú ý"
        } else {
            "Bình thường"
        };

        ws_bc.write_number_with_format(r, 0, (idx + 1) as f64, fmt)?;
        ws_bc.write_string_with_format(r, 1, hk_label, fmt)?;
        ws_bc.write_string_with_format(r, 2, &month_short, fmt)?;
        ws_bc.write_string_with_format(r, 3, &st.name, fmt)?;
        ws_bc.write_string_with_format(r, 4, &st.code, fmt)?;
        ws_bc.write_number_with_format(r, 5, abs_cnt as f64, fmt)?;
        ws_bc.write_string_with_format(r, 6, &reason_str, fmt)?;
        ws_bc.write_string_with_format(r, 7, tuition_label(t_status), fmt)?;
        ws_bc.write_string_with_format(r, 8, t_reason, fmt)?;
        ws_bc.write_string_with_format(r, 9, lh_txt, fmt)?;
        ws_bc.write_string_with_format(r, 10, p_phone, fmt)?;
        ws_bc.write_string_with_format(r, 11, warn_txt, fmt)?;
        ws_bc.write_string_with_format(r, 12, &st.last_contact_note, fmt)?;
    }
    for (ci, w) in [6, 9, 11, 24, 13, 13, 36, 16, 24, 16, 15, 22, 28].iter().enumerate() {
        ws_bc.set_column_width(ci as u16, *w as f64)?;
    }

    // 10. BC_VP_KT (BM 07-2/3)
    let ws_vp = wb.add_worksheet();
    ws_vp.set_name("BC_VP_KT")?;
    write_school_header(ws_vp, "BM 07-2/3", "BÁO CÁO VI PHẠM & ĐỀ XUẤT KHEN THƯỞNG", 9)?;
    let h_vp = [
        "TT", "Học kỳ", "Tháng", "Họ và tên", "Mã SV", "Loại",
        "Nội dung / Lý do", "Hình thức xử lý / khen thưởng", "Đã liên hệ PH", "Ghi chú",
    ];
    for (ci, h) in h_vp.iter().enumerate() {
        ws_vp.write_string_with_format(9, ci as u16, *h, &f_hdr)?;
    }
    let mut vp_row = 10u32;
    let mut vp_stt = 1u32;
    for rec in &conducts {
        ws_vp.write_number_with_format(vp_row, 0, vp_stt as f64, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 1, hk_label, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 2, &month_short, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 3, &rec.student_name, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 4, &rec.student_code, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 5, if rec.record_type == "reward" { "Khen thưởng" } else { "Vi phạm" }, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 6, &rec.reason, &f_reg)?;
        ws_vp.write_string_with_format(vp_row, 7, &rec.action_taken, &f_reg)?;
        ws_vp.write_string_with_format(
            vp_row,
            8,
            match rec.parent_contacted.as_str() {
                "yes" => "Đã liên hệ",
                "no" => "Chưa liên hệ",
                _ => "Không cần",
            },
            &f_reg,
        )?;
        ws_vp.write_string_with_format(vp_row, 9, &rec.note, &f_reg)?;
        vp_row += 1;
        vp_stt += 1;
    }
    if conducts.is_empty() {
        for st in stus.iter().filter(|s| s.has_ban_risk || s.absent_count >= 10) {
            ws_vp.write_number_with_format(vp_row, 0, vp_stt as f64, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 1, hk_label, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 2, &month_short, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 3, &st.name, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 4, &st.code, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 5, "Vi phạm", &f_red)?;
            ws_vp.write_string_with_format(
                vp_row,
                6,
                &format!("Nghỉ học không phép {} buổi trong kỳ ({})", st.absent_count, st.ban_risk_subjects),
                &f_red,
            )?;
            ws_vp.write_string_with_format(vp_row, 7, "Cảnh báo học tập, yêu cầu viết bản kiểm điểm & liên hệ PH", &f_red)?;
            ws_vp.write_string_with_format(vp_row, 8, if st.parent_contacted { "Đã liên hệ" } else { "Cần liên hệ" }, &f_red)?;
            ws_vp.write_string_with_format(vp_row, 9, "Tự động tổng hợp từ dữ liệu điểm danh", &f_red)?;
            vp_row += 1;
            vp_stt += 1;
        }
    }
    for (ci, w) in [6, 9, 11, 24, 13, 14, 38, 32, 14, 24].iter().enumerate() {
        ws_vp.set_column_width(ci as u16, *w as f64)?;
    }

    // 11. PHAN_ANH (BM 07-4/5/6)
    let ws_pa = wb.add_worksheet();
    ws_pa.set_name("PHAN_ANH")?;
    write_school_header(ws_pa, "BM 07-4/5/6", "TỔNG HỢP Ý KIẾN PHẢN ÁNH (PHỤ HUYNH / SINH VIÊN / GIÁO VIÊN)", 8)?;
    let h_pa = [
        "TT", "Học kỳ", "Tháng", "Nguồn", "Người phản ánh",
        "SV liên quan", "Nội dung ý kiến", "Đã xử lý", "Ghi chú",
    ];
    for (ci, h) in h_pa.iter().enumerate() {
        ws_pa.write_string_with_format(9, ci as u16, *h, &f_hdr)?;
    }
    for (idx, log) in contact_logs.iter().enumerate() {
        let r = (10 + idx) as u32;
        let src_lbl = match log.source.as_str() {
            "parent" => "Phụ huynh",
            "student" => "Sinh viên",
            "teacher" => "Giáo viên",
            _ => "GVCN",
        };
        ws_pa.write_number_with_format(r, 0, (idx + 1) as f64, &f_reg)?;
        ws_pa.write_string_with_format(r, 1, hk_label, &f_reg)?;
        ws_pa.write_string_with_format(r, 2, &month_short, &f_reg)?;
        ws_pa.write_string_with_format(r, 3, src_lbl, &f_reg)?;
        ws_pa.write_string_with_format(r, 4, &log.reporter_name, &f_reg)?;
        ws_pa.write_string_with_format(r, 5, &log.student_name, &f_reg)?;
        ws_pa.write_string_with_format(r, 6, &log.content, &f_reg)?;
        ws_pa.write_string_with_format(r, 7, if log.state == "resolved" { "Đã xử lý" } else { "Đang theo dõi" }, &f_reg)?;
        ws_pa.write_string_with_format(r, 8, &log.note, &f_reg)?;
    }
    for (ci, w) in [6, 9, 11, 14, 22, 22, 42, 15, 26].iter().enumerate() {
        ws_pa.set_column_width(ci as u16, *w as f64)?;
    }

    let raw = wb.save_to_buffer()?;
    let safe_cls = cls.name.replace(' ', "_");
    let fname = format!("Bao_Cao_GVCN_{}_{}.xlsx", safe_cls, target_month);
    Ok((fname, raw))
}
