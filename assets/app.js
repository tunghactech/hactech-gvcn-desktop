const state = {
  data: null,
  classId: null,
  dateMode: "month",
  monthCode: "",
  customFrom: "",
  customTo: "",
  activeTab: "overview",
  detail: null,
  detailTab: "attendance",
  detailLineFilter: "all",
  editingFamily: false,
};

function esc(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function toast(msg, kind = "ok") {
  const c = document.getElementById("toast-container");
  const el = document.createElement("div");
  el.className = `toast ${kind}`;
  el.textContent = msg;
  c.appendChild(el);
  setTimeout(() => el.remove(), 4200);
}

async function apiJson(url, opts = {}) {
  const res = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...opts,
  });
  const js = await res.json().catch(() => ({}));
  if (!res.ok) {
    throw new Error(js.message || `HTTP ${res.status}`);
  }
  return js;
}

function toggleAccountPanel(force) {
  const el = document.getElementById("account-panel");
  if (typeof force === "boolean") {
    el.classList.toggle("hidden", !force);
  } else {
    el.classList.toggle("hidden");
  }
}

async function loadDashboard() {
  const qs = new URLSearchParams();
  if (state.classId) qs.set("class_id", state.classId);
  qs.set("date_mode", state.dateMode);
  if (state.monthCode) qs.set("month_code", state.monthCode);
  if (state.dateMode === "custom") {
    if (state.customFrom) qs.set("date_from", state.customFrom);
    if (state.customTo) qs.set("date_to", state.customTo);
  }
  try {
    const data = await apiJson(`/api/dashboard?${qs.toString()}`);
    state.data = data;
    if (data.selected_class) {
      state.classId = data.selected_class.id;
    }
    state.monthCode = data.selected_month || "";
    state.customFrom = data.period?.date_from || "";
    state.customTo = data.period?.date_to || "";
    renderAll();
  } catch (e) {
    toast("Lỗi tải dữ liệu: " + e.message, "err");
  }
}

function renderAll() {
  const d = state.data;
  if (!d) return;

  // Account fields
  const acc = d.account;
  document.getElementById("acc-base-url").value = acc.base_url || "https://qlgg.hactech.edu.vn:8443";
  if (!document.getElementById("acc-username").value && acc.username) {
    document.getElementById("acc-username").value = acc.username;
  }
  document.getElementById("acc-remember").checked = !!acc.remember_password;

  // Semesters dropdown
  const semSel = document.getElementById("acc-semester");
  const curSemVal = acc.selected_semester_id || 0;
  let semHtml = `<option value="0">Tự động chọn học kỳ hiện tại</option>`;
  for (const s of d.semesters || []) {
    semHtml += `<option value="${s.id}" ${s.id === curSemVal ? "selected" : ""}>${esc(s.name)} (${esc(s.school_year || s.code)})${s.is_current ? " ★" : ""}</option>`;
  }
  semSel.innerHTML = semHtml;

  // Banner
  const cls = d.selected_class;
  document.getElementById("banner-title").textContent = cls
    ? `TRUNG TÂM GIÁO VIÊN CHỦ NHIỆM — LỚP ${cls.name}`
    : "TRUNG TÂM GIÁO VIÊN CHỦ NHIỆM HACTECH";
  document.getElementById("banner-meta").innerHTML =
    `GVCN: <b>${esc(cls?.teacher_name || acc.full_name || "Chưa kết nối")}</b> • ` +
    `Tài khoản QLGG: <b>${esc(acc.username || "Chưa đăng nhập")}</b> • ` +
    `Học kỳ: <b>${esc(acc.selected_semester_name || "Mặc định")}</b> • ` +
    `Kỳ lọc: <b>${esc(d.period?.label || "")}</b> • ` +
    `Đồng bộ gần nhất: ${esc(cls?.last_sync || acc.last_sync_at || "Chưa có")}`;

  document.getElementById("btn-toggle-account").textContent = acc.username
    ? `Tài khoản (${acc.username})`
    : "Đăng nhập QLGG";
  document.getElementById("btn-export-period").disabled = !cls;
  document.getElementById("btn-export-bm").disabled = !cls;

  // Show/hide panels
  const hasClasses = (d.classes || []).length > 0;
  if (!acc.has_account) {
    toggleAccountPanel(true);
  }
  document.getElementById("empty-state").classList.toggle("hidden", hasClasses);
  document.getElementById("main-workspace").classList.toggle("hidden", !hasClasses);
  if (!hasClasses) return;

  // Class dropdown
  const selClass = document.getElementById("sel-class");
  selClass.innerHTML = d.classes
    .map(
      (c) =>
        `<option value="${c.id}" ${c.id === state.classId ? "selected" : ""}>${esc(c.name)} (${c.student_count} SV${c.critical_count ? ` • 🔴${c.critical_count}` : ""})</option>`
    )
    .join("");

  // Month dropdown
  const selMonth = document.getElementById("sel-month");
  selMonth.innerHTML = (d.months_available || [])
    .map(
      (m) =>
        `<option value="${esc(m)}" ${m === state.monthCode ? "selected" : ""}>Tháng ${esc(m)}</option>`
    )
    .join("");

  document.getElementById("inp-from").value = state.customFrom;
  document.getElementById("inp-to").value = state.customTo;
  document.getElementById("lbl-tuition-month").textContent = d.selected_month;

  document.querySelectorAll(".btn-seg").forEach((b) => {
    b.classList.toggle("active", b.dataset.mode === state.dateMode);
  });

  renderKpis();
  renderActiveTab();
}

function renderKpis() {
  const k = state.data.kpi;
  const d = state.data;
  document.getElementById("kpi-grid").innerHTML = `
    <div class="kpi-card success">
      <div class="kpi-label">Sĩ số Lớp</div>
      <div class="kpi-val">${k.student_count}</div>
      <div class="kpi-sub text-success">Đi học đủ 100%: <b>${k.perfect_count}</b> SV</div>
    </div>
    <div class="kpi-card danger">
      <div class="kpi-label">Báo động đỏ (Cấm thi)</div>
      <div class="kpi-val text-danger">${k.critical_count}</div>
      <div class="kpi-sub">Vắng ≥10b hoặc môn ≥20% / Rút HP</div>
    </div>
    <div class="kpi-card warn">
      <div class="kpi-label">Cảnh báo (≥3b / HP)</div>
      <div class="kpi-val text-warn">${k.warning_count}</div>
      <div class="kpi-sub">Trong kỳ lọc ≥3b: <b>${k.period_warning_count}</b> SV</div>
    </div>
    <div class="kpi-card info">
      <div class="kpi-label">Lượt vắng (Kỳ lọc)</div>
      <div class="kpi-val text-primary">${k.period_absent_turns}</div>
      <div class="kpi-sub">${k.period_absent_students} SV nghỉ • Phép: ${k.period_excused_turns} • Muộn: ${k.period_late_turns}</div>
    </div>
    <div class="kpi-card success">
      <div class="kpi-label">Học phí (${esc(d.selected_month)})</div>
      <div class="kpi-val text-success">${k.tuition_paid_rate}%</div>
      <div class="kpi-sub text-danger">Chưa nộp / Rút: <b>${k.tuition_unpaid_count}</b> SV</div>
    </div>
    <div class="kpi-card info">
      <div class="kpi-label">Phản ánh &amp; Liên hệ PH</div>
      <div class="kpi-val">${(d.contact_logs || []).length}</div>
      <div class="kpi-sub">Chưa xử lý: <b>${k.open_feedback_count}</b> • Họp lớp: ${(d.meeting_records || []).length}</div>
    </div>
  `;
}

function getFilteredStudents() {
  const q = (document.getElementById("inp-search")?.value || "").trim().toLowerCase();
  const af = document.getElementById("sel-alert")?.value || "all";
  return (state.data?.students || []).filter((st) => {
    if (af === "risk" && st.alert_level !== "critical" && st.alert_level !== "warning") return false;
    if (af === "critical" && st.alert_level !== "critical") return false;
    if (af === "unpaid" && st.tuition_status !== "unpaid" && st.tuition_status !== "withdrawing") return false;
    if (af === "normal" && st.alert_level !== "normal") return false;
    if (q) {
      const hay = `${st.code} ${st.name} ${st.phone} ${st.father_phone} ${st.mother_phone} ${st.missed_subjects_summary} ${st.ban_risk_subjects}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });
}

function getFilteredLines() {
  const q = (document.getElementById("inp-search")?.value || "").trim().toLowerCase();
  return (state.data?.attendance_lines || []).filter((ln) => {
    if (!q) return true;
    const hay = `${ln.student_code} ${ln.student_name} ${ln.subject_name} ${ln.lecturer} ${ln.date_vn}`.toLowerCase();
    return hay.includes(q);
  });
}

function setTab(tab) {
  state.activeTab = tab;
  document.querySelectorAll(".tab-btn").forEach((b) => {
    b.classList.toggle("active", b.dataset.tab === tab);
  });
  renderActiveTab();
}

function renderActiveTab() {
  if (!state.data) return;
  const stus = getFilteredStudents();
  const lines = getFilteredLines();
  document.getElementById("cnt-students").textContent = stus.length;
  document.getElementById("cnt-lines").textContent = lines.length;

  const box = document.getElementById("tab-content");
  if (state.activeTab === "overview") box.innerHTML = renderTabOverview(stus);
  else if (state.activeTab === "students") box.innerHTML = renderTabStudents(stus);
  else if (state.activeTab === "tuition") box.innerHTML = renderTabTuition(stus);
  else if (state.activeTab === "attendance") box.innerHTML = renderTabAttendance(lines);
  else if (state.activeTab === "logs") box.innerHTML = renderTabLogs();
}

function renderTabOverview(stus) {
  const risky = stus.filter((s) => s.alert_level === "critical" || s.alert_level === "warning");
  const bySub = state.data.by_subject || [];
  const maxTurns = bySub.length ? Math.max(...bySub.map((x) => x.absent_turns), 1) : 1;

  const rowsHtml = risky.length
    ? risky
        .map(
          (st) => `
      <tr>
        <td><b>${esc(st.code)}</b></td>
        <td>
          <a class="stu-link" onclick="openStudentDetail(${st.id})">${esc(st.name)}</a>
          <div><span class="badge badge-${st.alert_level}">${esc(st.alert_label)}</span></div>
        </td>
        <td>
          <div class="mini-pills">
            <span class="mini-pill ${st.absent_today ? "has-abs" : ""}">HN: ${st.absent_today}b</span>
            <span class="mini-pill ${st.absent_week ? "has-abs" : ""}">Tuần: ${st.absent_week}b</span>
            <span class="mini-pill ${st.absent_month ? "has-abs" : ""}">Tháng: ${st.absent_month}b</span>
            <span class="mini-pill has-abs">Kỳ: ${st.absent_semester}b</span>
          </div>
          <div class="small muted">Chuyên cần: <b>${st.attendance_rate}%</b></div>
        </td>
        <td class="small">
          ${
            st.has_ban_risk
              ? `<span class="text-danger fw-bold">${esc(st.ban_risk_subjects)}</span>`
              : `<span class="muted">${esc(st.missed_subjects_summary || "—")}</span>`
          }
        </td>
        <td class="small">
          <a class="stu-link" onclick="openStudentDetail(${st.id}, 'scores')">
            ${st.avg_score ? `<b>${st.avg_score} đ</b>` : `<span class="muted">Xem điểm</span>`}
          </a>
        </td>
        <td class="small">
          ${st.father_phone ? `<div>Bố: <b>${esc(st.father_phone)}</b></div>` : ""}
          ${st.mother_phone ? `<div>Mẹ: <b>${esc(st.mother_phone)}</b></div>` : ""}
          ${!st.father_phone && !st.mother_phone ? `<span class="muted">Chưa có SĐT PH</span>` : ""}
        </td>
        <td>
          <div class="btn-row">
            <button class="btn btn-xs btn-dark" onclick="openStudentDetail(${st.id})">360°</button>
            ${st.father_zalo_url ? `<a class="btn btn-xs btn-blue" href="${esc(st.father_zalo_url)}" target="_blank">Zalo Bố</a>` : ""}
            ${st.mother_zalo_url ? `<a class="btn btn-xs btn-info" href="${esc(st.mother_zalo_url)}" target="_blank">Zalo Mẹ</a>` : ""}
            <button class="btn btn-xs btn-outline" onclick="copyZaloById(${st.id})">Copy tin</button>
            <button class="btn btn-xs btn-success" onclick="quickLogContact(${st.id})">Đã LH</button>
          </div>
        </td>
      </tr>`
        )
        .join("")
    : `<tr><td colspan="7" class="text-center muted" style="padding:20px;">Không có sinh viên nào ở mức Cảnh báo / Báo động đỏ.</td></tr>`;

  const subjHtml = bySub.length
    ? bySub
        .map(
          (sub) => `
      <div class="prog-row">
        <div class="prog-head">
          <span>${esc(sub.subject_name)}</span>
          <span>${sub.absent_turns} lượt (${sub.student_count} SV)</span>
        </div>
        <div class="prog-track">
          <div class="prog-bar" style="width:${Math.round((sub.absent_turns / maxTurns) * 100)}%"></div>
        </div>
      </div>`
        )
        .join("")
    : `<p class="muted small">Chưa phát sinh buổi vắng nào trong kỳ lọc này.</p>`;

  return `
    <div class="grid-2-1">
      <div class="panel">
        <h3 class="text-danger">Sinh viên Nghỉ nhiều &amp; Nguy cơ Cấm thi Cần xử lý ngay (${risky.length} SV)</h3>
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Mã SV</th><th>Họ và tên</th><th>Điểm danh (HN / Tuần / Tháng / Kỳ)</th>
                <th>Nguy cơ Cấm thi (≥20%)</th><th>Điểm TB</th><th>SĐT Phụ huynh</th><th>Thao tác nhanh</th>
              </tr>
            </thead>
            <tbody>${rowsHtml}</tbody>
          </table>
        </div>
      </div>
      <div class="panel">
        <h3>Thống kê Vắng theo Môn (${esc(state.data.period.label)})</h3>
        ${subjHtml}
      </div>
    </div>`;
}

function renderTabStudents(stus) {
  const rows = stus
    .map(
      (st) => `
    <tr>
      <td><b>${esc(st.code)}</b></td>
      <td>
        <a class="stu-link" onclick="openStudentDetail(${st.id})">${esc(st.name)}</a>
        <div class="small muted">${esc(st.role_label)} • ${esc(st.phone || "Chưa có SĐT")}</div>
      </td>
      <td>
        <div class="mini-pills">
          <span class="mini-pill ${st.absent_today ? "has-abs" : ""}">HN: ${st.present_today}/${st.absent_today}v</span>
          <span class="mini-pill ${st.absent_week ? "has-abs" : ""}">Tuần: ${st.present_week}/${st.absent_week}v</span>
          <span class="mini-pill ${st.absent_month ? "has-abs" : ""}">Tháng: ${st.present_month}/${st.absent_month}v</span>
        </div>
      </td>
      <td>
        <div><b>${st.absent_semester}</b>/${st.taught_schedules}b • CC: <b>${st.attendance_rate}%</b></div>
        <div class="small">Max môn: <b class="${st.has_ban_risk ? "text-danger" : ""}">${st.max_subject_absence_rate}%</b></div>
      </td>
      <td class="small">
        <a class="stu-link" onclick="openStudentDetail(${st.id}, 'scores')">
          ${st.avg_score ? `<div><b>TB: ${st.avg_score} đ</b></div>` : ""}
          <div class="muted">${esc(st.scores_summary || "Chưa có điểm")}</div>
        </a>
      </td>
      <td class="small">
        ${st.has_ban_risk ? `<span class="text-danger fw-bold">${esc(st.ban_risk_subjects)}</span>` : esc(st.missed_subjects_summary || "—")}
      </td>
      <td><span class="badge badge-${st.tuition_status}">${esc(st.tuition_label)}</span></td>
      <td class="small">
        <div>Bố: <b>${esc(st.father_phone || "-")}</b> <span class="muted">(${esc(st.father_name || "")})</span></div>
        <div>Mẹ: <b>${esc(st.mother_phone || "-")}</b> <span class="muted">(${esc(st.mother_name || "")})</span></div>
        ${st.family_note ? `<div class="text-warn">${esc(st.family_note)}</div>` : ""}
      </td>
      <td><span class="badge badge-${st.alert_level}">${esc(st.alert_label)}</span></td>
      <td>
        <div class="btn-row">
          <button class="btn btn-xs btn-dark" onclick="openStudentDetail(${st.id})">360°</button>
          ${st.father_zalo_url ? `<a class="btn btn-xs btn-blue" href="${esc(st.father_zalo_url)}" target="_blank">Zalo Bố</a>` : ""}
          ${st.mother_zalo_url ? `<a class="btn btn-xs btn-info" href="${esc(st.mother_zalo_url)}" target="_blank">Zalo Mẹ</a>` : ""}
        </div>
      </td>
    </tr>`
    )
    .join("");

  return `
    <div class="panel table-wrap">
      <table>
        <thead>
          <tr>
            <th>Mã SV</th><th>Họ và tên</th><th>Ngày / Tuần / Tháng</th><th>Cả kỳ (Vắng / CC%)</th>
            <th>Điểm GK &amp; CK</th><th>Môn vắng / Cấm thi</th><th>Học phí</th>
            <th>Gia đình &amp; Lưu ý</th><th>Cảnh báo</th><th>Hồ sơ 360°</th>
          </tr>
        </thead>
        <tbody>${rows || `<tr><td colspan="10" class="text-center muted">Không tìm thấy sinh viên nào.</td></tr>`}</tbody>
      </table>
    </div>`;
}

function renderTabTuition(stus) {
  const rows = stus
    .map(
      (st) => `
    <tr>
      <td><b>${esc(st.code)}</b></td>
      <td><a class="stu-link" onclick="openStudentDetail(${st.id})">${esc(st.name)}</a></td>
      <td>${esc(st.primary_parent_phone || "-")}</td>
      <td><span class="badge badge-${st.tuition_status}">${esc(st.tuition_label)}</span></td>
      <td class="small">${esc(st.tuition_reason || "—")}</td>
      <td>
        <div class="btn-row">
          <button class="btn btn-xs btn-success" onclick="setTuition(${st.id}, 'paid', '')">Đã nộp</button>
          <button class="btn btn-xs btn-warning" onclick="setTuitionPrompt(${st.id}, 'unpaid', 'Chưa hoàn thành học phí tháng')">Chưa nộp</button>
          <button class="btn btn-xs btn-outline-danger" onclick="setTuitionPrompt(${st.id}, 'withdrawing', 'Xin rút học phí / Thôi học')">Xin rút HP</button>
          <button class="btn btn-xs btn-outline" onclick="setTuition(${st.id}, 'exempt', 'Miễn giảm học phí')">Miễn giảm</button>
        </div>
      </td>
    </tr>`
    )
    .join("");

  return `
    <div class="panel table-wrap">
      <h3>Theo dõi Học phí Tháng ${esc(state.data.selected_month)}</h3>
      <table>
        <thead>
          <tr><th>Mã SV</th><th>Họ và tên</th><th>SĐT Phụ huynh</th><th>Trạng thái HP</th><th>Lý do / Ghi chú</th><th>Cập nhật nhanh</th></tr>
        </thead>
        <tbody>${rows}</tbody>
      </table>
    </div>`;
}

function renderTabAttendance(lines) {
  const rows = lines
    .map(
      (ln) => `
    <tr>
      <td>${esc(ln.date_vn)} (${esc(ln.weekday)})</td>
      <td><b>${esc(ln.student_code)}</b></td>
      <td><a class="stu-link" onclick="openStudentDetail(${ln.student_id})">${esc(ln.student_name)}</a></td>
      <td><b>${esc(ln.subject_name)}</b></td>
      <td>${esc(ln.period_text)}</td>
      <td>${esc(ln.lecturer)}</td>
      <td><span class="badge ${ln.status === "absent" ? "badge-critical" : ln.status === "excused" ? "badge-notice" : "badge-warning"}">${esc(ln.status_label)}</span></td>
    </tr>`
    )
    .join("");

  return `
    <div class="panel table-wrap">
      <h3>Nhật ký Điểm danh Vắng / Có phép / Đi muộn (${esc(state.data.period.label)})</h3>
      <table>
        <thead>
          <tr><th>Ngày</th><th>Mã SV</th><th>Họ và tên</th><th>Môn học</th><th>Tiết học</th><th>Giảng viên</th><th>Trạng thái</th></tr>
        </thead>
        <tbody>${rows || `<tr><td colspan="7" class="text-center muted">Không có bản ghi điểm danh nào trong khoảng lọc.</td></tr>`}</tbody>
      </table>
    </div>`;
}

function renderTabLogs() {
  const d = state.data;
  const stuOptions = `<option value="">-- Toàn lớp --</option>` + (d.students || []).map((s) => `<option value="${s.id}">${esc(s.code)} - ${esc(s.name)}</option>`).join("");
  const stuOptionsReq = (d.students || []).map((s) => `<option value="${s.id}">${esc(s.code)} - ${esc(s.name)}</option>`).join("");

  return `
    <div class="grid-2">
      <!-- Nhật ký liên hệ & Phản ánh -->
      <div class="panel">
        <h3>1. Nhật ký Liên hệ Phụ huynh &amp; Phản ánh (PHAN_ANH - BM 07)</h3>
        <div class="mini-form">
          <select id="f-log-stu" class="input">${stuOptions}</select>
          <select id="f-log-src" class="input">
            <option value="gvcn">GVCN chủ động</option>
            <option value="parent">Phụ huynh</option>
            <option value="student">Sinh viên</option>
            <option value="teacher">Giáo viên BM</option>
          </select>
          <input id="f-log-rep" class="input" placeholder="Người trao đổi" value="${esc(d.selected_class?.teacher_name || "GVCN")}" />
          <select id="f-log-state" class="input">
            <option value="resolved">Đã xử lý</option>
            <option value="pending">Đang theo dõi</option>
          </select>
          <input id="f-log-content" class="input" style="grid-column: span 2;" placeholder="Nội dung trao đổi / phản ánh..." />
          <input id="f-log-note" class="input" placeholder="Kết quả / Ghi chú" />
          <button class="btn btn-sm btn-primary" onclick="addContactLog()">+ Thêm nhật ký</button>
        </div>
        <div class="table-wrap">
          <table>
            <thead><tr><th>Ngày</th><th>SV</th><th>Nội dung</th><th>TT</th><th></th></tr></thead>
            <tbody>
              ${(d.contact_logs || [])
                .map(
                  (c) => `
                <tr>
                  <td class="small">${esc(c.date_vn)}</td>
                  <td class="small"><b>${esc(c.student_name)}</b></td>
                  <td class="small">${esc(c.content)}${c.note ? `<div class="muted">→ ${esc(c.note)}</div>` : ""}</td>
                  <td><span class="badge ${c.state === "resolved" ? "badge-normal" : "badge-warning"}">${c.state === "resolved" ? "Đã XL" : "Theo dõi"}</span></td>
                  <td><button class="btn btn-xs btn-outline-danger" onclick="deleteItem('contact_log', ${c.id})">✕</button></td>
                </tr>`
                )
                .join("") || `<tr><td colspan="5" class="text-center muted">Chưa có nhật ký.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>

      <!-- Vi phạm & Khen thưởng -->
      <div class="panel">
        <h3>2. Vi phạm &amp; Khen thưởng (BC_VP_KT - BM 04)</h3>
        <div class="mini-form">
          <select id="f-cd-stu" class="input">${stuOptionsReq}</select>
          <select id="f-cd-type" class="input">
            <option value="violation">Vi phạm</option>
            <option value="reward">Khen thưởng</option>
          </select>
          <input id="f-cd-reason" class="input" placeholder="Nội dung / Lý do..." />
          <input id="f-cd-action" class="input" placeholder="Hình thức xử lý / KT" />
          <button class="btn btn-sm btn-primary" onclick="addConduct()">+ Thêm ghi nhận</button>
        </div>
        <div class="table-wrap">
          <table>
            <thead><tr><th>Ngày</th><th>SV</th><th>Loại</th><th>Lý do &amp; Xử lý</th><th></th></tr></thead>
            <tbody>
              ${(d.conduct_records || [])
                .map(
                  (r) => `
                <tr>
                  <td class="small">${esc(r.date_vn)}</td>
                  <td class="small"><b>${esc(r.student_name)}</b></td>
                  <td><span class="badge ${r.record_type === "reward" ? "badge-normal" : "badge-critical"}">${r.record_type === "reward" ? "Khen thưởng" : "Vi phạm"}</span></td>
                  <td class="small">${esc(r.reason)}${r.action_taken ? `<div class="muted">Xử lý: ${esc(r.action_taken)}</div>` : ""}</td>
                  <td><button class="btn btn-xs btn-outline-danger" onclick="deleteItem('conduct', ${r.id})">✕</button></td>
                </tr>`
                )
                .join("") || `<tr><td colspan="5" class="text-center muted">Chưa có ghi nhận.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>

      <!-- Biên bản Họp lớp -->
      <div class="panel">
        <h3>3. Biên bản Họp lớp &amp; Sinh hoạt lớp (BB_HOP_LOP)</h3>
        <div class="mini-form">
          <input type="date" id="f-mt-date" class="input" value="${esc(d.period?.date_to || "")}" />
          <input id="f-mt-loc" class="input" placeholder="Phòng / Địa điểm" />
          <input id="f-mt-chair" class="input" placeholder="Chủ tọa" value="${esc(d.selected_class?.teacher_name || "")}" />
          <input id="f-mt-content" class="input" style="grid-column: span 2;" placeholder="Nội dung chính buổi họp lớp..." />
          <input id="f-mt-opinions" class="input" placeholder="Ý kiến sinh viên" />
          <button class="btn btn-sm btn-primary" onclick="addMeeting()">+ Thêm biên bản</button>
        </div>
        <div class="table-wrap">
          <table>
            <thead><tr><th>Ngày</th><th>Phòng</th><th>Nội dung</th><th></th></tr></thead>
            <tbody>
              ${(d.meeting_records || [])
                .map(
                  (m) => `
                <tr>
                  <td class="small">${esc(m.date_vn)}</td>
                  <td class="small">${esc(m.location)}</td>
                  <td class="small"><b>${esc(m.content)}</b>${m.student_opinions ? `<div class="muted">Ý kiến SV: ${esc(m.student_opinions)}</div>` : ""}</td>
                  <td><button class="btn btn-xs btn-outline-danger" onclick="deleteItem('meeting', ${m.id})">✕</button></td>
                </tr>`
                )
                .join("") || `<tr><td colspan="4" class="text-center muted">Chưa có biên bản họp lớp.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>

      <!-- Thay đổi thông tin SV -->
      <div class="panel">
        <h3>4. Thay đổi Thông tin Sinh viên (TT_THAY_DOI)</h3>
        <div class="mini-form">
          <select id="f-ic-stu" class="input">${stuOptionsReq}</select>
          <input id="f-ic-old" class="input" placeholder="Thông tin cũ" />
          <input id="f-ic-new" class="input" placeholder="Thông tin mới" />
          <input id="f-ic-note" class="input" placeholder="Ghi chú" />
          <button class="btn btn-sm btn-primary" onclick="addInfoChange()">+ Lưu thay đổi</button>
        </div>
        <div class="table-wrap">
          <table>
            <thead><tr><th>Ngày</th><th>SV</th><th>Cũ → Mới</th><th></th></tr></thead>
            <tbody>
              ${(d.info_changes || [])
                .map(
                  (ic) => `
                <tr>
                  <td class="small">${esc(ic.date_vn)}</td>
                  <td class="small"><b>${esc(ic.student_name)}</b></td>
                  <td class="small">${esc(ic.old_info)} → <b>${esc(ic.new_info)}</b></td>
                  <td><button class="btn btn-xs btn-outline-danger" onclick="deleteItem('info_change', ${ic.id})">✕</button></td>
                </tr>`
                )
                .join("") || `<tr><td colspan="4" class="text-center muted">Chưa có thay đổi thông tin.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>
    </div>`;
}

// ============================================================================
// Actions
// ============================================================================

async function loginAndSync() {
  const btn = document.getElementById("btn-login-sync");
  const statusBar = document.getElementById("sync-status-bar");
  const username = document.getElementById("acc-username").value.trim();
  const password = document.getElementById("acc-password").value;
  const base_url = document.getElementById("acc-base-url").value.trim();
  const remember_password = document.getElementById("acc-remember").checked;
  const semVal = parseInt(document.getElementById("acc-semester").value || "0", 10);

  if (!username) {
    toast("Vui lòng nhập Tên đăng nhập QLGG.", "warn");
    return;
  }

  btn.disabled = true;
  btn.textContent = "Đang kết nối & đồng bộ QLGG...";
  statusBar.className = "status-note warn";
  statusBar.textContent = "Đang đăng nhập cổng QLGG, tải danh sách lớp, sinh viên, điểm danh & bảng điểm...";

  try {
    const res = await apiJson("/api/login_sync", {
      method: "POST",
      body: JSON.stringify({
        base_url,
        username,
        password,
        remember_password,
        semester_id: semVal > 0 ? semVal : null,
      }),
    });
    statusBar.className = `status-note ${res.status === "success" ? "ok" : "warn"}`;
    statusBar.textContent = res.message;
    toast(res.message, res.status === "success" ? "ok" : "warn");
    document.getElementById("acc-password").value = "";
    await loadDashboard();
    if (res.status === "success") {
      toggleAccountPanel(false);
    }
  } catch (e) {
    statusBar.className = "status-note err";
    statusBar.textContent = "Lỗi: " + e.message;
    toast(e.message, "err");
  } finally {
    btn.disabled = false;
    btn.textContent = "Đăng nhập & Đồng bộ lớp GVCN";
  }
}

async function syncNow() {
  const btn = document.getElementById("btn-sync-now");
  btn.disabled = true;
  btn.textContent = "Đang đồng bộ...";
  try {
    const res = await apiJson("/api/sync_now", {
      method: "POST",
      body: JSON.stringify({ class_id: null, semester_id: null }),
    });
    toast(res.message, res.status === "success" ? "ok" : "warn");
    await loadDashboard();
  } catch (e) {
    toast(e.message, "err");
    toggleAccountPanel(true);
  } finally {
    btn.disabled = false;
    btn.textContent = "Đồng bộ QLGG ngay";
  }
}

async function logoutAccount() {
  if (!confirm("Xóa dữ liệu đồng bộ hiện tại để đăng nhập tài khoản QLGG khác?")) return;
  await apiJson("/api/logout", { method: "POST" });
  document.getElementById("acc-username").value = "";
  document.getElementById("acc-password").value = "";
  state.classId = null;
  toast("Đã đăng xuất tài khoản QLGG.", "warn");
  await loadDashboard();
  toggleAccountPanel(true);
}

function onChangeClass() {
  state.classId = parseInt(document.getElementById("sel-class").value, 10);
  loadDashboard();
}

function setDateMode(mode) {
  state.dateMode = mode;
  loadDashboard();
}

function onChangeMonth() {
  state.monthCode = document.getElementById("sel-month").value;
  state.dateMode = "month";
  loadDashboard();
}

function applyCustomDate() {
  state.customFrom = document.getElementById("inp-from").value;
  state.customTo = document.getElementById("inp-to").value;
  state.dateMode = "custom";
  loadDashboard();
}

function exportExcel(kind) {
  if (!state.classId) return;
  const qs = new URLSearchParams({
    class_id: String(state.classId),
    report_kind: kind,
    date_mode: state.dateMode,
    month_code: state.monthCode || "",
    date_from: state.customFrom || "",
    date_to: state.customTo || "",
  });
  window.location.href = `/api/export_excel?${qs.toString()}`;
}

async function copyText(txt) {
  try {
    await navigator.clipboard.writeText(txt);
    toast("Đã sao chép tin nhắn Zalo vào bộ nhớ tạm!", "ok");
  } catch {
    prompt("Copy nội dung tin nhắn bên dưới:", txt);
  }
}

function copyZaloById(stuId) {
  const st = (state.data?.students || []).find((s) => s.id === stuId);
  if (st) copyText(st.zalo_message);
}

async function quickLogContact(stuId) {
  const st = (state.data?.students || []).find((s) => s.id === stuId);
  if (!st) return;
  const note = prompt(`Ghi chú kết quả liên hệ PH em ${st.name}:`, "Đã gọi/nhắn Zalo thông báo tình hình chuyên cần cho gia đình.");
  if (note === null) return;
  await apiJson("/api/contact_log", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: stuId,
      source: "gvcn",
      reporter_name: state.data.selected_class?.teacher_name || "GVCN",
      phone: st.primary_parent_phone,
      content: `Liên hệ PH em ${st.name} (vắng ${st.absent_semester}b kỳ)`,
      state: "resolved",
      note,
    }),
  });
  toast(`Đã lưu nhật ký liên hệ PH em ${st.name}.`);
  await loadDashboard();
}

async function setTuition(stuId, status, reason) {
  await apiJson("/api/tuition", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: stuId,
      month_code: state.data.selected_month,
      status,
      reason,
    }),
  });
  toast("Đã cập nhật tình trạng học phí.");
  await loadDashboard();
}

async function setTuitionPrompt(stuId, status, defaultReason) {
  const reason = prompt("Nhập lý do / ghi chú học phí:", defaultReason);
  if (reason === null) return;
  await setTuition(stuId, status, reason);
}

async function addContactLog() {
  const content = document.getElementById("f-log-content").value.trim();
  if (!content) return toast("Vui lòng nhập nội dung trao đổi.", "warn");
  const stuVal = document.getElementById("f-log-stu").value;
  await apiJson("/api/contact_log", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: stuVal ? parseInt(stuVal, 10) : null,
      source: document.getElementById("f-log-src").value,
      reporter_name: document.getElementById("f-log-rep").value.trim() || "GVCN",
      content,
      state: document.getElementById("f-log-state").value,
      note: document.getElementById("f-log-note").value.trim(),
    }),
  });
  toast("Đã thêm nhật ký liên hệ / phản ánh.");
  await loadDashboard();
}

async function addConduct() {
  const reason = document.getElementById("f-cd-reason").value.trim();
  if (!reason) return toast("Vui lòng nhập lý do vi phạm / khen thưởng.", "warn");
  await apiJson("/api/conduct", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: parseInt(document.getElementById("f-cd-stu").value, 10),
      record_type: document.getElementById("f-cd-type").value,
      reason,
      action_taken: document.getElementById("f-cd-action").value.trim(),
    }),
  });
  toast("Đã lưu vi phạm / khen thưởng.");
  await loadDashboard();
}

async function addMeeting() {
  const content = document.getElementById("f-mt-content").value.trim();
  if (!content) return toast("Vui lòng nhập nội dung họp lớp.", "warn");
  await apiJson("/api/meeting", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      date: document.getElementById("f-mt-date").value,
      location: document.getElementById("f-mt-loc").value.trim(),
      chair_name: document.getElementById("f-mt-chair").value.trim(),
      content,
      student_opinions: document.getElementById("f-mt-opinions").value.trim(),
    }),
  });
  toast("Đã lưu biên bản họp lớp.");
  await loadDashboard();
}

async function addInfoChange() {
  const new_info = document.getElementById("f-ic-new").value.trim();
  if (!new_info) return toast("Vui lòng nhập thông tin mới.", "warn");
  await apiJson("/api/info_change", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: parseInt(document.getElementById("f-ic-stu").value, 10),
      old_info: document.getElementById("f-ic-old").value.trim(),
      new_info,
      note: document.getElementById("f-ic-note").value.trim(),
    }),
  });
  toast("Đã lưu thay đổi thông tin sinh viên.");
  await loadDashboard();
}

async function deleteItem(kind, id) {
  if (!confirm("Xóa bản ghi này?")) return;
  await apiJson(`/api/${kind}/${id}`, { method: "DELETE" });
  toast("Đã xóa bản ghi.");
  await loadDashboard();
}

// ============================================================================
// Modal 360° Student Detail
// ============================================================================

async function openStudentDetail(studentId, initialTab = "attendance") {
  state.detailTab = initialTab;
  state.detailLineFilter = "all";
  state.editingFamily = false;
  try {
    state.detail = await apiJson(`/api/student/${studentId}`);
    renderStudentModal();
    document.getElementById("student-modal").classList.remove("hidden");
  } catch (e) {
    toast("Lỗi mở hồ sơ 360°: " + e.message, "err");
  }
}

function closeStudentModal() {
  document.getElementById("student-modal").classList.add("hidden");
  state.detail = null;
}

function setDetailTab(tab) {
  state.detailTab = tab;
  renderStudentModal();
}

function setDetailLineFilter(f) {
  state.detailLineFilter = f;
  renderStudentModal();
}

function toggleEditFamily(flag) {
  state.editingFamily = flag;
  renderStudentModal();
}

async function saveFamilyInfo(studentId) {
  await apiJson(`/api/student/${studentId}/family`, {
    method: "POST",
    body: JSON.stringify({
      father_name: document.getElementById("ed-fn").value.trim(),
      father_phone: document.getElementById("ed-fp").value.trim(),
      mother_name: document.getElementById("ed-mn").value.trim(),
      mother_phone: document.getElementById("ed-mp").value.trim(),
      family_note: document.getElementById("ed-fnote").value.trim(),
      class_role: document.getElementById("ed-role").value,
      study_status: document.getElementById("ed-sstat").value,
      note: document.getElementById("ed-note").value.trim(),
    }),
  });
  toast("Đã cập nhật hồ sơ gia đình & chức vụ sinh viên.");
  state.editingFamily = false;
  await loadDashboard();
  await openStudentDetail(studentId, state.detailTab);
}

async function saveDetailContactLog(studentId) {
  const content = document.getElementById("det-log-content").value.trim();
  if (!content) return toast("Vui lòng nhập nội dung liên hệ.", "warn");
  await apiJson("/api/contact_log", {
    method: "POST",
    body: JSON.stringify({
      class_id: state.classId,
      student_id: studentId,
      source: "gvcn",
      reporter_name: state.data?.selected_class?.teacher_name || "GVCN",
      phone: state.detail.profile.primary_parent_phone,
      content,
      state: "resolved",
      note: "",
    }),
  });
  toast("Đã lưu nhật ký liên hệ PH.");
  await loadDashboard();
  await openStudentDetail(studentId, "history");
}

function renderStudentModal() {
  const d = state.detail;
  if (!d) return;
  const p = d.profile;

  let tabBody = "";
  if (state.detailTab === "attendance") {
    const flines = (d.lines || []).filter((ln) => {
      if (state.detailLineFilter === "absent_late") return ln.status !== "present";
      return true;
    });
    tabBody = `
      <div class="grid-3" style="margin-bottom:12px;">
        <div class="panel" style="margin:0;">
          <h4>Xu hướng theo Tháng</h4>
          <table>
            <thead><tr><th>Tháng</th><th>CM</th><th>Vắng</th><th>Phép</th><th>CC%</th></tr></thead>
            <tbody>
              ${(d.by_month || [])
                .map(
                  (m) => `<tr><td><b>${esc(m.month)}</b></td><td>${m.present}</td><td class="${m.absent ? "text-danger fw-bold" : ""}">${m.absent}</td><td>${m.excused}</td><td><b>${m.rate}%</b></td></tr>`
                )
                .join("") || `<tr><td colspan="5" class="muted text-center">Chưa có dữ liệu.</td></tr>`}
            </tbody>
          </table>
        </div>
        <div class="panel" style="margin:0; max-height:240px; overflow-y:auto;">
          <h4>Xu hướng theo Tuần</h4>
          <table>
            <thead><tr><th>Tuần</th><th>CM</th><th>Vắng</th><th>CC%</th></tr></thead>
            <tbody>
              ${(d.by_week || [])
                .map(
                  (w) => `<tr><td class="small">${esc(w.week_label)}</td><td>${w.present}/${w.total}</td><td class="${w.absent ? "text-danger fw-bold" : ""}">${w.absent}</td><td><b>${w.rate}%</b></td></tr>`
                )
                .join("") || `<tr><td colspan="4" class="muted text-center">Chưa có dữ liệu.</td></tr>`}
            </tbody>
          </table>
        </div>
        <div class="panel" style="margin:0; max-height:240px; overflow-y:auto;">
          <h4>Tỷ lệ Vắng theo Môn (Ngưỡng 20%)</h4>
          ${(d.subjects_attendance || [])
            .map(
              (sa) => `
            <div class="prog-row">
              <div class="prog-head">
                <span class="small">${esc(sa.subject_name)}</span>
                <span class="${sa.is_ban_risk ? "text-danger" : ""}">${sa.num_absences}/${sa.total_schedules} (${sa.absence_rate}%)</span>
              </div>
              <div class="prog-track">
                <div class="prog-bar ${sa.is_ban_risk ? "" : "warn"}" style="width:${Math.min(100, sa.absence_rate)}%"></div>
              </div>
            </div>`
            )
            .join("") || `<p class="muted small">Chưa có môn nào bị tính vắng.</p>`}
        </div>
      </div>

      <div class="panel" style="margin:0;">
        <div class="panel-head">
          <h4>Nhật ký Điểm danh Từng buổi (${flines.length} buổi)</h4>
          <div class="btn-group">
            <button class="btn-seg ${state.detailLineFilter === "all" ? "active" : ""}" onclick="setDetailLineFilter('all')">Tất cả</button>
            <button class="btn-seg ${state.detailLineFilter === "absent_late" ? "active" : ""}" onclick="setDetailLineFilter('absent_late')">Chỉ Vắng &amp; Muộn</button>
          </div>
        </div>
        <div class="table-wrap" style="max-height:260px; overflow-y:auto;">
          <table>
            <thead><tr><th>Ngày</th><th>Thứ</th><th>Môn học</th><th>Giảng viên</th><th>Tiết</th><th>Trạng thái</th></tr></thead>
            <tbody>
              ${flines
                .map(
                  (ln) => `
                <tr>
                  <td>${esc(ln.date_vn)}</td><td>${esc(ln.weekday)}</td><td><b>${esc(ln.subject_name)}</b></td>
                  <td>${esc(ln.lecturer)}</td><td>${esc(ln.period_text)}</td>
                  <td><span class="badge ${ln.status === "present" ? "badge-normal" : ln.status === "absent" ? "badge-critical" : "badge-warning"}">${esc(ln.status_label)}</span></td>
                </tr>`
                )
                .join("") || `<tr><td colspan="6" class="text-center muted">Không có buổi học nào.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>`;
  } else if (state.detailTab === "scores") {
    tabBody = `
      <div class="panel table-wrap" style="margin:0;">
        <div class="panel-head">
          <h4>Bảng điểm Chi tiết Giữa kỳ &amp; Cuối kỳ (Từ QLGG)</h4>
          <span class="badge badge-notice">Điểm TB: ${p.avg_score || 0}</span>
        </div>
        <table>
          <thead>
            <tr>
              <th>Mã môn</th><th>Tên môn học</th><th class="text-center">GK LT</th><th class="text-center">GK TH</th>
              <th class="text-center">CK LT</th><th class="text-center">CK TH</th><th class="text-center">Tổng kết</th>
              <th class="text-center">Thi lại</th><th>Trạng thái</th>
            </tr>
          </thead>
          <tbody>
            ${(d.scores || [])
              .map(
                (sc) => `
              <tr>
                <td class="muted">${esc(sc.subject_code || "-")}</td>
                <td><b>${esc(sc.subject_name)}</b></td>
                <td class="text-center">${sc.midterm_theory_score ?? "-"}</td>
                <td class="text-center">${sc.midterm_practice_score ?? "-"}</td>
                <td class="text-center">${sc.theoretical_score ?? "-"}</td>
                <td class="text-center">${sc.practical_score ?? "-"}</td>
                <td class="text-center">${sc.subject_score != null ? `<span class="badge ${sc.subject_score >= 5 ? "badge-normal" : "badge-critical"}">${sc.subject_score}</span>` : "-"}</td>
                <td class="text-center">${sc.num_retesting || 0}</td>
                <td><b>${esc(sc.status_label)}</b>${sc.midterm_note ? `<div class="small muted">${esc(sc.midterm_note)}</div>` : ""}</td>
              </tr>`
              )
              .join("") || `<tr><td colspan="9" class="text-center muted">Chưa có điểm được công bố trên QLGG.</td></tr>`}
          </tbody>
        </table>
      </div>`;
  } else {
    tabBody = `
      <div class="panel">
        <h4>Ghi nhanh Nhật ký Liên hệ Phụ huynh</h4>
        <div class="btn-row" style="margin-bottom:8px;">
          <input id="det-log-content" class="input" style="flex:1;" placeholder="VD: Đã gọi phụ huynh trao đổi tình hình đi học tuần này..." />
          <button class="btn btn-sm btn-primary" onclick="saveDetailContactLog(${p.id})">Lưu nhật ký</button>
        </div>
        <div class="small muted" style="background:#f8fafc; padding:8px; border-radius:6px; border:1px solid #e2e8f0;">
          <b>Mẫu tin nhắn Zalo đề xuất:</b> ${esc(p.zalo_message)}
        </div>
      </div>
      <div class="grid-2">
        <div class="panel" style="margin:0;">
          <h4>Lịch sử Liên hệ PH</h4>
          <table>
            <thead><tr><th>Ngày</th><th>Nội dung</th><th>TT</th></tr></thead>
            <tbody>
              ${(d.contact_logs || [])
                .map((c) => `<tr><td class="small">${esc(c.date_vn)}</td><td class="small">${esc(c.content)}</td><td><span class="badge badge-normal">${esc(c.state)}</span></td></tr>`)
                .join("") || `<tr><td colspan="3" class="text-center muted">Chưa có lịch sử.</td></tr>`}
            </tbody>
          </table>
        </div>
        <div class="panel" style="margin:0;">
          <h4>Học phí &amp; Vi phạm / Khen thưởng</h4>
          <table>
            <thead><tr><th>Tháng</th><th>Học phí</th><th>Ghi chú</th></tr></thead>
            <tbody>
              ${(d.tuitions || [])
                .map((t) => `<tr><td><b>${esc(t.month_code)}</b></td><td>${esc(t.status)}</td><td class="small">${esc(t.reason)}</td></tr>`)
                .join("") || `<tr><td colspan="3" class="text-center muted">Chưa có bản ghi học phí riêng.</td></tr>`}
            </tbody>
          </table>
        </div>
      </div>`;
  }

  const famBlock = state.editingFamily
    ? `
      <div class="account-grid">
        <div class="field"><label>Họ tên Bố</label><input id="ed-fn" value="${esc(p.father_name)}" /></div>
        <div class="field"><label>SĐT Bố</label><input id="ed-fp" value="${esc(p.father_phone)}" /></div>
        <div class="field"><label>Họ tên Mẹ</label><input id="ed-mn" value="${esc(p.mother_name)}" /></div>
        <div class="field"><label>SĐT Mẹ</label><input id="ed-mp" value="${esc(p.mother_phone)}" /></div>
        <div class="field">
          <label>Chức vụ lớp</label>
          <select id="ed-role">
            <option value="student" ${p.class_role === "student" ? "selected" : ""}>Sinh viên</option>
            <option value="monitor" ${p.class_role === "monitor" ? "selected" : ""}>Lớp trưởng</option>
            <option value="vice_monitor" ${p.class_role === "vice_monitor" ? "selected" : ""}>Lớp phó</option>
            <option value="secretary" ${p.class_role === "secretary" ? "selected" : ""}>Bí thư Chi đoàn</option>
            <option value="member" ${p.class_role === "member" ? "selected" : ""}>Ban cán sự</option>
          </select>
        </div>
        <div class="field">
          <label>Tình trạng học tập</label>
          <select id="ed-sstat">
            <option value="studying" ${p.study_status === "studying" ? "selected" : ""}>Đang theo học</option>
            <option value="withdrawing" ${p.study_status === "withdrawing" ? "selected" : ""}>Xin rút HP / Bảo lưu</option>
            <option value="dropped" ${p.study_status === "dropped" ? "selected" : ""}>Đã thôi học</option>
            <option value="graduated" ${p.study_status === "graduated" ? "selected" : ""}>Đã tốt nghiệp</option>
          </select>
        </div>
        <div class="field" style="grid-column: span 2;"><label>Ghi chú hoàn cảnh gia đình</label><input id="ed-fnote" value="${esc(p.family_note)}" /></div>
        <div class="field" style="grid-column: span 2;"><label>Ghi chú GVCN</label><input id="ed-note" value="${esc(p.note)}" /></div>
      </div>
      <div class="btn-row">
        <button class="btn btn-sm btn-primary" onclick="saveFamilyInfo(${p.id})">Lưu thông tin</button>
        <button class="btn btn-sm btn-outline" onclick="toggleEditFamily(false)">Hủy</button>
      </div>`
    : `
      <div class="grid-3 small">
        <div><b>Bố:</b> ${esc(p.father_name || "(Chưa có)")} • SĐT: <b>${esc(p.father_phone || "Chưa có")}</b></div>
        <div><b>Mẹ:</b> ${esc(p.mother_name || "(Chưa có)")} • SĐT: <b>${esc(p.mother_phone || "Chưa có")}</b></div>
        <div><b>Địa chỉ:</b> ${esc(p.address || d.hometown || "-")} • <b>CCCD:</b> ${esc(d.identified_number || "-")}</div>
      </div>
      ${p.family_note ? `<div class="family-warn"><b>Lưu ý gia đình:</b> ${esc(p.family_note)}</div>` : ""}`;

  document.getElementById("student-modal-content").innerHTML = `
    <div class="modal-header">
      <div>
        <div class="btn-row" style="margin-bottom:4px;">
          <span class="badge" style="background:#fff; color:#0f172a;">${esc(p.code)}</span>
          <h2 style="margin:0; font-size:19px;">${esc(p.name)}</h2>
          <span class="badge badge-warning">${esc(p.role_label)}</span>
          <span class="badge badge-${p.alert_level}">${esc(p.alert_label)}</span>
        </div>
        <div class="small" style="opacity:0.9;">
          Lớp: <b>${esc(d.class_name)}</b> • NS: ${esc(p.birthday || "-")} (${esc(p.gender)}) •
          ĐT SV: <b>${esc(p.phone || "-")}</b> • Học phí: <b>${esc(p.tuition_label)}</b> • Điểm TB: <b>${p.avg_score || 0}</b>
        </div>
      </div>
      <button class="btn btn-sm btn-light" onclick="closeStudentModal()">Đóng ✕</button>
    </div>

    <div class="modal-body">
      <div class="panel">
        <div class="panel-head">
          <h4>Thông tin Liên hệ Gia đình &amp; Chức vụ</h4>
          <div class="btn-row">
            ${p.father_zalo_url ? `<a class="btn btn-xs btn-blue" href="${esc(p.father_zalo_url)}" target="_blank">Zalo Bố (${esc(p.father_phone)})</a>` : ""}
            ${p.mother_zalo_url ? `<a class="btn btn-xs btn-info" href="${esc(p.mother_zalo_url)}" target="_blank">Zalo Mẹ (${esc(p.mother_phone)})</a>` : ""}
            <button class="btn btn-xs btn-outline" onclick="copyText(state.detail.profile.zalo_message)">Copy tin nhắn Zalo</button>
            ${!state.editingFamily ? `<button class="btn btn-xs btn-dark" onclick="toggleEditFamily(true)">Sửa GĐ / Chức vụ</button>` : ""}
          </div>
        </div>
        ${famBlock}
      </div>

      <div class="period-grid">
        ${[
          ["Hôm nay", d.periods.today],
          ["Tuần này", d.periods.week],
          ["Tháng này", d.periods.month],
          ["Cả học kỳ", d.periods.semester],
        ]
          .map(
            ([lbl, box]) => `
          <div class="period-card">
            <div class="small muted fw-bold">${lbl}</div>
            <div style="display:flex; justify-content:space-between; align-items:baseline; margin:4px 0;">
              <b style="font-size:20px; color:var(--brand);">${box.present}/${box.total}b</b>
              <span class="badge badge-notice">CC: ${box.rate}%</span>
            </div>
            <div class="small muted">Vắng KP: <b class="text-danger">${box.absent}</b> • Phép: <b>${box.excused}</b> • Muộn: <b>${box.late}</b></div>
          </div>`
          )
          .join("")}
      </div>

      <div class="tab-bar">
        <button class="tab-btn ${state.detailTab === "attendance" ? "active" : ""}" onclick="setDetailTab('attendance')">Điểm danh Tháng / Tuần / Từng buổi (${(d.lines || []).length})</button>
        <button class="tab-btn ${state.detailTab === "scores" ? "active" : ""}" onclick="setDetailTab('scores')">Bảng điểm Giữa kỳ &amp; Cuối kỳ (${(d.scores || []).length})</button>
        <button class="tab-btn ${state.detailTab === "history" ? "active" : ""}" onclick="setDetailTab('history')">Nhật ký Liên hệ PH &amp; Học phí (${(d.contact_logs || []).length})</button>
      </div>

      ${tabBody}
    </div>`;
}

async function shutdownApp() {
  if (!confirm("Bạn có muốn tắt hoàn toàn phần mềm HACTECH GVCN Desktop?")) return;
  try {
    await fetch("/api/shutdown", { method: "POST" });
  } catch {}
  document.body.innerHTML = `<div style="text-align:center; padding:80px 20px; font-family:Segoe UI,sans-serif;"><h2>Đã đóng HACTECH GVCN Desktop</h2><p>Bạn có thể đóng cửa sổ này.</p></div>`;
  window.close();
}

window.addEventListener("DOMContentLoaded", loadDashboard);
