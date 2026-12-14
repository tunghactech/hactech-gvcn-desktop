# CONTEXT PACK — HACTECH GVCN Desktop (Mốc v3.0.0 — Nhánh `dev`)

> **Mục đích:** Tệp ngữ cảnh nén chuẩn hóa theo từng mốc phát triển để trao đổi với chuyên gia thiết kế / MCP Claude mà không cần đọc toàn bộ mã nguồn.

## 1. Kiến trúc & Phiên bản hiện tại (`v3.0.0`)
- **Nền tảng:** Native Desktop App thuần **Rust (`egui` / `eframe` 0.29 + `egui_plot` + `rusqlite` + `rust_xlsxwriter` + `rfd` + `zip`)** — chạy native trên **Windows (.exe)** và **macOS Universal (.app — Apple Silicon & Intel)** qua `scripts/build_macos.sh` (hỗ trợ font hệ thống macOS trong `src/ui/theme.rs`).
- **Tự động cập nhật đa nền tảng (`src/updater.rs`):** `select_asset_url` phân tách rõ Windows (`HactechGVCN.exe`) và macOS (`HactechGVCN-macOS-Universal.zip`), tự giải nén & thay thế `.app` trên macOS hoặc mở trình cài đặt.
- **Đăng nhập & Phiên:** Trang Đăng nhập căn giữa hiển thị đầu tiên (đã có unit test tọa độ `1380×860`), hỗ trợ Hiện/Ẩn mật khẩu, phím `Enter`, lưu mật khẩu + Cookie/JWT Token mã hóa cục bộ trong SQLite (`auth_token_enc`).
- **Tự động cập nhật (Auto-Updater — `src/updater.rs`):**
  - Kiểm tra ngầm bản mới từ repo Public `tunghactech/hactech-gvcn-releases` (`/releases/latest`) khi mở app hoặc khi bấm nút `Kiểm tra cập nhật` ở Sidebar.
  - Khi có phiên bản mới hơn (`is_newer_version`), hiển thị thanh thông báo xanh với nút **Cập nhật ngay** → tự tải `HactechGVCN.exe`, chạy script tự thay thế và khởi động lại (giữ nguyên 100% SQLite & Cookie/Mật khẩu).
- **Quy trình phát hành 2 nhánh:**
  - Nhánh `dev`: Chứa bản thử nghiệm mới để tác giả tải Artifact kiểm thử trước trên Windows.
  - Nhánh `main`: Chỉ merge từ `dev` khi đã test ổn → phát hành chính thức sang `tunghactech/hactech-gvcn-releases` để toàn bộ giáo viên tự nhận bản cập nhật.

## 2. Biểu diễn Dữ liệu thân thiện cho GVCN không chuyên IT (Mốc v2.2.0)
Đã loại bỏ toàn bộ chữ viết tắt kiểu kỹ thuật (`Rủi ro 0/100`, `CM:3 V:1`, `0/1/3/8b`, `HN`, `CC%`, `Đã XL`, `360°`, `Hàng đợi`):
1. **Tổng quan & Việc hôm nay (`overview.rs`):**
   - 5 thẻ tổng quan tiếng Việt rõ nghĩa (*Sĩ số cả lớp*, *Tỷ lệ đi học*, *Cần gọi phụ huynh ngay*, *Sắp chạm ngưỡng cấm thi*, *Học phí tháng*).
   - 4 thẻ so sánh trực tiếp 4 tuần gần nhất (*Tăng/Giảm % so tuần trước*) + Khung *Việc cần xử lý hôm nay*.
   - Bảng *Sinh viên cần chú ý* dùng **1 câu kết luận tiếng Việt rõ ràng** (vd *"Nguy cơ cấm thi: Mạng MT"*, *"Nghỉ liền 3 ngày học gần đây"*, *"Chưa đóng học phí"*) kèm nút *Hồ sơ / Nhắn Zalo / Chép tin*.
2. **Tình hình từng Môn học (`subjects.rs`):** Gọn 6 cột rõ nghĩa + biểu đồ phân bố điểm 4 mức (*Chưa đạt <5*, *Trung bình 5–6.9*, *Khá 7–8.4*, *Giỏi ≥8.5*).
3. **Sổ Chuyên cần & Điểm (`matrix.rs`):** Mặc định hiển thị thoáng chế độ **Sổ Chuyên cần** (`Đi đủ` / `Nghỉ 2 buổi` / `Sắp cấm` / `Cấm thi`), chuyển 1-click sang **Sổ Điểm cả lớp** hoặc **Xem cả hai**.
4. **Theo dõi Ngày–Tuần–Tháng (`temporal.rs`):** Chi tiết theo Ngày, Tổng hợp theo Tuần/Tháng, cảnh báo Nghỉ nhiều ngày liên tiếp.
5. **Danh sách SV & Học phí (`students_tuition.rs`) & Sổ tay Cuối tháng (`notebook.rs`):** Có nút lọc nhanh *"Chưa đóng học phí"* và **Checklist hoàn thiện Sổ tay Cuối tháng (BM 00–07)** báo đủ/thiếu từng mục trước khi xuất Excel.
6. **Hồ sơ nhanh trượt phải (`inspector.rs`):** Có **Khung Tóm tắt 3 dòng đọc trực tiếp cho Phụ huynh nghe** (*Đi học — Học tập — Học phí*), 4 ô thời gian viết đầy đủ chữ tiếng Việt, mặc định hiện 10 buổi gần nhất + nút *Xem tất cả*.

## 3. Cập nhật Mốc v2.2.1 (Xuất Báo cáo Tháng 11 Sheet & 12 Mẫu trao đổi Phụ huynh)
- **Xuất Báo cáo Tháng chuẩn form SharePoint (`src/excel.rs`):** Xuất đầy đủ **11 sheet chuẩn** (`TRANG_CHU`, `DS_SV`, `DANH_MUC_CV`, `DS_CBL`, `DS_GV`, `DK_SHL`, `BB_HOP_LOP`, `TT_THAY_DOI`, `BC_NGHI_HOC_HOC_PHI`, `BC_VP_KT`, `PHAN_ANH`), lấy 100% dữ liệu trực tiếp từ hệ thống phần mềm (tự trích danh sách giảng viên giảng dạy `DS_GV` từ lịch sử điểm danh, tự tính tổng hợp nghỉ học & học phí 13 cột trong `BC_NGHI_HOC_HOC_PHI`).
- **Bộ 12 mẫu lý do & kịch bản trao đổi Phụ huynh (`src/parent_scripts.rs` + `src/ui/inspector.rs`):**
  - Chia 3 nhóm rõ ràng: *Chuyên cần* (4 mẫu), *Học tập* (4 mẫu), *Học phí & Kỷ luật* (4 mẫu).
  - Tự động gợi ý mẫu phù hợp nhất theo tình trạng thực tế của từng sinh viên (`suggest_template_id`) và tự điền tên SV, lớp, số buổi nghỉ, môn nguy cơ cấm thi, điểm trung bình, trạng thái học phí (`render_parent_message`).
  - Hỗ trợ 1-click **Chép mẫu gửi Zalo** và **Lưu vào Nhật ký PH**.
- **Hỗ trợ đa nền tảng macOS (`src/ui/theme.rs`, `scripts/build_macos.sh`):** Bổ sung font tiếng Việt hệ thống macOS (SF Pro / Arial Unicode / Helvetica Neue) và script đóng gói `HACTECH GVCN.app`.

## 4. Cập nhật Mốc v2.2.2 (Giữ nguyên 100% bố cục Excel mẫu gốc & Menu Help)
- **Điền trực tiếp vào file mẫu Excel gốc (`src/report_template.rs` + `assets/templates/bao_cao_thang_gvcn.xlsx`):** Không vẽ lại bằng `rust_xlsxwriter` mà dùng `TemplateFiller` thao tác OpenXML trực tiếp trên khung mẫu trắng 11 sheet giữ nguyên 100% bố cục, merged cells, styles, màu nền, viền, công thức Dashboard, hyperlink và data validation; chỉ điền dữ liệu thật từ phần mềm.
- **Menu Help & Hướng dẫn sử dụng (`src/ui/help.rs` + `src/ui/mod.rs`):** Bổ sung menu thả xuống `Help ▾` trên thanh trên cùng, nút *Hướng dẫn sử dụng (Help)* ở Sidebar và phím tắt `F1`, mở cửa sổ Hướng dẫn 5 chủ đề đầy đủ cho GVCN.

## 5. Cập nhật Mốc v3.0.0 (Giao diện mới 4 Phần chuẩn Google Stitch + macOS Universal)
- **Khung chuẩn Stitch (`src/ui/theme.rs`, `src/ui/mod.rs`):** Thanh trên cùng nền trắng mảnh `#FFFFFF` phân cấp rõ ràng, Sidebar trái `212px` rút gọn còn **4 Phần nghiệp vụ trọng tâm**, giữ sắc đỏ đô `#8B1538` làm điểm nhấn.
- **Phần 1 (`overview.rs`):** Dải thông tin lớp & Ban cán sự + 4 thẻ trụ cột (Chuyên cần 4 tuần, Học tập & Phổ điểm 4 mức, Học phí tháng, Mức độ cần quan tâm) + Bảng tổng quan 6 môn học song song với Việc cần xử lý & Khen thưởng + Danh sách SV cần chú ý.
- **Phần 2 (`student_360.rs`):** Thay ngăn kéo 370px bằng màn hình **Master–Detail 2 cột rộng** — cột trái lọc & chuyển nhanh `← Trước / Tiếp →` toàn lớp; cột phải hiển thị đồng thời Hero card, Lý lịch & Gia đình (Bố/Mẹ + Zalo), Chuyên cần 4 mốc & Học phí các tháng, Bảng hợp nhất Chuyên cần & Điểm GK/CK từng môn, 12 mẫu trao đổi PH và Dòng thời gian.
- **Phần 3 (`matrix.rs` + `temporal.rs`):** Ma trận kết hợp Chuyên cần & Điểm kèm xem nhanh Bản đồ ngày gần nhất & Cảnh báo nghỉ liên tiếp + tab chi tiết biểu đồ Tuần/Tháng.
- **Phần 4 (`notebook.rs` + `students_tuition.rs`):** Trung tâm Xuất Báo cáo Tháng 11 sheet kèm Checklist 5 bước + 5 tab Học phí tháng và Sổ tay GVCN (`PHAN_ANH`, `BC_VP_KT`, `BB_HOP_LOP`, `TT_THAY_DOI`).
- **Tài liệu workflow macOS (`docs/github_workflow_macos.yml`) & `scripts/build_macos.sh`:** Hỗ trợ build macOS Universal Binary (`aarch64-apple-darwin` + `x86_64-apple-darwin`).
- **Bản vá nóng `v3.0.1`:** Khắc phục triệt để lỗi kế thừa layout ngang khi dùng `egui::Frame::show` trực tiếp trong `ui.horizontal_top` ở `student_360.rs`, `overview.rs`, `matrix.rs` (bọc `Layout::top_down` tường minh), thay thế toàn bộ ký tự Unicode lỗi ô vuông trên Windows (`Help ▾`, `✓`, `⚠`, `★`) và bổ sung 4 unit test kiểm chứng tọa độ ở viewport `1366×768`.
