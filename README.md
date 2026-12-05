# HACTECH GVCN Desktop (Rust — Windows)

Phần mềm Desktop chạy trên **Windows 10/11 (64-bit)** viết bằng **Rust**, kế thừa đầy đủ nghiệp vụ và giao diện tổng quan của module **`hactech_gvcn`** (Odoo HACTECH). Giáo viên Chủ nhiệm chỉ cần nhập **tài khoản Quản lý Giảng dạy (QLGG)** của trường là có thể tự động đồng bộ toàn bộ lớp chủ nhiệm, theo dõi tình trạng học tập 360° của sinh viên và xuất báo cáo hàng tháng chuẩn mẫu Trường.

---

## 1. Tải về & Chạy ngay trên Windows (Release v1.0.0)

Truy cập trang phát hành chính thức: **[Releases v1.0.0](https://github.com/tunghactech/hactech-gvcn-desktop/releases/tag/v1.0.0)**

| Phiên bản | Dung lượng | Mô tả | Link tải trực tiếp |
| :--- | :---: | :--- | :--- |
| **`HactechGVCN.exe`** | ~6.3 MB | **Bản chạy độc lập (Portable)** — 1 file duy nhất, không cần cài đặt, copy sang máy Windows nào cũng chạy ngay. | [Tải HactechGVCN.exe](https://github.com/tunghactech/hactech-gvcn-desktop/releases/download/v1.0.0/HactechGVCN.exe) |
| **`HactechGVCN-Setup-1.0.0.exe`** | ~4.1 MB | **Bộ cài đặt Windows (Installer)** — tự động tạo lối tắt trên màn hình Desktop & Start Menu. | [Tải HactechGVCN-Setup-1.0.0.exe](https://github.com/tunghactech/hactech-gvcn-desktop/releases/download/v1.0.0/HactechGVCN-Setup-1.0.0.exe) |

> **Lưu ý khi mở lần đầu trên Windows:** Vì phần mềm nội bộ chưa mua chứng chỉ ký số thương mại (Code Signing), nếu Windows Defender SmartScreen hiện thông báo *"Windows protected your PC"*, bạn bấm **More info** → **Run anyway** để chạy bình thường.

---

## 2. Hướng dẫn Sử dụng cho Giáo viên Chủ nhiệm

### Bước 1: Đăng nhập & Đồng bộ dữ liệu QLGG
1. Mở **HACTECH GVCN Desktop** — phần mềm tự động mở cửa sổ ứng dụng độc lập (dùng Microsoft Edge/Chrome ở chế độ App).
2. Tại khung **Kết nối Tài khoản Quản lý Giảng dạy (QLGG HACTECH)**:
   - **Cổng QLGG:** Giữ mặc định `https://qlgg.hactech.edu.vn:8443`.
   - **Tài khoản & Mật khẩu QLGG:** Nhập tài khoản giảng viên của bạn.
   - **Nhớ mật khẩu cục bộ:** Tích chọn nếu muốn lần sau chỉ cần bấm **Đồng bộ QLGG ngay** mà không phải gõ lại mật khẩu (mật khẩu được mã hóa cục bộ trên máy).
3. Bấm **Đăng nhập & Đồng bộ lớp GVCN**. Phần mềm sẽ tự động tải:
   - Danh sách Học kỳ & tất cả các lớp bạn được phân công làm GVCN.
   - 100% hồ sơ sinh viên & thông tin Bố/Mẹ.
   - Nhật ký điểm danh từng buổi (Có mặt, Vắng không phép, Có phép, Đi muộn) và tỷ lệ vắng từng môn (**cảnh báo nguy cơ cấm thi ≥ 20%**).
   - Bảng điểm **Giữa kỳ & Cuối kỳ**.

### Bước 2: Theo dõi tổng quan & Hồ sơ 360° Sinh viên
- **Bộ lọc thời gian linh hoạt:** Chuyển nhanh giữa `Hôm nay` | `Tuần này` | `Tháng` | `Cả học kỳ` | `Khoảng ngày tùy chỉnh`, kết hợp tìm kiếm theo Mã SV / Họ tên / Môn học / SĐT phụ huynh và lọc theo mức cảnh báo.
- **6 Khối KPI đầu trang:** Sĩ số lớp (đi học đủ 100%), Báo động đỏ (Cấm thi ≥20% / ≥10 buổi / Xin rút HP), Cảnh báo (≥3 buổi / Chưa nộp HP), Lượt vắng trong kỳ lọc, Tỷ lệ hoàn thành học phí tháng, Phản ánh & Liên hệ PH.
- **5 Tab nghiệp vụ chuyên sâu:**
  1. **Tổng quan & Cảnh báo trọng điểm:** Danh sách sinh viên cần ưu tiên xử lý kèm biểu đồ môn vắng nhiều, nút **Zalo Bố / Zalo Mẹ 1-chạm**, nút **Copy tin** (tự soạn sẵn tin nhắn chuẩn sư phạm cá nhân hóa theo từng sinh viên) và nút đánh dấu **Đã LH**.
  2. **Toàn bộ Sinh viên:** Bảng tổng hợp chuyên cần Hôm nay / Tuần / Tháng / Cả kỳ, điểm TB, học phí, SĐT gia đình.
  3. **Quản lý Học phí theo tháng:** Chuyển nhanh 1-click trạng thái *Đã nộp / Chưa nộp / Xin rút HP / Miễn giảm* kèm lý do.
  4. **Chi tiết Điểm danh:** Nhật ký từng buổi Vắng KP / Có phép / Đi muộn theo ngày, môn, tiết học và giảng viên.
  5. **Sổ tay Cuối tháng (BM 04–07):** Thêm mới và quản lý trực tiếp *Nhật ký Liên hệ PH & Phản ánh (`PHAN_ANH`)*, *Vi phạm & Khen thưởng (`BC_VP_KT`)*, *Biên bản Họp lớp (`BB_HOP_LOP`)*, *Thay đổi thông tin SV (`TT_THAY_DOI`)*.
- **Hồ sơ 360° Sinh viên:** Bấm vào tên sinh viên hoặc nút **360°** để xem xu hướng chuyên cần theo tháng/tuần, tỷ lệ vắng từng môn, bảng điểm Giữa kỳ + Cuối kỳ, sửa thông tin gia đình / chức vụ Ban cán sự lớp và ghi nhanh nhật ký liên hệ phụ huynh.

### Bước 3: Xuất Báo cáo Excel (`.xlsx`)
Ngay trên thanh tiêu đề có sẵn 2 nút xuất báo cáo chuẩn định dạng HACTECH:
1. **Xuất Báo cáo Kỳ lọc (`.xlsx`):** Gồm 4 sheet (`TONG_QUAN_LOP`, `CHI_TIET_SINH_VIEN`, `NHAT_KY_NGHI_HOC`, `TINH_HINH_HOC_PHI`) theo đúng khoảng thời gian đang lọc.
2. **Xuất Sổ tay Tháng (BM 00–07):** Báo cáo hàng tháng chuẩn mẫu Trường gồm 9 sheet (`TRANG_CHU`, `DS_SV`, `DS_CBL`, `BC_NGHI_HOC_HOC_PHI`, `BC_VP_KT`, `PHAN_ANH`, `BB_HOP_LOP`, `TT_THAY_DOI`, `TONG_HOP_DIEM`).

### Dữ liệu cục bộ & Bảo toàn thông tin
- Toàn bộ dữ liệu được lưu trong CSDL SQLite cục bộ tại:
  ```text
  %LOCALAPPDATA%\HACTECH\HactechGVCN\data\hactech_gvcn.db
  ```
- Bạn có thể mở xem lại dữ liệu kể cả khi không có Internet. Khi bấm đồng bộ lại từ QLGG, phần mềm **tự động bảo toàn** các thông tin bạn đã nhập bổ sung (học phí từng tháng, chức vụ lớp, ghi chú gia đình, nhật ký PH, vi phạm/khen thưởng, biên bản họp lớp).
- Khi xong việc, bấm nút **Thoát** ở góc phải trên cùng để tắt hoàn toàn tiến trình phần mềm.

---

## 3. Hướng dẫn Tự biên dịch (Dành cho Lập trình viên)

### Biên dịch trên máy Windows
1. Cài đặt [Rustup](https://rustup.rs/) (toolchain `x86_64-pc-windows-msvc`).
2. Mở PowerShell tại thư mục mã nguồn và chạy:
   ```powershell
   .\build_windows.ps1
   ```
   Sản phẩm sinh ra tại `dist\HactechGVCN.exe`.
3. *(Tùy chọn)* Đóng gói bộ cài đặt Windows bằng **Inno Setup 6**:
   ```powershell
   iscc installer\hactech-gvcn.iss
   ```

### Tự động biên dịch & phát hành qua GitHub Actions
Mỗi khi có commit mới đẩy lên nhánh `main` (hoặc chạy thủ công tại tab **Actions → Build Windows EXE → Run workflow**), GitHub Actions sẽ tự động biên dịch bản release Windows 64-bit, đóng gói cả `HactechGVCN.exe` lẫn `HactechGVCN-Setup-1.0.0.exe` và cập nhật lên trang **Releases**.

---

## 4. Cấu trúc Mã nguồn

```text
hactech-gvcn-desktop/
├── Cargo.toml                           # Cấu hình crate Rust (axum, reqwest, rusqlite, rust_xlsxwriter)
├── build_windows.ps1                    # Script build 1-click trên Windows
├── installer/hactech-gvcn.iss           # Script Inno Setup đóng gói bộ cài đặt Windows
├── .github/workflows/build-windows.yml  # GitHub Actions tự động build & phát hành Release .exe
├── src/
│   ├── main.rs                          # Khởi chạy SQLite, Axum local server & mở cửa sổ App Windows
│   ├── models.rs                        # Kiểu dữ liệu QLGG, SQLite & DTO cho Dashboard 360°
│   ├── db.rs                            # Tầng lưu trữ SQLite cục bộ (bảo toàn dữ liệu thủ công khi sync)
│   ├── qlgg.rs                          # Client gọi trực tiếp REST API QLGG HACTECH
│   ├── analytics.rs                     # Engine thống kê KPI, cảnh báo cấm thi & Hồ sơ 360°
│   ├── excel.rs                         # Xuất báo cáo Excel kỳ lọc & Sổ tay GVCN BM 00-07
│   └── server.rs                        # REST API cục bộ & phục vụ giao diện nhúng sẵn
└── assets/
    ├── index.html                       # Giao diện Dashboard GVCN 360° (nhúng trong binary)
    ├── style.css                        # Phong cách HACTECH (không phụ thuộc CDN ngoài)
    └── app.js                           # Logic tương tác SPA đầy đủ
```
