use serde::{Deserialize, Serialize};

// ============================================================================
// Cấu hình tài khoản & Kết nối QLGG
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountConfig {
    pub base_url: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password: String,
    #[serde(skip_serializing)]
    pub auth_token: String,
    pub remember_password: bool,
    pub qlgg_user_id: i64,
    pub full_name: String,
    pub role_key: String,
    pub phone: String,
    pub selected_semester_id: i64,
    pub selected_semester_name: String,
    pub last_sync_at: String,
    pub last_sync_status: String,
    pub last_sync_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountPublicInfo {
    pub has_account: bool,
    pub base_url: String,
    pub username: String,
    pub remember_password: bool,
    pub qlgg_user_id: i64,
    pub full_name: String,
    pub role_key: String,
    pub phone: String,
    pub selected_semester_id: i64,
    pub selected_semester_name: String,
    pub last_sync_at: String,
    pub last_sync_status: String,
    pub last_sync_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemesterInfo {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub school_year: String,
    pub start_date: String,
    pub end_date: String,
    pub is_current: bool,
}

// ============================================================================
// Lớp GVCN & Sinh viên lưu trữ trong SQLite
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GvcnClass {
    pub id: i64, // qlgg_class_id
    pub name: String,
    pub code: String,
    pub short_name: String,
    pub course_name: String,
    pub academic_year: String,
    pub semester_id: i64,
    pub teacher_qlgg_id: i64,
    pub teacher_name: String,
    pub teacher_phone: String,
    pub co_teacher_name: String,
    pub co_teacher_phone: String,
    pub is_active: bool,
    pub last_sync_at: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentRecord {
    pub id: i64, // qlgg_student_id
    pub class_id: i64,
    pub code: String,
    pub name: String,
    pub firstname: String,
    pub lastname: String,
    pub birthday: String,
    pub gender: String, // "male" | "female"
    pub ethnic: String,
    pub identified_number: String,
    pub place_of_birth: String,
    pub hometown: String,
    pub address: String,
    pub high_school: String,
    pub high_school_grad_year: i32,
    pub phone: String,
    pub email: String,
    pub student_email: String,
    pub father_name: String,
    pub father_phone: String,
    pub father_career: String,
    pub mother_name: String,
    pub mother_phone: String,
    pub mother_career: String,
    pub family_note: String,
    pub status: String,
    pub study_status: String, // studying | withdrawing | dropped | graduated
    pub class_role: String,   // student | monitor | vice_monitor | secretary | member
    pub total_schedules: i32,
    pub taught_schedules: i32,
    pub absent_count: i32,
    pub excused_count: i32,
    pub late_count: i32,
    pub missed_subjects_summary: String,
    pub max_subject_absence_rate: f64,
    pub has_ban_risk: bool,
    pub ban_risk_subjects: String,
    pub current_tuition_status: String, // paid | unpaid | withdrawing | exempt
    pub tuition_note: String,
    pub parent_contacted: bool,
    pub last_contact_note: String,
    pub note: String,
    pub scores_summary: String,
    pub avg_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceLine {
    pub id: i64,
    pub student_id: i64,
    pub class_id: i64,
    pub semester_id: i64,
    pub date: String,       // YYYY-MM-DD
    pub month_code: String, // YYYY-MM
    pub week_label: String,
    pub subject_name: String,
    pub lecturer: String,
    pub period_text: String,
    pub status: String, // absent | excused | late | present
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectStat {
    pub student_id: i64,
    pub class_id: i64,
    pub semester_id: i64,
    pub subject_code: String,
    pub subject_name: String,
    pub total_schedules: i32,
    pub num_absences: i32,
    pub absence_rate: f64,
    pub is_ban_risk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentScore {
    pub student_id: i64,
    pub class_id: i64,
    pub semester_id: i64,
    pub subject_code: String,
    pub subject_name: String,
    pub midterm_theory_score: Option<f64>,
    pub midterm_practice_score: Option<f64>,
    pub midterm_note: String,
    pub theoretical_score: Option<f64>,
    pub practical_score: Option<f64>,
    pub subject_score: Option<f64>,
    pub has_final_score: bool,
    pub passed_theory: bool,
    pub passed_practice: bool,
    pub num_retesting: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuitionRecord {
    pub id: i64,
    pub class_id: i64,
    pub student_id: i64,
    pub month_code: String,
    pub status: String, // paid | unpaid | withdrawing | exempt
    pub reason: String,
    pub parent_contacted: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactLog {
    pub id: i64,
    pub class_id: i64,
    pub student_id: Option<i64>,
    pub student_name: String,
    pub date: String,
    pub date_vn: String,
    pub source: String, // parent | student | teacher | gvcn
    pub reporter_name: String,
    pub phone: String,
    pub content: String,
    pub state: String, // pending | resolved
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConductRecord {
    pub id: i64,
    pub class_id: i64,
    pub student_id: i64,
    pub student_name: String,
    pub student_code: String,
    pub date: String,
    pub date_vn: String,
    pub record_type: String, // violation | reward
    pub reason: String,
    pub action_taken: String,
    pub parent_contacted: String, // yes | no | na
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeetingRecord {
    pub id: i64,
    pub class_id: i64,
    pub date: String,
    pub date_vn: String,
    pub location: String,
    pub participants: String,
    pub content: String,
    pub student_opinions: String,
    pub duration: String,
    pub chair_name: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoChangeRecord {
    pub id: i64,
    pub class_id: i64,
    pub student_id: i64,
    pub student_name: String,
    pub student_code: String,
    pub date: String,
    pub date_vn: String,
    pub old_info: String,
    pub new_info: String,
    pub note: String,
}

// ============================================================================
// Payload JSON trả cho Frontend Dashboard & Modal 360°
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct ClassSummaryDto {
    pub id: i64,
    pub name: String,
    pub course_name: String,
    pub student_count: usize,
    pub critical_count: usize,
    pub warning_count: usize,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SelectedClassDto {
    pub id: i64,
    pub name: String,
    pub short_name: String,
    pub course_name: String,
    pub academic_year: String,
    pub teacher_name: String,
    pub teacher_phone: String,
    pub co_teacher_name: String,
    pub co_teacher_phone: String,
    pub last_sync: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeriodDto {
    pub date_mode: String,
    pub date_from: String,
    pub date_to: String,
    pub date_from_vn: String,
    pub date_to_vn: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardKpiDto {
    pub student_count: usize,
    pub perfect_count: usize,
    pub notice_count: usize,
    pub warning_count: usize,
    pub critical_count: usize,
    pub period_absent_students: usize,
    pub period_absent_turns: usize,
    pub period_excused_turns: usize,
    pub period_late_turns: usize,
    pub period_warning_count: usize,
    pub tuition_paid_count: usize,
    pub tuition_unpaid_count: usize,
    pub tuition_paid_rate: f64,
    pub open_feedback_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubjectAbsentSummaryDto {
    pub subject_name: String,
    pub absent_turns: usize,
    pub student_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudentRowDto {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub birthday: String,
    pub gender: String,
    pub phone: String,
    pub student_email: String,
    pub father_name: String,
    pub father_phone: String,
    pub father_career: String,
    pub father_zalo_url: String,
    pub mother_name: String,
    pub mother_phone: String,
    pub mother_career: String,
    pub mother_zalo_url: String,
    pub family_note: String,
    pub address: String,
    pub place_of_birth: String,
    pub primary_parent_phone: String,
    pub zalo_url: String,
    pub zalo_message: String,
    pub class_role: String,
    pub role_label: String,
    pub study_status: String,
    pub total_schedules: i32,
    pub taught_schedules: i32,
    pub absent_semester: i32,
    pub excused_semester: i32,
    pub late_semester: i32,
    pub attendance_rate: f64,
    pub present_today: i32,
    pub absent_today: i32,
    pub present_week: i32,
    pub absent_week: i32,
    pub present_month: i32,
    pub absent_month: i32,
    pub period_absent: i32,
    pub period_excused: i32,
    pub period_late: i32,
    pub period_present: i32,
    pub period_missed_subjects: String,
    pub missed_subjects_summary: String,
    pub max_subject_absence_rate: f64,
    pub has_ban_risk: bool,
    pub ban_risk_subjects: String,
    pub tuition_status: String,
    pub tuition_label: String,
    pub tuition_reason: String,
    pub parent_contacted: bool,
    pub last_contact_note: String,
    pub note: String,
    pub alert_level: String,
    pub alert_rank: i32,
    pub alert_label: String,
    pub scores_summary: String,
    pub avg_score: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttendanceLineDto {
    pub id: i64,
    pub student_id: i64,
    pub student_code: String,
    pub student_name: String,
    pub date: String,
    pub date_vn: String,
    pub weekday: String,
    pub month_code: String,
    pub week_key: String,
    pub week_label: String,
    pub subject_name: String,
    pub lecturer: String,
    pub period_text: String,
    pub status: String,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardPayload {
    pub account: AccountPublicInfo,
    pub semesters: Vec<SemesterInfo>,
    pub classes: Vec<ClassSummaryDto>,
    pub months_available: Vec<String>,
    pub selected_month: String,
    pub selected_class: Option<SelectedClassDto>,
    pub period: PeriodDto,
    pub kpi: DashboardKpiDto,
    pub by_subject: Vec<SubjectAbsentSummaryDto>,
    pub students: Vec<StudentRowDto>,
    pub attendance_lines: Vec<AttendanceLineDto>,
    pub contact_logs: Vec<ContactLog>,
    pub conduct_records: Vec<ConductRecord>,
    pub meeting_records: Vec<MeetingRecord>,
    pub info_changes: Vec<InfoChangeRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeriodStatBox {
    pub present: i32,
    pub absent: i32,
    pub excused: i32,
    pub late: i32,
    pub total: i32,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeriodSummary4 {
    pub today: PeriodStatBox,
    pub week: PeriodStatBox,
    pub month: PeriodStatBox,
    pub semester: PeriodStatBox,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonthTrendRow {
    pub month: String,
    pub present: i32,
    pub absent: i32,
    pub excused: i32,
    pub late: i32,
    pub total: i32,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeekTrendRow {
    pub week_key: String,
    pub week_label: String,
    pub present: i32,
    pub absent: i32,
    pub excused: i32,
    pub late: i32,
    pub total: i32,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScoreRowDto {
    pub subject_code: String,
    pub subject_name: String,
    pub midterm_theory_score: Option<f64>,
    pub midterm_practice_score: Option<f64>,
    pub midterm_note: String,
    pub theoretical_score: Option<f64>,
    pub practical_score: Option<f64>,
    pub subject_score: Option<f64>,
    pub has_final_score: bool,
    pub passed_theory: bool,
    pub passed_practice: bool,
    pub num_retesting: i32,
    pub status_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StudentDetailPayload {
    pub profile: StudentRowDto,
    pub class_name: String,
    pub identified_number: String,
    pub hometown: String,
    pub high_school: String,
    pub email: String,
    pub periods: PeriodSummary4,
    pub by_month: Vec<MonthTrendRow>,
    pub by_week: Vec<WeekTrendRow>,
    pub subjects_attendance: Vec<SubjectStat>,
    pub scores: Vec<ScoreRowDto>,
    pub lines: Vec<AttendanceLineDto>,
    pub tuitions: Vec<TuitionRecord>,
    pub contact_logs: Vec<ContactLog>,
    pub conducts: Vec<ConductRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub status: String,
    pub classes: usize,
    pub students: usize,
    pub attendance_lines: usize,
    pub message: String,
}

// ============================================================================
// v2.0 Native Analytics: 4 Trục Giám sát GVCN
// ============================================================================

#[derive(Debug, Clone)]
pub struct ActionInboxItem {
    pub severity: String, // "critical" | "warning" | "info"
    pub title: String,
    pub detail: String,
    pub student_id: Option<i64>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SubjectStudentEntry {
    pub student_id: i64,
    pub student_code: String,
    pub student_name: String,
    pub total_schedules: i32,
    pub num_absences: i32,
    pub absence_rate: f64,
    pub is_ban_risk: bool,
    pub is_near_ban: bool,
    pub midterm_t: Option<f64>,
    pub midterm_p: Option<f64>,
    pub final_score: Option<f64>,
    pub passed: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SubjectClassSummary {
    pub subject_code: String,
    pub subject_name: String,
    pub max_schedules: i32,
    pub total_absences: i32,
    pub class_attendance_rate: f64,
    pub ban_risk_count: usize,
    pub near_ban_count: usize,
    pub avg_midterm: Option<f64>,
    pub avg_final: Option<f64>,
    pub fail_count: usize,
    pub dist_lt5: usize,
    pub dist_5_69: usize,
    pub dist_7_84: usize,
    pub dist_85_10: usize,
    pub students: Vec<SubjectStudentEntry>,
}

#[derive(Debug, Clone)]
pub struct MatrixCell {
    pub subject_name: String,
    pub total_schedules: i32,
    pub num_absences: i32,
    pub absence_rate: f64,
    pub is_ban_risk: bool,
    pub is_near_ban: bool,
    pub midterm_score: Option<f64>,
    pub final_score: Option<f64>,
    pub passed: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MatrixStudentRow {
    pub student_id: i64,
    pub code: String,
    pub name: String,
    pub alert_level: String,
    pub attendance_rate: f64,
    pub avg_score: f64,
    pub risk_score: i32,
    pub streak_days: i32,
    pub cells: Vec<MatrixCell>,
}

#[derive(Debug, Clone, Default)]
pub struct MatrixPayload {
    pub subjects: Vec<String>,
    pub subject_totals: Vec<i32>,
    pub rows: Vec<MatrixStudentRow>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DayHeatmapEntry {
    pub date: String,
    pub date_vn: String,
    pub weekday: String,
    pub month_code: String,
    pub absent_count: usize,
    pub excused_count: usize,
    pub late_count: usize,
    pub present_count: usize,
    pub lines: Vec<AttendanceLineDto>,
}

#[derive(Debug, Clone)]
pub struct ClassTrendPoint {
    pub label: String,
    pub attendance_rate: f64,
    pub absent_turns: usize,
    pub present_turns: usize,
}

#[derive(Debug, Clone)]
pub struct StreakStudentAlert {
    pub student_id: i64,
    pub code: String,
    pub name: String,
    pub streak_days: i32,
    pub last_absent_date: String,
    pub subjects: String,
}

#[derive(Debug, Clone, Default)]
pub struct TemporalPayload {
    pub days: Vec<DayHeatmapEntry>,
    pub weekly_trend: Vec<ClassTrendPoint>,
    pub monthly_trend: Vec<ClassTrendPoint>,
    pub streaks: Vec<StreakStudentAlert>,
}

#[derive(Debug, Clone)]
pub struct ClassFullAnalytics {
    pub dashboard: DashboardPayload,
    pub subjects: Vec<SubjectClassSummary>,
    pub matrix: MatrixPayload,
    pub temporal: TemporalPayload,
    pub inbox: Vec<ActionInboxItem>,
    pub near_ban_count: usize,
    pub class_attendance_rate: f64,
    pub class_avg_score: f64,
    pub student_risk_scores: std::collections::HashMap<i64, i32>,
    pub student_streaks: std::collections::HashMap<i64, i32>,
}
