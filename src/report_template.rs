use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Read, Write};

use anyhow::{anyhow, Context, Result};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Clone)]
enum CellValue {
    Str(String),
    Num(f64),
}

/// Bộ điền dữ liệu trực tiếp vào file mẫu Excel (.xlsx) ở mức OpenXML.
/// Bảo toàn 100% bố cục, merged cells, styles, theme, data validation,
/// hyperlink, độ rộng cột, chiều cao dòng và toàn bộ công thức của file gốc.
pub struct TemplateFiller {
    template_bytes: Vec<u8>,
    /// Ánh xạ tên sheet (vd: "TRANG_CHU") -> đường dẫn trong ZIP (vd: "xl/worksheets/sheet1.xml")
    sheet_paths: HashMap<String, String>,
    /// Các ô cần điền: sheet_path -> row_num -> col_idx -> (cell_ref, CellValue)
    updates: HashMap<String, BTreeMap<usize, BTreeMap<usize, (String, CellValue)>>>,
}

impl TemplateFiller {
    pub fn open(bytes: &[u8]) -> Result<Self> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))
            .context("Không thể đọc gói khung mẫu Excel (.xlsx)")?;

        let wb_xml = read_zip_string(&mut archive, "xl/workbook.xml")?;
        let rels_xml = read_zip_string(&mut archive, "xl/_rels/workbook.xml.rels")?;

        let rel_map = parse_rels(&rels_xml);
        let sheet_paths = parse_sheet_paths(&wb_xml, &rel_map);

        Ok(Self {
            template_bytes: bytes.to_vec(),
            sheet_paths,
            updates: HashMap::new(),
        })
    }

    #[allow(dead_code)]
    pub fn has_sheet(&self, sheet_name: &str) -> bool {
        self.sheet_paths.contains_key(sheet_name)
    }

    /// Điền chuỗi nếu giá trị sau khi cắt khoảng trắng không rỗng.
    pub fn put(&mut self, sheet: &str, cell: &str, val: impl AsRef<str>) {
        let s = val.as_ref().trim();
        if s.is_empty() {
            return;
        }
        self.set_str(sheet, cell, s);
    }

    /// Điền chuỗi vào đúng tọa độ ô (vd: "B6"), giữ nguyên style gốc của ô.
    pub fn set_str(&mut self, sheet: &str, cell: &str, val: impl AsRef<str>) {
        self.set_value(sheet, cell, CellValue::Str(val.as_ref().to_string()));
    }

    /// Điền số vào đúng tọa độ ô (vd: "F12"), giữ nguyên style gốc của ô.
    pub fn set_num(&mut self, sheet: &str, cell: &str, val: f64) {
        self.set_value(sheet, cell, CellValue::Num(val));
    }

    fn set_value(&mut self, sheet: &str, cell: &str, val: CellValue) {
        let Some(path) = self.sheet_paths.get(sheet).cloned() else {
            return;
        };
        let Some((col_idx, row_num)) = parse_cell_ref(cell) else {
            return;
        };
        self.updates
            .entry(path)
            .or_default()
            .entry(row_num)
            .or_default()
            .insert(col_idx, (cell.to_ascii_uppercase(), val));
    }

    /// Xuất ra buffer `.xlsx` hoàn chỉnh, giữ nguyên toàn bộ cấu trúc file mẫu gốc.
    pub fn save(self) -> Result<Vec<u8>> {
        let mut zin = ZipArchive::new(Cursor::new(&self.template_bytes))
            .context("Không thể mở lại khung mẫu Excel")?;
        let mut out_buf = Cursor::new(Vec::with_capacity(self.template_bytes.len() + 32 * 1024));

        {
            let mut zout = ZipWriter::new(&mut out_buf);
            for i in 0..zin.len() {
                let mut entry = zin.by_index(i)?;
                let name = entry.name().to_string();

                // Bỏ calcChain.xml (nếu còn) để Excel tự tính lại mọi công thức
                if name == "xl/calcChain.xml" {
                    continue;
                }

                let mut data = Vec::with_capacity(entry.size() as usize);
                entry.read_to_end(&mut data)?;

                let options = SimpleFileOptions::default()
                    .compression_method(CompressionMethod::Deflated);

                if let Some(sheet_updates) = self.updates.get(&name) {
                    let xml = String::from_utf8(data)
                        .with_context(|| format!("Sheet {} không phải UTF-8", name))?;
                    let patched = patch_worksheet_xml(&xml, sheet_updates)?;
                    zout.start_file(&name, options)?;
                    zout.write_all(patched.as_bytes())?;
                } else {
                    zout.start_file(&name, options)?;
                    zout.write_all(&data)?;
                }
            }
            zout.finish()?;
        }

        Ok(out_buf.into_inner())
    }
}

fn read_zip_string(archive: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<String> {
    let mut f = archive
        .by_name(name)
        .with_context(|| format!("Không tìm thấy {} trong file mẫu Excel", name))?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

fn parse_rels(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<Relationship ") {
        rest = &rest[pos + 14..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        if let (Some(id), Some(target)) = (extract_attr(tag, "Id"), extract_attr(tag, "Target")) {
            let full = if target.starts_with('/') {
                target.trim_start_matches('/').to_string()
            } else if target.starts_with("xl/") {
                target
            } else {
                format!("xl/{}", target)
            };
            map.insert(id, full);
        }
        rest = &rest[end + 1..];
    }
    map
}

fn parse_sheet_paths(wb_xml: &str, rel_map: &HashMap<String, String>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = wb_xml;
    while let Some(pos) = rest.find("<sheet ") {
        rest = &rest[pos + 7..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        if let (Some(name), Some(rid)) = (
            extract_attr(tag, "name"),
            extract_attr(tag, "r:id"),
        ) {
            if let Some(path) = rel_map.get(&rid) {
                map.insert(name, path.clone());
            }
        }
        rest = &rest[end + 1..];
    }
    map
}

fn extract_attr(tag: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{}=\"", attr_name);
    let mut search_from = 0;
    while let Some(idx) = tag[search_from..].find(&needle) {
        let abs = search_from + idx;
        // Bảo đảm trước tên thuộc tính là khoảng trắng hoặc đầu chuỗi (tránh nhầm `r:id` với `id`)
        if abs == 0 || tag.as_bytes()[abs - 1].is_ascii_whitespace() {
            let val_start = abs + needle.len();
            if let Some(val_end) = tag[val_start..].find('"') {
                return Some(tag[val_start..val_start + val_end].to_string());
            }
            return None;
        }
        search_from = abs + needle.len();
    }
    None
}

fn parse_cell_ref(cell: &str) -> Option<(usize, usize)> {
    let bytes = cell.trim().as_bytes();
    let mut col: usize = 0;
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        let ch = bytes[i].to_ascii_uppercase();
        col = col * 26 + ((ch - b'A') as usize + 1);
        i += 1;
    }
    if col == 0 || i >= bytes.len() {
        return None;
    }
    let row: usize = std::str::from_utf8(&bytes[i..]).ok()?.parse().ok()?;
    if row == 0 {
        return None;
    }
    Some((col, row))
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Bỏ ký tự điều khiển không hợp lệ trong XML 1.0 (giữ \t, \n, \r)
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}

fn format_cell_xml(cell_ref: &str, style_s: Option<&str>, val: &CellValue) -> String {
    let s_attr = match style_s {
        Some(s) if !s.is_empty() => format!(" s=\"{}\"", s),
        _ => String::new(),
    };
    match val {
        CellValue::Str(text) => {
            let esc = xml_escape(text);
            format!(
                "<c r=\"{}\"{} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                cell_ref, s_attr, esc
            )
        }
        CellValue::Num(n) => {
            let num_str = if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{}", n)
            };
            format!("<c r=\"{}\"{}><v>{}</v></c>", cell_ref, s_attr, num_str)
        }
    }
}

/// Cập nhật các ô trong `<sheetData>...</sheetData>` của 1 worksheet XML,
/// bảo toàn thứ tự dòng/cột, thuộc tính `s="..."` gốc và không ghi đè công thức `<f>`.
fn patch_worksheet_xml(
    xml: &str,
    row_updates: &BTreeMap<usize, BTreeMap<usize, (String, CellValue)>>,
) -> Result<String> {
    let sd_open_start = xml
        .find("<sheetData")
        .ok_or_else(|| anyhow!("Worksheet XML thiếu thẻ <sheetData>"))?;
    let sd_open_end_rel = xml[sd_open_start..]
        .find('>')
        .ok_or_else(|| anyhow!("Thẻ <sheetData> không hợp lệ"))?;
    let sd_open_end = sd_open_start + sd_open_end_rel + 1;

    // Trường hợp hiếm: <sheetData/> rỗng
    if xml[sd_open_start..sd_open_end].ends_with("/>") {
        let mut out = String::with_capacity(xml.len() + 4096);
        out.push_str(&xml[..sd_open_start]);
        out.push_str("<sheetData>");
        for (row_num, cols) in row_updates {
            out.push_str(&format!("<row r=\"{}\">", row_num));
            for (cell_ref, val) in cols.values() {
                out.push_str(&format_cell_xml(cell_ref, None, val));
            }
            out.push_str("</row>");
        }
        out.push_str("</sheetData>");
        out.push_str(&xml[sd_open_end..]);
        return Ok(out);
    }

    let sd_close_rel = xml[sd_open_end..]
        .find("</sheetData>")
        .ok_or_else(|| anyhow!("Worksheet XML thiếu thẻ đóng </sheetData>"))?;
    let sd_close_start = sd_open_end + sd_close_rel;
    let body = &xml[sd_open_end..sd_close_start];

    // Thu thập style mặc định theo từng cột (nếu phải chèn ô mới chưa có trong template)
    let mut col_default_style: HashMap<usize, String> = HashMap::new();

    let mut pending_rows = row_updates.iter().peekable();
    let mut out_body = String::with_capacity(body.len() + 8192);
    let mut pos = 0;

    while let Some(rel) = body[pos..].find("<row ") {
        let r_start = pos + rel;
        out_body.push_str(&body[pos..r_start]);

        let tag_end_rel = body[r_start..]
            .find('>')
            .ok_or_else(|| anyhow!("Thẻ <row> không hợp lệ"))?;
        let tag_end = r_start + tag_end_rel + 1;
        let open_tag = &body[r_start..tag_end];
        let self_closing = open_tag.ends_with("/>");

        let (r_end, inner_cells) = if self_closing {
            (tag_end, "")
        } else {
            let close_rel = body[tag_end..]
                .find("</row>")
                .ok_or_else(|| anyhow!("Thiếu </row>"))?;
            let close_start = tag_end + close_rel;
            (close_start + 6, &body[tag_end..close_start])
        };

        let row_num = extract_attr(open_tag, "r")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);

        // Chèn các dòng mới nhỏ hơn row_num hiện tại (nếu có)
        while let Some(&(&upd_r, upd_cols)) = pending_rows.peek() {
            if upd_r < row_num {
                out_body.push_str(&format!("<row r=\"{}\">", upd_r));
                for (&col_idx, (cell_ref, val)) in upd_cols {
                    let st = col_default_style.get(&col_idx).map(|s| s.as_str());
                    out_body.push_str(&format_cell_xml(cell_ref, st, val));
                }
                out_body.push_str("</row>");
                pending_rows.next();
            } else {
                break;
            }
        }

        // Ghi nhận style của các cột đang có trong dòng này
        record_row_styles(inner_cells, &mut col_default_style);

        if let Some(&(&upd_r, upd_cols)) = pending_rows.peek() {
            if upd_r == row_num {
                let open_non_self = if self_closing {
                    format!("{}>", &open_tag[..open_tag.len() - 2])
                } else {
                    open_tag.to_string()
                };
                out_body.push_str(&open_non_self);
                let patched_cells = patch_row_cells(inner_cells, upd_cols, &col_default_style)?;
                out_body.push_str(&patched_cells);
                out_body.push_str("</row>");
                pending_rows.next();
                pos = r_end;
                continue;
            }
        }

        // Giữ nguyên dòng không cần cập nhật
        out_body.push_str(&body[r_start..r_end]);
        pos = r_end;
    }

    out_body.push_str(&body[pos..]);

    // Chèn các dòng còn lại ở cuối bảng
    for (&upd_r, upd_cols) in pending_rows {
        out_body.push_str(&format!("<row r=\"{}\">", upd_r));
        for (&col_idx, (cell_ref, val)) in upd_cols {
            let st = col_default_style.get(&col_idx).map(|s| s.as_str());
            out_body.push_str(&format_cell_xml(cell_ref, st, val));
        }
        out_body.push_str("</row>");
    }

    let mut out = String::with_capacity(xml.len() + 8192);
    out.push_str(&xml[..sd_open_end]);
    out.push_str(&out_body);
    out.push_str(&xml[sd_close_start..]);
    Ok(out)
}

fn record_row_styles(inner_cells: &str, col_default_style: &mut HashMap<usize, String>) {
    let mut pos = 0;
    while let Some(rel) = inner_cells[pos..].find("<c ") {
        let c_start = pos + rel;
        let Some(tag_end_rel) = inner_cells[c_start..].find('>') else {
            break;
        };
        let tag_end = c_start + tag_end_rel + 1;
        let open_tag = &inner_cells[c_start..tag_end];
        if let (Some(r_attr), Some(s_attr)) = (extract_attr(open_tag, "r"), extract_attr(open_tag, "s")) {
            if let Some((col_idx, _)) = parse_cell_ref(&r_attr) {
                col_default_style.entry(col_idx).or_insert(s_attr);
            }
        }
        pos = tag_end;
    }
}

fn patch_row_cells(
    inner_cells: &str,
    upd_cols: &BTreeMap<usize, (String, CellValue)>,
    col_default_style: &HashMap<usize, String>,
) -> Result<String> {
    let mut pending = upd_cols.iter().peekable();
    let mut out = String::with_capacity(inner_cells.len() + 512);
    let mut pos = 0;

    while let Some(rel) = inner_cells[pos..].find("<c ") {
        let c_start = pos + rel;
        out.push_str(&inner_cells[pos..c_start]);

        let tag_end_rel = inner_cells[c_start..]
            .find('>')
            .ok_or_else(|| anyhow!("Thẻ <c> không hợp lệ"))?;
        let tag_end = c_start + tag_end_rel + 1;
        let open_tag = &inner_cells[c_start..tag_end];
        let self_closing = open_tag.ends_with("/>");

        let (c_end, cell_body) = if self_closing {
            (tag_end, "")
        } else {
            let close_rel = inner_cells[tag_end..]
                .find("</c>")
                .ok_or_else(|| anyhow!("Thiếu </c>"))?;
            let close_start = tag_end + close_rel;
            (close_start + 4, &inner_cells[tag_end..close_start])
        };

        let cur_col = extract_attr(open_tag, "r")
            .and_then(|r| parse_cell_ref(&r))
            .map(|(c, _)| c)
            .unwrap_or(0);

        // Chèn các ô mới có thứ tự cột nhỏ hơn ô hiện tại
        while let Some(&(&upd_c, (cell_ref, val))) = pending.peek() {
            if upd_c < cur_col {
                let st = col_default_style.get(&upd_c).map(|s| s.as_str());
                out.push_str(&format_cell_xml(cell_ref, st, val));
                pending.next();
            } else {
                break;
            }
        }

        if let Some(&(&upd_c, (cell_ref, val))) = pending.peek() {
            if upd_c == cur_col {
                // Bảo vệ công thức: không ghi đè ô có <f>
                if cell_body.contains("<f") {
                    out.push_str(&inner_cells[c_start..c_end]);
                } else {
                    let style_s = extract_attr(open_tag, "s");
                    out.push_str(&format_cell_xml(cell_ref, style_s.as_deref(), val));
                }
                pending.next();
                pos = c_end;
                continue;
            }
        }

        out.push_str(&inner_cells[c_start..c_end]);
        pos = c_end;
    }

    out.push_str(&inner_cells[pos..]);

    // Chèn các ô mới ở cuối dòng
    for (&upd_c, (cell_ref, val)) in pending {
        let st = col_default_style.get(&upd_c).map(|s| s.as_str());
        out.push_str(&format_cell_xml(cell_ref, st, val));
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_TEMPLATE: &[u8] = include_bytes!("../assets/templates/bao_cao_thang_gvcn.xlsx");

    #[test]
    fn test_template_filler_preserves_layout_and_formulas() {
        let mut t = TemplateFiller::open(TEST_TEMPLATE).unwrap();
        t.put("TRANG_CHU", "B6", "K18");
        t.put("TRANG_CHU", "F6", "QTM 1");
        t.put("TRANG_CHU", "B7", "Nguyễn Văn A & B <GVCN>");
        t.put("DS_SV", "B5", "CD260001");
        t.put("DS_SV", "C5", "Trần Thị Minh Thư");
        t.set_num("BC_NGHI_HOC_HOC_PHI", "F12", 4.0);
        t.put("BC_NGHI_HOC_HOC_PHI", "H12", "Chưa nộp");

        let out = t.save().unwrap();
        let mut z = ZipArchive::new(Cursor::new(out)).unwrap();

        let mut s1 = String::new();
        z.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut s1).unwrap();
        assert!(s1.contains("Nguyễn Văn A &amp; B &lt;GVCN&gt;"));
        assert!(s1.contains("COUNTA(DS_SV!C5:C47)"), "phải giữ nguyên công thức TRANG_CHU");
        assert!(s1.contains("<mergeCells"), "phải giữ nguyên merged cells");

        let mut s2 = String::new();
        z.by_name("xl/worksheets/sheet2.xml").unwrap().read_to_string(&mut s2).unwrap();
        assert!(s2.contains("CD260001"));
        assert!(s2.contains("Trần Thị Minh Thư"));
        assert!(s2.contains("TRANG_CHU!$F$6"), "phải giữ nguyên công thức cột Lớp");

        let mut s9 = String::new();
        z.by_name("xl/worksheets/sheet9.xml").unwrap().read_to_string(&mut s9).unwrap();
        assert!(s9.contains("<v>4</v>"));
        assert!(s9.contains("Chưa nộp"));
        assert!(s9.contains("INDEX(DS_HoTen,1)"), "phải giữ nguyên công thức tự động lấy tên SV");
    }
}
