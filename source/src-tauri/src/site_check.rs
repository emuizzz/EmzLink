use serde::Serialize;
use std::{
    net::{SocketAddr, TcpStream},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use crate::hosts_mgr;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Clone)]
pub struct SiteCheckResult {
    pub domain: String,
    /// "ok" | "dpi" | "geo" | "blocked"
    pub verdict: String,
    /// "none" | "zapret" | "hosts" | "proxy"
    pub recommended: String,
    pub proxy_ip: Option<String>,
    pub detail: String,
}

fn quiet_cmd(c: &mut Command) -> &mut Command {
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

fn curl_probe(url: &str, resolve_ip: Option<&str>, domain: &str) -> (u32, u32, String) {
    let mut c = Command::new("curl.exe");
    c.args([
        "-s", "-m", "4", "--ssl-no-revoke", "-o", "NUL",
        "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
        "-w", "%{http_code} %{time_total} %{redirect_url}",
    ]);
    if let Some(ip) = resolve_ip {
        c.args(["--resolve", &format!("{}:443:{}", domain, ip)]);
    }
    c.arg(url);
    quiet_cmd(&mut c);
    let Ok(out) = c.output() else {
        return (0, 0, String::new());
    };
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let mut it = text.splitn(3, ' ');
    let code: u32 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let secs: f64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0.0);
    let redir = it.next().unwrap_or("").trim().to_string();
    (code, (secs * 1000.0) as u32, redir)
}

fn is_geo_block(code: u32, redir: &str) -> bool {
    let r = redir.to_ascii_lowercase();
    code == 451
        || r.contains("unavailable-in-region")
        || r.contains("not-supported")
        || r.contains("country")
        || r.contains("region")
}

/// Diagnoses how a domain is blocked and recommends Zapret vs Hosts vs external proxy.
pub fn inspect_site(domain: &str) -> SiteCheckResult {
    let url = format!("https://{}", domain);
    let (code, ms, redir) = curl_probe(&url, None, domain);

    if code >= 200 && code < 400 && !is_geo_block(code, &redir) {
        return SiteCheckResult {
            domain: domain.into(),
            verdict: "ok".into(),
            recommended: "none".into(),
            proxy_ip: None,
            detail: format!("Открывается напрямую (HTTP {} · {} мс)", code, ms),
        };
    }

    // Check if DNS resolves to an IP and TCP:443 connects
    let doh_ips = hosts_mgr::resolve_doh_ips(domain);
    let tcp_ok = doh_ips.first().is_some_and(|ip| {
        let addr = SocketAddr::from((*ip, 443));
        let t0 = Instant::now();
        let ok = TcpStream::connect_timeout(&addr, Duration::from_millis(1800)).is_ok();
        ok && t0.elapsed().as_millis() < 1800
    });

    if code == 0 && tcp_ok {
        return SiteCheckResult {
            domain: domain.into(),
            verdict: "dpi".into(),
            recommended: "zapret".into(),
            proxy_ip: None,
            detail: "TCP:443 открыт, но TLS режется (DPI/ТСПУ) — нужен Zapret".into(),
        };
    }

    // Try GeoHideDNS EU proxy IP (cached first, then live)
    let proxy_opt = hosts_mgr::cached_geohide_ip()
        .or_else(|| hosts_mgr::pick_live_geohide_ip().map(|(ip, _)| ip));
    if let Some(pip) = proxy_opt {
        let ps = pip.to_string();
        let (pcode, pms, predir) = curl_probe(&url, Some(&ps), domain);
        if pcode >= 200 && pcode < 500 && !is_geo_block(pcode, &predir) {
            return SiteCheckResult {
                domain: domain.into(),
                verdict: "geo".into(),
                recommended: "hosts".into(),
                proxy_ip: Some(ps.clone()),
                detail: format!("Открывается через Hosts ({} · {} мс)", ps, pms),
            };
        }
    }

    if is_geo_block(code, &redir) || code == 403 {
        return SiteCheckResult {
            domain: domain.into(),
            verdict: "geo".into(),
            recommended: "hosts".into(),
            proxy_ip: proxy_opt.map(|p| p.to_string()),
            detail: format!("Гео-блок (HTTP {}) — попробуйте Hosts или внешний прокси", code),
        };
    }

    SiteCheckResult {
        domain: domain.into(),
        verdict: "blocked".into(),
        recommended: "zapret".into(),
        proxy_ip: None,
        detail: "Нет ответа — можно попробовать добавить в Zapret (если не поможет, нужен VPN)".into(),
    }
}
