use serde::Serialize;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Stdio},
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const APP_RELEASE_API: &str = "https://api.github.com/repos/emuizzz/EmzLink/releases/latest";

#[derive(Serialize, Clone)]
pub struct AppUpdateInfo {
    pub local: String,
    pub remote: String,
    pub has_update: bool,
    pub download_url: String,
    pub notes: String,
}

fn quiet_cmd(c: &mut Command) -> &mut Command {
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

fn parse_ver(s: &str) -> Vec<u32> {
    s.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .unwrap_or(0)
        })
        .collect()
}

fn is_newer(remote: &str, local: &str) -> bool {
    let r = parse_ver(remote);
    let l = parse_ver(local);
    let n = r.len().max(l.len());
    for i in 0..n {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv != lv {
            return rv > lv;
        }
    }
    false
}

pub fn check_app_update() -> Result<AppUpdateInfo, String> {
    let local = env!("CARGO_PKG_VERSION").to_string();
    let mut c = Command::new("curl.exe");
    c.args([
        "-sL", "-m", "8", "--ssl-no-revoke",
        "-H", "User-Agent: EmzLink",
        "-H", "Accept: application/vnd.github+json",
        APP_RELEASE_API,
    ]);
    quiet_cmd(&mut c);
    let out = c.output().map_err(|e| format!("Не удалось проверить обновления: {}", e))?;
    if !out.status.success() {
        return Err("GitHub не ответил. Проверьте интернет.".into());
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Некорректный ответ GitHub.".to_string())?;
    let remote = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if remote.is_empty() {
        return Ok(AppUpdateInfo {
            local,
            remote: String::new(),
            has_update: false,
            download_url: String::new(),
            notes: String::new(),
        });
    }
    let mut download_url = String::new();
    if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if name.eq_ignore_ascii_case("EmzLink.exe") {
                download_url = a.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or("").to_string();
                break;
            }
        }
        if download_url.is_empty() {
            for a in assets {
                let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("");
                if name.to_ascii_lowercase().ends_with(".exe") && !name.to_ascii_lowercase().contains("setup") {
                    download_url = a.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or("").to_string();
                    break;
                }
            }
        }
    }
    let notes = v.get("body").and_then(|b| b.as_str()).unwrap_or("").trim().to_string();
    let has_update = !download_url.is_empty() && is_newer(&remote, &local);
    Ok(AppUpdateInfo {
        local,
        remote,
        has_update,
        download_url,
        notes,
    })
}

pub fn download_and_replace_exe(download_url: &str) -> Result<(), String> {
    if !download_url.starts_with("https://") {
        return Err("Некорректная ссылка загрузки".into());
    }
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp_dir = std::env::temp_dir().join("emzlink_self_update");
    let _ = fs::create_dir_all(&tmp_dir);
    let new_exe = tmp_dir.join("EmzLink.exe.new");
    let _ = fs::remove_file(&new_exe);

    let mut c = Command::new("curl.exe");
    c.args(["-sL", "-m", "120", "--ssl-no-revoke", "-H", "User-Agent: EmzLink", "-o"])
        .arg(&new_exe)
        .arg(download_url);
    quiet_cmd(&mut c);
    let out = c.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("Не удалось скачать обновление EmzLink.".into());
    }
    let data = fs::read(&new_exe).map_err(|e| e.to_string())?;
    if data.len() < 500_000 || &data[..2] != b"MZ" {
        let _ = fs::remove_file(&new_exe);
        return Err("Скачанный файл повреждён.".into());
    }

    let bat: PathBuf = tmp_dir.join("apply.bat");
    let pid = std::process::id();
    let script = format!(
        "@echo off\r\n\
         :wait\r\n\
         tasklist /FI \"PID eq {}\" 2>nul | find \"{}\" >nul\r\n\
         if not errorlevel 1 (timeout /t 1 /nobreak >nul & goto wait)\r\n\
         copy /y \"{}\" \"{}\"\r\n\
         if not errorlevel 1 start \"\" \"{}\"\r\n\
         del /q \"{}\" >nul 2>&1\r\n\
         (goto) 2>nul & del \"%~f0\"\r\n",
        pid,
        pid,
        new_exe.display(),
        cur.display(),
        cur.display(),
        new_exe.display()
    );
    fs::write(&bat, script).map_err(|e| e.to_string())?;

    let mut runner = Command::new("cmd.exe");
    runner.args(["/c"]).arg(&bat).stdout(Stdio::null()).stderr(Stdio::null());
    quiet_cmd(&mut runner);
    runner.spawn().map_err(|e| e.to_string())?;
    Ok(())
}
