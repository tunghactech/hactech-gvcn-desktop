use crate::models::{SelectedClassDto, StudentRowDto};

#[derive(Debug, Clone, Copy)]
pub struct ParentReasonTemplate {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
}

pub const PARENT_TEMPLATES: &[ParentReasonTemplate] = &[
    // Nhóm A: Chuyên cần & Đi học
    ParentReasonTemplate {
        id: "ban_risk",
        group: "Chuyên cần",
        title: "Cảnh báo nguy cơ cấm thi (vắng ≥ 20% môn học)",
    },
    ParentReasonTemplate {
        id: "near_ban",
        group: "Chuyên cần",
        title: "Nhắc nhở sớm — sắp chạm ngưỡng cấm thi (15%–19%)",
    },
    ParentReasonTemplate {
        id: "streak_absent",
        group: "Chuyên cần",
        title: "Nghỉ học liên tiếp nhiều ngày không xin phép",
    },
    ParentReasonTemplate {
        id: "late_or_scattered",
        group: "Chuyên cần",
        title: "Đi học muộn / nghỉ rải rác một số buổi trong tháng",
    },
    ParentReasonTemplate {
        id: "praise_attendance",
        group: "Chuyên cần",
        title: "Biểu dương sinh viên đi học chuyên cần đầy đủ 100%",
    },
    // Nhóm B: Học tập & Điểm số
    ParentReasonTemplate {
        id: "low_midterm",
        group: "Học tập",
        title: "Điểm kiểm tra giữa kỳ thấp (< 5.0) — cần ôn tập gấp",
    },
    ParentReasonTemplate {
        id: "failed_subject",
        group: "Học tập",
        title: "Có môn chưa đạt / cần thi lại — phối hợp đốc thúc",
    },
    ParentReasonTemplate {
        id: "praise_study",
        group: "Học tập",
        title: "Khen ngợi kết quả học tập tốt / có tiến bộ rõ rệt",
    },
    // Nhóm C: Kỷ luật, Học phí & Nguyện vọng
    ParentReasonTemplate {
        id: "tuition_unpaid",
        group: "Học phí & Kỷ luật",
        title: "Nhắc nhở hoàn thành học phí tháng đúng thời hạn",
    },
    ParentReasonTemplate {
        id: "tuition_withdraw",
        group: "Học phí & Kỷ luật",
        title: "Trao đổi thủ tục xin rút học phí / bảo lưu / thôi học",
    },
    ParentReasonTemplate {
        id: "discipline_issue",
        group: "Học phí & Kỷ luật",
        title: "Vi phạm nội quy lớp học / tác phong / chưa tập trung",
    },
    ParentReasonTemplate {
        id: "invite_meeting",
        group: "Học phí & Kỷ luật",
        title: "Mời gia đình trao đổi trực tiếp về học tập & kỷ luật",
    },
];

/// Tự động đề xuất mã mẫu lý do phù hợp nhất với tình trạng thực tế của sinh viên
pub fn suggest_template_id(st: &StudentRowDto) -> &'static str {
    if st.study_status == "withdrawing" || st.tuition_status == "withdrawing" {
        "tuition_withdraw"
    } else if st.has_ban_risk {
        "ban_risk"
    } else if st.max_subject_absence_rate >= 15.0 {
        "near_ban"
    } else if st.absent_semester >= 5 {
        "streak_absent"
    } else if st.tuition_status == "unpaid" {
        "tuition_unpaid"
    } else if st.avg_score > 0.0 && st.avg_score < 5.0 {
        "low_midterm"
    } else if st.absent_semester > 0 || st.late_semester >= 2 {
        "late_or_scattered"
    } else if st.avg_score >= 7.5 {
        "praise_study"
    } else {
        "praise_attendance"
    }
}

/// Tạo nội dung tin nhắn / kịch bản trao đổi chuẩn sư phạm với Phụ huynh từ dữ liệu thực tế
pub fn render_parent_message(
    template_id: &str,
    st: &StudentRowDto,
    cls: Option<&SelectedClassDto>,
    selected_month: &str,
) -> String {
    let parent_call = if !st.father_name.is_empty() && !st.father_name.to_lowercase().contains("đã mất") {
        format!("Anh/Chị {}", st.father_name)
    } else if !st.mother_name.is_empty() && !st.mother_name.to_lowercase().contains("đã mất") {
        format!("Anh/Chị {}", st.mother_name)
    } else {
        "Quý Phụ huynh".to_string()
    };

    let cls_name = cls.map(|c| c.name.as_str()).unwrap_or("lớp chủ nhiệm");
    let gvcn_name = cls
        .map(|c| c.teacher_name.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Giáo viên Chủ nhiệm");
    let gvcn_phone = cls.map(|c| c.teacher_phone.as_str()).unwrap_or("");
    let phone_part = if gvcn_phone.is_empty() {
        String::new()
    } else {
        format!(" (SĐT: {})", gvcn_phone)
    };

    let intro = format!(
        "Kính chào {}, tôi là {} — Giáo viên Chủ nhiệm lớp {}{}, Trường CĐN Bách Khoa Hà Nội (HACTECH). Tôi xin phép trao đổi nhanh về tình hình của em {} (Mã SV: {}):",
        parent_call, gvcn_name, cls_name, phone_part, st.name, st.code
    );

    let body = match template_id {
        "ban_risk" => format!(
            "Tính từ đầu học kỳ đến nay, em đã nghỉ {} buổi không phép (tháng {} nghỉ {} buổi). Đặc biệt, em đang ở mức CẢNH BÁO NGUY CƠ CẤM THI (vắng từ 20% số tiết trở lên) ở môn: {}. Nếu không khắc phục ngay, em sẽ không đủ điều kiện dự thi kết thúc môn và phải học lại. Rất mong gia đình trao đổi ngay với em và phản hồi lại cho GVCN để cùng tìm hướng hỗ trợ kịp thời.",
            st.absent_semester,
            selected_month,
            st.absent_month,
            if st.ban_risk_subjects.is_empty() { &st.missed_subjects_summary } else { &st.ban_risk_subjects }
        ),
        "near_ban" => format!(
            "Hiện tại em đã nghỉ {} buổi trong học kỳ (tỷ lệ vắng môn cao nhất đạt {:.0}% — rất sát mốc 20% bị cấm thi). Các môn em vắng gồm: {}. Chỉ cần nghỉ thêm 1 buổi nữa là em có nguy cơ bị cấm thi. Kính đề nghị gia đình nhắc nhở em đi học đầy đủ tất cả các buổi còn lại của học kỳ.",
            st.absent_semester,
            st.max_subject_absence_rate,
            if st.missed_subjects_summary.is_empty() { "theo bảng điểm danh lớp" } else { &st.missed_subjects_summary }
        ),
        "streak_absent" => format!(
            "Trong những ngày gần đây, em nghỉ học liên tiếp nhiều buổi không có đơn xin phép (tổng cả kỳ đã vắng {} buổi, tháng {} vắng {} buổi). GVCN rất lo lắng không rõ em có gặp vấn đề về sức khỏe hay việc riêng gì không. Rất mong gia đình kiểm tra tình hình sinh hoạt của em và thông tin lại giúp nhà trường.",
            st.absent_semester, selected_month, st.absent_month
        ),
        "late_or_scattered" => format!(
            "Tháng {} vừa qua, em có nghỉ rải rác {} buổi (tổng từ đầu kỳ: {} buổi vắng, {} lần đi muộn). Tuy chưa đến mức cấm thi nhưng việc nghỉ lẻ tẻ và đi muộn sẽ làm em hổng kiến thức thực hành. Kính nhờ gia đình nhắc nhở em giữ nề nếp, đi học đúng giờ để đạt kết quả học tập tốt.",
            selected_month, st.absent_month, st.absent_semester, st.late_semester
        ),
        "praise_attendance" => format!(
            "GVCN xin vui mừng thông báo: từ đầu học kỳ đến nay, em {} chấp hành rất tốt nội quy, đi học chuyên cần đầy đủ (tỷ lệ chuyên cần {:.1}%), thái độ học tập nghiêm túc. Xin cảm ơn gia đình đã luôn đồng hành cùng nhà trường trong việc rèn luyện nề nếp cho em.",
            st.name, st.attendance_rate
        ),
        "low_midterm" => format!(
            "Qua rà soát kết quả kiểm tra giữa kỳ, điểm trung bình hiện tại của em đang ở mức thấp ({:.1} điểm; {}). Giai đoạn thi kết thúc học phần sắp tới, rất mong gia đình quan tâm, nhắc nhở em dành thêm thời gian ôn tập và tham gia đầy đủ các buổi học phụ đạo/thực hành để cải thiện điểm số.",
            st.avg_score,
            if st.scores_summary.is_empty() { "một số môn dưới 5.0" } else { &st.scores_summary }
        ),
        "failed_subject" => format!(
            "Theo bảng điểm học kỳ hiện tại ({}), em có học phần chưa đạt yêu cầu và cần chuẩn bị thi lại/học lại. Gia đình vui lòng phối hợp cùng GVCN đôn đốc em theo dõi lịch thi lại của Phòng Đào tạo, ôn tập nghiêm túc để tránh bị nợ môn kéo dài.",
            if st.scores_summary.is_empty() { "đã cập nhật trên hệ thống QLGG" } else { &st.scores_summary }
        ),
        "praise_study" => format!(
            "GVCN xin gửi lời chúc mừng tới gia đình: trong học kỳ này, em {} có ý thức học tập rất tốt, điểm trung bình hiện đạt {:.1} điểm ({}), chuyên cần đạt {:.1}%. Mong em tiếp tục phát huy phong độ này trong thời gian tới.",
            st.name, st.avg_score, st.scores_summary, st.attendance_rate
        ),
        "tuition_unpaid" => format!(
            "Theo rà soát tình hình học phí tháng {}, hệ thống ghi nhận em {} hiện chưa hoàn thành nghĩa vụ học phí{}. Kính đề nghị gia đình quan tâm kiểm tra và hoàn tất học phí đúng thời hạn quy định của nhà trường để không ảnh hưởng tới quyền dự thi cuối kỳ của em.",
            selected_month,
            st.name,
            if st.tuition_reason.is_empty() { String::new() } else { format!(" (ghi chú: {})", st.tuition_reason) }
        ),
        "tuition_withdraw" => format!(
            "Liên quan đến nguyện vọng xin rút học phí / bảo lưu của em {} ({}), GVCN xin thông báo gia đình cần phối hợp cùng em hoàn thiện đơn theo đúng quy trình tại Phòng Đào tạo & Quản lý Sinh viên để đảm bảo quyền lợi cho em. Nếu cần hỗ trợ thủ tục, gia đình cứ liên hệ trực tiếp với tôi.",
            st.name,
            if st.tuition_reason.is_empty() { "đang theo dõi hồ sơ" } else { &st.tuition_reason }
        ),
        "discipline_issue" => format!(
            "Trong thời gian gần đây, giáo viên bộ môn và GVCN ghi nhận em còn chưa chấp hành nghiêm túc nội quy lớp học (tác phong / sử dụng điện thoại / mất tập trung trong giờ học; hiện đã nghỉ {} buổi). Rất mong gia đình phối hợp nhắc nhở, giáo dục thêm để em điều chỉnh ý thức kỷ luật ngay từ đầu khóa.",
            st.absent_semester
        ),
        _ => format!(
            "Hiện tại em {} đang gặp một số vấn đề cần quan tâm đồng thời cả về chuyên cần (vắng {} buổi trong kỳ{}) và ý thức học tập (ĐTB: {:.1}). Kính mời {} sắp xếp thời gian trao đổi trực tiếp qua điện thoại hoặc gặp mặt tại Khoa để gia đình và nhà trường thống nhất biện pháp hỗ trợ em tiến bộ.",
            st.name,
            st.absent_semester,
            if st.has_ban_risk { format!(", nguy cơ cấm thi: {}", st.ban_risk_subjects) } else { String::new() },
            st.avg_score,
            parent_call
        ),
    };

    format!("{}\n\n{}\n\nTrân trọng cảm ơn sự phối hợp của gia đình!", intro, body)
}
