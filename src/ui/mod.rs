pub mod help;
pub mod matrix;
pub mod notebook;
pub mod overview;
pub mod student_360;
pub mod students_tuition;
pub mod temporal;
pub mod theme;

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use egui::{Color32, Context, Margin, RichText, Rounding, ScrollArea, Stroke, Vec2};

use crate::analytics::{build_class_full_analytics, build_student_detail_payload};
use crate::db::Database;
use crate::excel::{export_bm00_07_monthly_excel, export_period_excel};
use crate::models::{ClassFullAnalytics, StudentDetailPayload, SyncResult};
use crate::qlgg::{sync_from_qlgg, today_vn};
use crate::ui::theme::*;
use crate::updater::{self, UpdateInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Student360,
    MatrixTimeline,
    TuitionNotebook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixCellMode {
    Both,
    AttendanceOnly,
    ScoreOnly,
}

#[derive(Debug, Clone)]
pub enum UiAction {
    OpenInspector(i64, Option<String>),
    Navigate(Screen),
    FilterStudents(String),
    ExportMonthly,
    ExportPeriod,
    CopyText(String),
    UpdateTuition(i64, String, String),
    ReloadData,
    Toast(String, bool),
}

pub struct GvcnApp {
    pub db: Arc<Database>,
    pub rt: tokio::runtime::Runtime,
    pub screen: Screen,

    // Bộ lọc toàn cục
    pub selected_class_id: Option<i64>,
    pub date_mode: String, // today | week | month | semester
    pub selected_month: String,
    pub overview_search: String,
    pub overview_filter: String,
    pub tuition_search: String,
    pub alert_filter: String, // all | risk | critical | unpaid | normal

    // Dữ liệu phân tích 4 trục đã tính sẵn
    pub data: Option<ClassFullAnalytics>,

    // Trạng thái Phần 3 (Ma trận & Thời gian)
    pub matrix_subtab: usize, // 0: Ma trận kết hợp + Preview ngày, 1: Chi tiết Ngày-Tuần-Tháng
    pub matrix_search: String,
    pub matrix_mode: MatrixCellMode,
    pub matrix_only_risk: bool,
    pub temporal_subtab: usize,
    pub selected_day_iso: Option<String>,

    // Trạng thái Phần 4 (Học phí & Sổ tay cuối tháng)
    pub notebook_subtab: usize, // 0: Học phí tháng, 1: PHAN_ANH, 2: VP-KT, 3: Họp lớp, 4: Thay đổi TT
    pub nb_form: notebook::NotebookForms,

    // Trạng thái Phần 2 (Hồ sơ Chi tiết Từng Sinh viên 360°)
    pub student360_state: student_360::Student360State,
    pub inspector_detail: Option<StudentDetailPayload>,
    pub inspector_focus_subject: Option<String>,

    // Trạng thái Tài khoản, Cookie/Token & Đồng bộ nền
    pub is_logged_in: bool,
    pub show_login_modal: bool,
    pub show_password_plain: bool,
    pub acc_base_url: String,
    pub acc_username: String,
    pub acc_password: String,
    pub acc_auth_token: String,
    pub acc_remember: bool,
    pub acc_semester_id: i64,
    pub login_error_msg: String,
    pub syncing: bool,
    pub sync_rx: Option<Receiver<Result<SyncResult, String>>>,

    // Toast
    pub toast_msg: Option<(String, bool, f64)>,

    // Auto-Updater (GitHub Releases)
    pub available_update: Option<UpdateInfo>,
    pub update_dismissed: bool,
    pub checking_update: bool,
    pub applying_update: bool,
    pub update_check_rx: Option<Receiver<Result<Option<UpdateInfo>, String>>>,
    pub update_apply_rx: Option<Receiver<Result<(bool, String), String>>>,

    // Menu Help / Hướng dẫn sử dụng
    pub show_help_modal: bool,
    pub help_topic: usize,
}

impl GvcnApp {
    pub fn new(cc: &eframe::CreationContext<'_>, db: Arc<Database>) -> Self {
        theme::setup_fonts_and_style(&cc.egui_ctx);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Không thể khởi tạo Tokio runtime");

        let acc = db.get_account().ok();
        let has_saved_session = acc
            .as_ref()
            .map(|a| !a.username.is_empty() && (!a.auth_token.is_empty() || !a.password.is_empty()))
            .unwrap_or(false);

        let mut app = Self {
            db,
            rt,
            screen: Screen::Overview,
            selected_class_id: None,
            date_mode: "month".to_string(),
            selected_month: today_vn().format("%Y-%m").to_string(),
            overview_search: String::new(),
            overview_filter: "attention".to_string(),
            tuition_search: String::new(),
            alert_filter: "all".to_string(),
            data: None,
            matrix_subtab: 0,
            matrix_search: String::new(),
            matrix_mode: MatrixCellMode::Both,
            matrix_only_risk: false,
            temporal_subtab: 0,
            selected_day_iso: None,
            notebook_subtab: 0,
            nb_form: notebook::NotebookForms::default(),
            student360_state: student_360::Student360State::default(),
            inspector_detail: None,
            inspector_focus_subject: None,
            is_logged_in: false,
            show_login_modal: false,
            show_password_plain: false,
            acc_base_url: acc
                .as_ref()
                .map(|a| a.base_url.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "https://qlgg.hactech.edu.vn:8443".to_string()),
            acc_username: acc.as_ref().map(|a| a.username.clone()).unwrap_or_default(),
            acc_password: acc.as_ref().map(|a| a.password.clone()).unwrap_or_default(),
            acc_auth_token: acc.as_ref().map(|a| a.auth_token.clone()).unwrap_or_default(),
            acc_remember: acc.as_ref().map(|a| a.remember_password).unwrap_or(true),
            acc_semester_id: acc.as_ref().map(|a| a.selected_semester_id).unwrap_or(0),
            login_error_msg: String::new(),
            syncing: false,
            sync_rx: None,
            toast_msg: None,
            available_update: None,
            update_dismissed: false,
            checking_update: false,
            applying_update: false,
            update_check_rx: None,
            update_apply_rx: None,
            show_help_modal: false,
            help_topic: 0,
        };
        app.reload_data();
        let has_classes = app
            .data
            .as_ref()
            .map(|d| !d.dashboard.classes.is_empty())
            .unwrap_or(false);
        app.is_logged_in = has_saved_session && has_classes;
        app.trigger_update_check(&cc.egui_ctx, true);
        app
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_err: bool, now: f64) {
        self.toast_msg = Some((msg.into(), is_err, now + 5.0));
    }

    pub fn reload_data(&mut self) {
        match build_class_full_analytics(
            &self.db,
            self.selected_class_id,
            &self.date_mode,
            Some(&self.selected_month),
            None,
            None,
        ) {
            Ok(full) => {
                if let Some(cls) = &full.dashboard.selected_class {
                    self.selected_class_id = Some(cls.id);
                }
                self.selected_month = full.dashboard.selected_month.clone();
                if self.selected_day_iso.is_none() {
                    self.selected_day_iso = full.temporal.days.first().map(|d| d.date.clone());
                }
                // Nếu đang mở Student360 hoặc chưa chọn SV nào, sẵn sàng nạp SV đầu tiên khi cần
                let cur_in_class = self
                    .inspector_detail
                    .as_ref()
                    .map(|d| full.dashboard.students.iter().any(|s| s.id == d.profile.id))
                    .unwrap_or(false);
                if !cur_in_class {
                    self.inspector_detail = None;
                    if let Some(first_sid) = full.dashboard.students.first().map(|s| s.id) {
                        if let Ok(detail) = build_student_detail_payload(&self.db, first_sid) {
                            self.student360_state.edit.load_from(&detail.profile);
                            self.inspector_detail = Some(detail);
                        }
                    }
                }
                self.data = Some(full);
            }
            Err(e) => {
                tracing::error!("Lỗi nạp dữ liệu: {}", e);
            }
        }
    }

    pub fn open_student_360(&mut self, student_id: i64, focus_subject: Option<String>) {
        if let Ok(detail) = build_student_detail_payload(&self.db, student_id) {
            self.student360_state.edit.load_from(&detail.profile);
            self.inspector_detail = Some(detail);
            self.inspector_focus_subject = focus_subject;
            self.screen = Screen::Student360;
        }
    }

    pub fn trigger_update_check(&mut self, ctx: &Context, silent: bool) {
        if self.checking_update {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update_check_rx = Some(rx);
        self.checking_update = true;
        if !silent {
            self.update_dismissed = false;
        }
        let repaint_ctx = ctx.clone();
        self.rt.spawn(async move {
            let res = updater::check_for_update().await.map_err(|e| e.to_string());
            let _ = tx.send(res);
            repaint_ctx.request_repaint();
        });
    }

    pub fn trigger_apply_update(&mut self, ctx: &Context, url: String) {
        if self.applying_update {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update_apply_rx = Some(rx);
        self.applying_update = true;
        let repaint_ctx = ctx.clone();
        self.rt.spawn(async move {
            let res = updater::download_and_apply_update(&url)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(res);
            repaint_ctx.request_repaint();
        });
    }

    pub fn trigger_sync(&mut self, ctx: &Context) {
        if self.syncing {
            return;
        }
        self.login_error_msg.clear();
        if self.acc_username.trim().is_empty()
            || (self.acc_password.is_empty() && self.acc_auth_token.is_empty())
        {
            self.show_login_modal = true;
            let msg = "Vui lòng nhập Tên đăng nhập và Mật khẩu QLGG.";
            self.login_error_msg = msg.to_string();
            self.set_toast(msg, true, ctx.input(|i| i.time));
            return;
        }
        let (tx, rx): (Sender<Result<SyncResult, String>>, _) = mpsc::channel();
        self.sync_rx = Some(rx);
        self.syncing = true;

        let db = self.db.clone();
        let base_url = self.acc_base_url.clone();
        let username = self.acc_username.clone();
        let password = self.acc_password.clone();
        let saved_token = if self.acc_auth_token.is_empty() {
            None
        } else {
            Some(self.acc_auth_token.clone())
        };
        let remember = self.acc_remember;
        let sem_id = if self.acc_semester_id > 0 {
            Some(self.acc_semester_id)
        } else {
            None
        };
        let repaint_ctx = ctx.clone();

        self.rt.spawn(async move {
            let res = sync_from_qlgg(
                &db,
                &base_url,
                &username,
                &password,
                saved_token.as_deref(),
                remember,
                sem_id,
                None,
            )
            .await
            .map_err(|e| e.to_string());
            let _ = tx.send(res);
            repaint_ctx.request_repaint();
        });
    }

    fn export_excel_dialog(&mut self, kind: &str, now: f64) {
        let Some(cid) = self.selected_class_id else {
            self.set_toast("Chưa có lớp GVCN để xuất báo cáo.", true, now);
            return;
        };
        let res = if kind == "bm00_07" {
            export_bm00_07_monthly_excel(&self.db, cid, Some(&self.selected_month))
        } else {
            export_period_excel(&self.db, cid, &self.date_mode, Some(&self.selected_month), None, None)
        };
        match res {
            Ok((fname, bytes)) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&fname)
                    .add_filter("Excel Workbook", &["xlsx"])
                    .save_file()
                {
                    match std::fs::write(&path, bytes) {
                        Ok(_) => {
                            self.set_toast(
                                format!("Đã xuất báo cáo thành công: {}", path.display()),
                                false,
                                now,
                            );
                            let _ = open::that(&path);
                        }
                        Err(e) => self.set_toast(format!("Lỗi lưu file: {}", e), true, now),
                    }
                }
            }
            Err(e) => self.set_toast(format!("Lỗi tạo file Excel: {}", e), true, now),
        }
    }

    fn render_top_bar(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        egui::TopBottomPanel::top("top_command_bar")
            .frame(
                egui::Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::symmetric(14.0, 9.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Bên trái: Chọn lớp + Bộ chọn kỳ + Chọn tháng
                    let mut need_reload_top = false;
                    if let Some(d) = &self.data {
                        let cur_cls_lbl = d
                            .dashboard
                            .selected_class
                            .as_ref()
                            .map(|c| format!("Lớp {} ({} SV)", c.name, d.dashboard.students.len()))
                            .unwrap_or_else(|| "Chưa có lớp".to_string());
                        let classes_snap = d.dashboard.classes.clone();
                        let months = d.dashboard.months_available.clone();
                        let mut next_cid = self.selected_class_id;
                        egui::ComboBox::from_id_salt("top_cls_combo")
                            .selected_text(RichText::new(&cur_cls_lbl).strong().color(TEXT_MAIN))
                            .width(190.0)
                            .show_ui(ui, |ui| {
                                for c in &classes_snap {
                                    let lbl = format!("{} ({} SV)", c.name, c.student_count);
                                    if ui
                                        .selectable_label(self.selected_class_id == Some(c.id), lbl)
                                        .clicked()
                                    {
                                        next_cid = Some(c.id);
                                    }
                                }
                            });
                        if next_cid != self.selected_class_id {
                            self.selected_class_id = next_cid;
                            self.selected_day_iso = None;
                            self.inspector_detail = None;
                            need_reload_top = true;
                        }

                        ui.separator();

                        for (m_key, m_lbl) in [
                            ("today", "Hôm nay"),
                            ("week", "Tuần"),
                            ("month", "Tháng"),
                            ("semester", "Cả kỳ"),
                        ] {
                            let active = self.date_mode == m_key;
                            let btn = egui::Button::new(
                                RichText::new(m_lbl)
                                    .size(12.0)
                                    .color(if active { Color32::WHITE } else { TEXT_MAIN })
                                    .strong(),
                            )
                            .fill(if active { BRAND } else { BG_APP })
                            .rounding(Rounding::same(6.0));
                            if ui.add(btn).clicked() && !active {
                                self.date_mode = m_key.to_string();
                                need_reload_top = true;
                            }
                        }

                        let mut next_month = self.selected_month.clone();
                        egui::ComboBox::from_id_salt("top_month_combo")
                            .selected_text(format!("T {}", next_month))
                            .width(96.0)
                            .show_ui(ui, |ui| {
                                for m in &months {
                                    if ui
                                        .selectable_label(&next_month == m, format!("Tháng {}", m))
                                        .clicked()
                                    {
                                        next_month = m.clone();
                                    }
                                }
                            });
                        if next_month != self.selected_month {
                            self.selected_month = next_month;
                            self.date_mode = "month".to_string();
                            need_reload_top = true;
                        }
                    }
                    if need_reload_top {
                        self.reload_data();
                    }

                    // Bên phải: Trợ giúp, Xuất Báo cáo Tháng, Đồng bộ QLGG
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button(
                            RichText::new("Trợ giúp").color(TEXT_MAIN).strong(),
                            |ui| {
                                ui.set_min_width(245.0);
                                if ui.button("Hướng dẫn sử dụng phần mềm (F1)").clicked() {
                                    self.help_topic = 0;
                                    self.show_help_modal = true;
                                    ui.close_menu();
                                }
                                if ui.button("Theo dõi lớp hàng ngày (4 phần)").clicked() {
                                    self.help_topic = 1;
                                    self.show_help_modal = true;
                                    ui.close_menu();
                                }
                                if ui.button("Trao đổi Phụ huynh (12 mẫu lý do)").clicked() {
                                    self.help_topic = 2;
                                    self.show_help_modal = true;
                                    ui.close_menu();
                                }
                                if ui.button("Quy trình Báo cáo cuối tháng (11 Sheet)").clicked() {
                                    self.help_topic = 3;
                                    self.show_help_modal = true;
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button("Xuất nhanh Excel Kỳ đang lọc").clicked() {
                                    self.export_excel_dialog("period", now);
                                    ui.close_menu();
                                }
                                if ui
                                    .add_enabled(
                                        !self.checking_update,
                                        egui::Button::new("Kiểm tra cập nhật phiên bản mới"),
                                    )
                                    .clicked()
                                {
                                    self.trigger_update_check(ctx, false);
                                    ui.close_menu();
                                }
                                if ui
                                    .button(format!(
                                        "Giới thiệu phần mềm (v{})",
                                        updater::CURRENT_VERSION
                                    ))
                                    .clicked()
                                {
                                    self.help_topic = 4;
                                    self.show_help_modal = true;
                                    ui.close_menu();
                                }
                            },
                        );

                        if ui
                            .add(theme::primary_button("Xuất Báo cáo Tháng"))
                            .clicked()
                        {
                            self.export_excel_dialog("bm00_07", now);
                        }

                        let sync_lbl = if self.syncing {
                            "Đang đồng bộ..."
                        } else {
                            "Đồng bộ QLGG"
                        };
                        if ui
                            .add_enabled(!self.syncing, theme::secondary_button(sync_lbl))
                            .clicked()
                        {
                            self.trigger_sync(ctx);
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &Context) {
        egui::SidePanel::left("nav_rail")
            .resizable(false)
            .exact_width(212.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                // Logo nhận diện gọn ở đầu Sidebar
                ui.horizontal(|ui| {
                    theme::avatar_circle(ui, "HT", 32.0, BRAND, Color32::WHITE);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new("HACTECH GVCN")
                                .size(14.0)
                                .strong()
                                .color(BRAND),
                        );
                        ui.label(
                            RichText::new(format!("Phiên bản {}", updater::CURRENT_VERSION))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(
                    RichText::new("QUẢN LÝ CHỦ NHIỆM")
                        .size(10.5)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);

                let nav_items = [
                    (Screen::Overview, "Tổng quan cả lớp"),
                    (Screen::Student360, "Hồ sơ từng Sinh viên"),
                    (Screen::MatrixTimeline, "Ma trận & Lịch điểm danh"),
                    (Screen::TuitionNotebook, "Học phí & Báo cáo tháng"),
                ];

                for (scr, label) in nav_items {
                    let selected = self.screen == scr;
                    let fill = if selected { BRAND } else { Color32::TRANSPARENT };
                    let fg = if selected { Color32::WHITE } else { TEXT_MAIN };
                    let btn = egui::Button::new(RichText::new(label).color(fg).strong().size(13.0))
                        .fill(fill)
                        .min_size(Vec2::new(188.0, 36.0))
                        .rounding(Rounding::same(6.0));
                    if ui.add(btn).clicked() {
                        self.screen = scr;
                    }
                    ui.add_space(3.0);
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(10.0);

                let acc_btn = egui::Button::new(
                    RichText::new(if self.acc_username.is_empty() {
                        "Đăng nhập QLGG"
                    } else {
                        "Tài khoản / Đăng nhập"
                    })
                    .color(BRAND)
                    .strong()
                    .size(12.5),
                )
                .fill(BRAND_SOFT)
                .stroke(Stroke::new(1.0_f32, BRAND))
                .min_size(Vec2::new(188.0, 32.0));
                if ui.add(acc_btn).clicked() {
                    self.show_login_modal = true;
                }

                ui.add_space(6.0);
                let upd_lbl = if self.checking_update {
                    "Đang kiểm tra bản mới..."
                } else {
                    "Kiểm tra cập nhật"
                };
                if ui
                    .add_enabled(
                        !self.checking_update,
                        egui::Button::new(RichText::new(upd_lbl).size(12.0).color(INFO))
                            .fill(Color32::TRANSPARENT)
                            .min_size(Vec2::new(188.0, 28.0)),
                    )
                    .clicked()
                {
                    self.trigger_update_check(ctx, false);
                }

                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Hướng dẫn sử dụng (Help)")
                                .size(12.0)
                                .color(TEXT_MAIN),
                        )
                        .fill(Color32::TRANSPARENT)
                        .min_size(Vec2::new(188.0, 28.0)),
                    )
                    .clicked()
                {
                    self.show_help_modal = true;
                }

                if let Some(d) = &self.data {
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        if let Some(cls) = &d.dashboard.selected_class {
                            ui.label(
                                RichText::new(format!("Sync: {}", cls.last_sync))
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                            ui.label(
                                RichText::new(format!("GVCN: {}", cls.teacher_name))
                                    .size(11.0)
                                    .strong()
                                    .color(TEXT_MAIN),
                            );
                        }
                    });
                }
            });
    }

    fn render_login_form_body(&mut self, ui: &mut egui::Ui, ctx: &Context, is_modal: bool) {
        let now = ctx.input(|i| i.time);
        let mut submit_now = false;

        egui::Grid::new(if is_modal { "modal_acc_grid" } else { "full_acc_grid" })
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Cổng QLGG:").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.acc_base_url).desired_width(330.0),
                );
                ui.end_row();

                ui.label(RichText::new("Tài khoản QLGG:").strong());
                let u_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.acc_username)
                        .hint_text("VD: tungnt")
                        .desired_width(330.0),
                );
                if u_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit_now = true;
                }
                ui.end_row();

                ui.label(RichText::new("Mật khẩu QLGG:").strong());
                ui.horizontal(|ui| {
                    let p_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.acc_password)
                            .password(!self.show_password_plain)
                            .hint_text("Nhập mật khẩu QLGG")
                            .desired_width(275.0),
                    );
                    if p_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit_now = true;
                    }
                    let eye_lbl = if self.show_password_plain { "Ẩn" } else { "Hiện" };
                    if ui.small_button(eye_lbl).clicked() {
                        self.show_password_plain = !self.show_password_plain;
                    }
                });
                ui.end_row();

                if is_modal {
                    ui.label(RichText::new("Học kỳ đồng bộ:").strong());
                    let sems = self
                        .data
                        .as_ref()
                        .map(|d| d.dashboard.semesters.clone())
                        .unwrap_or_default();
                    let cur_lbl = sems
                        .iter()
                        .find(|s| s.id == self.acc_semester_id)
                        .map(|s| format!("{} ({})", s.name, s.school_year))
                        .unwrap_or_else(|| "Tự động chọn học kỳ hiện tại".to_string());
                    egui::ComboBox::from_id_salt("acc_sem_combo")
                        .selected_text(cur_lbl)
                        .width(330.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.acc_semester_id,
                                0,
                                "Tự động chọn học kỳ hiện tại",
                            );
                            for s in &sems {
                                let lbl = format!(
                                    "{} ({}){}",
                                    s.name,
                                    s.school_year,
                                    if s.is_current { " (Hiện tại)" } else { "" }
                                );
                                ui.selectable_value(&mut self.acc_semester_id, s.id, lbl);
                            }
                        });
                    ui.end_row();
                }
            });

        ui.add_space(10.0);
        ui.checkbox(
            &mut self.acc_remember,
            "Lưu mật khẩu & Giữ phiên đăng nhập (Cookie/Token) cho những lần sau",
        );

        if !self.login_error_msg.is_empty() {
            ui.add_space(8.0);
            egui::Frame::none()
                .fill(DANGER_BG)
                .stroke(Stroke::new(1.0_f32, DANGER))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(&self.login_error_msg).color(DANGER).strong().size(12.0));
                });
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let btn_txt = if self.syncing {
                "Đang xác thực & đồng bộ QLGG..."
            } else {
                "Đăng nhập & Đồng bộ lớp GVCN"
            };
            if ui
                .add_enabled(!self.syncing, theme::primary_button(btn_txt))
                .clicked()
            {
                submit_now = true;
            }
            if self.syncing {
                ui.spinner();
            }
            if is_modal {
                if ui.button("Đăng xuất").clicked() {
                    let _ = self.db.clear_account_data();
                    self.acc_username.clear();
                    self.acc_password.clear();
                    self.acc_auth_token.clear();
                    self.selected_class_id = None;
                    self.inspector_detail = None;
                    self.is_logged_in = false;
                    self.show_login_modal = false;
                    self.login_error_msg.clear();
                    self.reload_data();
                    self.set_toast("Đã đăng xuất khỏi tài khoản QLGG.", false, now);
                }
                if ui.button("Đóng").clicked() {
                    self.show_login_modal = false;
                }
            }
        });

        if submit_now && !self.syncing {
            if !self.acc_password.is_empty() {
                self.acc_auth_token.clear();
            }
            self.trigger_sync(ctx);
        }
    }

    fn render_fullscreen_login(&mut self, ctx: &Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_APP))
            .show(ctx, |_ui| {});

        let card_w = 500.0_f32;
        egui::Area::new(egui::Id::new("fullscreen_login_card"))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .movable(false)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(Rounding::same(12.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 6.0),
                        blur: 20.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(30),
                    })
                    .show(ui, |ui| {
                        ui.set_width(card_w);
                        ui.vertical(|ui| {
                            egui::Frame::none()
                                .fill(BRAND)
                                .rounding(Rounding {
                                    nw: 12.0,
                                    ne: 12.0,
                                    sw: 0.0,
                                    se: 0.0,
                                })
                                .inner_margin(Margin::symmetric(20.0, 16.0))
                                .show(ui, |ui| {
                                    ui.set_width(card_w - 40.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(
                                                "TRƯỜNG CAO ĐẲNG NGHỀ BÁCH KHOA HÀ NỘI (HACTECH)",
                                            )
                                            .size(11.0)
                                            .color(Color32::from_rgb(0xFD, 0xE8, 0xEC))
                                            .strong(),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new("ĐĂNG NHẬP HỆ THỐNG QUẢN LÝ GVCN")
                                                .size(19.0)
                                                .color(Color32::WHITE)
                                                .strong(),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(
                                                "Nhập tài khoản Quản lý Giảng dạy (QLGG) để đồng bộ lớp chủ nhiệm, chuyên cần, điểm số & báo cáo tháng.",
                                            )
                                            .size(11.5)
                                            .color(Color32::from_rgb(0xF8, 0xFA, 0xFC)),
                                        );
                                    });
                                });

                            egui::Frame::none()
                                .inner_margin(Margin::same(20.0))
                                .show(ui, |ui| {
                                    ui.set_width(card_w - 40.0);
                                    ui.vertical(|ui| {
                                        self.render_login_form_body(ui, ctx, false);
                                    });
                                });
                        });
                    });
            });
    }

    fn render_login_modal(&mut self, ctx: &Context) {
        if !self.show_login_modal {
            return;
        }
        let mut open = true;
        egui::Window::new("Đăng nhập / Cấu hình Tài khoản QLGG")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .default_width(480.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(
                            "Đổi tài khoản QLGG, chọn Học kỳ hoặc đồng bộ lại dữ liệu lớp chủ nhiệm.",
                        )
                        .size(12.0)
                        .color(TEXT_MUTED),
                    );
                    ui.add_space(8.0);
                    self.render_login_form_body(ui, ctx, true);
                });
            });
        if !open {
            self.show_login_modal = false;
        }
    }
}

impl eframe::App for GvcnApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);

        if let Some(rx) = &self.sync_rx {
            if let Ok(res) = rx.try_recv() {
                self.syncing = false;
                self.sync_rx = None;
                match res {
                    Ok(sr) => {
                        let is_err = sr.status != "success";
                        if let Ok(acc) = self.db.get_account() {
                            self.acc_auth_token = acc.auth_token;
                        }
                        self.reload_data();
                        if !is_err {
                            self.login_error_msg.clear();
                            self.is_logged_in = true;
                            self.show_login_modal = false;
                            self.screen = Screen::Overview;
                            self.set_toast(sr.message, false, now);
                        } else {
                            self.login_error_msg = sr.message.clone();
                            self.set_toast(sr.message, true, now);
                        }
                    }
                    Err(e) => {
                        let msg = format!("Lỗi đăng nhập / đồng bộ: {}", e);
                        self.login_error_msg = msg.clone();
                        self.set_toast(msg, true, now);
                    }
                }
            }
        }

        if let Some((_, _, exp)) = &self.toast_msg {
            if now > *exp {
                self.toast_msg = None;
            }
        }

        if let Some(rx) = &self.update_check_rx {
            if let Ok(res) = rx.try_recv() {
                self.checking_update = false;
                self.update_check_rx = None;
                if let Ok(Some(info)) = res {
                    self.available_update = Some(info);
                }
            }
        }

        if let Some(rx) = &self.update_apply_rx {
            if let Ok(res) = rx.try_recv() {
                self.applying_update = false;
                self.update_apply_rx = None;
                match res {
                    Ok((should_close, msg)) => {
                        self.set_toast(msg, false, now);
                        if should_close {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                    Err(e) => {
                        self.set_toast(format!("Lỗi cập nhật: {}", e), true, now);
                    }
                }
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.show_help_modal = !self.show_help_modal;
        }

        if !self.is_logged_in {
            self.render_fullscreen_login(ctx);
            help::render_help_window(ctx, &mut self.show_help_modal, &mut self.help_topic);
            return;
        }

        self.render_top_bar(ctx);
        self.render_sidebar(ctx);
        self.render_login_modal(ctx);
        help::render_help_window(ctx, &mut self.show_help_modal, &mut self.help_topic);

        let mut actions: Vec<UiAction> = Vec::new();

        // Main Workspace
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_APP).inner_margin(Margin::same(12.0)))
            .show(ctx, |ui| {
                // Banner thông báo phiên bản mới (Auto-Update 1-click)
                if !self.update_dismissed {
                    if let Some(upd) = self.available_update.clone() {
                        egui::Frame::none()
                            .fill(INFO_BG)
                            .stroke(Stroke::new(1.0_f32, INFO))
                            .rounding(Rounding::same(6.0))
                            .inner_margin(Margin::symmetric(10.0, 7.0))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    let first_note = upd.notes.lines().next().unwrap_or("").trim();
                                    ui.label(
                                        RichText::new(format!(
                                            "Đã có phiên bản mới {} (hiện tại: v{})",
                                            upd.latest_version,
                                            updater::CURRENT_VERSION
                                        ))
                                        .color(INFO)
                                        .strong()
                                        .size(12.5),
                                    )
                                    .on_hover_text(first_note);
                                    if self.applying_update {
                                        ui.spinner();
                                        ui.label(RichText::new("Đang tải bản mới...").color(INFO));
                                    } else {
                                        if ui
                                            .add(theme::primary_button("Cập nhật ngay"))
                                            .clicked()
                                        {
                                            self.trigger_apply_update(ctx, upd.download_url.clone());
                                        }
                                        if ui.small_button("Xem chi tiết").clicked() {
                                            let _ = open::that(&upd.release_page);
                                        }
                                        if ui.small_button("Để sau").clicked() {
                                            self.update_dismissed = true;
                                        }
                                    }
                                });
                            });
                        ui.add_space(8.0);
                    }
                }

                // Toast banner nếu có
                if let Some((msg, is_err, _)) = &self.toast_msg {
                    let (fg, bg) = if *is_err {
                        (DANGER, DANGER_BG)
                    } else {
                        (SUCCESS, SUCCESS_BG)
                    };
                    egui::Frame::none()
                        .fill(bg)
                        .stroke(Stroke::new(1.0_f32, fg))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(msg).color(fg).strong().size(12.5));
                        });
                    ui.add_space(8.0);
                }

                let Some(data_clone) = self.data.clone() else {
                    ui.label("Đang tải dữ liệu...");
                    return;
                };
                if data_clone.dashboard.classes.is_empty() {
                    self.is_logged_in = false;
                    return;
                }

                match self.screen {
                    Screen::Student360 => {
                        student_360::render_student_360(
                            ui,
                            &self.db,
                            &data_clone,
                            self.inspector_detail.as_ref(),
                            &self.inspector_focus_subject,
                            &mut self.student360_state,
                            &mut actions,
                        );
                    }
                    other => {
                        ScrollArea::vertical()
                            .id_salt("main_center_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| match other {
                                Screen::Overview => overview::render_overview(
                                    ui,
                                    &data_clone,
                                    &mut self.overview_search,
                                    &mut self.overview_filter,
                                    &mut actions,
                                ),
                                Screen::MatrixTimeline => matrix::render_matrix_timeline(
                                    ui,
                                    &data_clone,
                                    &mut self.matrix_subtab,
                                    &mut self.temporal_subtab,
                                    &mut self.matrix_search,
                                    &mut self.matrix_mode,
                                    &mut self.matrix_only_risk,
                                    &mut self.selected_day_iso,
                                    &mut actions,
                                ),
                                Screen::TuitionNotebook => notebook::render_notebook(
                                    ui,
                                    &self.db,
                                    &data_clone,
                                    &mut self.notebook_subtab,
                                    &mut self.tuition_search,
                                    &mut self.alert_filter,
                                    &mut self.nb_form,
                                    &mut actions,
                                ),
                                Screen::Student360 => {}
                            });
                    }
                }
            });

        // Xử lý các action phát sinh từ UI
        let mut need_reload = false;
        let mut reopen_sid: Option<(i64, Option<String>)> = None;
        for act in actions {
            match act {
                UiAction::OpenInspector(sid, subj) => {
                    reopen_sid = Some((sid, subj));
                }
                UiAction::Navigate(scr) => {
                    self.screen = scr;
                }
                UiAction::FilterStudents(flt) => {
                    self.student360_state.filter = flt;
                    self.screen = Screen::Student360;
                }
                UiAction::ExportMonthly => {
                    self.export_excel_dialog("bm00_07", now);
                }
                UiAction::ExportPeriod => {
                    self.export_excel_dialog("period", now);
                }
                UiAction::CopyText(txt) => {
                    ctx.copy_text(txt);
                    self.set_toast("Đã sao chép tin nhắn Zalo vào bộ nhớ tạm!", false, now);
                }
                UiAction::UpdateTuition(sid, status, reason) => {
                    if let Some(cid) = self.selected_class_id {
                        let _ = self
                            .db
                            .upsert_tuition(cid, sid, &self.selected_month, &status, &reason);
                        self.set_toast("Đã cập nhật trạng thái học phí.", false, now);
                        need_reload = true;
                    }
                }
                UiAction::ReloadData => {
                    need_reload = true;
                }
                UiAction::Toast(msg, is_err) => {
                    self.set_toast(msg, is_err, now);
                }
            }
        }
        if need_reload {
            self.reload_data();
            if let Some(d) = &self.inspector_detail {
                let sid = d.profile.id;
                let fsub = self.inspector_focus_subject.clone();
                if let Ok(detail) = build_student_detail_payload(&self.db, sid) {
                    self.student360_state.edit.load_from(&detail.profile);
                    self.inspector_detail = Some(detail);
                    self.inspector_focus_subject = fsub;
                }
            }
        }
        if let Some((sid, subj)) = reopen_sid {
            self.open_student_360(sid, subj);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;
    use eframe::App as _;

    fn make_test_app() -> GvcnApp {
        let db = Arc::new(Database::open_default().expect("open db"));
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        GvcnApp {
            db,
            rt,
            screen: Screen::Overview,
            selected_class_id: Some(1),
            date_mode: "month".to_string(),
            selected_month: "2026-12".to_string(),
            overview_search: String::new(),
            overview_filter: "attention".to_string(),
            tuition_search: String::new(),
            alert_filter: "all".to_string(),
            data: None,
            matrix_subtab: 0,
            matrix_search: String::new(),
            matrix_mode: MatrixCellMode::Both,
            matrix_only_risk: false,
            temporal_subtab: 0,
            selected_day_iso: None,
            notebook_subtab: 0,
            nb_form: notebook::NotebookForms::default(),
            student360_state: student_360::Student360State::default(),
            inspector_detail: None,
            inspector_focus_subject: None,
            is_logged_in: false,
            show_login_modal: false,
            show_password_plain: false,
            acc_base_url: "https://qlgg.hactech.edu.vn:8443".to_string(),
            acc_username: "tungnt".to_string(),
            acc_password: String::new(),
            acc_auth_token: String::new(),
            acc_remember: true,
            acc_semester_id: 0,
            login_error_msg: String::new(),
            syncing: false,
            sync_rx: None,
            toast_msg: None,
            available_update: None,
            update_dismissed: false,
            checking_update: false,
            applying_update: false,
            update_check_rx: None,
            update_apply_rx: None,
            show_help_modal: false,
            help_topic: 0,
        }
    }

    fn make_test_analytics() -> (ClassFullAnalytics, StudentDetailPayload) {
        let subjects_names = [
            "Mạng máy tính",
            "Lập trình Python cơ bản",
            "Cấu trúc máy tính",
            "Tin học",
            "Tiếng Anh 1",
            "Giáo dục chính trị",
        ];

        let mut students = Vec::new();
        let mut matrix_rows = Vec::new();
        let mut risk_map = std::collections::HashMap::new();
        let mut streak_map = std::collections::HashMap::new();

        for i in 1..=31 {
            let sid = i as i64;
            let alert = if i <= 18 {
                "critical"
            } else if i <= 20 {
                "warning"
            } else {
                "normal"
            };
            let abs = if i <= 18 { 12 } else if i <= 20 { 4 } else { 0 };
            let rate = 100.0 - (abs as f64 / 69.0) * 100.0;
            let st = StudentRowDto {
                id: sid,
                code: format!("CD2660{:02}", i),
                name: format!("Sinh viên Mẫu {:02}", i),
                birthday: "11/12/2008".into(),
                gender: "male".into(),
                phone: "0378323403".into(),
                student_email: "sv@hactech.edu.vn".into(),
                father_name: "Nguyễn Văn Bố".into(),
                father_phone: "0366017788".into(),
                father_career: "Tự do".into(),
                father_zalo_url: "https://zalo.me/0366017788".into(),
                mother_name: "Nguyễn Thị Mẹ".into(),
                mother_phone: "0982937785".into(),
                mother_career: "Nội trợ".into(),
                mother_zalo_url: "https://zalo.me/0982937785".into(),
                family_note: "Gia đình phối hợp tốt".into(),
                address: "Đồng Thái, Ninh Bình".into(),
                place_of_birth: "Ninh Bình".into(),
                primary_parent_phone: "0366017788".into(),
                zalo_url: "https://zalo.me/0366017788".into(),
                zalo_message: "Tin nhắn mẫu".into(),
                class_role: if i == 1 { "monitor".into() } else { "student".into() },
                role_label: if i == 1 { "Lớp trưởng".into() } else { "Sinh viên".into() },
                study_status: "studying".into(),
                total_schedules: 69,
                taught_schedules: 69,
                absent_semester: abs,
                excused_semester: 0,
                late_semester: 0,
                attendance_rate: rate,
                present_today: 2,
                absent_today: if i <= 3 { 1 } else { 0 },
                present_week: 8,
                absent_week: if i <= 3 { 2 } else { 0 },
                present_month: 20,
                absent_month: abs.min(8),
                period_absent: abs.min(8),
                period_excused: 0,
                period_late: 0,
                period_present: 20,
                period_missed_subjects: "Mạng máy tính".into(),
                missed_subjects_summary: if abs > 0 { "Mạng máy tính".into() } else { String::new() },
                max_subject_absence_rate: if i <= 18 { 25.0 } else { 0.0 },
                has_ban_risk: i <= 18,
                ban_risk_subjects: if i <= 18 { "Mạng máy tính".into() } else { String::new() },
                tuition_status: if i <= 2 { "unpaid".into() } else { "paid".into() },
                tuition_label: if i <= 2 { "Chưa nộp".into() } else { "Đã nộp".into() },
                tuition_reason: if i <= 2 { "Chờ gia hạn".into() } else { String::new() },
                parent_contacted: true,
                last_contact_note: String::new(),
                note: String::new(),
                alert_level: alert.into(),
                alert_rank: if i <= 18 { 3 } else { 0 },
                alert_label: if i <= 18 { "Báo động đỏ".into() } else { "Đi học tốt".into() },
                scores_summary: "Đạt 6/6 môn".into(),
                avg_score: 7.2,
            };
            risk_map.insert(sid, if i <= 18 { 85 } else { 10 });
            if i <= 2 {
                streak_map.insert(sid, 3);
            }
            let cells: Vec<MatrixCell> = subjects_names
                .iter()
                .map(|sn| MatrixCell {
                    subject_name: (*sn).into(),
                    total_schedules: 20,
                    num_absences: if i <= 18 { 5 } else { 0 },
                    absence_rate: if i <= 18 { 25.0 } else { 0.0 },
                    is_ban_risk: i <= 18,
                    is_near_ban: false,
                    midterm_score: Some(6.5),
                    final_score: Some(7.0),
                    passed: true,
                })
                .collect();
            matrix_rows.push(MatrixStudentRow {
                student_id: sid,
                code: st.code.clone(),
                name: st.name.clone(),
                alert_level: st.alert_level.clone(),
                attendance_rate: st.attendance_rate,
                avg_score: st.avg_score,
                risk_score: 80,
                streak_days: if i <= 2 { 3 } else { 0 },
                cells,
            });
            students.push(st);
        }

        let subjects: Vec<SubjectClassSummary> = subjects_names
            .iter()
            .map(|sn| SubjectClassSummary {
                subject_code: "SUB".into(),
                subject_name: (*sn).into(),
                max_schedules: 20,
                total_absences: 12,
                class_attendance_rate: 89.5,
                ban_risk_count: 3,
                near_ban_count: 2,
                avg_midterm: Some(6.8),
                avg_final: Some(7.2),
                fail_count: 1,
                dist_lt5: 1,
                dist_5_69: 10,
                dist_7_84: 14,
                dist_85_10: 6,
                students: Vec::new(),
            })
            .collect();

        let first_profile = students[0].clone();
        let detail = StudentDetailPayload {
            profile: first_profile,
            class_name: "QTM 1 K18".into(),
            identified_number: "037208000001".into(),
            hometown: "Ninh Bình".into(),
            high_school: "THPT Yên Mô B".into(),
            email: "dohainam11122008@gmail.com".into(),
            periods: PeriodSummary4 {
                today: PeriodStatBox { present: 2, absent: 1, excused: 0, late: 0, total: 3, rate: 66.7 },
                week: PeriodStatBox { present: 8, absent: 2, excused: 0, late: 0, total: 10, rate: 80.0 },
                month: PeriodStatBox { present: 20, absent: 4, excused: 0, late: 0, total: 24, rate: 83.3 },
                semester: PeriodStatBox { present: 57, absent: 12, excused: 0, late: 0, total: 69, rate: 82.6 },
            },
            by_month: Vec::new(),
            by_week: Vec::new(),
            subjects_attendance: subjects_names
                .iter()
                .map(|sn| SubjectStat {
                    student_id: 1,
                    class_id: 1,
                    semester_id: 1,
                    subject_code: "SUB".into(),
                    subject_name: (*sn).into(),
                    total_schedules: 20,
                    num_absences: 4,
                    absence_rate: 20.0,
                    is_ban_risk: true,
                })
                .collect(),
            scores: subjects_names
                .iter()
                .map(|sn| ScoreRowDto {
                    subject_code: "SUB".into(),
                    subject_name: (*sn).into(),
                    midterm_theory_score: Some(6.0),
                    midterm_practice_score: Some(7.0),
                    midterm_note: String::new(),
                    theoretical_score: Some(6.5),
                    practical_score: Some(7.5),
                    subject_score: Some(7.0),
                    has_final_score: true,
                    passed_theory: true,
                    passed_practice: true,
                    num_retesting: 0,
                    status_label: "Đạt".into(),
                })
                .collect(),
            lines: Vec::new(),
            tuitions: vec![TuitionRecord {
                id: 1,
                class_id: 1,
                student_id: 1,
                month_code: "2026-12".into(),
                status: "unpaid".into(),
                reason: "Chờ gia hạn".into(),
                parent_contacted: true,
                note: String::new(),
            }],
            contact_logs: Vec::new(),
            conducts: Vec::new(),
        };

        let analytics = ClassFullAnalytics {
            dashboard: DashboardPayload {
                account: AccountPublicInfo {
                    has_account: true,
                    base_url: "https://qlgg.hactech.edu.vn:8443".into(),
                    username: "tungnt".into(),
                    remember_password: true,
                    qlgg_user_id: 1,
                    full_name: "Nguyễn Thanh Tùng".into(),
                    role_key: "teacher".into(),
                    phone: "0912381498".into(),
                    selected_semester_id: 1,
                    selected_semester_name: "HK I".into(),
                    last_sync_at: "14/12/2026 14:46".into(),
                    last_sync_status: "success".into(),
                    last_sync_message: "OK".into(),
                },
                semesters: Vec::new(),
                classes: vec![ClassSummaryDto {
                    id: 1,
                    name: "QTM 1 K18".into(),
                    course_name: "K18".into(),
                    student_count: 31,
                    critical_count: 18,
                    warning_count: 2,
                    is_active: true,
                }],
                months_available: vec!["2026-12".into()],
                selected_month: "2026-12".into(),
                selected_class: Some(SelectedClassDto {
                    id: 1,
                    name: "QTM 1 K18".into(),
                    short_name: "QTM 1".into(),
                    course_name: "K18".into(),
                    academic_year: "2026-2027".into(),
                    teacher_name: "Nguyễn Thanh Tùng".into(),
                    teacher_phone: "0912381498".into(),
                    co_teacher_name: String::new(),
                    co_teacher_phone: String::new(),
                    last_sync: "14/12/2026 14:46".into(),
                }),
                period: PeriodDto {
                    date_mode: "month".into(),
                    date_from: "2026-12-01".into(),
                    date_to: "2026-12-31".into(),
                    date_from_vn: "01/12/2026".into(),
                    date_to_vn: "31/12/2026".into(),
                    label: "Tháng 12/2026".into(),
                },
                kpi: DashboardKpiDto {
                    student_count: 31,
                    perfect_count: 11,
                    notice_count: 0,
                    warning_count: 2,
                    critical_count: 18,
                    period_absent_students: 20,
                    period_absent_turns: 45,
                    period_excused_turns: 0,
                    period_late_turns: 2,
                    period_warning_count: 20,
                    tuition_paid_count: 29,
                    tuition_unpaid_count: 2,
                    tuition_paid_rate: 93.5,
                    open_feedback_count: 1,
                },
                by_subject: Vec::new(),
                students,
                attendance_lines: Vec::new(),
                contact_logs: Vec::new(),
                conduct_records: Vec::new(),
                meeting_records: Vec::new(),
                info_changes: Vec::new(),
            },
            subjects,
            matrix: MatrixPayload {
                subjects: subjects_names.iter().map(|s| (*s).to_string()).collect(),
                subject_totals: vec![20; 6],
                rows: matrix_rows,
            },
            temporal: TemporalPayload {
                days: vec![DayHeatmapEntry {
                    date: "2026-12-14".into(),
                    date_vn: "14/12/2026".into(),
                    weekday: "T2".into(),
                    month_code: "2026-12".into(),
                    absent_count: 3,
                    excused_count: 0,
                    late_count: 0,
                    present_count: 28,
                    lines: Vec::new(),
                }],
                weekly_trend: vec![
                    ClassTrendPoint { label: "T48".into(), attendance_rate: 88.0, absent_turns: 15, present_turns: 110 },
                    ClassTrendPoint { label: "T49".into(), attendance_rate: 91.5, absent_turns: 10, present_turns: 115 },
                ],
                monthly_trend: Vec::new(),
                streaks: vec![StreakStudentAlert {
                    student_id: 1,
                    code: "CD266001".into(),
                    name: "Sinh viên Mẫu 01".into(),
                    streak_days: 3,
                    last_absent_date: "14/12/2026".into(),
                    subjects: "Mạng máy tính".into(),
                }],
            },
            inbox: vec![ActionInboxItem {
                severity: "critical".into(),
                title: "Cần gọi PH: Sinh viên Mẫu 01".into(),
                detail: "Nghỉ liền 3 ngày gần đây".into(),
                student_id: Some(1),
            }],
            near_ban_count: 2,
            class_attendance_rate: 89.5,
            class_avg_score: 7.2,
            student_risk_scores: risk_map,
            student_streaks: streak_map,
        };

        (analytics, detail)
    }

    fn run_screen_2_frames(screen: Screen) -> (egui::Context, egui::Rect) {
        let ctx = egui::Context::default();
        theme::setup_fonts_and_style(&ctx);

        let (analytics, detail) = make_test_analytics();
        let mut app = make_test_app();
        app.is_logged_in = true;
        app.screen = screen;
        app.data = Some(analytics);
        app.student360_state.edit.load_from(&detail.profile);
        app.inspector_detail = Some(detail);

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1366.0, 768.0),
            )),
            ..Default::default()
        };

        for _ in 0..2 {
            let _ = ctx.run(raw_input.clone(), |ctx| {
                app.render_top_bar(ctx);
                app.render_sidebar(ctx);
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(BG_APP).inner_margin(Margin::same(12.0)))
                    .show(ctx, |ui| {
                        let Some(data_clone) = app.data.clone() else { return; };
                        let mut actions = Vec::new();
                        match app.screen {
                            Screen::Student360 => {
                                student_360::render_student_360(
                                    ui,
                                    &app.db,
                                    &data_clone,
                                    app.inspector_detail.as_ref(),
                                    &app.inspector_focus_subject,
                                    &mut app.student360_state,
                                    &mut actions,
                                );
                            }
                            Screen::Overview => overview::render_overview(
                                ui,
                                &data_clone,
                                &mut app.overview_search,
                                &mut app.overview_filter,
                                &mut actions,
                            ),
                            Screen::MatrixTimeline => matrix::render_matrix_timeline(
                                ui,
                                &data_clone,
                                &mut app.matrix_subtab,
                                &mut app.temporal_subtab,
                                &mut app.matrix_search,
                                &mut app.matrix_mode,
                                &mut app.matrix_only_risk,
                                &mut app.selected_day_iso,
                                &mut actions,
                            ),
                            Screen::TuitionNotebook => notebook::render_notebook(
                                ui,
                                &app.db,
                                &data_clone,
                                &mut app.notebook_subtab,
                                &mut app.tuition_search,
                                &mut app.alert_filter,
                                &mut app.nb_form,
                                &mut actions,
                            ),
                        }
                    });
            });
        }
        let used = ctx.used_rect();
        let _fn_ptr: fn(&mut GvcnApp, &Context, &mut eframe::Frame) = GvcnApp::update;
        (ctx, used)
    }

    #[test]
    fn test_fullscreen_login_layout_is_centered_and_not_clipped() {
        let ctx = egui::Context::default();
        theme::setup_fonts_and_style(&ctx);
        let mut app = make_test_app();

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1380.0, 860.0),
            )),
            ..Default::default()
        };

        let mut final_rect = egui::Rect::NOTHING;
        for _ in 0..2 {
            let _ = ctx.run(raw_input.clone(), |ctx| {
                app.render_fullscreen_login(ctx);
                if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::new("fullscreen_login_card"))) {
                    final_rect = r;
                }
            });
        }

        assert!(final_rect.width() >= 480.0 && final_rect.width() <= 600.0, "Chiều rộng card đăng nhập bất thường: {:?}", final_rect);
        assert!(final_rect.height() >= 250.0 && final_rect.height() <= 520.0, "Chiều cao card đăng nhập bất thường: {:?}", final_rect);
        assert!(final_rect.min.x > 300.0 && final_rect.max.x < 1080.0, "Card không căn giữa ngang: {:?}", final_rect);
        assert!(final_rect.min.y > 100.0 && final_rect.max.y < 760.0, "Card không căn giữa dọc: {:?}", final_rect);
    }

    #[test]
    fn test_v3_student360_layout_vertical_master_and_visible_detail() {
        let (ctx, used) = run_screen_2_frames(Screen::Student360);
        let left_r: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("stu360_left_rect"))).expect("left_rect");
        let filter_r: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("stu360_filter_rect"))).expect("filter_rect");
        let c0: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("stu360_card_0"))).expect("card0");
        let c1: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("stu360_card_1"))).expect("card1");
        let detail_r: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("stu360_detail_rect"))).expect("detail_rect");

        assert!(left_r.min.x >= 210.0 && left_r.max.x <= 535.0, "Cột trái sai vị trí: {:?}", left_r);
        assert!(left_r.width() >= 260.0 && left_r.width() <= 310.0, "Chiều rộng cột trái bất thường: {:?}", left_r);
        assert!(filter_r.height() < 160.0, "Chip lọc bị vỡ dọc quá cao: {:?}", filter_r);
        assert!(c0.min.y < c1.min.y && (c0.min.x - c1.min.x).abs() < 2.0, "Thẻ SV không xếp dọc: c0={:?} c1={:?}", c0, c1);
        assert!(detail_r.min.x >= 490.0 && detail_r.min.x <= 555.0, "Cột phải bị đẩy lệch: {:?}", detail_r);
        assert!(detail_r.width() >= 750.0 && detail_r.max.x <= 1370.0, "Cột phải tràn hoặc hẹp: {:?}", detail_r);
        assert!(used.max.x <= 1370.0, "Màn hình Student360 tràn ngang: {:?}", used);
    }

    #[test]
    fn test_v3_overview_layout_two_columns_not_clipped() {
        let (ctx, used) = run_screen_2_frames(Screen::Overview);
        let l: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("overview_row2_left_rect"))).expect("ov_left");
        let r: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("overview_row2_right_rect"))).expect("ov_right");

        assert!(l.max.x <= r.min.x, "Hàng 2 Overview đè nhau: l={:?} r={:?}", l, r);
        assert!(l.height() >= 240.0 && r.height() >= 240.0, "Thẻ Hàng 2 Overview bị xẹp: l={:?} r={:?}", l, r);
        assert!(r.max.x <= 1370.0, "Thẻ phải Overview tràn màn hình: {:?}", r);
        assert!(used.max.x <= 1370.0, "Màn hình Overview tràn ngang: {:?}", used);
    }

    #[test]
    fn test_v3_matrix_timeline_layout_not_clipped() {
        let (ctx, used) = run_screen_2_frames(Screen::MatrixTimeline);
        let l: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("matrix_row2_left_rect"))).expect("mx_left");
        let r: egui::Rect = ctx.data(|d| d.get_temp(egui::Id::new("matrix_row2_right_rect"))).expect("mx_right");

        assert!(l.max.x <= r.min.x, "Hàng dưới Matrix đè nhau: l={:?} r={:?}", l, r);
        assert!(r.max.x <= 1370.0, "Khung Nghỉ liên tiếp tràn màn hình: {:?}", r);
        assert!(used.max.x <= 1370.0, "Màn hình Matrix tràn ngang: {:?}", used);
    }

    #[test]
    fn test_v3_notebook_layout_not_clipped() {
        let (_ctx, used) = run_screen_2_frames(Screen::TuitionNotebook);
        assert!(used.max.x <= 1370.0, "Màn hình Notebook tràn ngang: {:?}", used);
        assert!(used.height() > 200.0, "Màn hình Notebook quá thấp: {:?}", used);
    }
}
