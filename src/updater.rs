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

/// Chọn đúng tệp cài đặt/cập nhật theo hệ điều hành mục tiêu từ danh sách asset GitHub Release.
pub fn select_asset_url(assets: &[Value], is_macos: bool) -> String {
    let entries: Vec<(&str, &str)> = assets
        .iter()
        .filter_map(|a| {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if name.is_empty() || url.is_empty() {
                None
            } else {
                Some((name, url))
            }
        })
        .collect();

    if is_macos {
        // Ưu tiên gói macOS Universal (.zip) -> macOS .zip bất kỳ -> .dmg
        for (name, url) in &entries {
            let low = name.to_lowercase();
            if low.contains("macos") && low.contains("universal") && low.ends_with(".zip") {
                return (*url).to_string();
            }
        }
        for (name, url) in &entries {
            let low = name.to_lowercase();
            if low.contains("macos") && (low.ends_with(".zip") || low.ends_with(".dmg")) {
                return (*url).to_string();
            }
        }
        return String::new();
    }

    // Windows: ưu tiên bản Portable HactechGVCN.exe để tự thay thế 1-click
    for (name, url) in &entries {
        if name.eq_ignore_ascii_case("HactechGVCN.exe") {
            return (*url).to_string();
        }
    }
    for (name, url) in &entries {
        let low = name.to_lowercase();
        if low.ends_with(".exe") && !low.contains("setup") {
            return (*url).to_string();
        }
    }
    for (name, url) in &entries {
        if name.to_lowercase().ends_with(".exe") {
            return (*url).to_string();
        }
    }
    String::new()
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

    let download_url = js
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|arr| select_asset_url(arr, cfg!(target_os = "macos")))
        .unwrap_or_default();

    Ok(Some(UpdateInfo {
        latest_version: tag,
        notes,
        download_url,
        release_page,
    }))
}

/// Tải gói cập nhật mới và tự thay thế + khởi động lại trên Windows/macOS.
/// Trả về `true` nếu ứng dụng cần tự đóng để hoàn tất việc thay thế tệp.
pub async fn download_and_apply_update(download_url: &str) -> Result<(bool, String)> {
    if download_url.is_empty() {
        return Err(anyhow!("Không tìm thấy đường dẫn tải tệp cập nhật cho hệ điều hành này."));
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
        let current_exe =
            std::env::current_exe().context("Không xác định được vị trí file đang chạy")?;
        let temp_dir = std::env::temp_dir();
        let new_exe_path = temp_dir.join("HactechGVCN_update_new.exe");
        std::fs::write(&new_exe_path, &bytes)
            .context("Không thể ghi tệp cập nhật vào thư mục tạm")?;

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

    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt;
        use std::process::Command;

        let temp_dir = std::env::temp_dir();
        let zip_path = temp_dir.join("HactechGVCN_update_mac.zip");
        std::fs::write(&zip_path, &bytes)
            .context("Không thể ghi gói cập nhật macOS vào thư mục tạm")?;

        if let Ok(cur_exe) = std::env::current_exe() {
            let cur_str = cur_exe.to_string_lossy();
            if let Some(pos) = cur_str.find(".app/Contents/MacOS/") {
                let app_bundle = std::path::PathBuf::from(&cur_str[..pos + 4]);
                let parent_writable = app_bundle
                    .parent()
                    .and_then(|p| std::fs::OpenOptions::new().write(true).create_new(true).open(p.join(".gvcn_write_probe")).ok().map(|_| p.join(".gvcn_write_probe")))
                    .map(|probe| {
                        let _ = std::fs::remove_file(probe);
                        true
                    })
                    .unwrap_or(false);

                if parent_writable {
                    let sh_path = temp_dir.join("hactech_gvcn_apply_update.sh");
                    let unpack_dir = temp_dir.join("hactech_gvcn_unpack");
                    let sh_content = format!(
                        "#!/usr/bin/env bash\nsleep 2\nrm -rf \"{unpack}\"\nmkdir -p \"{unpack}\"\nunzip -oq \"{zip}\" -d \"{unpack}\" || exit 1\nNEW_APP=$(find \"{unpack}\" -maxdepth 2 -name '*.app' | head -n1)\nif [ -n \"$NEW_APP\" ]; then\n  rm -rf \"{target}\"\n  mv \"$NEW_APP\" \"{target}\"\n  xattr -dr com.apple.quarantine \"{target}\" 2>/dev/null || true\n  open \"{target}\"\nfi\nrm -rf \"{unpack}\" \"{zip}\" \"$0\"\n",
                        unpack = unpack_dir.display(),
                        zip = zip_path.display(),
                        target = app_bundle.display(),
                    );
                    std::fs::write(&sh_path, sh_content)?;
                    let _ = std::fs::set_permissions(&sh_path, std::fs::Permissions::from_mode(0o755));
                    Command::new("sh")
                        .arg(&sh_path)
                        .spawn()
                        .context("Không thể khởi chạy script cập nhật macOS")?;
                    return Ok((
                        true,
                        "Đã tải xong bản macOS mới! Phần mềm đang tự cập nhật và mở lại...".to_string(),
                    ));
                }
            }
        }

        let _ = open::that(&temp_dir);
        return Ok((
            false,
            format!(
                "Đã tải bản macOS mới về: {} — hãy giải nén và thay thế ứng dụng.",
                zip_path.display()
            ),
        ));
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let out_path = std::env::temp_dir().join("HactechGVCN_update_new.bin");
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
    use serde_json::json;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("2.1.1", "v2.2.0"));
        assert!(is_newer_version("2.2.0", "2.2.1"));
        assert!(is_newer_version("2.2.2", "v3.0.0"));
        assert!(!is_newer_version("3.0.0", "v3.0.0"));
        assert!(!is_newer_version("3.0.0", "v2.2.2"));
    }

    #[test]
    fn test_select_asset_url_win_and_macos() {
        let assets = vec![
            json!({
                "name": "HactechGVCN-Setup-3.0.0.exe",
                "browser_download_url": "https://example.com/Setup.exe"
            }),
            json!({
                "name": "HactechGVCN.exe",
                "browser_download_url": "https://example.com/HactechGVCN.exe"
            }),
            json!({
                "name": "HactechGVCN-macOS-arm64.zip",
                "browser_download_url": "https://example.com/mac-arm64.zip"
            }),
            json!({
                "name": "HactechGVCN-macOS-Universal.zip",
                "browser_download_url": "https://example.com/mac-universal.zip"
            }),
        ];
        assert_eq!(select_asset_url(&assets, false), "https://example.com/HactechGVCN.exe");
        assert_eq!(select_asset_url(&assets, true), "https://example.com/mac-universal.zip");
    }
}
