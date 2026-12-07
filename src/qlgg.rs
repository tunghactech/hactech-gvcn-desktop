use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Utc};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, COOKIE};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use crate::db::Database;
use crate::models::*;

pub fn vn_offset() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).unwrap()
}

pub fn today_vn() -> NaiveDate {
    Utc::now().with_timezone(&vn_offset()).date_naive()
}

pub fn now_vn_str() -> String {
    Utc::now()
        .with_timezone(&vn_offset())
        .format("%d/%m/%Y %H:%M")
        .to_string()
}

pub fn parse_iso_to_vn_date(iso: &str) -> Option<NaiveDate> {
    if iso.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
        return Some(dt.with_timezone(&vn_offset()).date_naive());
    }
    // Fallback YYYY-MM-DD
    if iso.len() >= 10 {
        if let Ok(d) = NaiveDate::parse_from_str(&iso[..10], "%Y-%m-%d") {
            return Some(d);
        }
    }
    None
}

fn build_client(token: Option<&str>) -> Result<reqwest::Client> {
    let mut headers = HeaderMap::new();
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/json, text/plain, */*"),
    );
    if let Some(tk) = token {
        let val = format!("Bearer {}", tk);
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&val).context("Token không hợp lệ")?,
        );
        let cookie_val = format!("token={}", tk);
        if let Ok(cv) = HeaderValue::from_str(&cookie_val) {
            headers.insert(COOKIE, cv);
        }
    }
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .default_headers(headers)
        .timeout(Duration::from_secs(35))
        .build()?;
    Ok(client)
}

fn val_str(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn val_i64(v: &Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| {
            x.as_i64()
                .or_else(|| x.as_u64().map(|u| u as i64))
                .or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
        })
        .unwrap_or(0)
}

fn val_f64(v: &Value, key: &str) -> f64 {
    v.get(key)
        .and_then(|x| {
            x.as_f64()
                .or_else(|| x.as_i64().map(|i| i as f64))
                .or_else(|| x.as_str().and_then(|s| s.parse::<f64>().ok()))
        })
        .unwrap_or(0.0)
}

#[derive(Debug, Default, Clone)]
struct MidtermEntry {
    subject_code: String,
    subject_name: String,
    has_t: bool,
    t_val: f64,
    has_p: bool,
    p_val: f64,
    note: String,
}

pub async fn sync_from_qlgg(
    db: &Database,
    base_url: &str,
    username: &str,
    password: &str,
    saved_token: Option<&str>,
    remember_password: bool,
    requested_semester_id: Option<i64>,
    only_class_id: Option<i64>,
) -> Result<SyncResult> {
    let base = base_url.trim_end_matches('/');
    let prev_acc = db.get_account().ok();

    // 1. Thử tái sử dụng Cookie/Token đã lưu nếu cùng tài khoản & còn hạn; ngược lại đăng nhập mới
    let mut token = String::new();
    let mut my_uid = prev_acc.as_ref().map(|a| a.qlgg_user_id).unwrap_or(0);
    let mut my_full_name = prev_acc.as_ref().map(|a| a.full_name.clone()).unwrap_or_default();
    let mut my_role_key = prev_acc.as_ref().map(|a| a.role_key.clone()).unwrap_or_default();
    let mut my_phone = prev_acc.as_ref().map(|a| a.phone.clone()).unwrap_or_default();

    let can_reuse_cookie = saved_token
        .filter(|t| !t.is_empty())
        .is_some()
        && prev_acc
            .as_ref()
            .map(|a| a.username.eq_ignore_ascii_case(username.trim()) && a.qlgg_user_id > 0)
            .unwrap_or(false);

    if can_reuse_cookie {
        if let Some(tk) = saved_token {
            if let Ok(test_client) = build_client(Some(tk)) {
                let probe_url = format!("{}/api/v1/homeroom-classes/getAll", base);
                if let Ok(resp) = test_client.get(&probe_url).query(&[("pageSize", "1")]).send().await {
                    if resp.status().is_success() {
                        token = tk.to_string();
                    }
                }
            }
        }
    }

    if token.is_empty() {
        if username.trim().is_empty() || password.is_empty() {
            return Err(anyhow!("Phiên đăng nhập đã hết hạn hoặc chưa nhập mật khẩu. Vui lòng nhập Tài khoản và Mật khẩu QLGG."));
        }
        let anon_client = build_client(None)?;
        let login_url = format!("{}/api/v1/login", base);
        let login_resp = anon_client
            .post(&login_url)
            .json(&serde_json::json!({
                "username": username.trim(),
                "password": password,
            }))
            .send()
            .await
            .with_context(|| format!("Không thể kết nối tới cổng QLGG ({})", base))?;

        if !login_resp.status().is_success() {
            return Err(anyhow!(
                "Cổng QLGG trả về lỗi HTTP {} khi đăng nhập.",
                login_resp.status()
            ));
        }

        let login_js: Value = login_resp
            .json()
            .await
            .context("Phản hồi đăng nhập QLGG không phải JSON hợp lệ")?;

        if val_i64(&login_js, "code") != 200 {
            let msg = val_str(&login_js, "message");
            return Err(anyhow!(
                "Đăng nhập QLGG thất bại ({}): {}",
                username,
                if msg.is_empty() { "Sai tài khoản hoặc mật khẩu" } else { &msg }
            ));
        }

        let data = login_js
            .get("data")
            .ok_or_else(|| anyhow!("Thiếu trường data trong phản hồi đăng nhập QLGG"))?;
        token = val_str(data, "token");
        if token.is_empty() {
            return Err(anyhow!("Không nhận được JWT token từ QLGG."));
        }

        let user_obj = data.get("user").cloned().unwrap_or(Value::Null);
        my_uid = val_i64(&user_obj, "id");
        my_full_name = val_str(&user_obj, "name");
        my_role_key = val_str(&user_obj, "roleKey");
        my_phone = val_str(&user_obj, "phone");
    }

    let client = build_client(Some(&token))?;

    // 2. Lấy danh sách học kỳ
    let semesters = fetch_semesters(&client, base).await.unwrap_or_default();
    if !semesters.is_empty() {
        let _ = db.replace_semesters(&semesters);
    }
    let stored_sems = if semesters.is_empty() {
        db.list_semesters().unwrap_or_default()
    } else {
        semesters
    };

    let selected_sem = if let Some(req_sid) = requested_semester_id.filter(|&x| x > 0) {
        stored_sems.iter().find(|s| s.id == req_sid).cloned()
    } else {
        stored_sems
            .iter()
            .find(|s| s.is_current)
            .cloned()
            .or_else(|| stored_sems.first().cloned())
    };
    let sem_id = selected_sem.as_ref().map(|s| s.id).unwrap_or(23);
    let sem_name = selected_sem
        .as_ref()
        .map(|s| s.name.clone())
        .unwrap_or_else(|| format!("Học kỳ {}", sem_id));
    let sem_school_year = selected_sem
        .as_ref()
        .map(|s| s.school_year.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "2026-2027".to_string());

    // 3. Lấy danh sách lớp chủ nhiệm từ QLGG
    let hr_url = format!("{}/api/v1/homeroom-classes/getAll", base);
    let hr_js: Value = client
        .get(&hr_url)
        .query(&[("pageSize", "200")])
        .send()
        .await
        .context("Lỗi tải danh sách lớp chủ nhiệm")?
        .json()
        .await
        .unwrap_or(Value::Null);

    let all_hr: Vec<Value> = hr_js
        .get("data")
        .and_then(|d| d.get("data").or(Some(d)))
        .and_then(|a| a.as_array())
        .cloned()
        .unwrap_or_default();

    let target_classes: Vec<Value> = if let Some(cid) = only_class_id {
        all_hr
            .into_iter()
            .filter(|c| val_i64(c, "id") == cid)
            .collect()
    } else {
        all_hr
            .into_iter()
            .filter(|c| {
                let tid = val_i64(c, "teacherId");
                let nested_tid = c.get("teacher").map(|t| val_i64(t, "id")).unwrap_or(0);
                tid == my_uid || nested_tid == my_uid
            })
            .collect()
    };

    if target_classes.is_empty() {
        let msg = format!(
            "Đăng nhập thành công ({}), nhưng không tìm thấy lớp GVCN nào được phân công cho tài khoản {}.",
            my_full_name, username
        );
        let acc = AccountConfig {
            base_url: base.to_string(),
            username: username.trim().to_string(),
            password: password.to_string(),
            auth_token: token.clone(),
            remember_password,
            qlgg_user_id: my_uid,
            full_name: my_full_name,
            role_key: my_role_key,
            phone: my_phone,
            selected_semester_id: sem_id,
            selected_semester_name: sem_name,
            last_sync_at: now_vn_str(),
            last_sync_status: "warning".to_string(),
            last_sync_message: msg.clone(),
        };
        db.save_account(&acc)?;
        return Ok(SyncResult {
            status: "warning".to_string(),
            classes: 0,
            students: 0,
            attendance_lines: 0,
            message: msg,
        });
    }

    // 4. Tải toàn bộ danh sách sinh viên (phân trang) và nhóm theo classId
    let all_students_raw = fetch_all_students(&client, base).await?;
    let mut students_by_cid: HashMap<i64, Vec<Value>> = HashMap::new();
    for s in all_students_raw {
        let cid = val_i64(&s, "classId");
        students_by_cid.entry(cid).or_default().push(s);
    }

    // Tải trước danh sách lectureClasses cho điểm giữa kỳ (dùng chung cho tất cả lớp)
    let lc_all = fetch_lecture_classes_for_score(&client, base, sem_id)
        .await
        .unwrap_or_default();

    let mut synced_classes = 0usize;
    let mut synced_students = 0usize;
    let mut synced_lines = 0usize;
    let now_str = now_vn_str();

    for hc in target_classes {
        let q_cid = val_i64(&hc, "id");
        let c_code_raw = val_str(&hc, "code");
        let c_name_raw = val_str(&hc, "name");
        let c_name = if !c_name_raw.is_empty() {
            c_name_raw
        } else if !c_code_raw.is_empty() {
            c_code_raw.clone()
        } else {
            format!("Lớp {}", q_cid)
        };
        let c_code = if !c_code_raw.is_empty() {
            c_code_raw
        } else {
            c_name.clone()
        };

        let t_obj = hc.get("teacher").cloned().unwrap_or(Value::Null);
        let t_uid = {
            let id1 = val_i64(&hc, "teacherId");
            if id1 > 0 {
                id1
            } else {
                let id2 = val_i64(&t_obj, "id");
                if id2 > 0 { id2 } else { my_uid }
            }
        };
        let t_name = {
            let n1 = val_str(&t_obj, "name");
            if !n1.is_empty() {
                n1
            } else if !my_full_name.is_empty() {
                my_full_name.clone()
            } else {
                "GVCN".to_string()
            }
        };
        let t_phone = {
            let p1 = val_str(&t_obj, "phone");
            if !p1.is_empty() { p1 } else { my_phone.clone() }
        };

        let raw_stus = students_by_cid.get(&q_cid).cloned().unwrap_or_default();

        // Suy ra Khóa (K16, K17, K18...)
        let mut course_name = raw_stus
            .first()
            .and_then(|s| s.get("course"))
            .map(|c| val_str(c, "code"))
            .unwrap_or_default();
        if course_name.is_empty() {
            let upper = c_code.to_uppercase();
            for token in ["K20", "K19", "K18", "K17", "K16", "K15", "K14"] {
                if upper.contains(token) {
                    course_name = token.to_string();
                    break;
                }
            }
        }
        let short_name = if !course_name.is_empty() {
            c_code.replace(&course_name, "").trim().to_string()
        } else {
            c_code.clone()
        };
        let is_active = !raw_stus.is_empty() && course_name != "K14" && course_name != "K15";

        let cls_rec = GvcnClass {
            id: q_cid,
            name: c_name.clone(),
            code: c_code,
            short_name,
            course_name: course_name.clone(),
            academic_year: sem_school_year.clone(),
            semester_id: sem_id,
            teacher_qlgg_id: t_uid,
            teacher_name: t_name,
            teacher_phone: t_phone,
            co_teacher_name: String::new(),
            co_teacher_phone: String::new(),
            is_active,
            last_sync_at: now_str.clone(),
            notes: String::new(),
        };
        db.upsert_class(&cls_rec)?;
        synced_classes += 1;

        if raw_stus.is_empty() {
            continue;
        }

        // 5a. Điểm danh tổng hợp + chi tiết từng buổi của lớp
        let att_by_code = fetch_attendance_all_stats(&client, base, q_cid, sem_id)
            .await
            .unwrap_or_default();

        // 5b. Bảng điểm cuối kỳ của lớp
        let (subj_meta_by_id, score_by_code) = fetch_all_scores_in_class(&client, base, q_cid, sem_id)
            .await
            .unwrap_or_default();

        // 5c. Điểm giữa kỳ từ lectureClasses
        let midterm_by_code =
            fetch_midterm_scores_for_class(&client, base, &c_name, &raw_stus, &lc_all)
                .await
                .unwrap_or_default();

        for s_raw in raw_stus {
            let q_sid = val_i64(&s_raw, "id");
            if q_sid <= 0 {
                continue;
            }
            let s_code = val_str(&s_raw, "code");
            let fname = val_str(&s_raw, "firstname");
            let lname = val_str(&s_raw, "lastname");
            let fullname = {
                let full = format!("{} {}", fname, lname).trim().to_string();
                if full.is_empty() { s_code.clone() } else { full }
            };

            let birthday = parse_iso_to_vn_date(&val_str(&s_raw, "birthday"))
                .map(|d| d.format("%d/%m/%Y").to_string())
                .unwrap_or_default();

            let gender_raw = val_str(&s_raw, "gender").to_uppercase();
            let gender = if gender_raw == "FEMALE" || gender_raw == "NỮ" || gender_raw == "NU" {
                "female".to_string()
            } else {
                "male".to_string()
            };

            let rels = s_raw
                .get("relationships")
                .and_then(|r| r.as_array())
                .cloned()
                .unwrap_or_default();
            let (f_name, f_phone, f_career) = extract_rel(&rels, 0);
            let (m_name, m_phone, m_career) = extract_rel(&rels, 1);

            let high_school = s_raw
                .get("other")
                .map(|o| val_str(o, "high_school"))
                .unwrap_or_default();

            let att_info = att_by_code.get(&s_code);
            let subj_abs_arr = att_info
                .and_then(|a| a.get("subjectAbsences"))
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();

            let mut missed_parts = Vec::new();
            let mut ban_risks = Vec::new();
            let mut max_rate = 0.0f64;
            let mut subj_stats_list = Vec::new();

            for sa in &subj_abs_arr {
                let rate = val_f64(sa, "absenceRate");
                let n_abs = val_i64(sa, "numOfAbsences") as i32;
                let tot_s = val_i64(sa, "totalSchedules") as i32;
                let scode = val_str(sa, "subjectCode");
                let sname = {
                    let sn = val_str(sa, "subjectName");
                    if sn.is_empty() { scode.clone() } else { sn }
                };
                if rate > max_rate {
                    max_rate = rate;
                }
                if n_abs > 0 {
                    missed_parts.push(format!("{} ({}/{})", sname, n_abs, tot_s));
                }
                if rate >= 20.0 {
                    ban_risks.push(format!("{} ({}/{} = {:.0}%)", sname, n_abs, tot_s, rate));
                }
                subj_stats_list.push(SubjectStat {
                    student_id: q_sid,
                    class_id: q_cid,
                    semester_id: sem_id,
                    subject_code: scode,
                    subject_name: sname,
                    total_schedules: tot_s,
                    num_absences: n_abs,
                    absence_rate: (rate * 10.0).round() / 10.0,
                    is_ban_risk: rate >= 20.0,
                });
            }

            // Attendance lines
            let mut att_lines_list = Vec::new();
            if let Some(ai) = att_info {
                let buckets = [
                    ("absent", "absenceDetail"),
                    ("excused", "permissionDetail"),
                    ("late", "lateDetail"),
                    ("present", "presenceDetail"),
                ];
                let mut seen_keys: HashSet<(String, String, String, String)> = HashSet::new();
                for (st_type, field_name) in buckets {
                    if let Some(arr) = ai.get(field_name).and_then(|x| x.as_array()) {
                        for d_item in arr {
                            let d_date = match parse_iso_to_vn_date(&val_str(d_item, "date")) {
                                Some(d) => d,
                                None => continue,
                            };
                            let date_iso = d_date.format("%Y-%m-%d").to_string();
                            let month_code = d_date.format("%Y-%m").to_string();
                            let week_label = format!("Tuần {}", d_date.iso_week().week());
                            let p_obj = d_item.get("period").cloned().unwrap_or(Value::Null);
                            let p_start = val_str(&p_obj, "startPeriodName");
                            let p_end = val_str(&p_obj, "endPeriodName");
                            let period_text = format!("{} - {}", p_start, p_end)
                                .trim_matches(|c| c == ' ' || c == '-')
                                .to_string();
                            let s_name = {
                                let sn = val_str(d_item, "subjectName");
                                if sn.is_empty() { "Khác".to_string() } else { sn }
                            };
                            let lecturer = val_str(d_item, "lecturer");
                            let key = (
                                date_iso.clone(),
                                s_name.clone(),
                                period_text.clone(),
                                st_type.to_string(),
                            );
                            if seen_keys.insert(key) {
                                att_lines_list.push(AttendanceLine {
                                    id: 0,
                                    student_id: q_sid,
                                    class_id: q_cid,
                                    semester_id: sem_id,
                                    date: date_iso,
                                    month_code,
                                    week_label,
                                    subject_name: s_name,
                                    lecturer,
                                    period_text,
                                    status: st_type.to_string(),
                                });
                            }
                        }
                    }
                }
            }

            // Scores (Final + Midterm)
            let sc_list = score_by_code.get(&s_code).cloned().unwrap_or_default();
            let mt_map = midterm_by_code.get(&s_code).cloned().unwrap_or_default();
            let mut score_records = Vec::new();
            let mut seen_subj_keys: HashSet<String> = HashSet::new();

            let mut passed_cnt = 0usize;
            for sc_item in &sc_list {
                let sid_ref = val_str(sc_item, "subjectId");
                let sm = subj_meta_by_id.get(&sid_ref);
                let scode = sm
                    .map(|m| val_str(m, "code"))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| sid_ref.clone());
                let sname = sm
                    .map(|m| val_str(m, "name"))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| scode.clone());

                let mt_ent = mt_map
                    .get(&sid_ref)
                    .or_else(|| mt_map.get(&scode))
                    .or_else(|| mt_map.values().find(|v| v.subject_name == sname));

                let t_sc = sc_item.get("theoretical_score").and_then(|x| x.as_f64());
                let p_sc = sc_item.get("practical_score").and_then(|x| x.as_f64());
                let f_sc = sc_item.get("subject_score").and_then(|x| x.as_f64());
                let has_fin = f_sc.map(|v| v > 0.0).unwrap_or(false)
                    || t_sc.map(|v| v > 0.0).unwrap_or(false)
                    || p_sc.map(|v| v > 0.0).unwrap_or(false);
                let passed_t = sc_item
                    .get("passed_theory")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(true);
                let passed_p = sc_item
                    .get("passed_practice")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(true);
                if has_fin && passed_t && passed_p {
                    passed_cnt += 1;
                }

                seen_subj_keys.insert(scode.clone());
                seen_subj_keys.insert(sname.clone());

                score_records.push(StudentScore {
                    student_id: q_sid,
                    class_id: q_cid,
                    semester_id: sem_id,
                    subject_code: scode,
                    subject_name: sname,
                    midterm_theory_score: mt_ent.filter(|m| m.has_t).map(|m| m.t_val),
                    midterm_practice_score: mt_ent.filter(|m| m.has_p).map(|m| m.p_val),
                    midterm_note: mt_ent.map(|m| m.note.clone()).unwrap_or_default(),
                    theoretical_score: if has_fin { t_sc } else { None },
                    practical_score: if has_fin { p_sc } else { None },
                    subject_score: if has_fin { f_sc } else { None },
                    has_final_score: has_fin,
                    passed_theory: passed_t,
                    passed_practice: passed_p,
                    num_retesting: val_i64(sc_item, "num_retesting") as i32,
                });
            }

            // Các môn chỉ có điểm giữa kỳ
            for (k_mt, mt_ent) in &mt_map {
                let m_scode = if mt_ent.subject_code.is_empty() {
                    k_mt.clone()
                } else {
                    mt_ent.subject_code.clone()
                };
                let m_sname = if mt_ent.subject_name.is_empty() {
                    m_scode.clone()
                } else {
                    mt_ent.subject_name.clone()
                };
                if seen_subj_keys.contains(&m_scode) || seen_subj_keys.contains(&m_sname) {
                    continue;
                }
                score_records.push(StudentScore {
                    student_id: q_sid,
                    class_id: q_cid,
                    semester_id: sem_id,
                    subject_code: m_scode,
                    subject_name: m_sname,
                    midterm_theory_score: if mt_ent.has_t { Some(mt_ent.t_val) } else { None },
                    midterm_practice_score: if mt_ent.has_p { Some(mt_ent.p_val) } else { None },
                    midterm_note: mt_ent.note.clone(),
                    theoretical_score: None,
                    practical_score: None,
                    subject_score: None,
                    has_final_score: false,
                    passed_theory: true,
                    passed_practice: true,
                    num_retesting: 0,
                });
            }

            // Tính điểm TB & tóm tắt điểm
            let mut avg_vals = Vec::new();
            for sc in &score_records {
                if sc.has_final_score {
                    if let Some(v) = sc.subject_score {
                        avg_vals.push(v);
                    }
                } else if let Some(v) = sc.midterm_theory_score {
                    avg_vals.push(v);
                }
            }
            let avg_score = if avg_vals.is_empty() {
                0.0
            } else {
                let s: f64 = avg_vals.iter().sum();
                ((s / avg_vals.len() as f64) * 10.0).round() / 10.0
            };

            let mt_cnt = mt_map.values().filter(|v| v.has_t || v.has_p).count();
            let mut parts_sc = Vec::new();
            if mt_cnt > 0 {
                parts_sc.push(format!("Giữa kỳ: {} môn", mt_cnt));
            }
            if passed_cnt > 0 {
                parts_sc.push(format!("Tổng kết đạt: {}/{}", passed_cnt, sc_list.len()));
            } else if !sc_list.is_empty() {
                parts_sc.push(format!("{} môn học kỳ", sc_list.len()));
            }
            let scores_summary = parts_sc.join(" | ");

            let raw_status = {
                let st = val_str(&s_raw, "status").to_uppercase();
                if st.is_empty() { "ACTIVATED".to_string() } else { st }
            };
            let study_status = if course_name == "K14" || course_name == "K15" {
                "graduated".to_string()
            } else if raw_status == "DELETED" || raw_status == "DROPPED" {
                "dropped".to_string()
            } else {
                "studying".to_string()
            };

            let address = {
                let a = val_str(&s_raw, "address");
                if !a.is_empty() { a } else { val_str(&s_raw, "hometown") }
            };

            let stu_rec = StudentRecord {
                id: q_sid,
                class_id: q_cid,
                code: s_code,
                name: fullname,
                firstname: fname,
                lastname: lname,
                birthday,
                gender,
                ethnic: {
                    let e = val_str(&s_raw, "ethnic");
                    if e.is_empty() { "Kinh".to_string() } else { e }
                },
                identified_number: val_str(&s_raw, "identifiedNumber"),
                place_of_birth: val_str(&s_raw, "placeOfBirth"),
                hometown: val_str(&s_raw, "hometown"),
                address,
                high_school,
                high_school_grad_year: val_i64(&s_raw, "highSchoolGradYear") as i32,
                phone: val_str(&s_raw, "phone"),
                email: val_str(&s_raw, "email"),
                student_email: val_str(&s_raw, "studentEmail"),
                father_name: f_name,
                father_phone: f_phone,
                father_career: f_career,
                mother_name: m_name,
                mother_phone: m_phone,
                mother_career: m_career,
                family_note: String::new(),
                status: raw_status,
                study_status,
                class_role: "student".to_string(),
                total_schedules: att_info.map(|a| val_i64(a, "totalSchedules") as i32).unwrap_or(0),
                taught_schedules: att_info.map(|a| val_i64(a, "taughtSchedules") as i32).unwrap_or(0),
                absent_count: att_info.map(|a| val_i64(a, "numOfAbsences") as i32).unwrap_or(0),
                excused_count: att_info.map(|a| val_i64(a, "numOfHadPermis") as i32).unwrap_or(0),
                late_count: att_info.map(|a| val_i64(a, "numOfLate") as i32).unwrap_or(0),
                missed_subjects_summary: missed_parts.into_iter().take(5).collect::<Vec<_>>().join(", "),
                max_subject_absence_rate: (max_rate * 10.0).round() / 10.0,
                has_ban_risk: max_rate >= 20.0,
                ban_risk_subjects: ban_risks.join(", "),
                current_tuition_status: "paid".to_string(),
                tuition_note: String::new(),
                parent_contacted: false,
                last_contact_note: String::new(),
                note: String::new(),
                scores_summary,
                avg_score,
            };

            db.upsert_student_preserving_manual(&stu_rec)?;
            db.replace_student_subject_stats(q_sid, sem_id, &subj_stats_list)?;
            synced_lines += att_lines_list.len();
            db.replace_student_attendance(q_sid, sem_id, &att_lines_list)?;
            db.replace_student_scores(q_sid, sem_id, &score_records)?;
            synced_students += 1;
        }
    }

    let msg = format!(
        "Đồng bộ thành công ({}): {} lớp GVCN, {} sinh viên, {} lượt điểm danh.",
        sem_name, synced_classes, synced_students, synced_lines
    );

    let acc = AccountConfig {
        base_url: base.to_string(),
        username: username.trim().to_string(),
        password: password.to_string(),
        auth_token: token,
        remember_password,
        qlgg_user_id: my_uid,
        full_name: my_full_name,
        role_key: my_role_key,
        phone: my_phone,
        selected_semester_id: sem_id,
        selected_semester_name: sem_name,
        last_sync_at: now_str,
        last_sync_status: "success".to_string(),
        last_sync_message: msg.clone(),
    };
    db.save_account(&acc)?;

    Ok(SyncResult {
        status: "success".to_string(),
        classes: synced_classes,
        students: synced_students,
        attendance_lines: synced_lines,
        message: msg,
    })
}

fn extract_rel(rels: &[Value], idx: usize) -> (String, String, String) {
    if let Some(r) = rels.get(idx) {
        let name = val_str(r, "fullname");
        let phone = r
            .get("phone")
            .and_then(|p| {
                p.as_array()
                    .and_then(|arr| arr.first())
                    .and_then(|x| x.as_str())
                    .or_else(|| p.as_str())
            })
            .unwrap_or("")
            .trim()
            .to_string();
        let career = val_str(r, "career");
        (name, phone, career)
    } else {
        (String::new(), String::new(), String::new())
    }
}

async fn fetch_semesters(client: &reqwest::Client, base: &str) -> Result<Vec<SemesterInfo>> {
    let url = format!("{}/api/v1/semesters", base);
    let resp = client.get(&url).query(&[("pageSize", "50")]).send().await?;
    if !resp.status().is_success() {
        return Ok(Vec::new());
    }
    let js: Value = resp.json().await.unwrap_or(Value::Null);
    let arr = js
        .get("data")
        .and_then(|d| d.get("data").or(Some(d)))
        .and_then(|a| a.as_array())
        .cloned()
        .unwrap_or_default();

    let today = today_vn();
    let mut out = Vec::new();
    for item in arr {
        let id = val_i64(&item, "id");
        if id <= 0 {
            continue;
        }
        let name = val_str(&item, "name");
        let code = val_str(&item, "code");
        let school_year = val_str(&item, "schoolYear");
        let start_d = parse_iso_to_vn_date(&val_str(&item, "startDate"));
        let end_d = parse_iso_to_vn_date(&val_str(&item, "endDate"));
        let is_current = match (start_d, end_d) {
            (Some(s), Some(e)) => today >= s && today <= e,
            _ => false,
        };
        out.push(SemesterInfo {
            id,
            name: if name.is_empty() { code.clone() } else { name },
            code,
            school_year,
            start_date: start_d.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
            end_date: end_d.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
            is_current,
        });
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    if !out.iter().any(|s| s.is_current) {
        if let Some(first) = out.first_mut() {
            first.is_current = true;
        }
    }
    Ok(out)
}

async fn fetch_all_students(client: &reqwest::Client, base: &str) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    let mut seen: HashSet<i64> = HashSet::new();
    let mut page = 0usize;
    loop {
        let url = format!("{}/api/v1/students", base);
        let resp = client
            .get(&url)
            .query(&[("pageSize", "3000"), ("page", &page.to_string())])
            .send()
            .await
            .context("Lỗi tải danh sách sinh viên từ QLGG")?;
        if !resp.status().is_success() {
            break;
        }
        let js: Value = resp.json().await.unwrap_or(Value::Null);
        let d = js.get("data").cloned().unwrap_or(Value::Null);
        let batch = d
            .get("data")
            .and_then(|x| x.as_array())
            .or_else(|| d.as_array())
            .cloned()
            .unwrap_or_default();
        if batch.is_empty() {
            break;
        }
        let batch_len = batch.len();
        let mut added = 0usize;
        for item in batch {
            let sid = val_i64(&item, "id");
            if sid > 0 && seen.insert(sid) {
                all.push(item);
                added += 1;
            }
        }
        let total = val_i64(&d, "total") as usize;
        if added == 0 || (total > 0 && all.len() >= total) || batch_len < 3000 {
            break;
        }
        page += 1;
    }
    Ok(all)
}

async fn fetch_attendance_all_stats(
    client: &reqwest::Client,
    base: &str,
    class_id: i64,
    semester_id: i64,
) -> Result<HashMap<String, Value>> {
    let url = format!("{}/api/v1/homeroom-classes/attendanceAllStats", base);
    let resp = client
        .get(&url)
        .query(&[
            ("classId", class_id.to_string()),
            ("semesterId", semester_id.to_string()),
        ])
        .send()
        .await?;
    if !resp.status().is_success() {
        return Ok(HashMap::new());
    }
    let js: Value = resp.json().await.unwrap_or(Value::Null);
    let d = js.get("data").cloned().unwrap_or(Value::Null);
    let arr = d
        .get("data")
        .and_then(|x| x.as_array())
        .or_else(|| d.as_array())
        .cloned()
        .unwrap_or_default();
    let mut map = HashMap::new();
    for item in arr {
        let code = val_str(&item, "code");
        if !code.is_empty() {
            map.insert(code, item);
        }
    }
    Ok(map)
}

async fn fetch_all_scores_in_class(
    client: &reqwest::Client,
    base: &str,
    class_id: i64,
    semester_id: i64,
) -> Result<(HashMap<String, Value>, HashMap<String, Vec<Value>>)> {
    let url = format!("{}/api/v1/homeroom-classes/getAllScoreInClass", base);
    let resp = client
        .get(&url)
        .query(&[
            ("classId", class_id.to_string()),
            ("semesterId", semester_id.to_string()),
        ])
        .send()
        .await?;
    if !resp.status().is_success() {
        return Ok((HashMap::new(), HashMap::new()));
    }
    let js: Value = resp.json().await.unwrap_or(Value::Null);
    let sd = js.get("data").cloned().unwrap_or(Value::Null);
    let mut subj_meta = HashMap::new();
    if let Some(subs) = sd.get("subjects").and_then(|x| x.as_array()) {
        for sub in subs {
            let sid = val_str(sub, "_id");
            if !sid.is_empty() {
                subj_meta.insert(sid, sub.clone());
            }
        }
    }
    let mut score_by_code = HashMap::new();
    if let Some(stus) = sd.get("students").and_then(|x| x.as_array()) {
        for st in stus {
            let code = val_str(st, "code");
            if !code.is_empty() {
                let fin = st
                    .get("final_scores")
                    .and_then(|x| x.as_array())
                    .cloned()
                    .unwrap_or_default();
                score_by_code.insert(code, fin);
            }
        }
    }
    Ok((subj_meta, score_by_code))
}

async fn fetch_lecture_classes_for_score(
    client: &reqwest::Client,
    base: &str,
    semester_id: i64,
) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    for pg in 0..10 {
        let url = format!("{}/api/v1/lectureClasses/list-for-enter-score", base);
        let resp = client
            .get(&url)
            .query(&[
                ("semesterId", semester_id.to_string()),
                ("pageSize", "200".to_string()),
                ("page", pg.to_string()),
            ])
            .send()
            .await?;
        if !resp.status().is_success() {
            break;
        }
        let js: Value = resp.json().await.unwrap_or(Value::Null);
        let batch = js
            .get("data")
            .and_then(|d| d.get("data"))
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default();
        if batch.is_empty() {
            break;
        }
        let len = batch.len();
        all.extend(batch);
        if len < 200 {
            break;
        }
    }
    Ok(all)
}

async fn fetch_midterm_scores_for_class(
    client: &reqwest::Client,
    base: &str,
    class_name: &str,
    raw_stus: &[Value],
    lc_all: &[Value],
) -> Result<HashMap<String, HashMap<String, MidtermEntry>>> {
    let raw_stu_ids: HashSet<String> = raw_stus
        .iter()
        .map(|s| val_str(s, "_id"))
        .filter(|x| !x.is_empty())
        .collect();

    let mut out: HashMap<String, HashMap<String, MidtermEntry>> = HashMap::new();

    for lc in lc_all {
        let lc_cls = lc.get("class").cloned().unwrap_or(Value::Null);
        let lc_cls_name = {
            let n = val_str(&lc_cls, "name");
            if !n.is_empty() { n } else { val_str(&lc_cls, "code") }
        };
        let lc_stu_ids: HashSet<String> = lc
            .get("studentIds")
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        if lc_cls_name != class_name && raw_stu_ids.is_disjoint(&lc_stu_ids) {
            continue;
        }
        let lc_code = val_str(lc, "code");
        if lc_code.is_empty() {
            continue;
        }

        let mid_info = lc.get("enter_mid_term_score_info").cloned().unwrap_or(Value::Null);
        let has_t = mid_info
            .get("turn_1_tscore")
            .map(|x| {
                x.get("value").and_then(|v| v.as_bool()).unwrap_or(false)
                    || !val_str(x, "status").is_empty()
            })
            .unwrap_or(false);
        let has_p = mid_info
            .get("turn_1_pscore")
            .map(|x| {
                x.get("value").and_then(|v| v.as_bool()).unwrap_or(false)
                    || !val_str(x, "status").is_empty()
            })
            .unwrap_or(false);

        let sub_obj = lc.get("subject").cloned().unwrap_or(Value::Null);
        let sub_id = {
            let s1 = val_str(lc, "subjectId");
            if !s1.is_empty() { s1 } else { val_str(&sub_obj, "_id") }
        };
        let sub_code = val_str(&sub_obj, "code");
        let sub_name = val_str(&sub_obj, "name");
        let key_ref = if !sub_id.is_empty() {
            sub_id
        } else if !sub_code.is_empty() {
            sub_code.clone()
        } else {
            sub_name.clone()
        };

        for (mtype, enabled) in [("theory", has_t), ("practice", has_p)] {
            if !enabled {
                continue;
            }
            let url = format!(
                "{}/api/v1/lectureClasses/{}/get-list-student-mid-term-score",
                base, lc_code
            );
            let resp = match client
                .get(&url)
                .query(&[("turn", "1"), ("type", mtype)])
                .send()
                .await
            {
                Ok(r) if r.status().is_success() => r,
                _ => continue,
            };
            let js: Value = resp.json().await.unwrap_or(Value::Null);
            let rows = js
                .get("data")
                .and_then(|d| d.get("data"))
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();

            for mrow in rows {
                let st_code = val_str(&mrow, "code");
                if st_code.is_empty() {
                    continue;
                }
                let sc_ent = match mrow
                    .get("score")
                    .and_then(|x| x.as_array())
                    .and_then(|a| a.first())
                {
                    Some(v) => v,
                    None => continue,
                };
                let entry = out
                    .entry(st_code)
                    .or_default()
                    .entry(key_ref.clone())
                    .or_insert_with(|| MidtermEntry {
                        subject_code: sub_code.clone(),
                        subject_name: sub_name.clone(),
                        ..Default::default()
                    });
                if mtype == "theory" {
                    if let Some(tv) = sc_ent.get("theoretical_score").and_then(|x| x.as_f64()) {
                        entry.has_t = true;
                        entry.t_val = tv;
                    }
                    let tn = val_str(sc_ent, "tnote");
                    if !tn.is_empty() {
                        entry.note = tn;
                    }
                } else {
                    if let Some(pv) = sc_ent.get("practical_score").and_then(|x| x.as_f64()) {
                        entry.has_p = true;
                        entry.p_val = pv;
                    }
                    let pn = val_str(sc_ent, "pnote");
                    if !pn.is_empty() {
                        entry.note = format!("{} {}", entry.note, pn).trim().to_string();
                    }
                }
            }
        }
    }

    Ok(out)
}
