# HACTECH GVCN Desktop v2.0 (Native Windows App — Rust)

Phần mềm **Native Windows Desktop** viết thuần bằng **Rust (`egui` / `eframe` + `egui_plot` + `rusqlite`)** cho đội ngũ Giáo viên Chủ nhiệm Trường Cao đẳng Nghề Bách Khoa Hà Nội (**HACTECH**).

Phiên bản **v2.0** loại bỏ hoàn toàn giao diện web/trình duyệt, chuyển sang **cửa sổ ứng dụng Desktop thuần Windows 11 Fluent** với **4 trục giám sát toàn diện**: *Tổng quan Lớp* ↔ *Theo Môn học* ↔ *Ma trận Sinh viên × Môn học* ↔ *Trục thời gian Ngày/Tuần/Tháng/Học kỳ* kèm **Inspector 360° trượt phải**.

---

## 1. Tải về & Chạy ngay trên Windows (64-bit)

Truy cập trang phát hành mới nhất: **[GitHub Releases](https://github.com/tunghactech/hactech-gvcn-desktop/releases)**

- **`HactechGVCN.exe`**: Bản chạy độc lập 1 file duy nhất (Portable, không cần trình duyệt, không cần cài đặt).
- **`HactechGVCN-Setup-2.0.0.exe`**: Bộ cài đặt Windows chuẩn có lối tắt ngoài Desktop & Start Menu.

> **Lưu ý khi mở lần đầu trên Windows:** Nếu Windows SmartScreen hiện cảnh báo *"Windows protected your PC"* do ứng dụng nội bộ chưa ký số thương mại, bấm **More info** → **Run anyway**.

---

## 2. Điểm nổi bật của Phiên bản v2.0 (Native Desktop)

1. **Thuần Native Windows (`egui/eframe`) — không dùng Edge/WebView2:**
   - Khởi động tức thì, ưu tiên font `Segoe UI` gốc Windows 11 (kèm font Tiếng Việt nhúng sẵn làm dự phòng).
   - Bố cục Desktop chuyên nghiệp: **Top Command Bar** + **Navigation Rail bên trái** + **Vùng làm việc trung tâm** + **Inspector 360° trượt phải** (xem chi tiết SV/Môn mà không rời màn hình đang làm việc).
2. **Mô hình 4 Trục Giám sát Toàn diện của GVCN:**
   - **Tổng quan Lớp (Command Center):** 5 thẻ KPI lớn, biểu đồ đường xu hướng chuyên cần theo tuần, **Hàng đợi việc cần làm hôm nay** (SV vắng hôm nay, SV nghỉ liên tiếp, SV cận ngưỡng 15–19%, học phí, Sổ tay tháng), bảng Top SV rủi ro theo **Điểm Rủi ro Sớm (0–100)**.
   - **Góc nhìn theo Môn học:** Tổng hợp tỷ lệ chuyên cần cả lớp, số lượt vắng, số SV cấm thi (`≥20%`), cận ngưỡng (`15–19%`), ĐTB Giữa kỳ / Cuối kỳ và **Biểu đồ cột Phổ điểm 4 mức** (`<5`, `5–6.9`, `7–8.4`, `8.5–10`) của từng môn.
   - **Ma trận Lớp (`Sinh viên × Môn học`):** Nhìn tổng thể từng sinh viên đi học và điểm số ra sao ở từng môn; chuyển nhanh 3 chế độ ô (*Vắng + Điểm* / *Chỉ Chuyên cần* / *Chỉ Điểm*); bấm vào bất kỳ ô nào để mở chi tiết buổi vắng & điểm môn đó ở Inspector phải.
   - **Trục Thời gian (Ngày / Tuần / Tháng / Học kỳ):** Lưới **Heatmap mật độ vắng theo Ngày** (bấm vào từng ngày xem ngay ai vắng), biểu đồ xu hướng theo **Tuần** và **Tháng**, danh sách cảnh báo sớm **SV nghỉ liên tiếp ≥ 2 ngày**.
3. **Sinh viên, Học phí tháng & Sổ tay Cuối tháng (BM 00–07):**
   - Cập nhật học phí tháng 1-click, sửa thông tin gia đình & Ban cán sự lớp, mở **Zalo Bố / Zalo Mẹ 1-chạm** + Copy tin nhắn cá nhân hóa chuẩn sư phạm.
   - Quản lý trực tiếp 4 loại sổ (*Liên hệ PH & Phản ánh*, *Vi phạm & Khen thưởng*, *Biên bản Họp lớp*, *Thay đổi thông tin SV*) và xuất 2 loại báo cáo **Excel (`.xlsx`)** qua hộp thoại lưu file chuẩn Windows (`rfd`):
     - **Báo cáo Excel Kỳ lọc** (4 sheet).
     - **Sổ tay GVCN Cuối tháng BM 00–07** (9 sheet chuẩn mẫu Trường).

---

## 3. Lưu trữ Cục bộ & Tự biên dịch

- CSDL SQLite cục bộ lưu tại: `%LOCALAPPDATA%\HACTECH\HactechGVCN\data\hactech_gvcn.db` (tự động bảo toàn dữ liệu nhập tay khi đồng bộ lại từ QLGG).
- Biên dịch trên Windows: cài [Rustup](https://rustup.rs/) rồi chạy `.\build_windows.ps1` (hoặc dùng GitHub Actions tự động build mỗi khi push lên `main`).
