use serde::Serialize;
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    thread,
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Clone)]
pub struct ProbeItem {
    pub url: String,
    pub ok: bool,
    pub code: u32,
    pub ms: u32,
}

#[derive(Serialize, Clone)]
pub struct DiagDto {
    pub app_version: String,
    pub zapret_version: String,
    pub zapret_dir: String,
    pub tg_version: String,
    pub winws_running: bool,
    pub winws_process: String,
    pub windivert_state: String,
    pub curl_ok: bool,
    pub hosts_count: usize,
    pub foreign_hosts: Vec<String>,
    pub ag_unlocker_active: bool,
    pub slipgate_active: bool,
    pub ipv6_active: bool,
    pub log_lines: Vec<String>,
}

fn quiet_cmd(c: &mut Command) -> &mut Command {
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

pub fn probe_list(urls: &[String]) -> Vec<ProbeItem> {
    let handles: Vec<_> = urls
        .iter()
        .map(|u| {
            let u = u.clone();
            thread::spawn(move || -> ProbeItem {
                let mut c = Command::new("curl.exe");
                c.args([
                    "-s", "-o", "NUL", "-I", "-m", "4", "--ssl-no-revoke",
                    "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
                    "-w", "%{http_code} %{time_appconnect}",
                ])
                .arg(&u);
                quiet_cmd(&mut c);
                if let Ok(out) = c.output() {
                    let text = String::from_utf8_lossy(&out.stdout).to_string();
                    let mut it = text.split_whitespace();
                    let code: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                    let secs: f64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
                    let ms = (secs * 1000.0) as u32;
                    return ProbeItem {
                        url: u,
                        ok: code >= 100,
                        code,
                        ms,
                    };
                }
                ProbeItem {
                    url: u,
                    ok: false,
                    code: 0,
                    ms: 0,
                }
            })
        })
        .collect();
    handles.into_iter().filter_map(|h| h.join().ok()).collect()
}

fn fmt_unix_ts(secs: u64) -> String {
    // Convert Unix epoch seconds to readable "DD.MM HH:MM:SS" (UTC+3 fallback if TZ unavailable).
    let tz_offset: i64 = 3 * 3600;
    let total = secs as i64 + tz_offset;
    let days = total.div_euclid(86_400);
    let rem = total.rem_euclid(86_400);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    // Howard Hinnant civil_from_days
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:02}.{:02} {:02}:{:02}:{:02}", d, m, hh, mm, ss)
}

fn prettify_log_line(line: &str) -> String {
    if let Some(rest) = line.strip_prefix('[') {
        if let Some((num, msg)) = rest.split_once(']') {
            if num.len() >= 9 && num.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(ts) = num.parse::<u64>() {
                    return format!("[{}]{}", fmt_unix_ts(ts), msg);
                }
            }
        }
    }
    line.to_string()
}

pub fn read_log_tail(log_path: &Path, max_lines: usize) -> Vec<String> {
    let Ok(text) = fs::read_to_string(log_path) else {
        return Vec::new();
    };
    let all: Vec<String> = text.lines().map(prettify_log_line).collect();
    if all.len() <= max_lines {
        all
    } else {
        all[all.len() - max_lines..].to_vec()
    }
}

pub fn has_global_ipv6() -> bool {
    let mut c = Command::new("netsh");
    c.args(["interface", "ipv6", "show", "addresses"]);
    quiet_cmd(&mut c);
    if let Ok(out) = c.output() {
        let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
        for line in text.lines() {
            if (line.contains("public") || line.contains("manual") || line.contains("dhcp"))
                && !line.contains("fe80:")
                && !line.contains("::1")
                && !line.contains("fd")
            {
                return true;
            }
        }
    }
    false
}
