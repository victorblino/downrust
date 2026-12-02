//! Self-update for release builds: find the latest GitHub release, swap the executable in place.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/victorblino/downrust/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

/// The release workflow's package name suffix for this build.
fn package() -> Option<&'static str> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64.zip",
        ("windows", "aarch64") => "windows-arm64.zip",
        ("linux", "x86_64") => "linux-x64.tar.xz",
        ("linux", "aarch64") => "linux-arm64.tar.xz",
        ("macos", "x86_64") => "macos-x64.tar.xz",
        ("macos", "aarch64") => "macos-arm64.tar.xz",
        _ => return None,
    })
}

fn version(s: &str) -> Option<(u64, u64, u64)> {
    let mut it = s.trim_start_matches('v').split('.').map(|p| p.parse().ok());
    Some((it.next()??, it.next()??, it.next()??))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((version(latest), version(current)), (Some(a), Some(b)) if a > b)
}

/// The asset for `pkg` in a releases API response.
pub fn parse_latest(body: &str, pkg: &str) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let tag = v["tag_name"].as_str()?;
    let name = format!("downrust-{tag}-{pkg}");
    let asset = v["assets"].as_array()?.iter().find(|a| a["name"].as_str() == Some(&name))?;
    Some(Release { version: tag.trim_start_matches('v').into(), url: asset["browser_download_url"].as_str()?.into() })
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(secs))).build().into()
}

/// Blocking. The latest release, if it is newer than this build and has a package for this platform.
pub fn check() -> Option<Release> {
    let mut r = agent(15).get(LATEST).header("Accept", "application/vnd.github+json").call().ok()?;
    let body = r.body_mut().read_to_string().ok()?;
    parse_latest(&body, package()?).filter(|r| is_newer(&r.version, env!("CARGO_PKG_VERSION")))
}

/// Where the running executable is moved to while the new one takes its place.
pub fn old_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_owned();
    name.push(".old");
    exe.with_file_name(name)
}

/// Blocking. Removes the executable left behind by the last update.
pub fn cleanup() {
    let Ok(exe) = std::env::current_exe() else { return };
    let old = old_path(&exe);
    // Right after an update the old process may still be closing, and Windows keeps its file locked until it exits.
    for _ in 0..20 {
        if !old.exists() || fs::remove_file(&old).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Blocking. Downloads `r`, puts its executable where this one is and returns that path to start.
pub fn install(r: &Release) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = r.url.rsplit('/').next().unwrap_or_default();
    let folder = file.trim_end_matches(".zip").trim_end_matches(".tar.xz");
    let tmp = std::env::temp_dir().join(format!("downrust-update-{}", r.version));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let archive = tmp.join(file);

    let mut resp = agent(600).get(&r.url).call().map_err(|e| format!("download falhou: {e}"))?;
    let mut body = resp.body_mut().with_config().limit(1 << 30).reader();
    let mut out = fs::File::create(&archive).map_err(|e| e.to_string())?;
    std::io::copy(&mut body, &mut out).map_err(|e| format!("download falhou: {e}"))?;
    drop(out);

    let member = format!("{folder}/downrust{}", std::env::consts::EXE_SUFFIX);
    let ok = super::runner::command(&tar()).arg("-xf").arg(&archive).arg("-C").arg(&tmp).arg(&member).status().is_ok_and(|s| s.success());
    let new = tmp.join(&member);
    if !ok || !new.is_file() {
        return Err("não foi possível extrair o pacote".into());
    }

    let old = old_path(&exe);
    let _ = fs::remove_file(&old);
    fs::rename(&exe, &old).map_err(|e| format!("sem permissão na pasta do downrust ({e})"))?;
    if let Err(e) = fs::copy(&new, &exe) {
        let _ = fs::rename(&old, &exe);
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(&tmp);
    Ok(exe)
}

fn tar() -> PathBuf {
    // Windows' own bsdtar reads .zip; a Git for Windows tar earlier on PATH can't.
    #[cfg(windows)]
    if let Ok(root) = std::env::var("SystemRoot") {
        return Path::new(&root).join("System32").join("tar.exe");
    }
    "tar".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("v1.0.0", "0.2.1"));
        assert!(!is_newer("0.2.1", "0.2.1"));
        assert!(!is_newer("0.2.0", "0.2.1"));
        assert!(!is_newer("garbage", "0.2.1"));
    }

    #[test]
    fn picks_this_platforms_asset() {
        let body = serde_json::json!({
            "tag_name": "v0.3.0",
            "assets": [
                { "name": "downrust-v0.3.0-linux-x64.tar.xz", "browser_download_url": "https://x/linux" },
                { "name": "downrust-v0.3.0-windows-x64.zip", "browser_download_url": "https://x/win" },
            ]
        })
        .to_string();
        assert_eq!(parse_latest(&body, "windows-x64.zip"), Some(Release { version: "0.3.0".into(), url: "https://x/win".into() }));
        assert_eq!(parse_latest(&body, "macos-arm64.tar.xz"), None);
    }

    #[test]
    fn old_path_keeps_the_name() {
        assert_eq!(old_path(Path::new("/a/downrust.exe")), Path::new("/a/downrust.exe.old"));
    }
}
