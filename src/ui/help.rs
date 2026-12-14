use egui::{Color32, Context, Margin, RichText, Rounding, ScrollArea, Stroke, Vec2};

use crate::ui::theme::*;
use crate::updater;

pub const HELP_TOPICS: [&str; 5] = [
    "1. Bắt đầu nhanh",
    "2. Theo dõi lớp hàng ngày",
    "3. Trao đổi Phụ huynh",
    "4. Báo cáo cuối tháng",
    "5. Cập nhật & Giới thiệu",
];

pub fn render_help_window(ctx: &Context, open: &mut bool, active_topic: &mut usize) {
    if !*open {
        return;
    }

    let mut is_open = *open;
    egui::Window::new("Hướng dẫn sử dụng — HACTECH GVCN Desktop")
        .open(&mut is_open)
        .collapsible(false)
        .resizable(true)
        .default_size(Vec2::new(780.0, 560.0))
        .min_size(Vec2::new(620.0, 440.0))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            // Thanh chọn chủ đề dạng nút ngang dễ bấm
            ui.horizontal_wrapped(|ui| {
                for (idx, title) in HELP_TOPICS.iter().enumerate() {
                    let selected = *active_topic == idx;
                    let fill = if selected { BRAND } else { BG_APP };
                    let fg = if selected { Color32::WHITE } else { TEXT_MAIN };
                    let btn = egui::Button::new(RichText::new(*title).color(fg).strong().size(12.5))
                        .fill(fill)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(0.0, 30.0));
                    if ui.add(btn).clicked() {
                        *active_topic = idx;
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            ScrollArea::vertical()
                .id_salt("help_content_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| match *active_topic {
                    0 => render_topic_quickstart(ui),
                    1 => render_topic_daily(ui),
                    2 => render_topic_parent(ui),
                    3 => render_topic_monthly_report(ui),
                    _ => render_topic_about(ui),
                });

            ui.add_space(8.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "HACTECH GVCN Desktop v{}  ·  Nhấn F1 bất kỳ lúc nào để mở Hướng dẫn",
                        updater::CURRENT_VERSION
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(primary_button("Đóng hướng dẫn")).clicked() {
                        *open = false;
                    }
                });
            });
        });

    if !is_open {
        *open = false;
    }
}

fn section_card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(14.0).strong().color(BRAND));
            ui.add_space(6.0);
            body(ui);
        });
    ui.add_space(8.0);
}

fn bullet(ui: &mut egui::Ui, lead: &str, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("•").strong().color(BRAND));
        if !lead.is_empty() {
            ui.label(RichText::new(lead).strong().size(13.0).color(TEXT_MAIN));
        }
        ui.label(RichText::new(text).size(13.0).color(TEXT_MAIN));
    });
    ui.add_space(3.0);
}

fn render_topic_quickstart(ui: &mut egui::Ui) {
    section_card(ui, "Bước 1: Đăng nhập Cổng QLGG lần đầu", |ui| {
        bullet(ui, "Cổng QLGG: ", "Giữ nguyên mặc định https://qlgg.hactech.edu.vn:8443.");
        bullet(ui, "Tài khoản & Mật khẩu: ", "Nhập đúng tài khoản giảng viên dùng trên cổng QLGG.");
        bullet(ui, "Ghi nhớ đăng nhập: ", "Tích chọn để phần mềm lưu phiên đăng nhập cục bộ, những lần mở sau vào thẳng dữ liệu lớp mà không cần gõ lại mật khẩu.");
        bullet(ui, "Phím tắt: ", "Nhấn Enter sau khi nhập mật khẩu để đăng nhập nhanh.");
    });

    section_card(ui, "Bước 2: Chọn lớp chủ nhiệm & Đồng bộ dữ liệu", |ui| {
        bullet(ui, "Chọn lớp & kỳ xem: ", "Ở thanh trên cùng, chọn lớp chủ nhiệm (nếu phụ trách nhiều lớp) và chọn kỳ xem: Hôm nay / Tuần / Tháng / Cả kỳ.");
        bullet(ui, "Đồng bộ QLGG: ", "Bấm nút \"Đồng bộ QLGG\" ở góc trên bên phải để tải mới nhất danh sách sinh viên, điểm danh từng buổi và điểm quá trình/thi từ hệ thống Trường.");
        bullet(ui, "Làm việc khi mất mạng: ", "Toàn bộ dữ liệu sau khi đồng bộ được lưu trong máy (SQLite), thầy/cô vẫn mở xem, ghi chú Sổ tay và xuất Excel bình thường ngay cả khi không có Internet.");
    });
}

fn render_topic_daily(ui: &mut egui::Ui) {
    section_card(ui, "4 phần quản lý trọng tâm ở thanh bên trái", |ui| {
        bullet(ui, "1. Tổng quan cả lớp: ", "Xem trọn 4 trụ cột sức khỏe lớp (Chuyên cần + xu hướng 4 tuần, Học tập & Phổ điểm 4 mức, Học phí tháng, Mức độ cần quan tâm), Bảng tổng quan từng Môn học, Việc cần xử lý hôm nay và Danh sách sinh viên cần chú ý.");
        bullet(ui, "2. Hồ sơ từng Sinh viên: ", "Bố cục 2 cột rộng — chọn nhanh hoặc bấm Trước/Tiếp ở danh sách lớp bên trái để xem trọn Lý lịch/Gia đình, 4 mốc thời gian, Bảng hợp nhất Chuyên cần & Điểm GK/CK từng môn, 12 mẫu trao đổi PH và Dòng thời gian.");
        bullet(ui, "3. Ma trận & Lịch điểm danh: ", "Bảng ma trận Sinh viên × Môn học (Chuyên cần / Điểm số / Kết hợp cả 2) kèm Bản đồ chuyên cần theo ngày, Cảnh báo nghỉ nhiều ngày liên tiếp và Biểu đồ Tuần/Tháng.");
        bullet(ui, "4. Học phí & Báo cáo tháng: ", "Cập nhật nhanh Học phí tháng, Checklist hoàn thiện 5 bước và ghi Sổ tay (Phản ánh, Vi phạm/Khen thưởng, Họp lớp, Thay đổi thông tin) trước khi xuất 11 sheet chuẩn mẫu Trường.");
    });
}

fn render_topic_parent(ui: &mut egui::Ui) {
    section_card(ui, "Mở Hồ sơ chi tiết 360° của từng sinh viên", |ui| {
        bullet(ui, "Cách mở: ", "Chọn mục \"Hồ sơ từng Sinh viên\" ở thanh bên trái hoặc bấm vào tên sinh viên / nút \"Hồ sơ 360°\" ở bất kỳ bảng nào.");
        bullet(ui, "Đầy đủ trên 1 màn hình: ", "Thấy ngay chỉ số Chuyên cần/ĐTB/Học phí, SĐT Bố/Mẹ kèm nút Zalo, bảng chi tiết từng môn và lịch sử nghỉ gần nhất để trao đổi ngay khi gọi phụ huynh.");
    });

    section_card(ui, "Sử dụng 12 mẫu lý do trao đổi Phụ huynh", |ui| {
        bullet(ui, "Tự động gợi ý: ", "Chuyển sang tab \"Gia đình & Nhật ký\" trong Hồ sơ sinh viên. Phần mềm tự chọn mẫu phù hợp nhất theo tình trạng thực tế của sinh viên (Chuyên cần / Học tập / Học phí & Kỷ luật).");
        bullet(ui, "Tự điền số liệu thật: ", "Nội dung tin nhắn đã tự điền sẵn tên SV, lớp, số buổi nghỉ, môn nguy cơ cấm thi, điểm trung bình, tình trạng học phí. Thầy/cô có thể sửa lại câu chữ nếu muốn.");
        bullet(ui, "Gửi Zalo & Lưu nhật ký: ", "Bấm \"Chép mẫu gửi Zalo\" để dán thẳng vào Zalo phụ huynh, sau đó bấm \"Lưu vào Nhật ký PH\" để tự động ghi nhận vào sheet PHAN_ANH cuối tháng.");
    });
}

fn render_topic_monthly_report(ui: &mut egui::Ui) {
    section_card(ui, "Quy trình 3 bước xuất Báo cáo cuối tháng chuẩn mẫu Trường", |ui| {
        bullet(ui, "Bước 1 — Đồng bộ & rà soát Học phí: ", "Bấm \"Đồng bộ QLGG\" để cập nhật đủ điểm danh tháng báo cáo. Vào mục \"Học phí & Báo cáo tháng\" cập nhật trạng thái nộp học phí các bạn chưa nộp.");
        bullet(ui, "Bước 2 — Hoàn thiện Checklist & Sổ tay: ", "Kiểm tra thanh Checklist 5 bước ngay đầu màn hình và bổ sung các mục phát sinh (Phản ánh, Vi phạm/Khen thưởng, Biên bản họp lớp, Thay đổi thông tin).");
        bullet(ui, "Bước 3 — Xuất file Excel: ", "Chọn đúng Tháng báo cáo ở thanh trên cùng → bấm nút \"Xuất Báo cáo Tháng\" → chọn nơi lưu file .xlsx.");
    });

    section_card(ui, "Giữ nguyên 100% bố cục & công thức file mẫu 11 Sheet", |ui| {
        bullet(ui, "Cấu trúc chuẩn: ", "File xuất ra giữ nguyên tuyệt đối bố cục, màu nền, viền, liên kết điều hướng và công thức tự động của cả 11 sheet (TRANG_CHU, DS_SV, DANH_MUC_CV, DS_CBL, DS_GV, DK_SHL, BB_HOP_LOP, TT_THAY_DOI, BC_NGHI_HOC_HOC_PHI, BC_VP_KT, PHAN_ANH).");
        bullet(ui, "Tự động tính Dashboard: ", "Khi mở bằng Microsoft Excel, trang TRANG_CHU tự động tổng hợp Sĩ số, Lượt SV nghỉ học, % Học phí đã nộp, Vi phạm/Khen thưởng và Phản ánh chưa xử lý từ dữ liệu phần mềm đã điền.");
        bullet(ui, "Ghi chú thêm: ", "Ngoài \"Xuất Báo cáo Tháng\", có thể bấm \"Xuất Excel Kỳ đang lọc\" trong menu Trợ giúp hoặc Sổ tay khi cần bảng điểm danh riêng của tuần/ngày đang lọc.");
    });
}

fn render_topic_about(ui: &mut egui::Ui) {
    section_card(ui, "Tự động cập nhật phiên bản mới (Auto-Updater)", |ui| {
        bullet(ui, "Kiểm tra tự động: ", "Mỗi lần mở phần mềm (hoặc khi bấm \"Kiểm tra cập nhật\" ở thanh bên trái / menu Trợ giúp), ứng dụng tự kiểm tra bản mới từ kênh phát hành chính thức.");
        bullet(ui, "Nâng cấp 1-click: ", "Khi có thanh thông báo bản mới màu xanh, bấm \"Cập nhật ngay\" → phần mềm tự tải, tự thay thế và khởi động lại. Toàn bộ dữ liệu SQLite, mật khẩu và Sổ tay đã nhập được giữ nguyên 100%.");
    });

    section_card(ui, "Thông tin phần mềm & Hỗ trợ kỹ thuật", |ui| {
        bullet(ui, "Phần mềm: ", &format!("HACTECH GVCN Desktop v{}", updater::CURRENT_VERSION));
        bullet(ui, "Đơn vị phát triển: ", "Khoa Công nghệ Thông tin — Trường Cao đẳng Nghề Bách Khoa Hà Nội (HACTECH).");
        bullet(ui, "Phím tắt hữu ích: ", "F1: Mở cửa sổ Hướng dẫn sử dụng  ·  Enter: Đăng nhập nhanh.");
        bullet(ui, "Xử lý sự cố thường gặp: ", "Nếu không đồng bộ được, kiểm tra kết nối mạng/VPN tới cổng QLGG rồi vào \"Tài khoản / Đăng nhập\" để đăng nhập lại lấy phiên mới.");
    });
}
