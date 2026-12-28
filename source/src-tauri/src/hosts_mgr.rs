use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const HOSTS_PATH: &str = r"C:\Windows\System32\drivers\etc\hosts";
const MARKER_START: &str = "# >>> EmzLink";
const MARKER_END: &str = "# <<< EmzLink";
const GEOHIDE_EU_URL: &str =
    "https://raw.githubusercontent.com/Internet-Helper/GeoHideDNS/main/hosts/eu/hosts";
const GEOHIDE_EU_FALLBACK: &[&str] = &[
    "37.221.93.128",
    "31.25.239.132",
    "45.13.237.213",
    "143.20.64.192",
];
const SMART_DOH_URLS: &[&str] = &[
    "https://xbox-dns.ru/dns-query",
    "https://dns.comss.one/dns-query",
    "https://dns.malw.link/dns-query",
];

pub const ROBLOX_CDN_DOMAINS: &[&str] = &[
    "tr.rbxcdn.com",
    "images.rbxcdn.com",
    "setup.rbxcdn.com",
    "t0.rbxcdn.com",
    "t1.rbxcdn.com",
    "t2.rbxcdn.com",
    "t3.rbxcdn.com",
    "t4.rbxcdn.com",
    "t5.rbxcdn.com",
    "t6.rbxcdn.com",
    "t7.rbxcdn.com",
    "c0.rbxcdn.com",
    "c1.rbxcdn.com",
    "c2.rbxcdn.com",
    "c3.rbxcdn.com",
    "c4.rbxcdn.com",
    "c5.rbxcdn.com",
    "c6.rbxcdn.com",
    "c7.rbxcdn.com",
    "assetdelivery.roblox.com",
    "thumbnails.roblox.com",
];

pub struct HostsPresetDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub group: &'static str,
    pub domains: &'static [&'static str],
}

pub const HOSTS_PRESETS: &[HostsPresetDef] = &[
    HostsPresetDef {
        id: "roblox_cdn",
        name: "Roblox (картинки)",
        desc: "Быстрый CDN через DoH",
        group: "roblox",
        domains: ROBLOX_CDN_DOMAINS,
    },
    HostsPresetDef {
        id: "gemini",
        name: "Gemini",
        desc: "Google Gemini и AI Studio",
        group: "geo",
        domains: &[
            "gemini.google.com",
            "geminiweb-pa.clients6.google.com",
            "aistudio.google.com",
            "makersuite.google.com",
            "generativelanguage.googleapis.com",
            "alkalimakersuite-pa.clients6.google.com",
            "proactivebackend-pa.googleapis.com",
        ],
    },
    HostsPresetDef {
        id: "chatgpt",
        name: "ChatGPT",
        desc: "OpenAI и Sora",
        group: "geo",
        domains: &[
            "chatgpt.com",
            "chat.openai.com",
            "api.openai.com",
            "auth.openai.com",
            "auth0.openai.com",
            "cdn.oaistatic.com",
            "oaiusercontent.com",
            "files.oaiusercontent.com",
        ],
    },
    HostsPresetDef {
        id: "claude",
        name: "Claude",
        desc: "Anthropic и API",
        group: "geo",
        domains: &[
            "claude.ai",
            "www.claude.ai",
            "api.claude.ai",
            "api.claude.com",
            "claude.com",
            "www.claude.com",
            "platform.claude.com",
            "platform.claude.ai",
            "downloads.claude.ai",
            "a.claude.ai",
            "anthropic.com",
            "www.anthropic.com",
            "api.anthropic.com",
            "auth.anthropic.com",
            "console.anthropic.com",
            "api.console.anthropic.com",
            "a-api.anthropic.com",
            "a-cdn.anthropic.com",
            "s-cdn.anthropic.com",
            "assets-proxy.anthropic.com",
            "statsig.anthropic.com",
            "status.anthropic.com",
            "support.anthropic.com",
            "claudeusercontent.com",
            "www.claudeusercontent.com",
            "claudemcpclient.com",
            "www.claudemcpclient.com",
        ],
    },
    HostsPresetDef {
        id: "openrouter",
        name: "OpenRouter",
        desc: "openrouter.ai и API",
        group: "geo",
        domains: &[
            "openrouter.ai",
            "www.openrouter.ai",
            "api.openrouter.ai",
            "eu.openrouter.ai",
            "us.openrouter.ai",
        ],
    },
    HostsPresetDef {
        id: "antigravity",
        name: "Antigravity",
        desc: "IDE и AI-эндпоинты",
        group: "geo",
        domains: &[
            "antigravity.google",
            "antigravity.googleapis.com",
            "antigravity-pa.googleapis.com",
            "antigravity-unleash.goog",
            "www.antigravity-unleash.goog",
            "daily-cloudcode-pa.googleapis.com",
            "aicode.googleapis.com",
            "ogads-pa.clients6.google.com",
            "signaler-pa.clients6.google.com",
        ],
    },
    HostsPresetDef {
        id: "copilot",
        name: "Copilot",
        desc: "Microsoft Copilot",
        group: "geo",
        domains: &[
            "copilot.microsoft.com",
            "sydney.bing.com",
            "edgeservices.bing.com",
        ],
    },
    HostsPresetDef {
        id: "spotify",
        name: "Spotify",
        desc: "open.spotify.com и API",
        group: "geo",
        domains: &[
            "open.spotify.com",
            "api.spotify.com",
            "accounts.spotify.com",
            "spclient.wg.spotify.com",
        ],
    },
    HostsPresetDef {
        id: "notion_canva",
        name: "Notion & Canva",
        desc: "notion.so и canva.com",
        group: "geo",
        domains: &[
            "www.notion.so",
            "notion.so",
            "www.canva.com",
            "canva.com",
            "api.canva.com",
        ],
    },
];

#[derive(Serialize, Deserialize, Clone, Default)]
struct HostsCache {
    /// Last known GOOD IP per domain (never overwritten with a direct Google IP on failure).
    domain_ips: HashMap<String, String>,
    /// Last verified status per preset id: (status, text).
    preset_status: HashMap<String, (String, String)>,
    last_geohide_ip: String,
    last_geohide_ms: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct HostsPresetOut {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub group: &'static str,
    pub enabled: bool,
    pub status: String,
    pub status_text: String,
}

#[derive(Serialize, Clone)]
pub struct HostsDto {
    pub active_count: usize,
    pub roblox_summary: String,
    pub proxy_summary: String,
    pub presets: Vec<HostsPresetOut>,
    pub custom_entries: Vec<String>,
}

fn cache_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("com.emzlink.app").join("hosts_cache.json")
}

fn load_cache() -> HostsCache {
    fs::read_to_string(cache_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_cache(c: &HostsCache) {
    let p = cache_path();
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(c) {
        let _ = fs::write(p, text);
    }
}

fn quiet_cmd(c: &mut Command) -> &mut Command {
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

pub fn flush_dns_cache() {
    let mut c = Command::new("ipconfig");
    c.arg("/flushdns").stdout(Stdio::null()).stderr(Stdio::null());
    quiet_cmd(&mut c);
    let _ = c.output();
}

pub fn is_google_direct_ip(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    (o[0] == 142 && (o[1] == 250 || o[1] == 251))
        || (o[0] == 172 && o[1] == 217)
        || (o[0] == 209 && o[1] == 85)
        || (o[0] == 216 && o[1] == 58)
        || (o[0] == 74 && o[1] == 125)
        || (o[0] == 64 && o[1] == 233)
}

/// Resolves A records for a domain via DoH JSON API (dns.google / cloudflare-dns.com / 1.1.1.1).
pub fn resolve_doh_ips(domain: &str) -> Vec<Ipv4Addr> {
    let urls = [
        format!("https://dns.google/resolve?name={}&type=A", domain),
        format!("https://cloudflare-dns.com/dns-query?name={}&type=A", domain),
        format!("https://1.1.1.1/dns-query?name={}&type=A", domain),
    ];
    for url in &urls {
        let mut c = Command::new("curl.exe");
        c.args(["-s", "-m", "3", "--ssl-no-revoke", "-H", "Accept: application/dns-json"])
            .arg(url);
        quiet_cmd(&mut c);
        if let Ok(out) = c.output() {
            if out.status.success() {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                    if let Some(arr) = v.get("Answer").and_then(|a| a.as_array()) {
                        let ips: Vec<Ipv4Addr> = arr
                            .iter()
                            .filter(|x| x.get("type").and_then(|t| t.as_u64()) == Some(1))
                            .filter_map(|x| x.get("data").and_then(|d| d.as_str()))
                            .filter_map(|s| s.parse::<Ipv4Addr>().ok())
                            .filter(|ip| !ip.is_unspecified() && !ip.is_loopback())
                            .collect();
                        if !ips.is_empty() {
                            return ips;
                        }
                    }
                }
            }
        }
    }
    Vec::new()
}

/// Measures TCP:443 handshake latency and picks the fastest IP for the user's region.
pub fn pick_fastest_ip(ips: &[Ipv4Addr]) -> Option<(Ipv4Addr, u32)> {
    if ips.is_empty() {
        return None;
    }
    if ips.len() == 1 {
        let addr = SocketAddr::from((ips[0], 443));
        let t0 = Instant::now();
        let ms = if TcpStream::connect_timeout(&addr, Duration::from_millis(1200)).is_ok() {
            t0.elapsed().as_millis() as u32
        } else {
            999
        };
        return Some((ips[0], ms));
    }
    let handles: Vec<_> = ips
        .iter()
        .take(6)
        .map(|&ip| {
            thread::spawn(move || {
                let addr = SocketAddr::from((ip, 443));
                let t0 = Instant::now();
                if TcpStream::connect_timeout(&addr, Duration::from_millis(1200)).is_ok() {
                    Some((ip, t0.elapsed().as_millis() as u32))
                } else {
                    None
                }
            })
        })
        .collect();
    let mut best: Option<(Ipv4Addr, u32)> = None;
    for h in handles {
        if let Ok(Some((ip, ms))) = h.join() {
            if best.map(|b| ms < b.1).unwrap_or(true) {
                best = Some((ip, ms));
            }
        }
    }
    best.or(Some((ips[0], 999)))
}

fn build_dns_query(domain: &str) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&[0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    for label in domain.split('.') {
        let b = label.as_bytes();
        if b.is_empty() || b.len() > 63 {
            continue;
        }
        buf.push(b.len() as u8);
        buf.extend_from_slice(b);
    }
    buf.extend_from_slice(&[0x00, 0x00, 0x01, 0x00, 0x01]);
    buf
}

fn parse_dns_a_response(buf: &[u8]) -> Vec<Ipv4Addr> {
    if buf.len() < 12 {
        return Vec::new();
    }
    let ancount = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    let mut i = 12usize;
    while i < buf.len() && buf[i] != 0 {
        if (buf[i] & 0xC0) == 0xC0 {
            i += 2;
            break;
        }
        i += 1 + buf[i] as usize;
    }
    if i < buf.len() && buf[i] == 0 {
        i += 1;
    }
    i += 4;
    let mut out = Vec::new();
    for _ in 0..ancount {
        if i >= buf.len() {
            break;
        }
        if (buf[i] & 0xC0) == 0xC0 {
            i += 2;
        } else {
            while i < buf.len() && buf[i] != 0 {
                i += 1 + buf[i] as usize;
            }
            i += 1;
        }
        if i + 10 > buf.len() {
            break;
        }
        let rtype = u16::from_be_bytes([buf[i], buf[i + 1]]);
        let rdlen = u16::from_be_bytes([buf[i + 8], buf[i + 9]]) as usize;
        i += 10;
        if rtype == 1 && rdlen == 4 && i + 4 <= buf.len() {
            let ip = Ipv4Addr::new(buf[i], buf[i + 1], buf[i + 2], buf[i + 3]);
            if !ip.is_unspecified() && !ip.is_loopback() {
                out.push(ip);
            }
        }
        i += rdlen;
    }
    out
}

#[cfg(windows)]
fn post_doh_h2(host: &str, path: &str, query: &[u8]) -> Vec<Ipv4Addr> {
    use windows_sys::Win32::Networking::WinHttp::*;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    unsafe {
        let ua = wide("EmzLink/1.0");
        let sess = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, std::ptr::null(), std::ptr::null(), 0);
        if sess.is_null() {
            return Vec::new();
        }
        let http2: u32 = WINHTTP_PROTOCOL_FLAG_HTTP2;
        WinHttpSetOption(sess, WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, &http2 as *const u32 as *const _, 4);
        WinHttpSetTimeouts(sess, 1800, 1800, 1800, 2200);

        let h_w = wide(host);
        let conn = WinHttpConnect(sess, h_w.as_ptr(), 443, 0);
        if conn.is_null() {
            WinHttpCloseHandle(sess);
            return Vec::new();
        }
        let verb = wide("POST");
        let p_w = wide(path);
        let req = WinHttpOpenRequest(conn, verb.as_ptr(), p_w.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), WINHTTP_FLAG_SECURE);
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(sess);
            return Vec::new();
        }
        let hdrs = wide("Content-Type: application/dns-message\r\nAccept: application/dns-message\r\n");
        let ok = WinHttpSendRequest(
            req,
            hdrs.as_ptr(),
            hdrs.len() as u32 - 1,
            query.as_ptr() as *mut _,
            query.len() as u32,
            query.len() as u32,
            0,
        );
        let mut body = Vec::new();
        if ok != 0 && WinHttpReceiveResponse(req, std::ptr::null_mut()) != 0 {
            let mut avail: u32 = 0;
            while WinHttpQueryDataAvailable(req, &mut avail) != 0 && avail > 0 {
                let mut chunk = vec![0u8; avail as usize];
                let mut read: u32 = 0;
                if WinHttpReadData(req, chunk.as_mut_ptr() as *mut _, avail, &mut read) != 0 && read > 0 {
                    body.extend_from_slice(&chunk[..read as usize]);
                } else {
                    break;
                }
            }
        }
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(sess);
        parse_dns_a_response(&body)
    }
}

#[cfg(not(windows))]
fn post_doh_h2(_host: &str, _path: &str, _query: &[u8]) -> Vec<Ipv4Addr> {
    Vec::new()
}

/// Resolves a proxy IP strictly (never returns a direct Google IP for Google/Gemini domains).
pub fn resolve_proxy_ip_strict(domain: &str) -> Option<Ipv4Addr> {
    let url = format!("https://{}", domain);
    let is_google = domain.contains("google")
        || domain.contains("gstatic")
        || domain.contains("aistudio")
        || domain.contains("makersuite");

    let q = build_dns_query(domain);
    let h2_ips = post_doh_h2("dns.dns-ai.ru", "/dns-query", &q);
    if let Some((ip, _)) = pick_fastest_ip(&h2_ips) {
        if !(is_google && is_google_direct_ip(ip)) {
            return Some(ip);
        }
    }

    for doh in SMART_DOH_URLS {
        let mut c = Command::new("curl.exe");
        c.args([
            "-s", "-m", "5", "--ssl-no-revoke", "-4", "-w", "%{remote_ip}", "-o", "NUL",
            "--doh-url", doh,
        ])
        .arg(&url);
        quiet_cmd(&mut c);
        if let Ok(out) = c.output() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Ok(ip) = text.parse::<Ipv4Addr>() {
                if !ip.is_unspecified() && !ip.is_loopback() && !(is_google && is_google_direct_ip(ip)) {
                    return Some(ip);
                }
            }
        }
    }
    None
}

/// Fetches candidate EU SNI-proxy IPs from GeoHideDNS (with built-in fallback),
/// tests TCP:443 + real HTTPS response against openrouter.ai, and returns the fastest live IP.
pub fn pick_live_geohide_ip() -> Option<(Ipv4Addr, u32)> {
    let mut candidates: Vec<Ipv4Addr> = Vec::new();
    let mut seen: HashSet<Ipv4Addr> = HashSet::new();

    let mut c = Command::new("curl.exe");
    c.args(["-sL", "-m", "5", "--ssl-no-revoke", GEOHIDE_EU_URL]);
    quiet_cmd(&mut c);
    if let Ok(out) = c.output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines().take(200) {
                let t = line.trim();
                if t.starts_with('#') || t.is_empty() {
                    continue;
                }
                if let Some(ip_str) = t.split_whitespace().next() {
                    if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
                        if !ip.is_unspecified() && !ip.is_loopback() && seen.insert(ip) {
                            candidates.push(ip);
                            if candidates.len() >= 10 {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    for s in GEOHIDE_EU_FALLBACK {
        if let Ok(ip) = s.parse::<Ipv4Addr>() {
            if seen.insert(ip) {
                candidates.push(ip);
            }
        }
    }

    let reachable: Vec<(Ipv4Addr, u32)> = thread::scope(|s| {
        let handles: Vec<_> = candidates
            .into_iter()
            .map(|ip| {
                s.spawn(move || {
                    let addr = SocketAddr::from((ip, 443));
                    let t0 = Instant::now();
                    if TcpStream::connect_timeout(&addr, Duration::from_millis(1600)).is_ok() {
                        Some((ip, t0.elapsed().as_millis() as u32))
                    } else {
                        None
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|h| h.join().ok().flatten())
            .collect()
    });
    let mut sorted = reachable;
    sorted.sort_by_key(|x| x.1);

    for (ip, ms) in &sorted {
        let mut c = Command::new("curl.exe");
        c.args([
            "-s", "-m", "4", "--ssl-no-revoke", "-o", "NUL", "-w", "%{http_code}",
            "--resolve", &format!("openrouter.ai:443:{}", ip),
            "https://openrouter.ai",
        ]);
        quiet_cmd(&mut c);
        if let Ok(out) = c.output() {
            let code: u32 = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap_or(0);
            if code >= 200 && code < 500 && code != 403 {
                return Some((*ip, *ms));
            }
        }
    }
    sorted.first().copied()
}

pub fn cached_geohide_ip() -> Option<Ipv4Addr> {
    load_cache().last_geohide_ip.parse::<Ipv4Addr>().ok()
}

fn strip_managed_block(content: &str) -> String {
    let mut out = Vec::new();
    let mut inside = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == MARKER_START {
            inside = true;
            continue;
        }
        if trimmed == MARKER_END {
            inside = false;
            continue;
        }
        if !inside {
            out.push(line);
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    if out.is_empty() {
        String::new()
    } else {
        let mut s = out.join("\r\n");
        s.push_str("\r\n");
        s
    }
}

fn write_hosts_safe(content: &str) -> Result<(), String> {
    let path = Path::new(HOSTS_PATH);
    if path.exists() {
        if let Ok(meta) = fs::metadata(path) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(path, perms);
            }
        }
    }
    fs::write(path, content.as_bytes()).map_err(|e| {
        format!(
            "Нет доступа к файлу hosts ({}). Запустите EmzLink от имени администратора.",
            e
        )
    })
}

pub fn clean_hosts_entry(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() || t.starts_with('#') {
        return None;
    }
    let parts: Vec<&str> = t.split_whitespace().collect();
    match parts.as_slice() {
        [ip, dom] if ip.parse::<Ipv4Addr>().is_ok() => {
            let d = dom.trim_end_matches('.').to_ascii_lowercase();
            if d.contains('.') && !d.contains('/') {
                Some(format!("{} {}", ip, d))
            } else {
                None
            }
        }
        [dom] => {
            let d = dom
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .split('/')
                .next()
                .unwrap_or("")
                .trim_end_matches('.')
                .to_ascii_lowercase();
            if d.contains('.') && !d.contains(' ') {
                Some(d)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Applies all enabled hosts presets honestly: NEVER overwrites a working proxy IP with a direct
/// Google IP when a Smart-DNS server times out — keeps the last working IP and reports "warn".
pub fn apply_hosts(presets: &HashMap<String, bool>, custom_entries: &[String]) -> Result<usize, String> {
    let mut cache = load_cache();
    cache.preset_status.clear();

    let roblox_on = presets.get("roblox_cdn").copied().unwrap_or(false);
    let gemini_on = presets.get("gemini").copied().unwrap_or(false);
    let any_geohide = HOSTS_PRESETS
        .iter()
        .any(|p| p.group == "geo" && p.id != "gemini" && presets.get(p.id).copied().unwrap_or(false));

    let mut lines: Vec<String> = Vec::new();
    let mut seen_domains: HashSet<String> = HashSet::new();

    if roblox_on {
        let resolved: Vec<(&'static str, Option<(Ipv4Addr, u32)>)> = thread::scope(|s| {
            let handles: Vec<_> = ROBLOX_CDN_DOMAINS
                .iter()
                .map(|&dom| {
                    s.spawn(move || {
                        let ips = resolve_doh_ips(dom);
                        (dom, pick_fastest_ip(&ips))
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or(("", None)))
                .collect()
        });
        let mut ok_n = 0usize;
        let mut primary = String::new();
        for (dom, res) in resolved {
            let chosen = res.map(|(ip, ms)| {
                cache.domain_ips.insert(dom.to_string(), ip.to_string());
                (ip.to_string(), Some(ms))
            }).or_else(|| cache.domain_ips.get(dom).cloned().map(|ip| (ip, None)));

            if let Some((ip_s, ms_opt)) = chosen {
                if seen_domains.insert(dom.to_string()) {
                    lines.push(format!("{:<16} {}", ip_s, dom));
                    if ms_opt.is_some() {
                        ok_n += 1;
                    }
                    if dom == "tr.rbxcdn.com" {
                        primary = match ms_opt {
                            Some(ms) => format!("{} · {} мс", ip_s, ms),
                            None => format!("{} (кэш)", ip_s),
                        };
                    }
                }
            }
        }
        if ok_n > 0 {
            cache.preset_status.insert(
                "roblox_cdn".into(),
                ("ok".into(), if primary.is_empty() { format!("{} доменов", ok_n) } else { primary }),
            );
        } else if !lines.is_empty() {
            cache.preset_status.insert("roblox_cdn".into(), ("warn".into(), "DoH недоступен · кэш".into()));
        } else {
            cache.preset_status.insert("roblox_cdn".into(), ("error".into(), "DoH недоступен".into()));
        }
    }

    // Gemini uses xbox-dns.ru strictly — NEVER overwrite with a direct Google IP on timeout!
    if gemini_on {
        if let Some(p) = HOSTS_PRESETS.iter().find(|p| p.id == "gemini") {
            let gemini_domains: Vec<&'static str> = p
                .domains
                .iter()
                .copied()
                .filter(|d| seen_domains.insert(d.to_string()))
                .collect();
            let resolved_gem: Vec<(&'static str, Option<Ipv4Addr>)> = thread::scope(|s| {
                let handles: Vec<_> = gemini_domains
                    .into_iter()
                    .map(|dom| s.spawn(move || (dom, resolve_proxy_ip_strict(dom))))
                    .collect();
                handles
                    .into_iter()
                    .map(|h| h.join().unwrap_or(("", None)))
                    .collect()
            });
            let mut fresh_main = false;
            let mut used_cache_main = false;
            let mut main_ip = String::new();
            for (dom, ip_opt) in resolved_gem {
                if let Some(ip) = ip_opt {
                    let s = ip.to_string();
                    cache.domain_ips.insert(dom.to_string(), s.clone());
                    lines.push(format!("{:<16} {}", s, dom));
                    if dom == "gemini.google.com" {
                        fresh_main = true;
                        main_ip = s;
                    }
                } else if let Some(old_s) = cache.domain_ips.get(dom).cloned() {
                    if let Ok(old_ip) = old_s.parse::<Ipv4Addr>() {
                        if !is_google_direct_ip(old_ip) {
                            lines.push(format!("{:<16} {}", old_s, dom));
                            if dom == "gemini.google.com" {
                                used_cache_main = true;
                                main_ip = old_s;
                            }
                        }
                    }
                }
            }
            if fresh_main {
                cache.preset_status.insert("gemini".into(), ("ok".into(), format!("{} · прокси", main_ip)));
            } else if used_cache_main {
                cache.preset_status.insert("gemini".into(), ("warn".into(), format!("{} (прошлый IP)", main_ip)));
            } else {
                cache.preset_status.insert("gemini".into(), ("error".into(), "xbox-dns.ru не ответил".into()));
            }
        }
    }

    // Claude, OpenRouter, ChatGPT, Antigravity, Copilot, Spotify, Notion/Canva use verified live GeoHideDNS EU proxy
    if any_geohide {
        let live = pick_live_geohide_ip();
        let (proxy_ip, status_kind, status_label) = match live {
            Some((ip, ms)) => {
                cache.last_geohide_ip = ip.to_string();
                cache.last_geohide_ms = ms;
                (Some(ip), "ok", format!("{} · {} мс", ip, ms))
            }
            None => match cache.last_geohide_ip.parse::<Ipv4Addr>() {
                Ok(old) => (Some(old), "warn", format!("{} (прошлый IP)", old)),
                Err(_) => (None, "error", "Нет живого прокси".into()),
            },
        };

        for p in HOSTS_PRESETS.iter().filter(|p| p.group == "geo" && p.id != "gemini") {
            if !presets.get(p.id).copied().unwrap_or(false) {
                continue;
            }
            let mut wrote = false;
            for &dom in p.domains {
                if !seen_domains.insert(dom.to_string()) {
                    continue;
                }
                if let Some(ip) = proxy_ip {
                    lines.push(format!("{:<16} {}", ip, dom));
                    cache.domain_ips.insert(dom.to_string(), ip.to_string());
                    wrote = true;
                }
            }
            if wrote {
                cache.preset_status.insert(p.id.into(), (status_kind.into(), status_label.clone()));
            } else {
                cache.preset_status.insert(p.id.into(), ("error".into(), "Нет живого прокси".into()));
            }
        }
    }

    let mut custom_to_resolve: Vec<String> = Vec::new();
    for entry in custom_entries {
        let parts: Vec<&str> = entry.split_whitespace().collect();
        if parts.len() == 2 && parts[0].parse::<Ipv4Addr>().is_ok() {
            let dom = parts[1].to_ascii_lowercase();
            if seen_domains.insert(dom.clone()) {
                lines.push(format!("{:<16} {}", parts[0], dom));
            }
        } else if parts.len() == 1 {
            let dom = parts[0].to_ascii_lowercase();
            if seen_domains.insert(dom.clone()) {
                custom_to_resolve.push(dom);
            }
        }
    }
    if !custom_to_resolve.is_empty() {
        let fallback_proxy = cache.last_geohide_ip.parse::<Ipv4Addr>().ok();
        let resolved_custom: Vec<(String, Option<Ipv4Addr>)> = thread::scope(|s| {
            let handles: Vec<_> = custom_to_resolve
                .into_iter()
                .map(|dom| {
                    s.spawn(move || {
                        let ip = resolve_proxy_ip_strict(&dom)
                            .or(fallback_proxy)
                            .or_else(|| pick_fastest_ip(&resolve_doh_ips(&dom)).map(|(ip, _)| ip));
                        (dom, ip)
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        for (dom, ip_opt) in resolved_custom {
            if let Some(ip) = ip_opt {
                lines.push(format!("{:<16} {}", ip, dom));
            }
        }
    }

    let existing = if Path::new(HOSTS_PATH).exists() {
        fs::read_to_string(HOSTS_PATH).map_err(|e| format!("Ошибка чтения hosts: {}", e))?
    } else {
        String::new()
    };

    let mut new_content = strip_managed_block(&existing);
    if !lines.is_empty() {
        if !new_content.is_empty() && !new_content.ends_with("\r\n\r\n") {
            new_content.push_str("\r\n");
        }
        new_content.push_str(MARKER_START);
        new_content.push_str("\r\n");
        for l in &lines {
            new_content.push_str(l);
            new_content.push_str("\r\n");
        }
        new_content.push_str(MARKER_END);
        new_content.push_str("\r\n");
    }

    write_hosts_safe(&new_content)?;
    save_cache(&cache);
    flush_dns_cache();
    Ok(lines.len())
}

pub fn clear_hosts() -> Result<(), String> {
    if Path::new(HOSTS_PATH).exists() {
        let existing = fs::read_to_string(HOSTS_PATH).map_err(|e| format!("Ошибка чтения hosts: {}", e))?;
        if existing.contains(MARKER_START) {
            let cleaned = strip_managed_block(&existing);
            write_hosts_safe(&cleaned)?;
            flush_dns_cache();
        }
    }
    let mut cache = load_cache();
    cache.preset_status.clear();
    save_cache(&cache);
    Ok(())
}

pub fn read_hosts_stats() -> (usize, String) {
    let Ok(content) = fs::read_to_string(HOSTS_PATH) else {
        return (0, String::new());
    };
    let Some(start) = content.find(MARKER_START) else {
        return (0, String::new());
    };
    let Some(rel_end) = content[start..].find(MARKER_END) else {
        return (0, String::new());
    };
    let block = &content[start..start + rel_end];
    let mut count = 0usize;
    let mut rbx_ip = String::new();
    for line in block.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut parts = t.split_whitespace();
        if let (Some(ip), Some(dom)) = (parts.next(), parts.next()) {
            count += 1;
            if dom == "tr.rbxcdn.com" {
                rbx_ip = ip.to_string();
            }
        }
    }
    (count, rbx_ip)
}

/// Detects third-party managed blocks in hosts (outside EmzLink's block).
pub fn detect_foreign_blocks() -> Vec<String> {
    let Ok(content) = fs::read_to_string(HOSTS_PATH) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (needle, label) in [
        ("slipgate", "SlipGate"),
        ("ag_unlocker", "AGUnlocker"),
        ("calamitos_rbxfix", "RbxFix"),
        ("malw.link", "dns.malw.link"),
        ("geohide", "GeoHideDNS"),
    ] {
        if content.to_ascii_lowercase().contains(needle) {
            found.push(label.to_string());
        }
    }
    found
}

pub fn build_hosts_dto(presets: &HashMap<String, bool>, custom_entries: &[String]) -> HostsDto {
    let (active_count, rbx_ip) = read_hosts_stats();
    let cache = load_cache();
    let roblox_summary = if !rbx_ip.is_empty() {
        format!("tr.rbxcdn.com → {}", rbx_ip)
    } else {
        String::new()
    };
    let proxy_summary = if !cache.last_geohide_ip.is_empty() {
        format!("{} · {} мс", cache.last_geohide_ip, cache.last_geohide_ms)
    } else {
        String::new()
    };
    let out_presets = HOSTS_PRESETS
        .iter()
        .map(|p| {
            let enabled = presets.get(p.id).copied().unwrap_or(false);
            let (status, status_text) = if !enabled {
                ("off".to_string(), String::new())
            } else if let Some((st, txt)) = cache.preset_status.get(p.id) {
                (st.clone(), txt.clone())
            } else {
                ("warn".to_string(), "Ожидает обновления".to_string())
            };
            HostsPresetOut {
                id: p.id,
                name: p.name,
                desc: p.desc,
                group: p.group,
                enabled,
                status,
                status_text,
            }
        })
        .collect();
    HostsDto {
        active_count,
        roblox_summary,
        proxy_summary,
        presets: out_presets,
        custom_entries: custom_entries.to_vec(),
    }
}
