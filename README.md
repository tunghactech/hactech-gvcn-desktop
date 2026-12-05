# HACTECH GVCN Desktop (Rust — Windows)

Phần mềm Desktop chạy trên **Windows 10/11** viết bằng **Rust**, kế thừa đầy đủ nghiệp vụ và giao diện trực quan của module **`hactech_gvcn`** (Odoo `10.0.0.6`). Giáo viên Chủ nhiệm chỉ cần nhập **tài khoản Quản lý Giảng dạy (QLGG)** của trường là có thể tự động đồng bộ toàn bộ lớp chủ nhiệm, theo dõi tình trạng học tập 360° của sinh viên và xuất báo cáo hàng tháng chuẩn mẫu trường.

---

## 1. Tính năng nổi bật

- **1 file `.exe` duy nhất, không cần cài Python/Odoo/Node.js**: Toàn bộ giao diện Dashboard 360° được nhúng trực tiếp vào file thực thi Rust, khi chạy tự động mở cửa sổ ứng dụng độc lập (qua Microsoft Edge `--app` có sẵn trên Windows 10/11).
- **Kết nối trực tiếp cổng QLGG (`https://qlgg.hactech.edu.vn:8443`)**:
  - Đăng nhập bằng tài khoản QLGG cá nhân của từng GVCN.
  - Tự động tải danh sách Học kỳ, các lớp được phân công làm GVCN, 100% hồ sơ sinh viên & phụ huynh, điểm danh chi tiết từng buổi (`absenceDetail`, `permissionDetail`, `lateDetail`, `presenceDetail`), thống kê vắng từng môn & cảnh báo **nguy cơ cấm thi (≥20%)**, bảng điểm **Giữa kỳ & Cuối kỳ**.
- **CSDL SQLite cục bộ (`%LOCALAPPDATA%\HACTECH\HactechGVCN\data\hactech_gvcn.db`)**:
  - Mở xem lại tức thì kể cả khi không có mạng.
  - Tự động bảo toàn các thông tin GVCN nhập bổ sung khi đồng bộ lại: tình trạng học phí từng tháng, chức vụ Ban cán sự lớp, lưu ý hoàn cảnh gia đình, nhật ký liên hệ phụ huynh, vi phạm/khen thưởng, biên bản họp lớp.
- **Dashboard Tổng quan & Hồ sơ 360° Sinh viên**:
  - 6 thẻ KPI trực quan + Bộ lọc linh hoạt theo `Hôm nay` / `Tuần này` / `Tháng` / `Cả học kỳ` / `Khoảng ngày tùy chỉnh`.
  - 5 Tab nghiệp vụ: *Tổng quan & Cảnh báo trọng điểm*, *Toàn bộ Sinh viên*, *Quản lý Học phí theo tháng*, *Chi tiết Điểm danh*, *Sổ tay Cuối tháng (CRUD trực tiếp)*.
  - Nút **Zalo Bố / Zalo Mẹ 1-chạm** kèm tính năng tự soạn và sao chép tin nhắn cá nhân hóa chuẩn sư phạm.
- **Xuất 2 loại Báo cáo Excel (`.xlsx`) chuẩn HACTECH**:
  1. **Báo cáo Tổng hợp Kỳ lọc** (4 sheet: `TONG_QUAN_LOP`, `CHI_TIET_SINH_VIEN`, `NHAT_KY_NGHI_HOC`, `TINH_HINH_HOC_PHI`).
  2. **Sổ tay GVCN Cuối tháng chuẩn mẫu Trường BM 00 – BM 07** (9 sheet: `TRANG_CHU`, `DS_SV`, `DS_CBL`, `BC_NGHI_HOC_HOC_PHI`, `BC_VP_KT`, `PHAN_ANH`, `BB_HOP_LOP`, `TT_THAY_DOI`, `TONG_HOP_DIEM`).

---

## 2. Hướng dẫn Biên dịch ra file `.exe` trên Windows

### Cách 1: Build trực tiếp trên máy Windows
1. Cài đặt **Rustup** tại https://rustup.rs/ (chọn toolchain mặc định `x86_64-pc-windows-msvc`).
2. Mở PowerShell tại thư mục `gvcn_desktop/` và chạy:
   ```powershell
   .\build_windows.ps1
   ```
3. File chạy độc lập được tạo tại: `dist\HactechGVCN.exe`. Copy file này sang bất kỳ máy Windows 10/11 nào là chạy ngay!

### Cách 2: Đóng gói thành bộ cài đặt Windows (`Setup.exe`)
Cài **Inno Setup 6**, sau đó chạy:
```powershell
iscc installer\hactech-gvcn.iss
```
File cài đặt được tạo tại `dist\HactechGVCN-Setup-1.0.0.exe`.

### Cách 3: Tự động build bằng GitHub Actions
Đẩy thư mục `gvcn_desktop` lên một repository GitHub → vào tab **Actions** → chạy workflow `Build Windows EXE` và tải về artifact `HactechGVCN-Windows-x64`.

---

## 3. Cấu trúc Mã nguồn

```text
gvcn_desktop/
├── Cargo.toml                  # Khai báo phụ thuộc Rust (axum, reqwest, rusqlite, rust_xlsxwriter)
├── build_windows.ps1           # Script build 1-click trên Windows
├── installer/hactech-gvcn.iss  # Script tạo bộ cài đặt Windows (Inno Setup)
├── src/
│   ├── main.rs                 # Khởi chạy SQLite, Axum local server & mở cửa sổ App Windows
│   ├── models.rs               # Kiểu dữ liệu QLGG, SQLite & DTO cho Dashboard 360°
│   ├── db.rs                   # Tầng lưu trữ SQLite cục bộ (bảo toàn dữ liệu thủ công khi sync)
│   ├── qlgg.rs                 # Client gọi trực tiếp REST API QLGG HACTECH
│   ├── analytics.rs            # Engine thống kê KPI, cảnh báo cấm thi & Hồ sơ 360°
│   ├── excel.rs                # Xuất báo cáo Excel kỳ lọc & Sổ tay GVCN BM 00-07
│   └── server.rs               # REST API cục bộ & phục vụ giao diện nhúng sẵn
└── assets/
    ├── index.html              # Giao diện Dashboard GVCN 360° (nhúng trong binary)
    ├── style.css               # Phong cách HACTECH (không phụ thuộc CDN ngoài)
    └── app.js                  # Logic tương tác SPA đầy đủ
```
