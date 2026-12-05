use anyhow::{anyhow, Result};
use chrono::{Datelike, Duration, NaiveDate};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::db::{fmt_vn_date, Database};
use crate::models::*;
use crate::qlgg::today_vn;

pub fn digits_only(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn make_zalo_url(phone: &str) -> String {
    let d = digits_only(phone);
    if d.is_empty() {
        String::new()
    } else {
        format!("https://zalo.me/{}", d)
    }
}

pub fn role_label(role: &str) -> &'static str {
    match role {
        "monitor" => "Lớp trưởng",
        "vice_monitor" => "Lớp phó",
        "secretary" => "Bí thư Chi đoàn",
        "member" => "Ban cán sự",
        _ => "Sinh viên",
    }
}

pub fn tuition_label(status: &str) -> &'static str {
    match status {
        "unpaid" => "Chưa nộp",
        "withdrawing" => "Xin rút học phí",
        "exempt" => "Miễn giảm",
        _ => "Đã nộp",
    }
}

pub fn compute_alert(st: &StudentRecord, tuition_status: &str) -> (&'static str, i32, &'static str) {
    if st.study_status == "withdrawing"
        || st.study_status == "dropped"
        || tuition_status == "withdrawing"
        || st.absent_count >= 10
        || st.has_ban_risk
    {
        ("critical", 30, "Báo động đỏ (Cấm thi)")
    } else if st.absent_count >= 3 || tuition_status == "unpaid" {
        ("warning", 20, "Cảnh báo (≥3b / HP)")
    } else if st.absent_count >= 1 {
        ("notice", 10, "Nhắc nhở (1–2b)")
    } else {
        ("normal", 0, "Đi học đầy đủ")
    }
}

pub fn resolve_date_range(
    date_mode: &str,
    month_code: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
    semester: Option<&SemesterInfo>,
) -> (NaiveDate, NaiveDate, String) {
    let today = today_vn();
    match date_mode {
        "today" => (
            today,
            today,
            format!("Hôm nay ({})", today.format("%d/%m/%Y")),
        ),
        "week" => {
            let wd = today.weekday().num_days_from_monday() as i64;
            let d1 = today - Duration::days(wd);
            let d2 = d1 + Duration::days(6);
            (
                d1,
                d2,
                format!(
                    "Tuần này ({} – {})",
                    d1.format("%d/%m"),
                    d2.format("%d/%m/%Y")
                ),
            )
        }
        "month" => {
            let m_str = month_code
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| today.format("%Y-%m").to_string());
            let parts: Vec<&str> = m_str.split('-').collect();
            let (d1, d2) = if parts.len() == 2 {
                if let (Ok(yr), Ok(mo)) = (parts[0].parse::<i32>(), parts[1].parse::<u32>()) {
                    if let Some(first) = NaiveDate::from_ymd_opt(yr, mo, 1) {
                        let next_m = if mo == 12 {
                            NaiveDate::from_ymd_opt(yr + 1, 1, 1).unwrap_or(first)
                        } else {
                            NaiveDate::from_ymd_opt(yr, mo + 1, 1).unwrap_or(first)
                        };
                        (first, next_m - Duration::days(1))
                    } else {
                        (NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap(), today)
                    }
                } else {
                    (NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap(), today)
                }
            } else {
                (NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap(), today)
            };
            (d1, d2, format!("Tháng {}", d1.format("%m/%Y")))
        }
        "semester" => {
            let (d1, d2) = if let Some(sem) = semester {
                let s = NaiveDate::parse_from_str(&sem.start_date, "%Y-%m-%d")
                    .unwrap_or_else(|_| NaiveDate::from_ymd_opt(today.year(), 8, 1).unwrap());
                let e = NaiveDate::parse_from_str(&sem.end_date, "%Y-%m-%d")
                    .unwrap_or_else(|_| today + Duration::days(90));
                (s, e)
            } else {
                (
                    NaiveDate::from_ymd_opt(today.year(), 8, 1).unwrap(),
                    today + Duration::days(90),
                )
            };
            let lbl = match semester {
                Some(s) if !s.name.is_empty() => format!("Cả học kỳ ({})", s.name),
                _ => "Cả học kỳ".to_string(),
            };
            (d1, d2, lbl)
        }
        _ => {
            let d1 = date_from
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                .unwrap_or_else(|| NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap());
            let d2 = date_to
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                .unwrap_or(today);
            (
                d1,
                d2,
                format!("{} → {}", d1.format("%d/%m/%Y"), d2.format("%d/%m/%Y")),
            )
        }
    }
}

fn weekday_vn(d: NaiveDate) -> &'static str {
    match d.weekday() {
        chrono::Weekday::Mon => "T2",
        chrono::Weekday::Tue => "T3",
        chrono::Weekday::Wed => "T4",
        chrono::Weekday::Thu => "T5",
        chrono::Weekday::Fri => "T6",
        chrono::Weekday::Sat => "T7",
        chrono::Weekday::Sun => "CN",
    }
}

fn status_label_vn(status: &str) -> &'static str {
    match status {
        "absent" => "Vắng KP",
        "excused" => "Có phép",
        "late" => "Đi muộn",
        "present" => "Có mặt",
        _ => "Khác",
    }
}

pub fn build_dashboard_payload(
    db: &Database,
    class_id: Option<i64>,
    date_mode: &str,
    month_code: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Result<DashboardPayload> {
    let account = db.get_account_public()?;
    let semesters = db.list_semesters()?;
    let all_classes = db.list_classes()?;
    let today = today_vn();
    let cur_month_str = today.format("%Y-%m").to_string();

    let mut classes_dto = Vec::new();
    for c in &all_classes {
        let stus = db.list_students_by_class(c.id)?;
        let mut crit = 0usize;
        let mut warn = 0usize;
        for s in &stus {
            let (lvl, _, _) = compute_alert(s, &s.current_tuition_status);
            if lvl == "critical" {
                crit += 1;
            } else if lvl == "warning" {
                warn += 1;
            }
        }
        classes_dto.push(ClassSummaryDto {
            id: c.id,
            name: c.name.clone(),
            course_name: c.course_name.clone(),
            student_count: stus.len(),
            critical_count: crit,
            warning_count: warn,
            is_active: c.is_active,
        });
    }

    let selected = if let Some(cid) = class_id {
        all_classes.iter().find(|c| c.id == cid).cloned()
    } else {
        None
    }
    .or_else(|| all_classes.iter().find(|c| c.is_active).cloned())
    .or_else(|| all_classes.first().cloned());

    let Some(cls) = selected else {
        return Ok(DashboardPayload {
            account,
            semesters,
            classes: classes_dto,
            months_available: vec![cur_month_str.clone()],
            selected_month: cur_month_str,
            selected_class: None,
            period: PeriodDto {
                date_mode: date_mode.to_string(),
                date_from: today.format("%Y-%m-%d").to_string(),
                date_to: today.format("%Y-%m-%d").to_string(),
                date_from_vn: today.format("%d/%m/%Y").to_string(),
                date_to_vn: today.format("%d/%m/%Y").to_string(),
                label: "Chưa có dữ liệu".to_string(),
            },
            kpi: DashboardKpiDto {
                student_count: 0,
                perfect_count: 0,
                notice_count: 0,
                warning_count: 0,
                critical_count: 0,
                period_absent_students: 0,
                period_absent_turns: 0,
                period_excused_turns: 0,
                period_late_turns: 0,
                period_warning_count: 0,
                tuition_paid_count: 0,
                tuition_unpaid_count: 0,
                tuition_paid_rate: 0.0,
                open_feedback_count: 0,
            },
            by_subject: Vec::new(),
            students: Vec::new(),
            attendance_lines: Vec::new(),
            contact_logs: Vec::new(),
            conduct_records: Vec::new(),
            meeting_records: Vec::new(),
            info_changes: Vec::new(),
        });
    };

    let sem_info = db.get_semester(cls.semester_id)?;
    let (d1, d2, period_label) =
        resolve_date_range(date_mode, month_code, date_from, date_to, sem_info.as_ref());
    let d1_iso = d1.format("%Y-%m-%d").to_string();
    let d2_iso = d2.format("%Y-%m-%d").to_string();
    let target_month = month_code
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            if date_mode == "month" || date_mode == "custom" {
                d1.format("%Y-%m").to_string()
            } else {
                cur_month_str.clone()
            }
        });

    let students = db.list_students_by_class(cls.id)?;
    let all_att = db.list_all_attendance_by_class(cls.id)?;
    let tuitions = db.list_tuitions_by_class_month(cls.id, &target_month)?;
    let tuition_by_stu: HashMap<i64, TuitionRecord> =
        tuitions.into_iter().map(|t| (t.student_id, t)).collect();
    let stu_meta: HashMap<i64, (String, String)> = students
        .iter()
        .map(|s| (s.id, (s.code.clone(), s.name.clone())))
        .collect();

    // Tính tháng sẵn có + thống kê HN / Tuần / Tháng hiện tại cho từng SV
    let mut months_set: BTreeSet<String> = BTreeSet::new();
    months_set.insert(cur_month_str.clone());

    let week_start = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let today_iso = today.format("%Y-%m-%d").to_string();
    let week_start_iso = week_start.format("%Y-%m-%d").to_string();

    #[derive(Default)]
    struct QuickCounts {
        present_today: i32,
        absent_today: i32,
        present_week: i32,
        absent_week: i32,
        present_month: i32,
        absent_month: i32,
    }
    let mut quick_map: HashMap<i64, QuickCounts> = HashMap::new();

    #[derive(Default)]
    struct PeriodCounts {
        absent: i32,
        excused: i32,
        late: i32,
        present: i32,
        subj_abs: HashMap<String, i32>,
    }
    let mut period_map: HashMap<i64, PeriodCounts> = HashMap::new();
    let mut by_subj_map: HashMap<String, (usize, HashSet<i64>)> = HashMap::new();
    let mut att_lines_dto: Vec<AttendanceLineDto> = Vec::new();

    for ln in &all_att {
        if !ln.month_code.is_empty() {
            months_set.insert(ln.month_code.clone());
        }
        let qc = quick_map.entry(ln.student_id).or_default();
        if ln.date == today_iso {
            if ln.status == "present" {
                qc.present_today += 1;
            } else if ln.status == "absent" {
                qc.absent_today += 1;
            }
        }
        if ln.date >= week_start_iso && ln.date <= today_iso {
            if ln.status == "present" {
                qc.present_week += 1;
            } else if ln.status == "absent" {
                qc.absent_week += 1;
            }
        }
        if ln.month_code == cur_month_str {
            if ln.status == "present" {
                qc.present_month += 1;
            } else if ln.status == "absent" {
                qc.absent_month += 1;
            }
        }

        // Trong khoảng lọc
        if ln.date >= d1_iso && ln.date <= d2_iso {
            let pc = period_map.entry(ln.student_id).or_default();
            match ln.status.as_str() {
                "absent" => {
                    pc.absent += 1;
                    *pc.subj_abs.entry(ln.subject_name.clone()).or_insert(0) += 1;
                    let ent = by_subj_map
                        .entry(ln.subject_name.clone())
                        .or_insert_with(|| (0, HashSet::new()));
                    ent.0 += 1;
                    ent.1.insert(ln.student_id);
                }
                "excused" => pc.excused += 1,
                "late" => pc.late += 1,
                "present" => pc.present += 1,
                _ => {}
            }

            if ln.status != "present" && att_lines_dto.len() < 800 {
                let (sc, sn) = stu_meta
                    .get(&ln.student_id)
                    .cloned()
                    .unwrap_or_else(|| (String::new(), String::new()));
                let nd = NaiveDate::parse_from_str(&ln.date, "%Y-%m-%d").ok();
                att_lines_dto.push(AttendanceLineDto {
                    id: ln.id,
                    student_id: ln.student_id,
                    student_code: sc,
                    student_name: sn,
                    date: ln.date.clone(),
                    date_vn: fmt_vn_date(&ln.date),
                    weekday: nd.map(weekday_vn).unwrap_or("").to_string(),
                    month_code: ln.month_code.clone(),
                    week_key: nd
                        .map(|d| format!("{}-W{:02}", d.iso_week().year(), d.iso_week().week()))
                        .unwrap_or_default(),
                    week_label: ln.week_label.clone(),
                    subject_name: ln.subject_name.clone(),
                    lecturer: ln.lecturer.clone(),
                    period_text: ln.period_text.clone(),
                    status: ln.status.clone(),
                    status_label: status_label_vn(&ln.status).to_string(),
                });
            }
        }
    }

    let mut perfect_count = 0usize;
    let mut notice_count = 0usize;
    let mut warning_count = 0usize;
    let mut critical_count = 0usize;
    let mut period_absent_students = 0usize;
    let mut period_absent_turns = 0usize;
    let mut period_excused_turns = 0usize;
    let mut period_late_turns = 0usize;
    let mut period_warning_count = 0usize;
    let mut tuition_paid = 0usize;
    let mut tuition_unpaid = 0usize;

    let mut student_rows = Vec::with_capacity(students.len());
    for st in &students {
        let qc = quick_map.get(&st.id);
        let pc = period_map.get(&st.id);
        let p_abs = pc.map(|x| x.absent).unwrap_or(0);
        let p_exc = pc.map(|x| x.excused).unwrap_or(0);
        let p_late = pc.map(|x| x.late).unwrap_or(0);
        let p_pres = pc.map(|x| x.present).unwrap_or(0);

        if p_abs > 0 {
            period_absent_students += 1;
        }
        if p_abs >= 3 {
            period_warning_count += 1;
        }
        period_absent_turns += p_abs as usize;
        period_excused_turns += p_exc as usize;
        period_late_turns += p_late as usize;

        let t_rec = tuition_by_stu.get(&st.id);
        let t_status = t_rec
            .map(|t| t.status.as_str())
            .unwrap_or(st.current_tuition_status.as_str());
        let t_reason = t_rec
            .map(|t| {
                if !t.reason.is_empty() {
                    t.reason.clone()
                } else {
                    t.note.clone()
                }
            })
            .unwrap_or_else(|| st.tuition_note.clone());

        if t_status == "unpaid" || t_status == "withdrawing" {
            tuition_unpaid += 1;
        } else {
            tuition_paid += 1;
        }

        let (alert_level, alert_rank, alert_lbl) = compute_alert(st, t_status);
        match alert_level {
            "critical" => critical_count += 1,
            "warning" => warning_count += 1,
            "notice" => notice_count += 1,
            _ => perfect_count += 1,
        }

        let p_subj_str = if let Some(pc_ref) = pc {
            let mut items: Vec<(&String, &i32)> = pc_ref.subj_abs.iter().collect();
            items.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
            items
                .into_iter()
                .map(|(k, v)| format!("{} ({})", k, v))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            String::new()
        };

        let primary_parent_phone = if !st.father_phone.trim().is_empty() {
            st.father_phone.trim().to_string()
        } else {
            st.mother_phone.trim().to_string()
        };
        let zalo_url = make_zalo_url(if !primary_parent_phone.is_empty() {
            &primary_parent_phone
        } else {
            &st.phone
        });
        let father_zalo_url = make_zalo_url(&st.father_phone);
        let mother_zalo_url = make_zalo_url(&st.mother_phone);

        let att_rate = if st.taught_schedules > 0 {
            let pres = (st.taught_schedules - st.absent_count).max(0) as f64;
            ((pres / st.taught_schedules as f64) * 1000.0).round() / 10.0
        } else {
            100.0
        };

        let parent_call = if !st.father_name.is_empty() {
            st.father_name.as_str()
        } else if !st.mother_name.is_empty() {
            st.mother_name.as_str()
        } else {
            "Phụ huynh"
        };
        let gvcn_name = if cls.teacher_name.is_empty() {
            "GVCN"
        } else {
            cls.teacher_name.as_str()
        };
        let mut zalo_msg = format!(
            "Kính gửi gia đình ({}) của em {} (Mã SV: {}, Lớp {}). Tôi là {} - GVCN lớp {} (ĐT: {}). Theo thống kê điểm danh ({}), em {} đã nghỉ {} buổi",
            parent_call, st.name, st.code, cls.name, gvcn_name, cls.name, cls.teacher_phone, period_label, st.name, p_abs
        );
        if !p_subj_str.is_empty() {
            zalo_msg.push_str(&format!(" ({})", p_subj_str));
        }
        zalo_msg.push_str(&format!("; tổng từ đầu kỳ: {} buổi", st.absent_count));
        if st.has_ban_risk {
            zalo_msg.push_str(&format!(
                " (CẢNH BÁO nguy cơ cấm thi môn: {})",
                st.ban_risk_subjects
            ));
        }
        if t_status == "unpaid" || t_status == "withdrawing" {
            zalo_msg.push_str(&format!(
                "; Tình trạng học phí {}: Chưa hoàn thành ({})",
                target_month, t_reason
            ));
        }
        zalo_msg.push_str(". Rất mong gia đình phối hợp nhắc nhở và trao đổi lại cùng GVCN để hỗ trợ em kịp thời.");

        student_rows.push(StudentRowDto {
            id: st.id,
            code: st.code.clone(),
            name: st.name.clone(),
            birthday: st.birthday.clone(),
            gender: if st.gender == "female" { "Nữ" } else { "Nam" }.to_string(),
            phone: st.phone.clone(),
            student_email: st.student_email.clone(),
            father_name: st.father_name.clone(),
            father_phone: st.father_phone.clone(),
            father_career: st.father_career.clone(),
            father_zalo_url,
            mother_name: st.mother_name.clone(),
            mother_phone: st.mother_phone.clone(),
            mother_career: st.mother_career.clone(),
            mother_zalo_url,
            family_note: st.family_note.clone(),
            address: st.address.clone(),
            place_of_birth: st.place_of_birth.clone(),
            primary_parent_phone,
            zalo_url,
            zalo_message: zalo_msg,
            class_role: st.class_role.clone(),
            role_label: role_label(&st.class_role).to_string(),
            study_status: st.study_status.clone(),
            total_schedules: st.total_schedules,
            taught_schedules: st.taught_schedules,
            absent_semester: st.absent_count,
            excused_semester: st.excused_count,
            late_semester: st.late_count,
            attendance_rate: att_rate,
            present_today: qc.map(|x| x.present_today).unwrap_or(0),
            absent_today: qc.map(|x| x.absent_today).unwrap_or(0),
            present_week: qc.map(|x| x.present_week).unwrap_or(0),
            absent_week: qc.map(|x| x.absent_week).unwrap_or(0),
            present_month: qc.map(|x| x.present_month).unwrap_or(0),
            absent_month: qc.map(|x| x.absent_month).unwrap_or(0),
            period_absent: p_abs,
            period_excused: p_exc,
            period_late: p_late,
            period_present: p_pres,
            period_missed_subjects: p_subj_str,
            missed_subjects_summary: st.missed_subjects_summary.clone(),
            max_subject_absence_rate: st.max_subject_absence_rate,
            has_ban_risk: st.has_ban_risk,
            ban_risk_subjects: st.ban_risk_subjects.clone(),
            tuition_status: t_status.to_string(),
            tuition_label: tuition_label(t_status).to_string(),
            tuition_reason: t_reason,
            parent_contacted: st.parent_contacted,
            last_contact_note: st.last_contact_note.clone(),
            note: st.note.clone(),
            alert_level: alert_level.to_string(),
            alert_rank,
            alert_label: alert_lbl.to_string(),
            scores_summary: st.scores_summary.clone(),
            avg_score: st.avg_score,
        });
    }

    // Sắp xếp ưu tiên cảnh báo cao nhất lên đầu
    student_rows.sort_by(|a, b| {
        b.alert_rank
            .cmp(&a.alert_rank)
            .then_with(|| b.absent_semester.cmp(&a.absent_semester))
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut by_subject: Vec<SubjectAbsentSummaryDto> = by_subj_map
        .into_iter()
        .map(|(subject_name, (absent_turns, stus))| SubjectAbsentSummaryDto {
            subject_name,
            absent_turns,
            student_count: stus.len(),
        })
        .collect();
    by_subject.sort_by(|a, b| {
        b.absent_turns
            .cmp(&a.absent_turns)
            .then_with(|| a.subject_name.cmp(&b.subject_name))
    });

    let contact_logs = db.list_contact_logs(cls.id, None)?;
    let open_feedback_count = contact_logs.iter().filter(|c| c.state == "pending").count();
    let conduct_records = db.list_conduct_records(cls.id, None)?;
    let meeting_records = db.list_meeting_records(cls.id)?;
    let info_changes = db.list_info_changes(cls.id)?;

    let total_stu = students.len();
    let tuition_paid_rate = if total_stu > 0 {
        ((tuition_paid as f64 / total_stu as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    Ok(DashboardPayload {
        account,
        semesters,
        classes: classes_dto,
        months_available: months_set.into_iter().collect(),
        selected_month: target_month,
        selected_class: Some(SelectedClassDto {
            id: cls.id,
            name: cls.name,
            short_name: cls.short_name,
            course_name: cls.course_name,
            academic_year: cls.academic_year,
            teacher_name: cls.teacher_name,
            teacher_phone: cls.teacher_phone,
            co_teacher_name: cls.co_teacher_name,
            co_teacher_phone: cls.co_teacher_phone,
            last_sync: cls.last_sync_at,
        }),
        period: PeriodDto {
            date_mode: date_mode.to_string(),
            date_from: d1_iso,
            date_to: d2_iso,
            date_from_vn: d1.format("%d/%m/%Y").to_string(),
            date_to_vn: d2.format("%d/%m/%Y").to_string(),
            label: period_label,
        },
        kpi: DashboardKpiDto {
            student_count: total_stu,
            perfect_count,
            notice_count,
            warning_count,
            critical_count,
            period_absent_students,
            period_absent_turns,
            period_excused_turns,
            period_late_turns,
            period_warning_count,
            tuition_paid_count: tuition_paid,
            tuition_unpaid_count: tuition_unpaid,
            tuition_paid_rate,
            open_feedback_count,
        },
        by_subject,
        students: student_rows,
        attendance_lines: att_lines_dto,
        contact_logs,
        conduct_records,
        meeting_records,
        info_changes,
    })
}

fn calc_box_rate(b: &mut PeriodStatBox) {
    let tot = b.present + b.absent + b.excused;
    b.rate = if tot > 0 {
        (((b.present + b.excused) as f64 / tot as f64) * 1000.0).round() / 10.0
    } else {
        100.0
    };
}

pub fn build_student_detail_payload(db: &Database, student_id: i64) -> Result<StudentDetailPayload> {
    let st = db
        .get_student(student_id)?
        .ok_or_else(|| anyhow!("Không tìm thấy sinh viên ID {}", student_id))?;
    let cls = db
        .get_class(st.class_id)?
        .ok_or_else(|| anyhow!("Không tìm thấy lớp của sinh viên"))?;

    let today = today_vn();
    let week_start = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let today_iso = today.format("%Y-%m-%d").to_string();
    let week_start_iso = week_start.format("%Y-%m-%d").to_string();
    let month_prefix = today.format("%Y-%m").to_string();

    let raw_lines = db.list_attendance_by_student(st.id)?;

    let mut p_today = PeriodStatBox { present: 0, absent: 0, excused: 0, late: 0, total: 0, rate: 100.0 };
    let mut p_week = PeriodStatBox { present: 0, absent: 0, excused: 0, late: 0, total: 0, rate: 100.0 };
    let mut p_month = PeriodStatBox { present: 0, absent: 0, excused: 0, late: 0, total: 0, rate: 100.0 };
    let mut p_sem = PeriodStatBox {
        present: 0,
        absent: st.absent_count,
        excused: st.excused_count,
        late: st.late_count,
        total: st.taught_schedules,
        rate: 100.0,
    };

    let mut by_month_map: BTreeMap<String, MonthTrendRow> = BTreeMap::new();
    let mut by_week_map: BTreeMap<String, WeekTrendRow> = BTreeMap::new();
    let mut lines_dto = Vec::with_capacity(raw_lines.len());

    for ln in &raw_lines {
        let nd = NaiveDate::parse_from_str(&ln.date, "%Y-%m-%d").ok();
        let inc_box = |b: &mut PeriodStatBox| {
            match ln.status.as_str() {
                "present" => b.present += 1,
                "absent" => b.absent += 1,
                "excused" => b.excused += 1,
                "late" => b.late += 1,
                _ => {}
            }
            b.total += 1;
        };
        if ln.date == today_iso {
            inc_box(&mut p_today);
        }
        if ln.date >= week_start_iso && ln.date <= today_iso {
            inc_box(&mut p_week);
        }
        if ln.month_code == month_prefix {
            inc_box(&mut p_month);
        }
        if ln.status == "present" {
            p_sem.present += 1;
        }

        if !ln.month_code.is_empty() {
            let bm = by_month_map
                .entry(ln.month_code.clone())
                .or_insert_with(|| MonthTrendRow {
                    month: ln.month_code.clone(),
                    present: 0,
                    absent: 0,
                    excused: 0,
                    late: 0,
                    total: 0,
                    rate: 100.0,
                });
            match ln.status.as_str() {
                "present" => bm.present += 1,
                "absent" => bm.absent += 1,
                "excused" => bm.excused += 1,
                "late" => bm.late += 1,
                _ => {}
            }
            bm.total += 1;
        }

        let week_key = if let Some(d) = nd {
            let wk = format!("{}-W{:02}", d.iso_week().year(), d.iso_week().week());
            let w_mon = d - Duration::days(d.weekday().num_days_from_monday() as i64);
            let w_sun = w_mon + Duration::days(6);
            let w_lbl = format!(
                "Tuần {} ({}–{})",
                d.iso_week().week(),
                w_mon.format("%d/%m"),
                w_sun.format("%d/%m")
            );
            let bw = by_week_map.entry(wk.clone()).or_insert_with(|| WeekTrendRow {
                week_key: wk.clone(),
                week_label: w_lbl,
                present: 0,
                absent: 0,
                excused: 0,
                late: 0,
                total: 0,
                rate: 100.0,
            });
            match ln.status.as_str() {
                "present" => bw.present += 1,
                "absent" => bw.absent += 1,
                "excused" => bw.excused += 1,
                "late" => bw.late += 1,
                _ => {}
            }
            bw.total += 1;
            wk
        } else {
            String::new()
        };

        lines_dto.push(AttendanceLineDto {
            id: ln.id,
            student_id: ln.student_id,
            student_code: st.code.clone(),
            student_name: st.name.clone(),
            date: ln.date.clone(),
            date_vn: fmt_vn_date(&ln.date),
            weekday: nd.map(weekday_vn).unwrap_or("").to_string(),
            month_code: ln.month_code.clone(),
            week_key,
            week_label: ln.week_label.clone(),
            subject_name: ln.subject_name.clone(),
            lecturer: ln.lecturer.clone(),
            period_text: ln.period_text.clone(),
            status: ln.status.clone(),
            status_label: status_label_vn(&ln.status).to_string(),
        });
    }

    if p_sem.present == 0 && st.taught_schedules > 0 {
        p_sem.present = (st.taught_schedules - st.absent_count - st.excused_count).max(0);
    }
    calc_box_rate(&mut p_today);
    calc_box_rate(&mut p_week);
    calc_box_rate(&mut p_month);
    calc_box_rate(&mut p_sem);

    let mut by_month: Vec<MonthTrendRow> = by_month_map
        .into_values()
        .map(|mut m| {
            let tot = m.present + m.absent + m.excused;
            m.rate = if tot > 0 {
                (((m.present + m.excused) as f64 / tot as f64) * 1000.0).round() / 10.0
            } else {
                100.0
            };
            m
        })
        .collect();
    by_month.reverse();

    let mut by_week: Vec<WeekTrendRow> = by_week_map
        .into_values()
        .map(|mut w| {
            let tot = w.present + w.absent + w.excused;
            w.rate = if tot > 0 {
                (((w.present + w.excused) as f64 / tot as f64) * 1000.0).round() / 10.0
            } else {
                100.0
            };
            w
        })
        .collect();
    by_week.reverse();

    let subjects_attendance = db.list_subject_stats_by_student(st.id)?;
    let raw_scores = db.list_scores_by_student(st.id)?;
    let scores: Vec<ScoreRowDto> = raw_scores
        .into_iter()
        .map(|sc| {
            let status_label = if sc.has_final_score {
                if sc.passed_theory && sc.passed_practice {
                    "Đạt"
                } else {
                    "Chưa đạt / Thi lại"
                }
            } else if sc.midterm_theory_score.is_some() || sc.midterm_practice_score.is_some() {
                "Đã có điểm GK"
            } else {
                "Chưa có điểm"
            };
            ScoreRowDto {
                subject_code: sc.subject_code,
                subject_name: sc.subject_name,
                midterm_theory_score: sc.midterm_theory_score,
                midterm_practice_score: sc.midterm_practice_score,
                midterm_note: sc.midterm_note,
                theoretical_score: sc.theoretical_score,
                practical_score: sc.practical_score,
                subject_score: sc.subject_score,
                has_final_score: sc.has_final_score,
                passed_theory: sc.passed_theory,
                passed_practice: sc.passed_practice,
                num_retesting: sc.num_retesting,
                status_label: status_label.to_string(),
            }
        })
        .collect();

    let tuitions = db.list_tuitions_by_student(st.id)?;
    let contact_logs = db.list_contact_logs(st.class_id, Some(st.id))?;
    let conducts = db.list_conduct_records(st.class_id, Some(st.id))?;

    let (alert_level, alert_rank, alert_lbl) = compute_alert(&st, &st.current_tuition_status);
    let primary_parent_phone = if !st.father_phone.trim().is_empty() {
        st.father_phone.trim().to_string()
    } else {
        st.mother_phone.trim().to_string()
    };
    let zalo_url = make_zalo_url(if !primary_parent_phone.is_empty() {
        &primary_parent_phone
    } else {
        &st.phone
    });

    let parent_call = if !st.father_name.is_empty() {
        st.father_name.as_str()
    } else if !st.mother_name.is_empty() {
        st.mother_name.as_str()
    } else {
        "Phụ huynh"
    };
    let mut zalo_msg = format!(
        "Kính gửi gia đình ({}) của em {} (Mã SV: {}, Lớp {}). Tôi là {} - GVCN lớp {} (ĐT: {}). Tính từ đầu học kỳ đến nay, em đã nghỉ {} buổi",
        parent_call, st.name, st.code, cls.name, cls.teacher_name, cls.name, cls.teacher_phone, st.absent_count
    );
    if st.has_ban_risk {
        zalo_msg.push_str(&format!(
            " (CẢNH BÁO nguy cơ cấm thi môn: {})",
            st.ban_risk_subjects
        ));
    }
    zalo_msg.push_str(". Rất mong gia đình phối hợp cùng GVCN đôn đốc việc học tập của em.");

    let profile = StudentRowDto {
        id: st.id,
        code: st.code.clone(),
        name: st.name.clone(),
        birthday: st.birthday.clone(),
        gender: if st.gender == "female" { "Nữ" } else { "Nam" }.to_string(),
        phone: st.phone.clone(),
        student_email: st.student_email.clone(),
        father_name: st.father_name.clone(),
        father_phone: st.father_phone.clone(),
        father_career: st.father_career.clone(),
        father_zalo_url: make_zalo_url(&st.father_phone),
        mother_name: st.mother_name.clone(),
        mother_phone: st.mother_phone.clone(),
        mother_career: st.mother_career.clone(),
        mother_zalo_url: make_zalo_url(&st.mother_phone),
        family_note: st.family_note.clone(),
        address: st.address.clone(),
        place_of_birth: st.place_of_birth.clone(),
        primary_parent_phone,
        zalo_url,
        zalo_message: zalo_msg,
        class_role: st.class_role.clone(),
        role_label: role_label(&st.class_role).to_string(),
        study_status: st.study_status.clone(),
        total_schedules: st.total_schedules,
        taught_schedules: st.taught_schedules,
        absent_semester: st.absent_count,
        excused_semester: st.excused_count,
        late_semester: st.late_count,
        attendance_rate: p_sem.rate,
        present_today: p_today.present,
        absent_today: p_today.absent,
        present_week: p_week.present,
        absent_week: p_week.absent,
        present_month: p_month.present,
        absent_month: p_month.absent,
        period_absent: p_month.absent,
        period_excused: p_month.excused,
        period_late: p_month.late,
        period_present: p_month.present,
        period_missed_subjects: String::new(),
        missed_subjects_summary: st.missed_subjects_summary.clone(),
        max_subject_absence_rate: st.max_subject_absence_rate,
        has_ban_risk: st.has_ban_risk,
        ban_risk_subjects: st.ban_risk_subjects.clone(),
        tuition_status: st.current_tuition_status.clone(),
        tuition_label: tuition_label(&st.current_tuition_status).to_string(),
        tuition_reason: st.tuition_note.clone(),
        parent_contacted: st.parent_contacted,
        last_contact_note: st.last_contact_note.clone(),
        note: st.note.clone(),
        alert_level: alert_level.to_string(),
        alert_rank,
        alert_label: alert_lbl.to_string(),
        scores_summary: st.scores_summary.clone(),
        avg_score: st.avg_score,
    };

    Ok(StudentDetailPayload {
        profile,
        class_name: cls.name,
        identified_number: st.identified_number,
        hometown: st.hometown,
        high_school: st.high_school,
        email: st.email,
        periods: PeriodSummary4 {
            today: p_today,
            week: p_week,
            month: p_month,
            semester: p_sem,
        },
        by_month,
        by_week,
        subjects_attendance,
        scores,
        lines: lines_dto,
        tuitions,
        contact_logs,
        conducts,
    })
}
