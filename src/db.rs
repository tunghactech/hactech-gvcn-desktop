use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use directories::ProjectDirs;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::sync::Mutex;

use crate::models::*;

const SECRET_KEY: &[u8] = b"HACTECH_GVCN_DESKTOP_LOCAL_KEY_2026_V1";

pub fn encode_secret(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    let bytes: Vec<u8> = plain
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ SECRET_KEY[i % SECRET_KEY.len()])
        .collect();
    B64.encode(bytes)
}

pub fn decode_secret(encoded: &str) -> String {
    if encoded.is_empty() {
        return String::new();
    }
    match B64.decode(encoded) {
        Ok(bytes) => {
            let plain: Vec<u8> = bytes
                .iter()
                .enumerate()
                .map(|(i, b)| b ^ SECRET_KEY[i % SECRET_KEY.len()])
                .collect();
            String::from_utf8(plain).unwrap_or_default()
        }
        Err(_) => String::new(),
    }
}

pub struct Database {
    conn: Mutex<Connection>,
    pub db_path: PathBuf,
}

impl Database {
    pub fn open_default() -> Result<Self> {
        let data_dir = if let Some(proj) = ProjectDirs::from("vn", "HACTECH", "HactechGVCN") {
            proj.data_local_dir().to_path_buf()
        } else {
            std::env::current_dir()?.join("data")
        };
        std::fs::create_dir_all(&data_dir)
            .with_context(|| format!("Không thể tạo thư mục dữ liệu: {:?}", data_dir))?;
        let db_path = data_dir.join("hactech_gvcn.db");
        let conn = Connection::open(&db_path)
            .with_context(|| format!("Không thể mở CSDL SQLite: {:?}", db_path))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        let db = Self {
            conn: Mutex::new(conn),
            db_path,
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS account_config (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                base_url TEXT NOT NULL DEFAULT 'https://qlgg.hactech.edu.vn:8443',
                username TEXT NOT NULL DEFAULT '',
                password_enc TEXT NOT NULL DEFAULT '',
                auth_token_enc TEXT NOT NULL DEFAULT '',
                remember_password INTEGER NOT NULL DEFAULT 1,
                qlgg_user_id INTEGER NOT NULL DEFAULT 0,
                full_name TEXT NOT NULL DEFAULT '',
                role_key TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                selected_semester_id INTEGER NOT NULL DEFAULT 0,
                selected_semester_name TEXT NOT NULL DEFAULT '',
                last_sync_at TEXT NOT NULL DEFAULT '',
                last_sync_status TEXT NOT NULL DEFAULT 'draft',
                last_sync_message TEXT NOT NULL DEFAULT ''
            );

            INSERT OR IGNORE INTO account_config (id) VALUES (1);

            CREATE TABLE IF NOT EXISTS semesters (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                code TEXT NOT NULL DEFAULT '',
                school_year TEXT NOT NULL DEFAULT '',
                start_date TEXT NOT NULL DEFAULT '',
                end_date TEXT NOT NULL DEFAULT '',
                is_current INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS gvcn_classes (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                code TEXT NOT NULL DEFAULT '',
                short_name TEXT NOT NULL DEFAULT '',
                course_name TEXT NOT NULL DEFAULT '',
                academic_year TEXT NOT NULL DEFAULT '2026-2027',
                semester_id INTEGER NOT NULL DEFAULT 0,
                teacher_qlgg_id INTEGER NOT NULL DEFAULT 0,
                teacher_name TEXT NOT NULL DEFAULT '',
                teacher_phone TEXT NOT NULL DEFAULT '',
                co_teacher_name TEXT NOT NULL DEFAULT '',
                co_teacher_phone TEXT NOT NULL DEFAULT '',
                is_active INTEGER NOT NULL DEFAULT 1,
                last_sync_at TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS gvcn_students (
                id INTEGER PRIMARY KEY,
                class_id INTEGER NOT NULL,
                code TEXT NOT NULL,
                name TEXT NOT NULL,
                firstname TEXT NOT NULL DEFAULT '',
                lastname TEXT NOT NULL DEFAULT '',
                birthday TEXT NOT NULL DEFAULT '',
                gender TEXT NOT NULL DEFAULT 'male',
                ethnic TEXT NOT NULL DEFAULT 'Kinh',
                identified_number TEXT NOT NULL DEFAULT '',
                place_of_birth TEXT NOT NULL DEFAULT '',
                hometown TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                high_school TEXT NOT NULL DEFAULT '',
                high_school_grad_year INTEGER NOT NULL DEFAULT 0,
                phone TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                student_email TEXT NOT NULL DEFAULT '',
                father_name TEXT NOT NULL DEFAULT '',
                father_phone TEXT NOT NULL DEFAULT '',
                father_career TEXT NOT NULL DEFAULT '',
                mother_name TEXT NOT NULL DEFAULT '',
                mother_phone TEXT NOT NULL DEFAULT '',
                mother_career TEXT NOT NULL DEFAULT '',
                family_note TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'ACTIVATED',
                study_status TEXT NOT NULL DEFAULT 'studying',
                class_role TEXT NOT NULL DEFAULT 'student',
                total_schedules INTEGER NOT NULL DEFAULT 0,
                taught_schedules INTEGER NOT NULL DEFAULT 0,
                absent_count INTEGER NOT NULL DEFAULT 0,
                excused_count INTEGER NOT NULL DEFAULT 0,
                late_count INTEGER NOT NULL DEFAULT 0,
                missed_subjects_summary TEXT NOT NULL DEFAULT '',
                max_subject_absence_rate REAL NOT NULL DEFAULT 0.0,
                has_ban_risk INTEGER NOT NULL DEFAULT 0,
                ban_risk_subjects TEXT NOT NULL DEFAULT '',
                current_tuition_status TEXT NOT NULL DEFAULT 'paid',
                tuition_note TEXT NOT NULL DEFAULT '',
                parent_contacted INTEGER NOT NULL DEFAULT 0,
                last_contact_note TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                scores_summary TEXT NOT NULL DEFAULT '',
                avg_score REAL NOT NULL DEFAULT 0.0
            );
            CREATE INDEX IF NOT EXISTS idx_students_class ON gvcn_students(class_id);

            CREATE TABLE IF NOT EXISTS attendance_lines (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                student_id INTEGER NOT NULL,
                class_id INTEGER NOT NULL,
                semester_id INTEGER NOT NULL,
                date TEXT NOT NULL,
                month_code TEXT NOT NULL,
                week_label TEXT NOT NULL DEFAULT '',
                subject_name TEXT NOT NULL,
                lecturer TEXT NOT NULL DEFAULT '',
                period_text TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_att_class_date ON attendance_lines(class_id, date);
            CREATE INDEX IF NOT EXISTS idx_att_student ON attendance_lines(student_id);

            CREATE TABLE IF NOT EXISTS subject_stats (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                student_id INTEGER NOT NULL,
                class_id INTEGER NOT NULL,
                semester_id INTEGER NOT NULL,
                subject_code TEXT NOT NULL DEFAULT '',
                subject_name TEXT NOT NULL,
                total_schedules INTEGER NOT NULL DEFAULT 0,
                num_absences INTEGER NOT NULL DEFAULT 0,
                absence_rate REAL NOT NULL DEFAULT 0.0,
                is_ban_risk INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_subj_student ON subject_stats(student_id);

            CREATE TABLE IF NOT EXISTS student_scores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                student_id INTEGER NOT NULL,
                class_id INTEGER NOT NULL,
                semester_id INTEGER NOT NULL,
                subject_code TEXT NOT NULL DEFAULT '',
                subject_name TEXT NOT NULL,
                midterm_theory_score REAL,
                midterm_practice_score REAL,
                midterm_note TEXT NOT NULL DEFAULT '',
                theoretical_score REAL,
                practical_score REAL,
                subject_score REAL,
                has_final_score INTEGER NOT NULL DEFAULT 0,
                passed_theory INTEGER NOT NULL DEFAULT 1,
                passed_practice INTEGER NOT NULL DEFAULT 1,
                num_retesting INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_scores_student ON student_scores(student_id);

            CREATE TABLE IF NOT EXISTS tuition_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                class_id INTEGER NOT NULL,
                student_id INTEGER NOT NULL,
                month_code TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'paid',
                reason TEXT NOT NULL DEFAULT '',
                parent_contacted INTEGER NOT NULL DEFAULT 0,
                note TEXT NOT NULL DEFAULT '',
                UNIQUE(class_id, student_id, month_code)
            );
            CREATE INDEX IF NOT EXISTS idx_tuition_cls_month ON tuition_records(class_id, month_code);

            CREATE TABLE IF NOT EXISTS contact_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                class_id INTEGER NOT NULL,
                student_id INTEGER,
                date TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'gvcn',
                reporter_name TEXT NOT NULL DEFAULT 'GVCN',
                phone TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL,
                state TEXT NOT NULL DEFAULT 'resolved',
                note TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS conduct_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                class_id INTEGER NOT NULL,
                student_id INTEGER NOT NULL,
                date TEXT NOT NULL,
                record_type TEXT NOT NULL DEFAULT 'violation',
                reason TEXT NOT NULL,
                action_taken TEXT NOT NULL DEFAULT '',
                parent_contacted TEXT NOT NULL DEFAULT 'yes',
                note TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS meeting_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                class_id INTEGER NOT NULL,
                date TEXT NOT NULL,
                location TEXT NOT NULL DEFAULT '',
                participants TEXT NOT NULL DEFAULT 'GVCN + Tập thể lớp',
                content TEXT NOT NULL,
                student_opinions TEXT NOT NULL DEFAULT '',
                duration TEXT NOT NULL DEFAULT '09h00 - 10h00',
                chair_name TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS info_changes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                class_id INTEGER NOT NULL,
                student_id INTEGER NOT NULL,
                date TEXT NOT NULL,
                old_info TEXT NOT NULL,
                new_info TEXT NOT NULL,
                note TEXT NOT NULL DEFAULT ''
            );
            "#,
        )?;
        // Migration an toàn cho DB cũ chưa có cột auth_token_enc
        let _ = conn.execute(
            "ALTER TABLE account_config ADD COLUMN auth_token_enc TEXT NOT NULL DEFAULT ''",
            [],
        );
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Account Config
    // ------------------------------------------------------------------------

    pub fn get_account(&self) -> Result<AccountConfig> {
        let conn = self.conn.lock().unwrap();
        let acc = conn.query_row(
            "SELECT base_url, username, password_enc, COALESCE(auth_token_enc, ''), remember_password, qlgg_user_id, full_name, role_key, phone,
                    selected_semester_id, selected_semester_name, last_sync_at, last_sync_status, last_sync_message
             FROM account_config WHERE id = 1",
            [],
            |row| {
                let enc: String = row.get(2)?;
                let tok_enc: String = row.get(3)?;
                Ok(AccountConfig {
                    base_url: row.get(0)?,
                    username: row.get(1)?,
                    password: decode_secret(&enc),
                    auth_token: decode_secret(&tok_enc),
                    remember_password: row.get::<_, i32>(4)? != 0,
                    qlgg_user_id: row.get(5)?,
                    full_name: row.get(6)?,
                    role_key: row.get(7)?,
                    phone: row.get(8)?,
                    selected_semester_id: row.get(9)?,
                    selected_semester_name: row.get(10)?,
                    last_sync_at: row.get(11)?,
                    last_sync_status: row.get(12)?,
                    last_sync_message: row.get(13)?,
                })
            },
        )?;
        Ok(acc)
    }

    pub fn get_account_public(&self) -> Result<AccountPublicInfo> {
        let acc = self.get_account()?;
        Ok(AccountPublicInfo {
            has_account: !acc.username.is_empty(),
            base_url: acc.base_url,
            username: acc.username,
            remember_password: acc.remember_password,
            qlgg_user_id: acc.qlgg_user_id,
            full_name: acc.full_name,
            role_key: acc.role_key,
            phone: acc.phone,
            selected_semester_id: acc.selected_semester_id,
            selected_semester_name: acc.selected_semester_name,
            last_sync_at: acc.last_sync_at,
            last_sync_status: acc.last_sync_status,
            last_sync_message: acc.last_sync_message,
        })
    }

    pub fn save_account(&self, acc: &AccountConfig) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let pw_enc = if acc.remember_password {
            encode_secret(&acc.password)
        } else {
            String::new()
        };
        let tok_enc = if acc.remember_password {
            encode_secret(&acc.auth_token)
        } else {
            String::new()
        };
        conn.execute(
            "UPDATE account_config SET
                base_url = ?1, username = ?2, password_enc = ?3, auth_token_enc = ?4, remember_password = ?5,
                qlgg_user_id = ?6, full_name = ?7, role_key = ?8, phone = ?9,
                selected_semester_id = ?10, selected_semester_name = ?11,
                last_sync_at = ?12, last_sync_status = ?13, last_sync_message = ?14
             WHERE id = 1",
            params![
                acc.base_url,
                acc.username,
                pw_enc,
                tok_enc,
                if acc.remember_password { 1 } else { 0 },
                acc.qlgg_user_id,
                acc.full_name,
                acc.role_key,
                acc.phone,
                acc.selected_semester_id,
                acc.selected_semester_name,
                acc.last_sync_at,
                acc.last_sync_status,
                acc.last_sync_message,
            ],
        )?;
        Ok(())
    }

    pub fn clear_account_data(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "DELETE FROM gvcn_classes;
             DELETE FROM gvcn_students;
             DELETE FROM attendance_lines;
             DELETE FROM subject_stats;
             DELETE FROM student_scores;
             UPDATE account_config SET username='', password_enc='', auth_token_enc='', qlgg_user_id=0, full_name='', role_key='',
                last_sync_at='', last_sync_status='draft', last_sync_message='' WHERE id=1;",
        )?;
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Semesters
    // ------------------------------------------------------------------------

    pub fn replace_semesters(&self, list: &[SemesterInfo]) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM semesters", [])?;
        for s in list {
            tx.execute(
                "INSERT INTO semesters (id, name, code, school_year, start_date, end_date, is_current)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    s.id,
                    s.name,
                    s.code,
                    s.school_year,
                    s.start_date,
                    s.end_date,
                    if s.is_current { 1 } else { 0 }
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_semesters(&self) -> Result<Vec<SemesterInfo>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, code, school_year, start_date, end_date, is_current FROM semesters ORDER BY id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SemesterInfo {
                id: r.get(0)?,
                name: r.get(1)?,
                code: r.get(2)?,
                school_year: r.get(3)?,
                start_date: r.get(4)?,
                end_date: r.get(5)?,
                is_current: r.get::<_, i32>(6)? != 0,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn get_semester(&self, id: i64) -> Result<Option<SemesterInfo>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, name, code, school_year, start_date, end_date, is_current FROM semesters WHERE id = ?1",
            params![id],
            |r| {
                Ok(SemesterInfo {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    code: r.get(2)?,
                    school_year: r.get(3)?,
                    start_date: r.get(4)?,
                    end_date: r.get(5)?,
                    is_current: r.get::<_, i32>(6)? != 0,
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    // ------------------------------------------------------------------------
    // Classes
    // ------------------------------------------------------------------------

    pub fn upsert_class(&self, cls: &GvcnClass) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let existing_extra: Option<(String, String, String)> = conn
            .query_row(
                "SELECT co_teacher_name, co_teacher_phone, notes FROM gvcn_classes WHERE id = ?1",
                params![cls.id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let (co_name, co_phone, notes) = match existing_extra {
            Some((cn, cp, n)) => (
                if cn.is_empty() { cls.co_teacher_name.clone() } else { cn },
                if cp.is_empty() { cls.co_teacher_phone.clone() } else { cp },
                if n.is_empty() { cls.notes.clone() } else { n },
            ),
            None => (
                cls.co_teacher_name.clone(),
                cls.co_teacher_phone.clone(),
                cls.notes.clone(),
            ),
        };
        conn.execute(
            "INSERT INTO gvcn_classes (
                id, name, code, short_name, course_name, academic_year, semester_id,
                teacher_qlgg_id, teacher_name, teacher_phone, co_teacher_name, co_teacher_phone,
                is_active, last_sync_at, notes
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
             ON CONFLICT(id) DO UPDATE SET
                name=excluded.name, code=excluded.code, short_name=excluded.short_name,
                course_name=excluded.course_name, academic_year=excluded.academic_year,
                semester_id=excluded.semester_id, teacher_qlgg_id=excluded.teacher_qlgg_id,
                teacher_name=excluded.teacher_name, teacher_phone=excluded.teacher_phone,
                co_teacher_name=excluded.co_teacher_name, co_teacher_phone=excluded.co_teacher_phone,
                is_active=excluded.is_active, last_sync_at=excluded.last_sync_at, notes=excluded.notes",
            params![
                cls.id,
                cls.name,
                cls.code,
                cls.short_name,
                cls.course_name,
                cls.academic_year,
                cls.semester_id,
                cls.teacher_qlgg_id,
                cls.teacher_name,
                cls.teacher_phone,
                co_name,
                co_phone,
                if cls.is_active { 1 } else { 0 },
                cls.last_sync_at,
                notes,
            ],
        )?;
        Ok(())
    }

    pub fn list_classes(&self) -> Result<Vec<GvcnClass>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, code, short_name, course_name, academic_year, semester_id,
                    teacher_qlgg_id, teacher_name, teacher_phone, co_teacher_name, co_teacher_phone,
                    is_active, last_sync_at, notes
             FROM gvcn_classes ORDER BY is_active DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(GvcnClass {
                id: r.get(0)?,
                name: r.get(1)?,
                code: r.get(2)?,
                short_name: r.get(3)?,
                course_name: r.get(4)?,
                academic_year: r.get(5)?,
                semester_id: r.get(6)?,
                teacher_qlgg_id: r.get(7)?,
                teacher_name: r.get(8)?,
                teacher_phone: r.get(9)?,
                co_teacher_name: r.get(10)?,
                co_teacher_phone: r.get(11)?,
                is_active: r.get::<_, i32>(12)? != 0,
                last_sync_at: r.get(13)?,
                notes: r.get(14)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn get_class(&self, class_id: i64) -> Result<Option<GvcnClass>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, name, code, short_name, course_name, academic_year, semester_id,
                    teacher_qlgg_id, teacher_name, teacher_phone, co_teacher_name, co_teacher_phone,
                    is_active, last_sync_at, notes
             FROM gvcn_classes WHERE id = ?1",
            params![class_id],
            |r| {
                Ok(GvcnClass {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    code: r.get(2)?,
                    short_name: r.get(3)?,
                    course_name: r.get(4)?,
                    academic_year: r.get(5)?,
                    semester_id: r.get(6)?,
                    teacher_qlgg_id: r.get(7)?,
                    teacher_name: r.get(8)?,
                    teacher_phone: r.get(9)?,
                    co_teacher_name: r.get(10)?,
                    co_teacher_phone: r.get(11)?,
                    is_active: r.get::<_, i32>(12)? != 0,
                    last_sync_at: r.get(13)?,
                    notes: r.get(14)?,
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    // ------------------------------------------------------------------------
    // Students (bảo toàn thông tin bổ sung cục bộ khi sync lại)
    // ------------------------------------------------------------------------

    pub fn upsert_student_preserving_manual(&self, st: &StudentRecord) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let prev: Option<(
            String, // father_name
            String, // father_phone
            String, // mother_name
            String, // mother_phone
            String, // family_note
            String, // study_status
            String, // class_role
            String, // current_tuition_status
            String, // tuition_note
            i32,    // parent_contacted
            String, // last_contact_note
            String, // note
        )> = conn
            .query_row(
                "SELECT father_name, father_phone, mother_name, mother_phone, family_note,
                        study_status, class_role, current_tuition_status, tuition_note,
                        parent_contacted, last_contact_note, note
                 FROM gvcn_students WHERE id = ?1",
                params![st.id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                        r.get(10)?,
                        r.get(11)?,
                    ))
                },
            )
            .optional()?;

        let mut s = st.clone();
        if let Some((
            p_fn,
            p_fp,
            p_mn,
            p_mp,
            p_fnote,
            p_sstat,
            p_role,
            p_tstat,
            p_tnote,
            p_pcon,
            p_lcnote,
            p_note,
        )) = prev
        {
            if p_fn.to_lowercase().contains("đã mất") || (s.father_name.is_empty() && !p_fn.is_empty()) {
                s.father_name = p_fn;
            }
            if s.father_phone.is_empty() && !p_fp.is_empty() {
                s.father_phone = p_fp;
            }
            if p_mn.to_lowercase().contains("đã mất") || (s.mother_name.is_empty() && !p_mn.is_empty()) {
                s.mother_name = p_mn;
            }
            if s.mother_phone.is_empty() && !p_mp.is_empty() {
                s.mother_phone = p_mp;
            }
            if !p_fnote.is_empty() {
                s.family_note = p_fnote;
            }
            if p_sstat == "withdrawing" || p_sstat == "dropped" {
                s.study_status = p_sstat;
            }
            if !p_role.is_empty() {
                s.class_role = p_role;
            }
            if !p_tstat.is_empty() {
                s.current_tuition_status = p_tstat;
            }
            if !p_tnote.is_empty() {
                s.tuition_note = p_tnote;
            }
            s.parent_contacted = p_pcon != 0;
            if !p_lcnote.is_empty() {
                s.last_contact_note = p_lcnote;
            }
            if !p_note.is_empty() {
                s.note = p_note;
            }
        }

        conn.execute(
            "INSERT INTO gvcn_students (
                id, class_id, code, name, firstname, lastname, birthday, gender, ethnic,
                identified_number, place_of_birth, hometown, address, high_school, high_school_grad_year,
                phone, email, student_email, father_name, father_phone, father_career,
                mother_name, mother_phone, mother_career, family_note, status, study_status, class_role,
                total_schedules, taught_schedules, absent_count, excused_count, late_count,
                missed_subjects_summary, max_subject_absence_rate, has_ban_risk, ban_risk_subjects,
                current_tuition_status, tuition_note, parent_contacted, last_contact_note, note,
                scores_summary, avg_score
             ) VALUES (
                ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,
                ?22,?23,?24,?25,?26,?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37,?38,?39,?40,?41,?42,?43,?44
             )
             ON CONFLICT(id) DO UPDATE SET
                class_id=excluded.class_id, code=excluded.code, name=excluded.name,
                firstname=excluded.firstname, lastname=excluded.lastname, birthday=excluded.birthday,
                gender=excluded.gender, ethnic=excluded.ethnic, identified_number=excluded.identified_number,
                place_of_birth=excluded.place_of_birth, hometown=excluded.hometown, address=excluded.address,
                high_school=excluded.high_school, high_school_grad_year=excluded.high_school_grad_year,
                phone=excluded.phone, email=excluded.email, student_email=excluded.student_email,
                father_name=excluded.father_name, father_phone=excluded.father_phone, father_career=excluded.father_career,
                mother_name=excluded.mother_name, mother_phone=excluded.mother_phone, mother_career=excluded.mother_career,
                family_note=excluded.family_note, status=excluded.status, study_status=excluded.study_status,
                class_role=excluded.class_role, total_schedules=excluded.total_schedules,
                taught_schedules=excluded.taught_schedules, absent_count=excluded.absent_count,
                excused_count=excluded.excused_count, late_count=excluded.late_count,
                missed_subjects_summary=excluded.missed_subjects_summary,
                max_subject_absence_rate=excluded.max_subject_absence_rate,
                has_ban_risk=excluded.has_ban_risk, ban_risk_subjects=excluded.ban_risk_subjects,
                current_tuition_status=excluded.current_tuition_status, tuition_note=excluded.tuition_note,
                parent_contacted=excluded.parent_contacted, last_contact_note=excluded.last_contact_note,
                note=excluded.note, scores_summary=excluded.scores_summary, avg_score=excluded.avg_score",
            params![
                s.id,
                s.class_id,
                s.code,
                s.name,
                s.firstname,
                s.lastname,
                s.birthday,
                s.gender,
                s.ethnic,
                s.identified_number,
                s.place_of_birth,
                s.hometown,
                s.address,
                s.high_school,
                s.high_school_grad_year,
                s.phone,
                s.email,
                s.student_email,
                s.father_name,
                s.father_phone,
                s.father_career,
                s.mother_name,
                s.mother_phone,
                s.mother_career,
                s.family_note,
                s.status,
                s.study_status,
                s.class_role,
                s.total_schedules,
                s.taught_schedules,
                s.absent_count,
                s.excused_count,
                s.late_count,
                s.missed_subjects_summary,
                s.max_subject_absence_rate,
                if s.has_ban_risk { 1 } else { 0 },
                s.ban_risk_subjects,
                s.current_tuition_status,
                s.tuition_note,
                if s.parent_contacted { 1 } else { 0 },
                s.last_contact_note,
                s.note,
                s.scores_summary,
                s.avg_score,
            ],
        )?;
        Ok(())
    }

    pub fn list_students_by_class(&self, class_id: i64) -> Result<Vec<StudentRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, class_id, code, name, firstname, lastname, birthday, gender, ethnic,
                    identified_number, place_of_birth, hometown, address, high_school, high_school_grad_year,
                    phone, email, student_email, father_name, father_phone, father_career,
                    mother_name, mother_phone, mother_career, family_note, status, study_status, class_role,
                    total_schedules, taught_schedules, absent_count, excused_count, late_count,
                    missed_subjects_summary, max_subject_absence_rate, has_ban_risk, ban_risk_subjects,
                    current_tuition_status, tuition_note, parent_contacted, last_contact_note, note,
                    scores_summary, avg_score
             FROM gvcn_students WHERE class_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt.query_map(params![class_id], Self::row_to_student)?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn get_student(&self, student_id: i64) -> Result<Option<StudentRecord>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, class_id, code, name, firstname, lastname, birthday, gender, ethnic,
                    identified_number, place_of_birth, hometown, address, high_school, high_school_grad_year,
                    phone, email, student_email, father_name, father_phone, father_career,
                    mother_name, mother_phone, mother_career, family_note, status, study_status, class_role,
                    total_schedules, taught_schedules, absent_count, excused_count, late_count,
                    missed_subjects_summary, max_subject_absence_rate, has_ban_risk, ban_risk_subjects,
                    current_tuition_status, tuition_note, parent_contacted, last_contact_note, note,
                    scores_summary, avg_score
             FROM gvcn_students WHERE id = ?1",
            params![student_id],
            Self::row_to_student,
        )
        .optional()
        .map_err(Into::into)
    }

    fn row_to_student(r: &rusqlite::Row<'_>) -> rusqlite::Result<StudentRecord> {
        Ok(StudentRecord {
            id: r.get(0)?,
            class_id: r.get(1)?,
            code: r.get(2)?,
            name: r.get(3)?,
            firstname: r.get(4)?,
            lastname: r.get(5)?,
            birthday: r.get(6)?,
            gender: r.get(7)?,
            ethnic: r.get(8)?,
            identified_number: r.get(9)?,
            place_of_birth: r.get(10)?,
            hometown: r.get(11)?,
            address: r.get(12)?,
            high_school: r.get(13)?,
            high_school_grad_year: r.get(14)?,
            phone: r.get(15)?,
            email: r.get(16)?,
            student_email: r.get(17)?,
            father_name: r.get(18)?,
            father_phone: r.get(19)?,
            father_career: r.get(20)?,
            mother_name: r.get(21)?,
            mother_phone: r.get(22)?,
            mother_career: r.get(23)?,
            family_note: r.get(24)?,
            status: r.get(25)?,
            study_status: r.get(26)?,
            class_role: r.get(27)?,
            total_schedules: r.get(28)?,
            taught_schedules: r.get(29)?,
            absent_count: r.get(30)?,
            excused_count: r.get(31)?,
            late_count: r.get(32)?,
            missed_subjects_summary: r.get(33)?,
            max_subject_absence_rate: r.get(34)?,
            has_ban_risk: r.get::<_, i32>(35)? != 0,
            ban_risk_subjects: r.get(36)?,
            current_tuition_status: r.get(37)?,
            tuition_note: r.get(38)?,
            parent_contacted: r.get::<_, i32>(39)? != 0,
            last_contact_note: r.get(40)?,
            note: r.get(41)?,
            scores_summary: r.get(42)?,
            avg_score: r.get(43)?,
        })
    }

    pub fn update_student_family_and_role(
        &self,
        student_id: i64,
        father_name: &str,
        father_phone: &str,
        mother_name: &str,
        mother_phone: &str,
        family_note: &str,
        class_role: Option<&str>,
        study_status: Option<&str>,
        note: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE gvcn_students SET father_name=?2, father_phone=?3, mother_name=?4, mother_phone=?5, family_note=?6
             WHERE id=?1",
            params![student_id, father_name, father_phone, mother_name, mother_phone, family_note],
        )?;
        if let Some(role) = class_role {
            conn.execute("UPDATE gvcn_students SET class_role=?2 WHERE id=?1", params![student_id, role])?;
        }
        if let Some(ss) = study_status {
            conn.execute("UPDATE gvcn_students SET study_status=?2 WHERE id=?1", params![student_id, ss])?;
        }
        if let Some(n) = note {
            conn.execute("UPDATE gvcn_students SET note=?2 WHERE id=?1", params![student_id, n])?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Attendance Lines, Subject Stats, Scores (Replace per student/semester)
    // ------------------------------------------------------------------------

    pub fn replace_student_attendance(
        &self,
        student_id: i64,
        semester_id: i64,
        lines: &[AttendanceLine],
    ) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute(
            "DELETE FROM attendance_lines WHERE student_id = ?1 AND semester_id = ?2",
            params![student_id, semester_id],
        )?;
        for ln in lines {
            tx.execute(
                "INSERT INTO attendance_lines (student_id, class_id, semester_id, date, month_code, week_label, subject_name, lecturer, period_text, status)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![
                    ln.student_id,
                    ln.class_id,
                    ln.semester_id,
                    ln.date,
                    ln.month_code,
                    ln.week_label,
                    ln.subject_name,
                    ln.lecturer,
                    ln.period_text,
                    ln.status,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn replace_student_subject_stats(
        &self,
        student_id: i64,
        semester_id: i64,
        stats: &[SubjectStat],
    ) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute(
            "DELETE FROM subject_stats WHERE student_id = ?1 AND semester_id = ?2",
            params![student_id, semester_id],
        )?;
        for st in stats {
            tx.execute(
                "INSERT INTO subject_stats (student_id, class_id, semester_id, subject_code, subject_name, total_schedules, num_absences, absence_rate, is_ban_risk)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    st.student_id,
                    st.class_id,
                    st.semester_id,
                    st.subject_code,
                    st.subject_name,
                    st.total_schedules,
                    st.num_absences,
                    st.absence_rate,
                    if st.is_ban_risk { 1 } else { 0 },
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn replace_student_scores(
        &self,
        student_id: i64,
        semester_id: i64,
        scores: &[StudentScore],
    ) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute(
            "DELETE FROM student_scores WHERE student_id = ?1 AND semester_id = ?2",
            params![student_id, semester_id],
        )?;
        for sc in scores {
            tx.execute(
                "INSERT INTO student_scores (
                    student_id, class_id, semester_id, subject_code, subject_name,
                    midterm_theory_score, midterm_practice_score, midterm_note,
                    theoretical_score, practical_score, subject_score,
                    has_final_score, passed_theory, passed_practice, num_retesting
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
                params![
                    sc.student_id,
                    sc.class_id,
                    sc.semester_id,
                    sc.subject_code,
                    sc.subject_name,
                    sc.midterm_theory_score,
                    sc.midterm_practice_score,
                    sc.midterm_note,
                    sc.theoretical_score,
                    sc.practical_score,
                    sc.subject_score,
                    if sc.has_final_score { 1 } else { 0 },
                    if sc.passed_theory { 1 } else { 0 },
                    if sc.passed_practice { 1 } else { 0 },
                    sc.num_retesting,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn list_attendance_by_class_range(
        &self,
        class_id: i64,
        d1: &str,
        d2: &str,
    ) -> Result<Vec<AttendanceLine>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, student_id, class_id, semester_id, date, month_code, week_label, subject_name, lecturer, period_text, status
             FROM attendance_lines WHERE class_id = ?1 AND date >= ?2 AND date <= ?3
             ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![class_id, d1, d2], |r| {
            Ok(AttendanceLine {
                id: r.get(0)?,
                student_id: r.get(1)?,
                class_id: r.get(2)?,
                semester_id: r.get(3)?,
                date: r.get(4)?,
                month_code: r.get(5)?,
                week_label: r.get(6)?,
                subject_name: r.get(7)?,
                lecturer: r.get(8)?,
                period_text: r.get(9)?,
                status: r.get(10)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_all_attendance_by_class(&self, class_id: i64) -> Result<Vec<AttendanceLine>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, student_id, class_id, semester_id, date, month_code, week_label, subject_name, lecturer, period_text, status
             FROM attendance_lines WHERE class_id = ?1 ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            Ok(AttendanceLine {
                id: r.get(0)?,
                student_id: r.get(1)?,
                class_id: r.get(2)?,
                semester_id: r.get(3)?,
                date: r.get(4)?,
                month_code: r.get(5)?,
                week_label: r.get(6)?,
                subject_name: r.get(7)?,
                lecturer: r.get(8)?,
                period_text: r.get(9)?,
                status: r.get(10)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_attendance_by_student(&self, student_id: i64) -> Result<Vec<AttendanceLine>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, student_id, class_id, semester_id, date, month_code, week_label, subject_name, lecturer, period_text, status
             FROM attendance_lines WHERE student_id = ?1 ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![student_id], |r| {
            Ok(AttendanceLine {
                id: r.get(0)?,
                student_id: r.get(1)?,
                class_id: r.get(2)?,
                semester_id: r.get(3)?,
                date: r.get(4)?,
                month_code: r.get(5)?,
                week_label: r.get(6)?,
                subject_name: r.get(7)?,
                lecturer: r.get(8)?,
                period_text: r.get(9)?,
                status: r.get(10)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_subject_stats_by_student(&self, student_id: i64) -> Result<Vec<SubjectStat>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT student_id, class_id, semester_id, subject_code, subject_name, total_schedules, num_absences, absence_rate, is_ban_risk
             FROM subject_stats WHERE student_id = ?1 ORDER BY absence_rate DESC, num_absences DESC",
        )?;
        let rows = stmt.query_map(params![student_id], |r| {
            Ok(SubjectStat {
                student_id: r.get(0)?,
                class_id: r.get(1)?,
                semester_id: r.get(2)?,
                subject_code: r.get(3)?,
                subject_name: r.get(4)?,
                total_schedules: r.get(5)?,
                num_absences: r.get(6)?,
                absence_rate: r.get(7)?,
                is_ban_risk: r.get::<_, i32>(8)? != 0,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_subject_stats_by_class(&self, class_id: i64) -> Result<Vec<SubjectStat>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT student_id, class_id, semester_id, subject_code, subject_name, total_schedules, num_absences, absence_rate, is_ban_risk
             FROM subject_stats WHERE class_id = ?1 ORDER BY subject_name ASC, absence_rate DESC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            Ok(SubjectStat {
                student_id: r.get(0)?,
                class_id: r.get(1)?,
                semester_id: r.get(2)?,
                subject_code: r.get(3)?,
                subject_name: r.get(4)?,
                total_schedules: r.get(5)?,
                num_absences: r.get(6)?,
                absence_rate: r.get(7)?,
                is_ban_risk: r.get::<_, i32>(8)? != 0,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_scores_by_student(&self, student_id: i64) -> Result<Vec<StudentScore>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT student_id, class_id, semester_id, subject_code, subject_name,
                    midterm_theory_score, midterm_practice_score, midterm_note,
                    theoretical_score, practical_score, subject_score,
                    has_final_score, passed_theory, passed_practice, num_retesting
             FROM student_scores WHERE student_id = ?1 ORDER BY subject_name ASC",
        )?;
        let rows = stmt.query_map(params![student_id], |r| {
            Ok(StudentScore {
                student_id: r.get(0)?,
                class_id: r.get(1)?,
                semester_id: r.get(2)?,
                subject_code: r.get(3)?,
                subject_name: r.get(4)?,
                midterm_theory_score: r.get(5)?,
                midterm_practice_score: r.get(6)?,
                midterm_note: r.get(7)?,
                theoretical_score: r.get(8)?,
                practical_score: r.get(9)?,
                subject_score: r.get(10)?,
                has_final_score: r.get::<_, i32>(11)? != 0,
                passed_theory: r.get::<_, i32>(12)? != 0,
                passed_practice: r.get::<_, i32>(13)? != 0,
                num_retesting: r.get(14)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_scores_by_class(&self, class_id: i64) -> Result<Vec<StudentScore>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT student_id, class_id, semester_id, subject_code, subject_name,
                    midterm_theory_score, midterm_practice_score, midterm_note,
                    theoretical_score, practical_score, subject_score,
                    has_final_score, passed_theory, passed_practice, num_retesting
             FROM student_scores WHERE class_id = ?1 ORDER BY subject_name ASC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            Ok(StudentScore {
                student_id: r.get(0)?,
                class_id: r.get(1)?,
                semester_id: r.get(2)?,
                subject_code: r.get(3)?,
                subject_name: r.get(4)?,
                midterm_theory_score: r.get(5)?,
                midterm_practice_score: r.get(6)?,
                midterm_note: r.get(7)?,
                theoretical_score: r.get(8)?,
                practical_score: r.get(9)?,
                subject_score: r.get(10)?,
                has_final_score: r.get::<_, i32>(11)? != 0,
                passed_theory: r.get::<_, i32>(12)? != 0,
                passed_practice: r.get::<_, i32>(13)? != 0,
                num_retesting: r.get(14)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    // ------------------------------------------------------------------------
    // Tuition Records
    // ------------------------------------------------------------------------

    pub fn upsert_tuition(
        &self,
        class_id: i64,
        student_id: i64,
        month_code: &str,
        status: &str,
        reason: &str,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO tuition_records (class_id, student_id, month_code, status, reason)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(class_id, student_id, month_code) DO UPDATE SET
                status = excluded.status, reason = excluded.reason",
            params![class_id, student_id, month_code, status, reason],
        )?;
        conn.execute(
            "UPDATE gvcn_students SET current_tuition_status = ?2, tuition_note = ?3 WHERE id = ?1",
            params![student_id, status, reason],
        )?;
        Ok(())
    }

    pub fn list_tuitions_by_class_month(&self, class_id: i64, month_code: &str) -> Result<Vec<TuitionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, class_id, student_id, month_code, status, reason, parent_contacted, note
             FROM tuition_records WHERE class_id = ?1 AND month_code = ?2",
        )?;
        let rows = stmt.query_map(params![class_id, month_code], |r| {
            Ok(TuitionRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                month_code: r.get(3)?,
                status: r.get(4)?,
                reason: r.get(5)?,
                parent_contacted: r.get::<_, i32>(6)? != 0,
                note: r.get(7)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_all_tuitions_by_class(&self, class_id: i64) -> Result<Vec<TuitionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, class_id, student_id, month_code, status, reason, parent_contacted, note
             FROM tuition_records WHERE class_id = ?1 ORDER BY month_code DESC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            Ok(TuitionRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                month_code: r.get(3)?,
                status: r.get(4)?,
                reason: r.get(5)?,
                parent_contacted: r.get::<_, i32>(6)? != 0,
                note: r.get(7)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    pub fn list_tuitions_by_student(&self, student_id: i64) -> Result<Vec<TuitionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, class_id, student_id, month_code, status, reason, parent_contacted, note
             FROM tuition_records WHERE student_id = ?1 ORDER BY month_code DESC",
        )?;
        let rows = stmt.query_map(params![student_id], |r| {
            Ok(TuitionRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                month_code: r.get(3)?,
                status: r.get(4)?,
                reason: r.get(5)?,
                parent_contacted: r.get::<_, i32>(6)? != 0,
                note: r.get(7)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    // ------------------------------------------------------------------------
    // Contact Logs (PHAN_ANH)
    // ------------------------------------------------------------------------

    pub fn add_contact_log(
        &self,
        class_id: i64,
        student_id: Option<i64>,
        date: &str,
        source: &str,
        reporter_name: &str,
        phone: &str,
        content: &str,
        state: &str,
        note: &str,
    ) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO contact_logs (class_id, student_id, date, source, reporter_name, phone, content, state, note)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![class_id, student_id, date, source, reporter_name, phone, content, state, note],
        )?;
        let id = conn.last_insert_rowid();
        if let Some(sid) = student_id {
            let short_note: String = (if note.is_empty() { content } else { note })
                .chars()
                .take(180)
                .collect();
            conn.execute(
                "UPDATE gvcn_students SET parent_contacted = 1, last_contact_note = ?2 WHERE id = ?1",
                params![sid, short_note],
            )?;
        }
        Ok(id)
    }

    pub fn delete_contact_log(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM contact_logs WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_contact_logs(&self, class_id: i64, student_id: Option<i64>) -> Result<Vec<ContactLog>> {
        let conn = self.conn.lock().unwrap();
        let sql = if student_id.is_some() {
            "SELECT l.id, l.class_id, l.student_id, COALESCE(s.name, 'Toàn lớp'), l.date, l.source, l.reporter_name, l.phone, l.content, l.state, l.note
             FROM contact_logs l LEFT JOIN gvcn_students s ON s.id = l.student_id
             WHERE l.class_id = ?1 AND l.student_id = ?2 ORDER BY l.date DESC, l.id DESC"
        } else {
            "SELECT l.id, l.class_id, l.student_id, COALESCE(s.name, 'Toàn lớp'), l.date, l.source, l.reporter_name, l.phone, l.content, l.state, l.note
             FROM contact_logs l LEFT JOIN gvcn_students s ON s.id = l.student_id
             WHERE l.class_id = ?1 ORDER BY l.date DESC, l.id DESC"
        };
        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            let d: String = r.get(4)?;
            Ok(ContactLog {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                student_name: r.get(3)?,
                date_vn: fmt_vn_date(&d),
                date: d,
                source: r.get(5)?,
                reporter_name: r.get(6)?,
                phone: r.get(7)?,
                content: r.get(8)?,
                state: r.get(9)?,
                note: r.get(10)?,
            })
        };
        let rows = if let Some(sid) = student_id {
            stmt.query_map(params![class_id, sid], mapper)?
                .filter_map(|x| x.ok())
                .collect()
        } else {
            stmt.query_map(params![class_id], mapper)?
                .filter_map(|x| x.ok())
                .collect()
        };
        Ok(rows)
    }

    // ------------------------------------------------------------------------
    // Conduct Records (BC_VP_KT)
    // ------------------------------------------------------------------------

    pub fn add_conduct_record(
        &self,
        class_id: i64,
        student_id: i64,
        date: &str,
        record_type: &str,
        reason: &str,
        action_taken: &str,
        parent_contacted: &str,
        note: &str,
    ) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO conduct_records (class_id, student_id, date, record_type, reason, action_taken, parent_contacted, note)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![class_id, student_id, date, record_type, reason, action_taken, parent_contacted, note],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn delete_conduct_record(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM conduct_records WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_conduct_records(&self, class_id: i64, student_id: Option<i64>) -> Result<Vec<ConductRecord>> {
        let conn = self.conn.lock().unwrap();
        let sql = if student_id.is_some() {
            "SELECT r.id, r.class_id, r.student_id, COALESCE(s.name,''), COALESCE(s.code,''), r.date, r.record_type, r.reason, r.action_taken, r.parent_contacted, r.note
             FROM conduct_records r LEFT JOIN gvcn_students s ON s.id = r.student_id
             WHERE r.class_id = ?1 AND r.student_id = ?2 ORDER BY r.date DESC, r.id DESC"
        } else {
            "SELECT r.id, r.class_id, r.student_id, COALESCE(s.name,''), COALESCE(s.code,''), r.date, r.record_type, r.reason, r.action_taken, r.parent_contacted, r.note
             FROM conduct_records r LEFT JOIN gvcn_students s ON s.id = r.student_id
             WHERE r.class_id = ?1 ORDER BY r.date DESC, r.id DESC"
        };
        let mut stmt = conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            let d: String = r.get(5)?;
            Ok(ConductRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                student_name: r.get(3)?,
                student_code: r.get(4)?,
                date_vn: fmt_vn_date(&d),
                date: d,
                record_type: r.get(6)?,
                reason: r.get(7)?,
                action_taken: r.get(8)?,
                parent_contacted: r.get(9)?,
                note: r.get(10)?,
            })
        };
        let rows = if let Some(sid) = student_id {
            stmt.query_map(params![class_id, sid], mapper)?
                .filter_map(|x| x.ok())
                .collect()
        } else {
            stmt.query_map(params![class_id], mapper)?
                .filter_map(|x| x.ok())
                .collect()
        };
        Ok(rows)
    }

    // ------------------------------------------------------------------------
    // Meeting Records (BB_HOP_LOP)
    // ------------------------------------------------------------------------

    pub fn add_meeting_record(
        &self,
        class_id: i64,
        date: &str,
        location: &str,
        participants: &str,
        content: &str,
        student_opinions: &str,
        duration: &str,
        chair_name: &str,
        note: &str,
    ) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO meeting_records (class_id, date, location, participants, content, student_opinions, duration, chair_name, note)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![class_id, date, location, participants, content, student_opinions, duration, chair_name, note],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn delete_meeting_record(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM meeting_records WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_meeting_records(&self, class_id: i64) -> Result<Vec<MeetingRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, class_id, date, location, participants, content, student_opinions, duration, chair_name, note
             FROM meeting_records WHERE class_id = ?1 ORDER BY date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            let d: String = r.get(2)?;
            Ok(MeetingRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                date_vn: fmt_vn_date(&d),
                date: d,
                location: r.get(3)?,
                participants: r.get(4)?,
                content: r.get(5)?,
                student_opinions: r.get(6)?,
                duration: r.get(7)?,
                chair_name: r.get(8)?,
                note: r.get(9)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }

    // ------------------------------------------------------------------------
    // Info Changes (TT_THAY_DOI)
    // ------------------------------------------------------------------------

    pub fn add_info_change(
        &self,
        class_id: i64,
        student_id: i64,
        date: &str,
        old_info: &str,
        new_info: &str,
        note: &str,
    ) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO info_changes (class_id, student_id, date, old_info, new_info, note)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![class_id, student_id, date, old_info, new_info, note],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn delete_info_change(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM info_changes WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_info_changes(&self, class_id: i64) -> Result<Vec<InfoChangeRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT c.id, c.class_id, c.student_id, COALESCE(s.name,''), COALESCE(s.code,''), c.date, c.old_info, c.new_info, c.note
             FROM info_changes c LEFT JOIN gvcn_students s ON s.id = c.student_id
             WHERE c.class_id = ?1 ORDER BY c.date DESC, c.id DESC",
        )?;
        let rows = stmt.query_map(params![class_id], |r| {
            let d: String = r.get(5)?;
            Ok(InfoChangeRecord {
                id: r.get(0)?,
                class_id: r.get(1)?,
                student_id: r.get(2)?,
                student_name: r.get(3)?,
                student_code: r.get(4)?,
                date_vn: fmt_vn_date(&d),
                date: d,
                old_info: r.get(6)?,
                new_info: r.get(7)?,
                note: r.get(8)?,
            })
        })?;
        Ok(rows.filter_map(|x| x.ok()).collect())
    }
}

pub fn fmt_vn_date(iso_ymd: &str) -> String {
    let parts: Vec<&str> = iso_ymd.split('-').collect();
    if parts.len() == 3 {
        format!("{}/{}/{}", parts[2], parts[1], parts[0])
    } else {
        iso_ymd.to_string()
    }
}
