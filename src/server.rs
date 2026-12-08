use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

use crate::analytics::{build_dashboard_payload, build_student_detail_payload};
use crate::db::Database;
use crate::excel::{export_bm00_07_monthly_excel, export_period_excel};
use crate::qlgg::{sync_from_qlgg, today_vn};

const INDEX_HTML: &str = include_str!("../assets/index.html");
const STYLE_CSS: &str = include_str!("../assets/style.css");
const APP_JS: &str = include_str!("../assets/app.js");

pub struct AppState {
    pub db: Arc<Database>,
    pub session_password: Mutex<String>,
    pub shutdown_notify: Arc<Notify>,
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(serve_index))
        .route("/assets/style.css", get(serve_css))
        .route("/assets/app.js", get(serve_js))
        .route("/api/dashboard", get(api_dashboard))
        .route("/api/student/:id", get(api_student_detail))
        .route("/api/login_sync", post(api_login_sync))
        .route("/api/sync_now", post(api_sync_now))
        .route("/api/logout", post(api_logout))
        .route("/api/student/:id/family", post(api_update_family))
        .route("/api/tuition", post(api_update_tuition))
        .route("/api/contact_log", post(api_add_contact_log))
        .route("/api/contact_log/:id", delete(api_delete_contact_log))
        .route("/api/conduct", post(api_add_conduct))
        .route("/api/conduct/:id", delete(api_delete_conduct))
        .route("/api/meeting", post(api_add_meeting))
        .route("/api/meeting/:id", delete(api_delete_meeting))
        .route("/api/info_change", post(api_add_info_change))
        .route("/api/info_change/:id", delete(api_delete_info_change))
        .route("/api/export_excel", get(api_export_excel))
        .route("/api/shutdown", post(api_shutdown))
        .with_state(state)
}

async fn serve_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn serve_css() -> Response {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLE_CSS,
    )
        .into_response()
}

async fn serve_js() -> Response {
    (
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
        .into_response()
}

fn json_err(status: StatusCode, msg: impl Into<String>) -> Response {
    (
        status,
        Json(serde_json::json!({
            "status": "error",
            "message": msg.into()
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct DashboardQuery {
    class_id: Option<i64>,
    date_mode: Option<String>,
    month_code: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
}

async fn api_dashboard(
    State(state): State<Arc<AppState>>,
    Query(q): Query<DashboardQuery>,
) -> Response {
    let mode = q.date_mode.as_deref().unwrap_or("month");
    match build_dashboard_payload(
        &state.db,
        q.class_id,
        mode,
        q.month_code.as_deref(),
        q.date_from.as_deref(),
        q.date_to.as_deref(),
    ) {
        Ok(payload) => Json(payload).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_student_detail(
    State(state): State<Arc<AppState>>,
    Path(student_id): Path<i64>,
) -> Response {
    match build_student_detail_payload(&state.db, student_id) {
        Ok(payload) => Json(payload).into_response(),
        Err(e) => json_err(StatusCode::NOT_FOUND, e.to_string()),
    }
}

#[derive(Deserialize)]
struct LoginSyncReq {
    base_url: Option<String>,
    username: String,
    password: String,
    remember_password: Option<bool>,
    semester_id: Option<i64>,
}

async fn api_login_sync(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginSyncReq>,
) -> Response {
    let cur = state.db.get_account().ok();
    let base_url = req
        .base_url
        .filter(|s| !s.trim().is_empty())
        .or_else(|| cur.as_ref().map(|a| a.base_url.clone()))
        .unwrap_or_else(|| "https://qlgg.hactech.edu.vn:8443".to_string());

    let pw = if !req.password.is_empty() {
        req.password.clone()
    } else {
        let sess_pw = state.session_password.lock().unwrap().clone();
        if !sess_pw.is_empty() {
            sess_pw
        } else {
            cur.as_ref().map(|a| a.password.clone()).unwrap_or_default()
        }
    };

    let remember = req.remember_password.unwrap_or(true);
    {
        *state.session_password.lock().unwrap() = pw.clone();
    }

    match sync_from_qlgg(
        &state.db,
        &base_url,
        &req.username,
        &pw,
        remember,
        req.semester_id,
        None,
    )
    .await
    {
        Ok(res) => Json(res).into_response(),
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

#[derive(Deserialize)]
struct SyncNowReq {
    class_id: Option<i64>,
    semester_id: Option<i64>,
}

async fn api_sync_now(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SyncNowReq>,
) -> Response {
    let acc = match state.db.get_account() {
        Ok(a) => a,
        Err(e) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    if acc.username.is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Chưa có tài khoản QLGG. Vui lòng đăng nhập tài khoản trước.",
        );
    }
    let pw = {
        let sess_pw = state.session_password.lock().unwrap().clone();
        if !sess_pw.is_empty() {
            sess_pw
        } else {
            acc.password.clone()
        }
    };
    if pw.is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Phiên hiện tại chưa có mật khẩu QLGG. Vui lòng mở mục Tài khoản để nhập lại mật khẩu.",
        );
    }
    let sem_id = req.semester_id.or(if acc.selected_semester_id > 0 {
        Some(acc.selected_semester_id)
    } else {
        None
    });

    match sync_from_qlgg(
        &state.db,
        &acc.base_url,
        &acc.username,
        &pw,
        acc.remember_password,
        sem_id,
        req.class_id,
    )
    .await
    {
        Ok(res) => Json(res).into_response(),
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn api_logout(State(state): State<Arc<AppState>>) -> Response {
    *state.session_password.lock().unwrap() = String::new();
    match state.db.clear_account_data() {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct UpdateFamilyReq {
    father_name: String,
    father_phone: String,
    mother_name: String,
    mother_phone: String,
    family_note: String,
    class_role: Option<String>,
    study_status: Option<String>,
    note: Option<String>,
}

async fn api_update_family(
    State(state): State<Arc<AppState>>,
    Path(student_id): Path<i64>,
    Json(req): Json<UpdateFamilyReq>,
) -> Response {
    match state.db.update_student_family_and_role(
        student_id,
        &req.father_name,
        &req.father_phone,
        &req.mother_name,
        &req.mother_phone,
        &req.family_note,
        req.class_role.as_deref(),
        req.study_status.as_deref(),
        req.note.as_deref(),
    ) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct UpdateTuitionReq {
    class_id: i64,
    student_id: i64,
    month_code: String,
    status: String,
    reason: Option<String>,
}

async fn api_update_tuition(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateTuitionReq>,
) -> Response {
    match state.db.upsert_tuition(
        req.class_id,
        req.student_id,
        &req.month_code,
        &req.status,
        req.reason.as_deref().unwrap_or(""),
    ) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct AddContactLogReq {
    class_id: i64,
    student_id: Option<i64>,
    date: Option<String>,
    source: Option<String>,
    reporter_name: Option<String>,
    phone: Option<String>,
    content: String,
    state: Option<String>,
    note: Option<String>,
}

async fn api_add_contact_log(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddContactLogReq>,
) -> Response {
    let d = req
        .date
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| today_vn().format("%Y-%m-%d").to_string());
    match state.db.add_contact_log(
        req.class_id,
        req.student_id,
        &d,
        req.source.as_deref().unwrap_or("gvcn"),
        req.reporter_name.as_deref().unwrap_or("GVCN"),
        req.phone.as_deref().unwrap_or(""),
        &req.content,
        req.state.as_deref().unwrap_or("resolved"),
        req.note.as_deref().unwrap_or(""),
    ) {
        Ok(id) => Json(serde_json::json!({"status": "ok", "id": id})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_delete_contact_log(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Response {
    match state.db.delete_contact_log(id) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct AddConductReq {
    class_id: i64,
    student_id: i64,
    date: Option<String>,
    record_type: Option<String>,
    reason: String,
    action_taken: Option<String>,
    parent_contacted: Option<String>,
    note: Option<String>,
}

async fn api_add_conduct(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddConductReq>,
) -> Response {
    let d = req
        .date
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| today_vn().format("%Y-%m-%d").to_string());
    match state.db.add_conduct_record(
        req.class_id,
        req.student_id,
        &d,
        req.record_type.as_deref().unwrap_or("violation"),
        &req.reason,
        req.action_taken.as_deref().unwrap_or(""),
        req.parent_contacted.as_deref().unwrap_or("yes"),
        req.note.as_deref().unwrap_or(""),
    ) {
        Ok(id) => Json(serde_json::json!({"status": "ok", "id": id})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_delete_conduct(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Response {
    match state.db.delete_conduct_record(id) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct AddMeetingReq {
    class_id: i64,
    date: Option<String>,
    location: Option<String>,
    participants: Option<String>,
    content: String,
    student_opinions: Option<String>,
    duration: Option<String>,
    chair_name: Option<String>,
    note: Option<String>,
}

async fn api_add_meeting(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddMeetingReq>,
) -> Response {
    let d = req
        .date
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| today_vn().format("%Y-%m-%d").to_string());
    match state.db.add_meeting_record(
        req.class_id,
        &d,
        req.location.as_deref().unwrap_or(""),
        req.participants.as_deref().unwrap_or("GVCN + Tập thể lớp"),
        &req.content,
        req.student_opinions.as_deref().unwrap_or(""),
        req.duration.as_deref().unwrap_or("09h00 - 10h00"),
        req.chair_name.as_deref().unwrap_or(""),
        req.note.as_deref().unwrap_or(""),
    ) {
        Ok(id) => Json(serde_json::json!({"status": "ok", "id": id})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_delete_meeting(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Response {
    match state.db.delete_meeting_record(id) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct AddInfoChangeReq {
    class_id: i64,
    student_id: i64,
    date: Option<String>,
    old_info: String,
    new_info: String,
    note: Option<String>,
}

async fn api_add_info_change(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddInfoChangeReq>,
) -> Response {
    let d = req
        .date
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| today_vn().format("%Y-%m-%d").to_string());
    match state.db.add_info_change(
        req.class_id,
        req.student_id,
        &d,
        &req.old_info,
        &req.new_info,
        req.note.as_deref().unwrap_or(""),
    ) {
        Ok(id) => Json(serde_json::json!({"status": "ok", "id": id})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn api_delete_info_change(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Response {
    match state.db.delete_info_change(id) {
        Ok(_) => Json(serde_json::json!({"status": "ok"})).into_response(),
        Err(e) => json_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct ExportQuery {
    class_id: i64,
    report_kind: Option<String>,
    date_mode: Option<String>,
    month_code: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
}

async fn api_export_excel(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ExportQuery>,
) -> Response {
    let kind = q.report_kind.as_deref().unwrap_or("period");
    let res = if kind == "bm00_07" {
        export_bm00_07_monthly_excel(&state.db, q.class_id, q.month_code.as_deref())
    } else {
        export_period_excel(
            &state.db,
            q.class_id,
            q.date_mode.as_deref().unwrap_or("month"),
            q.month_code.as_deref(),
            q.date_from.as_deref(),
            q.date_to.as_deref(),
        )
    };
    match res {
        Ok((fname, bytes)) => {
            let disp = format!("attachment; filename=\"{}\"", fname);
            (
                [
                    (
                        header::CONTENT_TYPE,
                        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string(),
                    ),
                    (header::CONTENT_DISPOSITION, disp),
                ],
                bytes,
            )
                .into_response()
        }
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn api_shutdown(State(state): State<Arc<AppState>>) -> Response {
    state.shutdown_notify.notify_waiters();
    Json(serde_json::json!({"status": "shutting_down"})).into_response()
}
