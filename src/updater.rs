use anyhow::{anyhow, Context, Result};
use serde_json::Value;
use std::time::Duration;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/tunghactech/hactech-gvcn-releases/releases/latest";

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub latest_version: String,
    pub notes: String,
    pub download_url: String,
    pub release_page: String,
}

fn parse_semver(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.');
    let major = parts
        .next()
        .and_then(|x| x.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .and_then(|x| x.parse::<u32>().ok())
        .unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|x| x.split('-').next())
        .and_then(|x| x.parse::<u32>().ok())
        .unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

pub async fn check_for_update() -> Result<Option<UpdateInfo>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(format!("HACTECH-GVCN-Desktop/{}", CURRENT_VERSION))
        .build()?;

    let resp = client.get(RELEASES_API_URL).send().await?;
    if resp.status().as_u16() == 404 {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(anyhow!(
            "Không thể kiểm tra bản cập nhật (HTTP {})",
            resp.status()
        ));
    }

    let js: Value = resp.json().await?;
    let tag = js
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() || !is_newer_version(CURRENT_VERSION, &tag) {
        return Ok(None);
    }

    let notes = js
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("Bản cập nhật mới đã sẵn sàng.")
        .trim()
        .to_string();
    let release_page = js
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("https://github.com/tunghactech/hactech-gvcn-releases/releases")
        .to_string();

    let mut download_url = String::new();
    if let Some(assets) = js.get("assets").and_then(|v| v.as_array()) {
        // Ưu tiên file portable HactechGVCN.exe để tự thay thế 1-click
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if name.eq_ignore_ascii_case("HactechGVCN.exe") && !url.is_empty() {
                download_url = url.to_string();
                break;
            }
        }
        if download_url.is_empty() {
            for a in assets {
                let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let url = a
                    .get("browser_download_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.to_lowercase().ends_with(".exe") && !url.is_empty() {
                    download_url = url.to_string();
                    break;
                }
            }
        }
    }

    Ok(Some(UpdateInfo {
        latest_version: tag,
        notes,
        download_url,
        release_page,
    }))
}

/// Tải file .exe mới và kích hoạt script tự thay thế + khởi động lại trên Windows.
/// Trả về `true` nếu ứng dụng cần tự đóng để hoàn tất việc thay thế file.
pub async fn download_and_apply_update(download_url: &str) -> Result<(bool, String)> {
    if download_url.is_empty() {
        return Err(anyhow!("Không tìm thấy đường dẫn tải file cập nhật."));
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent(format!("HACTECH-GVCN-Desktop/{}", CURRENT_VERSION))
        .build()?;

    let resp = client
        .get(download_url)
        .send()
        .await
        .context("Không thể tải tệp cập nhật từ GitHub")?;
    if !resp.status().is_success() {
        return Err(anyhow!("Tải bản cập nhật thất bại (HTTP {})", resp.status()));
    }
    let bytes = resp.bytes().await?;
    if bytes.len() < 100_000 {
        return Err(anyhow!("Tệp tải về không hợp lệ (dung lượng quá nhỏ)."));
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let current_exe = std::env::current_exe().context("Không xác định được vị trí file đang chạy")?;
        let temp_dir = std::env::temp_dir();
        let new_exe_path = temp_dir.join("HactechGVCN_update_new.exe");
        std::fs::write(&new_exe_path, &bytes).context("Không thể ghi tệp cập nhật vào thư mục tạm")?;

        let bat_path = temp_dir.join("hactech_gvcn_apply_update.bat");
        let bat_content = format!(
            "@echo off\r\nchcp 65001 >nul\r\ntimeout /t 2 /nobreak >nul\r\nmove /Y \"{}\" \"{}\"\r\nif errorlevel 1 (\r\n  copy /Y \"{}\" \"{}\"\r\n)\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
            new_exe_path.display(),
            current_exe.display(),
            new_exe_path.display(),
            current_exe.display(),
            current_exe.display(),
        );
        std::fs::write(&bat_path, bat_content).context("Không thể tạo script cập nhật")?;

        Command::new("cmd")
            .args(["/C", "start", "", "/MIN", &bat_path.to_string_lossy()])
            .spawn()
            .context("Không thể khởi chạy tiến trình cập nhật")?;

        return Ok((
            true,
            "Đã tải xong bản mới! Phần mềm đang tự cập nhật và sẽ mở lại sau 2 giây...".to_string(),
        ));
    }

    #[cfg(not(target_os = "windows"))]
    {
        let out_path = std::env::temp_dir().join("HactechGVCN_update_new.exe");
        std::fs::write(&out_path, &bytes)?;
        Ok((
            false,
            format!("Đã tải bản mới về: {}", out_path.display()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("2.1.1", "v2.2.0"));
        assert!(is_newer_version("2.2.0", "2.2.1"));
        assert!(is_newer_version("2.2.0", "v3.0.0"));
        assert!(!is_newer_version("2.2.0", "v2.2.0"));
        assert!(!is_newer_version("2.2.0", "v2.1.9"));
    }
}
