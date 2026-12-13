use anyhow::{anyhow, Result};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};

use crate::analytics::build_dashboard_payload;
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

// ============================================================================
// BÁO CÁO THÁNG GVCN — ĐIỀN VÀO ĐÚNG FILE MẪU 11 SHEET (BM 00 – BM 07)
// Giữ nguyên 100% bố cục / trường / sheet của file mẫu, chỉ thêm nội dung.
// ============================================================================

const MONTHLY_TEMPLATE: &[u8] = include_bytes!("../assets/templates/bao_cao_thang_gvcn.xlsx");

/// Học kỳ của một tháng: trả về (nhãn "I"/"II", danh sách 5 tháng (năm, tháng) của 5 khối báo cáo)
fn semester_blocks(target_month: &str) -> (&'static str, Vec<(i32, u32)>) {
    let y: i32 = target_month.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
    let m: u32 = target_month.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(9);
    if m >= 8 || m == 1 {
        let start = if m == 1 { y - 1 } else { y };
        (
            "I",
            vec![(start, 9), (start, 10), (start, 11), (start, 12), (start + 1, 1)],
        )
    } else {
        ("II", vec![(y, 2), (y, 3), (y, 4), (y, 5), (y, 6)])
    }
}

fn month_code_of(y: i32, m: u32) -> String {
    format!("{:04}-{:02}", y, m)
}

fn month_label_of_date(date: &str) -> String {
    date.get(5..7)
        .and_then(|s| s.parse::<u32>().ok())
        .map(|m| format!("Tháng {}", m))
        .unwrap_or_default()
}

fn template_role(role: &str) -> Option<&'static str> {
    match role {
        "monitor" => Some("Lớp trưởng"),
        "vice_monitor" => Some("Lớp phó"),
        "secretary" => Some("Bí thư chi đoàn"),
        "member" => Some("Ủy viên"),
        _ => None,
    }
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").trim().to_string()
}

/// Xuất Báo cáo Tháng GVCN: điền dữ liệu phần mềm vào đúng file mẫu 11 sheet của Trường.
pub fn export_bm00_07_monthly_excel(
    db: &Database,
    class_id: i64,
    month_code: Option<&str>,
) -> Result<(String, Vec<u8>)> {
    use crate::report_template::TemplateFiller;

    let cls = db
        .get_class(class_id)?
        .ok_or_else(|| anyhow!("Không tìm thấy lớp GVCN."))?;
    let target_month = month_code
        .filter(|s| s.len() >= 7)
        .map(|s| s[..7].to_string())
        .unwrap_or_else(|| today_vn().format("%Y-%m").to_string());

    let stus = db.list_students_by_class(class_id)?;
    let all_att = db.list_all_attendance_by_class(class_id)?;
    let all_tuitions = db.list_all_tuitions_by_class(class_id)?;
    let contact_logs = db.list_contact_logs(class_id, None)?;
    let conducts = db.list_conduct_records(class_id, None)?;
    let meetings = db.list_meeting_records(class_id)?;
    let info_changes = db.list_info_changes(class_id)?;

    let (hk_label, blocks) = semester_blocks(&target_month);
    let sem_months: Vec<String> = blocks.iter().map(|(y, m)| month_code_of(*y, *m)).collect();
    // Chỉ lấy dữ liệu trong học kỳ hiện tại, tính đến hết tháng báo cáo
    let in_scope = |date: &str| -> bool {
        if date.len() < 7 {
            return true;
        }
        let mc = &date[..7];
        sem_months.iter().any(|s| s == mc) && mc <= target_month.as_str()
    };
    let today_iso = today_vn().format("%Y-%m-%d").to_string();

    let mut t = TemplateFiller::open(MONTHLY_TEMPLATE)?;

    // ---------------- 1. TRANG_CHU ----------------
    let khoa = if !cls.course_name.trim().is_empty() {
        cls.course_name.trim().to_string()
    } else {
        cls.name
            .split_whitespace()
            .find(|w| w.len() >= 2 && w.starts_with('K') && w[1..].chars().all(|c| c.is_ascii_digit()))
            .unwrap_or("")
            .to_string()
    };
    let base_name = if !cls.short_name.trim().is_empty() {
        cls.short_name.trim().to_string()
    } else {
        cls.name.trim().to_string()
    };
    let lop = if !khoa.is_empty() && base_name.ends_with(&khoa) {
        base_name[..base_name.len() - khoa.len()].trim().to_string()
    } else {
        base_name
    };
    let nam_hoc = if !cls.academic_year.trim().is_empty() {
        cls.academic_year.trim().to_string()
    } else {
        let y0 = blocks[0].0 - if hk_label == "II" { 1 } else { 0 };
        format!("{}-{}", y0, y0 + 1)
    };
    t.put("TRANG_CHU", "B6", &khoa);
    t.put("TRANG_CHU", "F6", &lop);
    t.put("TRANG_CHU", "B7", &cls.teacher_name);
    t.put("TRANG_CHU", "F7", &cls.teacher_phone);
    t.put("TRANG_CHU", "B8", &cls.co_teacher_name);
    t.put("TRANG_CHU", "F8", &cls.co_teacher_phone);
    t.put("TRANG_CHU", "B9", hk_label);
    t.put("TRANG_CHU", "F9", &nam_hoc);

    // ---------------- 2. DS_SV (dữ liệu gốc) ----------------
    for (i, st) in stus.iter().enumerate() {
        let r = 5 + i;
        let sh = "DS_SV";
        t.put(sh, &format!("B{}", r), &st.code);
        t.put(sh, &format!("C{}", r), &st.name);
        t.put(sh, &format!("D{}", r), &st.birthday);
        t.put(
            sh,
            &format!("E{}", r),
            match st.gender.as_str() {
                "male" => "Nam",
                "female" => "Nữ",
                other => other,
            },
        );
        t.put(sh, &format!("G{}", r), &st.phone);
        let email = if !st.email.trim().is_empty() { &st.email } else { &st.student_email };
        t.put(sh, &format!("H{}", r), email);
        t.put(sh, &format!("I{}", r), &st.father_name);
        t.put(sh, &format!("J{}", r), &st.father_phone);
        t.put(sh, &format!("K{}", r), &st.mother_name);
        t.put(sh, &format!("L{}", r), &st.mother_phone);
        let addr = if !st.address.trim().is_empty() { &st.address } else { &st.hometown };
        t.put(sh, &format!("M{}", r), addr);
        let mut notes: Vec<String> = Vec::new();
        if let Some(role) = template_role(&st.class_role) {
            notes.push(role.to_string());
        }
        match st.study_status.as_str() {
            "withdrawing" => notes.push("Đang làm thủ tục thôi học".into()),
            "dropped" => notes.push("Đã thôi học".into()),
            _ => {}
        }
        if !st.place_of_birth.trim().is_empty() {
            notes.push(format!("Nơi sinh: {}", st.place_of_birth.trim()));
        }
        t.put(sh, &format!("N{}", r), notes.join("; "));
    }

    // ---------------- 4. DS_CBL (Ban cán sự) ----------------
    let mut cbl: Vec<&crate::models::StudentRecord> =
        stus.iter().filter(|s| template_role(&s.class_role).is_some()).collect();
    let prio = |r: &str| match r {
        "monitor" => 0,
        "vice_monitor" => 1,
        "secretary" => 2,
        _ => 3,
    };
    cbl.sort_by_key(|s| prio(&s.class_role));
    for (i, st) in cbl.iter().take(6).enumerate() {
        let r = 10 + i;
        t.put("DS_CBL", &format!("C{}", r), &st.name);
        t.put("DS_CBL", &format!("E{}", r), template_role(&st.class_role).unwrap_or(""));
    }

    // ---------------- 5. DS_GV (Giảng viên giảng dạy — trích từ lịch điểm danh) ----------------
    let mut gv_map: Vec<(String, Vec<String>)> = Vec::new();
    for a in all_att.iter().filter(|a| in_scope(&a.date)) {
        let lec = a.lecturer.trim();
        if lec.is_empty() {
            continue;
        }
        let subj = a.subject_name.trim().to_string();
        match gv_map.iter_mut().find(|(n, _)| n == lec) {
            Some((_, subs)) => {
                if !subj.is_empty() && !subs.contains(&subj) {
                    subs.push(subj);
                }
            }
            None => gv_map.push((lec.to_string(), if subj.is_empty() { vec![] } else { vec![subj] })),
        }
    }
    gv_map.sort_by(|a, b| a.0.cmp(&b.0));
    for (i, (lec, subs)) in gv_map.iter().take(20).enumerate() {
        let r = 10 + i;
        t.put("DS_GV", &format!("C{}", r), lec);
        if lec == cls.teacher_name.trim() {
            t.put("DS_GV", &format!("D{}", r), &cls.teacher_phone);
        }
        t.put("DS_GV", &format!("E{}", r), subs.join(", "));
    }

    // ---------------- 6. DK_SHL & 7. BB_HOP_LOP ----------------
    let mut mts: Vec<&crate::models::MeetingRecord> =
        meetings.iter().filter(|m| m.date.len() < 7 || sem_months.iter().any(|s| m.date.starts_with(s.as_str()))).collect();
    mts.sort_by(|a, b| a.date.cmp(&b.date));
    for (i, m) in mts.iter().take(10).enumerate() {
        let r = 10 + i;
        t.put("DK_SHL", &format!("B{}", r), &m.date_vn);
        t.put("DK_SHL", &format!("C{}", r), first_line(&m.content));
        t.put("DK_SHL", &format!("D{}", r), "Offline");
        t.put(
            "DK_SHL",
            &format!("E{}", r),
            if m.date.as_str() <= today_iso.as_str() { "Đã thực hiện" } else { "Dự kiến" },
        );
    }
    let held: Vec<&&crate::models::MeetingRecord> = mts.iter().filter(|m| in_scope(&m.date)).collect();
    for (i, m) in held.iter().take(15).enumerate() {
        let r = 10 + i;
        let sh = "BB_HOP_LOP";
        t.put(sh, &format!("C{}", r), &m.date_vn);
        t.put(sh, &format!("D{}", r), &m.location);
        t.put(sh, &format!("E{}", r), &m.participants);
        t.put(sh, &format!("F{}", r), &m.content);
        t.put(sh, &format!("G{}", r), &m.student_opinions);
        t.put(sh, &format!("H{}", r), &m.duration);
        t.put(sh, &format!("I{}", r), &m.note);
        t.put(sh, &format!("J{}", r), &m.chair_name);
    }

    // ---------------- 8. TT_THAY_DOI ----------------
    let mut ics: Vec<&crate::models::InfoChangeRecord> = info_changes.iter().filter(|c| in_scope(&c.date)).collect();
    ics.sort_by(|a, b| a.date.cmp(&b.date));
    for (i, c) in ics.iter().take(15).enumerate() {
        let r = 10 + i;
        t.put("TT_THAY_DOI", &format!("C{}", r), &c.student_name);
        t.put("TT_THAY_DOI", &format!("E{}", r), &c.old_info);
        t.put("TT_THAY_DOI", &format!("F{}", r), &c.new_info);
        let note = match (c.date_vn.trim().is_empty(), c.note.trim().is_empty()) {
            (false, false) => format!("{} (ngày {})", c.note.trim(), c.date_vn),
            (false, true) => format!("Cập nhật ngày {}", c.date_vn),
            _ => c.note.clone(),
        };
        t.put("TT_THAY_DOI", &format!("G{}", r), note);
    }

    // ---------------- 9. BC_NGHI_HOC_HOC_PHI (5 khối tháng × 70 dòng) ----------------
    const BLOCK_STARTS: [usize; 5] = [11, 82, 153, 224, 295];
    for (bi, (y, m)) in blocks.iter().enumerate() {
        let start = BLOCK_STARTS[bi];
        let sh = "BC_NGHI_HOC_HOC_PHI";
        t.set_str(sh, &format!("C{}", start), format!("Tháng {}", m));
        let mc = month_code_of(*y, *m);
        if mc.as_str() > target_month.as_str() {
            continue; // tháng chưa tới — để trống cho GVCN
        }
        for (i, st) in stus.iter().take(70).enumerate() {
            let r = start + 1 + i;
            let lines: Vec<&crate::models::AttendanceLine> = all_att
                .iter()
                .filter(|a| a.student_id == st.id && a.month_code == mc)
                .collect();
            let absent = lines.iter().filter(|a| a.status == "absent").count();
            let excused = lines.iter().filter(|a| a.status == "excused").count();
            let total_off = absent + excused;
            if total_off > 0 {
                t.set_num(sh, &format!("F{}", r), total_off as f64);
                let mut subs: Vec<String> = Vec::new();
                for a in lines.iter().filter(|a| a.status == "absent" || a.status == "excused") {
                    let s = a.subject_name.trim().to_string();
                    if !s.is_empty() && !subs.contains(&s) {
                        subs.push(s);
                    }
                }
                let mut reason = format!("Vắng {} buổi", total_off);
                if !subs.is_empty() {
                    reason.push_str(&format!(" ({})", subs.join(", ")));
                }
                if excused > 0 {
                    reason.push_str(&format!(" — có phép {} buổi", excused));
                }
                t.put(sh, &format!("G{}", r), reason);
            }

            let tu = all_tuitions.iter().find(|x| x.student_id == st.id && x.month_code == mc);
            let mut unpaid = false;
            if let Some(tu) = tu {
                let (lbl, why) = match tu.status.as_str() {
                    "unpaid" => ("Chưa nộp", tu.reason.clone()),
                    "withdrawing" => (
                        "Chưa nộp",
                        if tu.reason.trim().is_empty() { "Xin rút học phí".to_string() } else { tu.reason.clone() },
                    ),
                    "exempt" => ("Miễn giảm", String::new()),
                    _ => ("Đã nộp", String::new()),
                };
                unpaid = lbl == "Chưa nộp";
                t.put(sh, &format!("H{}", r), lbl);
                t.put(sh, &format!("I{}", r), why);
                t.put(sh, &format!("M{}", r), &tu.note);
            }
            let contacted = tu.map(|x| x.parent_contacted).unwrap_or(false)
                || contact_logs.iter().any(|l| l.student_id == Some(st.id) && l.date.starts_with(mc.as_str()));
            if contacted {
                t.put(sh, &format!("J{}", r), "Đã liên hệ");
            } else if total_off >= 3 || unpaid {
                t.put(sh, &format!("J{}", r), "Chưa liên hệ");
            }
        }
    }

    // ---------------- 10. BC_VP_KT ----------------
    let mut cds: Vec<&crate::models::ConductRecord> = conducts.iter().filter(|c| in_scope(&c.date)).collect();
    cds.sort_by(|a, b| a.date.cmp(&b.date));
    for (i, c) in cds.iter().take(30).enumerate() {
        let r = 11 + i;
        let sh = "BC_VP_KT";
        t.put(sh, &format!("C{}", r), month_label_of_date(&c.date));
        t.put(sh, &format!("D{}", r), &c.student_name);
        t.put(sh, &format!("F{}", r), if c.record_type == "reward" { "Khen thưởng" } else { "Vi phạm" });
        t.put(sh, &format!("G{}", r), &c.reason);
        t.put(sh, &format!("H{}", r), &c.action_taken);
        t.put(
            sh,
            &format!("I{}", r),
            match c.parent_contacted.as_str() {
                "yes" => "Đã liên hệ",
                "no" => "Chưa liên hệ",
                _ => "Không cần",
            },
        );
        t.put(sh, &format!("J{}", r), &c.note);
    }

    // ---------------- 11. PHAN_ANH ----------------
    let mut pas: Vec<&crate::models::ContactLog> = contact_logs.iter().filter(|l| in_scope(&l.date)).collect();
    pas.sort_by(|a, b| a.date.cmp(&b.date));
    let class_full = if khoa.is_empty() { lop.clone() } else { format!("Lớp {} {}", lop, khoa) };
    for (i, l) in pas.iter().take(30).enumerate() {
        let r = 11 + i;
        let sh = "PHAN_ANH";
        t.put(sh, &format!("C{}", r), month_label_of_date(&l.date));
        t.put(
            sh,
            &format!("D{}", r),
            match l.source.as_str() {
                "parent" => "Phụ huynh",
                "student" => "Sinh viên",
                "teacher" => "Giáo viên",
                _ => "GVCN",
            },
        );
        t.put(sh, &format!("E{}", r), &l.reporter_name);
        let sv = if l.student_name.trim().is_empty() { class_full.clone() } else { l.student_name.clone() };
        t.put(sh, &format!("F{}", r), sv);
        t.put(sh, &format!("G{}", r), &l.content);
        t.put(sh, &format!("H{}", r), if l.state == "resolved" { "Đã xử lý" } else { "Chưa xử lý" });
        t.put(sh, &format!("I{}", r), &l.note);
    }

    // ---------------- 3. DANH_MUC_CV — chỉ ghi "thời gian thực tế" khi phần mềm có bằng chứng ----------------
    if !cbl.is_empty() {
        t.put("DANH_MUC_CV", "C8", format!("Đã kiện toàn ({} cán sự)", cbl.len()));
    }
    if let Some(first) = ics.first() {
        t.put("DANH_MUC_CV", "C10", &first.date_vn);
    }
    if let Some(first) = mts.first() {
        t.put("DANH_MUC_CV", "C11", &first.date_vn);
    }
    let tm_lbl = format!(
        "Đến Tháng {}/{}",
        target_month.get(5..7).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0),
        target_month.get(0..4).unwrap_or("")
    );
    t.put("DANH_MUC_CV", "C16", format!("Hàng tháng ({})", tm_lbl));
    if !held.is_empty() {
        let ds: Vec<String> = held.iter().map(|m| m.date_vn.clone()).collect();
        t.put("DANH_MUC_CV", "C19", ds.join(" & "));
    }
    if !pas.is_empty() {
        t.put("DANH_MUC_CV", "C21", format!("Thường xuyên ({} lượt)", pas.len()));
    }
    if !cds.is_empty() {
        t.put("DANH_MUC_CV", "C23", format!("{} trường hợp ({})", cds.len(), tm_lbl));
    }

    let raw = t.save()?;
    let safe_cls = cls.name.replace(' ', "_");
    let fname = format!("Bao_Cao_Thang_GVCN_{}_{}.xlsx", safe_cls, target_month);
    Ok((fname, raw))
}

#[cfg(test)]
mod monthly_tests {
    use super::*;

    #[test]
    fn test_semester_blocks() {
        let (hk, b) = semester_blocks("2026-10");
        assert_eq!(hk, "I");
        assert_eq!(b, vec![(2026, 9), (2026, 10), (2026, 11), (2026, 12), (2027, 1)]);
        let (hk, b) = semester_blocks("2027-01");
        assert_eq!(hk, "I");
        assert_eq!(b[0], (2026, 9));
        let (hk, b) = semester_blocks("2027-03");
        assert_eq!(hk, "II");
        assert_eq!(b[0], (2027, 2));
    }

    #[test]
    fn test_template_has_all_11_sheets() {
        let t = crate::report_template::TemplateFiller::open(MONTHLY_TEMPLATE).unwrap();
        for s in [
            "TRANG_CHU", "DS_SV", "DANH_MUC_CV", "DS_CBL", "DS_GV", "DK_SHL", "BB_HOP_LOP",
            "TT_THAY_DOI", "BC_NGHI_HOC_HOC_PHI", "BC_VP_KT", "PHAN_ANH",
        ] {
            assert!(t.has_sheet(s), "thiếu sheet {}", s);
        }
    }
}
