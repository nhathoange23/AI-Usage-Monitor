//! Real-time local & CLI usage sync:
//! - GPT: Codex CLI local JSONL (`%USERPROFILE%\.codex\sessions\**\*.jsonl` -> `rate_limits.primary` & `secondary`)
//! - Gemini & Claude (Antigravity): official `agy usage --json` CLI (5h + weekly, background thread every 60s)

use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::json_mini::parse_json;
use crate::models::{format_iso_secs, now_local_secs, parse_iso_secs, AccountQuota};
use crate::win32::*;

const TAIL_BYTES: u64 = 128 * 1024;

#[derive(Debug, Clone, Default)]
pub struct QuotaWindow {
    pub used_pct: f64,
    pub reset_utc_secs: Option<i64>,
}

impl QuotaWindow {
    pub fn remaining_pct(&self) -> f64 {
        (100.0 - self.used_pct).clamp(0.0, 100.0)
    }

    pub fn formatted_countdown(&self, now_local: i64) -> String {
        let Some(utc) = self.reset_utc_secs else {
            return "--".into();
        };
        let reset_local = utc_to_local_secs(utc);
        let rem = (reset_local - now_local).max(0);
        if rem <= 0 {
            return "Sắp reset".into();
        }
        let days = rem / 86400;
        let rem = rem % 86400;
        let hours = rem / 3600;
        let mins = (rem % 3600) / 60;
        if days > 0 {
            format!("Còn {}d {}h", days, hours)
        } else if hours > 0 {
            format!("Còn {}h {:02}m", hours, mins)
        } else {
            format!("Còn {}m", mins.max(1))
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AgySnapshot {
    pub gemini_5h: Option<QuotaWindow>,
    pub gemini_weekly: Option<QuotaWindow>,
    pub third_party_5h: Option<QuotaWindow>,
    pub third_party_weekly: Option<QuotaWindow>,
}

#[derive(Debug, Clone, Default)]
pub struct CodexSnapshot {
    pub primary: Option<QuotaWindow>,
    pub secondary: Option<QuotaWindow>,
}

#[derive(Debug, Clone, Default)]
pub struct LiveDashboardData {
    pub agy: Option<AgySnapshot>,
    pub codex: Option<CodexSnapshot>,
}

static AGY_CACHE: OnceLock<Mutex<Option<AgySnapshot>>> = OnceLock::new();
static CODEX_CACHE: OnceLock<Mutex<Option<CodexSnapshot>>> = OnceLock::new();
static AGY_THREAD_STARTED: OnceLock<()> = OnceLock::new();

fn user_home() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
}

fn utc_now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn utc_to_local_secs(utc_secs: i64) -> i64 {
    let offset = now_local_secs() - utc_now_secs();
    utc_secs + offset
}

/// Parse `agy usage --json` output into 5-hour and weekly windows for Gemini and Claude/GPT (3p).
pub fn parse_agy_usage_json(raw: &str) -> Option<AgySnapshot> {
    let root = parse_json(raw).ok()?;
    if let Some(st) = root.get("status").and_then(|v| v.as_str()) {
        if !st.is_empty() && st != "SUCCESS" {
            return None;
        }
    }
    let groups = root
        .get("command")
        .and_then(|c| c.get("data"))
        .and_then(|d| d.get("groups"))
        .and_then(|g| g.as_array())?;

    let mut snap = AgySnapshot::default();
    for g in groups {
        let gname = g.get("name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let Some(buckets) = g.get("buckets").and_then(|b| b.as_array()) else { continue };
        for b in buckets {
            let bid = b.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let win = b.get("window").and_then(|v| v.as_str()).unwrap_or("");
            let is_5h = win == "5h" || bid.ends_with("-5h");
            let is_weekly = win == "weekly" || bid.ends_with("-weekly");
            if !is_5h && !is_weekly {
                continue;
            }
            let Some(rem) = b.get("remaining_fraction").and_then(|v| v.as_f64()) else { continue };
            if !(0.0..=1.0).contains(&rem) {
                continue;
            }
            let used_pct = (((1.0 - rem) * 100.0) * 10.0).round() / 10.0;
            let reset_utc = b
                .get("reset_time")
                .and_then(|v| v.as_str())
                .and_then(parse_iso_secs);

            let aw = QuotaWindow {
                used_pct: used_pct.clamp(0.0, 100.0),
                reset_utc_secs: reset_utc,
            };
            if bid.starts_with("gemini-") || gname.contains("gemini") {
                if is_5h && snap.gemini_5h.is_none() {
                    snap.gemini_5h = Some(aw);
                } else if is_weekly && snap.gemini_weekly.is_none() {
                    snap.gemini_weekly = Some(aw);
                }
            } else if bid.starts_with("3p-") || gname.contains("claude") || gname.contains("gpt") {
                if is_5h && snap.third_party_5h.is_none() {
                    snap.third_party_5h = Some(aw);
                } else if is_weekly && snap.third_party_weekly.is_none() {
                    snap.third_party_weekly = Some(aw);
                }
            }
        }
    }
    if snap.gemini_5h.is_none()
        && snap.gemini_weekly.is_none()
        && snap.third_party_5h.is_none()
        && snap.third_party_weekly.is_none()
    {
        return None;
    }
    Some(snap)
}

fn hidden_desktop_name() -> Option<Vec<u16>> {
    // Create a persistent invisible Win32 desktop once so any console/child window
    // spawned by `agy.exe` is isolated off-screen and can NEVER flash on the user's desktop.
    static HIDDEN_DESK: OnceLock<usize> = OnceLock::new();
    let h = *HIDDEN_DESK.get_or_init(|| unsafe {
        let name = to_wide("AIUsageHiddenDesk");
        // DESKTOP_ALL_ACCESS / GENERIC_ALL (0x1000_0000) or 0x01FF
        let desk = CreateDesktopW(name.as_ptr(), std::ptr::null(), std::ptr::null_mut(), 0, 0x01FF, std::ptr::null());
        desk as usize
    });
    if h != 0 {
        Some(to_wide("AIUsageHiddenDesk"))
    } else {
        None
    }
}

fn fetch_agy_once() -> Option<AgySnapshot> {
    let mut cmd_w = to_wide("agy usage --json");
    let mut desk_w = hidden_desktop_name();
    unsafe {
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as DWORD,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: 1,
        };
        let mut h_out_read: HANDLE = std::ptr::null_mut();
        let mut h_out_write: HANDLE = std::ptr::null_mut();
        if CreatePipe(&mut h_out_read, &mut h_out_write, &sa, 0) == 0 {
            return None;
        }
        let _ = SetHandleInformation(h_out_read, HANDLE_FLAG_INHERIT, 0);

        let mut si: STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<STARTUPINFOW>() as DWORD;
        si.dwFlags = STARTF_USESHOWWINDOW | STARTF_USESTDHANDLES;
        si.wShowWindow = SW_HIDE as WORD;
        si.hStdInput = std::ptr::null_mut();
        si.hStdOutput = h_out_write;
        si.hStdError = std::ptr::null_mut();
        if let Some(ref mut dw) = desk_w {
            si.lpDesktop = dw.as_mut_ptr();
        }

        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            std::ptr::null(),
            cmd_w.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
            CREATE_NO_WINDOW_FLAG,
            std::ptr::null_mut(),
            std::ptr::null(),
            &si,
            &mut pi,
        );
        CloseHandle(h_out_write);

        if ok == 0 {
            CloseHandle(h_out_read);
            return None;
        }
        CloseHandle(pi.hThread);

        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let mut n: DWORD = 0;
            if ReadFile(h_out_read, chunk.as_mut_ptr(), chunk.len() as DWORD, &mut n, std::ptr::null_mut()) == 0 || n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n as usize]);
            if buf.len() > 1024 * 1024 {
                break;
            }
        }
        CloseHandle(h_out_read);

        let wait_res = WaitForSingleObject(pi.hProcess, 20_000);
        if wait_res != 0 {
            let _ = TerminateProcess(pi.hProcess, 1);
        }
        CloseHandle(pi.hProcess);

        let text = String::from_utf8_lossy(&buf);
        parse_agy_usage_json(&text)
    }
}

pub fn start_agy_background_poller() {
    let cache = AGY_CACHE.get_or_init(|| Mutex::new(None));
    AGY_THREAD_STARTED.get_or_init(|| {
        thread::spawn(move || loop {
            if let Some(snap) = fetch_agy_once() {
                if let Ok(mut guard) = cache.lock() {
                    *guard = Some(snap);
                }
            }
            thread::sleep(Duration::from_secs(180));
        });
    });
}

/// Trigger an immediate non-blocking refresh of `agy usage --json`.
pub fn trigger_agy_refresh() {
    let cache = AGY_CACHE.get_or_init(|| Mutex::new(None));
    thread::spawn(move || {
        if let Some(snap) = fetch_agy_once() {
            if let Ok(mut guard) = cache.lock() {
                *guard = Some(snap);
            }
        }
    });
}

pub fn get_live_dashboard_data() -> LiveDashboardData {
    let agy = AGY_CACHE
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.clone());
    let codex = CODEX_CACHE
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.clone());
    LiveDashboardData {
        agy,
        codex,
    }
}

#[allow(dead_code)]
/// Parse the latest Codex `rate_limits.primary` & `secondary` from JSONL text.
pub fn parse_codex_rate_limits(jsonl_tail: &str) -> Option<(f64, Option<i64>)> {
    let snap = parse_codex_snapshot(jsonl_tail)?;
    let p = snap.primary?;
    Some((p.used_pct, p.reset_utc_secs))
}

pub fn parse_codex_snapshot(jsonl_tail: &str) -> Option<CodexSnapshot> {
    for line in jsonl_tail.lines().rev() {
        if !line.contains("rate_limits") {
            continue;
        }
        let Ok(val) = parse_json(line) else { continue };
        let rl = val
            .get("rate_limits")
            .or_else(|| val.get("payload").and_then(|p| p.get("rate_limits")));
        let Some(rl) = rl else { continue };

        let parse_w = |node: &crate::json_mini::JsonValue| -> Option<QuotaWindow> {
            let pct = node.get("used_percent").and_then(|v| v.as_f64())?;
            let resets = node.get("resets_at").and_then(|v| v.as_f64()).map(|n| n as i64);
            Some(QuotaWindow {
                used_pct: pct.clamp(0.0, 100.0),
                reset_utc_secs: resets,
            })
        };

        let primary = rl.get("primary").and_then(parse_w).or_else(|| parse_w(rl));
        let secondary = rl.get("secondary").and_then(parse_w);
        if primary.is_some() || secondary.is_some() {
            return Some(CodexSnapshot { primary, secondary });
        }
    }
    None
}

fn read_tail(path: &Path, max_bytes: u64) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len > max_bytes {
        let _ = file.seek(SeekFrom::Start(len - max_bytes));
    }
    let mut buf = Vec::with_capacity(len.min(max_bytes) as usize);
    file.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn find_newest_jsonl(dir: &Path, max_depth: usize, best: &mut Option<(SystemTime, PathBuf)>) {
    if max_depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_newest_jsonl(&path, max_depth - 1, best);
        } else if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            if let Ok(meta) = entry.metadata() {
                if let Ok(mtime) = meta.modified() {
                    if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                        *best = Some((mtime, path));
                    }
                }
            }
        }
    }
}

fn apply_pct_and_reset(acc: &mut AccountQuota, used_pct: f64, reset_utc: Option<i64>, now_local: i64) -> bool {
    let new_used = if acc.mode == "percent" {
        (used_pct * 10.0).round() / 10.0
    } else {
        ((used_pct / 100.0) * acc.effective_limit()).round()
    };
    let mut changed = (acc.used - new_used).abs() >= 0.1;
    acc.used = new_used;

    if let Some(utc_ts) = reset_utc {
        let local_ts = utc_to_local_secs(utc_ts);
        let iso = format_iso_secs(local_ts);
        if acc.next_reset_at.as_deref() != Some(iso.as_str()) {
            acc.next_reset_at = Some(iso);
            changed = true;
        }
    }
    if changed {
        acc.last_updated_at = Some(format_iso_secs(now_local));
    }
    changed
}

fn sync_codex_gpt(acc: &mut AccountQuota, home: &Path, now_local: i64) -> bool {
    let sessions_dir = home.join(".codex").join("sessions");
    if !sessions_dir.exists() {
        return false;
    }
    let mut newest: Option<(SystemTime, PathBuf)> = None;
    find_newest_jsonl(&sessions_dir, 5, &mut newest);
    let Some((_, path)) = newest else { return false };
    let Some(tail) = read_tail(&path, TAIL_BYTES) else { return false };
    let Some(snap) = parse_codex_snapshot(&tail) else { return false };

    let cache = CODEX_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(mut g) = cache.lock() {
        *g = Some(snap.clone());
    }
    let Some(p) = snap.primary else { return false };
    apply_pct_and_reset(acc, p.used_pct, p.reset_utc_secs, now_local)
}

/// Sync accounts from Codex local logs and cached `agy usage --json` snapshot.
pub fn sync_from_local_logs(accounts: &mut [AccountQuota], now_local: i64) -> bool {
    let home = user_home();
    let agy_snap = AGY_CACHE
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.clone());

    let mut any_changed = false;
    for acc in accounts.iter_mut() {
        let changed = match acc.provider.as_str() {
            "chatgpt" => home
                .as_deref()
                .map(|h| sync_codex_gpt(acc, h, now_local))
                .unwrap_or(false),
            "gemini" | "antigravity" => agy_snap
                .as_ref()
                .and_then(|s| s.gemini_5h.as_ref())
                .map(|w| apply_pct_and_reset(acc, w.used_pct, w.reset_utc_secs, now_local))
                .unwrap_or(false),
            "claude" => agy_snap
                .as_ref()
                .and_then(|s| s.third_party_5h.as_ref())
                .map(|w| apply_pct_and_reset(acc, w.used_pct, w.reset_utc_secs, now_local))
                .unwrap_or(false),
            _ => false,
        };
        if changed {
            any_changed = true;
        }
    }
    any_changed
}
