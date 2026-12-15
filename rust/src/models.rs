//! Account quota models, local ISO datetime math, auto-reset, and atomic JSON storage.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use crate::json_mini::{parse_json, JsonValue};
use crate::win32::{GetLocalTime, SYSTEMTIME};

/// Exact civil-date-to-days algorithm (Howard Hinnant), days since 1970-01-01.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

/// Current local time as seconds since 1970-01-01T00:00:00 (local naive, matching Python's datetime.now()).
pub fn now_local_secs() -> i64 {
    let mut st = SYSTEMTIME {
        wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0,
        wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    let days = days_from_civil(st.wYear as i64, st.wMonth as u32, st.wDay as u32);
    days * 86400 + (st.wHour as i64) * 3600 + (st.wMinute as i64) * 60 + (st.wSecond as i64)
}

pub fn parse_iso_secs(s: &str) -> Option<i64> {
    let trimmed = s.trim();
    if trimmed.len() < 19 {
        return None;
    }
    let y: i64 = trimmed.get(0..4)?.parse().ok()?;
    let mo: u32 = trimmed.get(5..7)?.parse().ok()?;
    let d: u32 = trimmed.get(8..10)?.parse().ok()?;
    let h: i64 = trimmed.get(11..13)?.parse().ok()?;
    let mi: i64 = trimmed.get(14..16)?.parse().ok()?;
    let se: i64 = trimmed.get(17..19)?.parse().ok()?;
    Some(days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + se)
}

pub fn format_iso_secs(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let h = rem / 3600;
    let mi = (rem % 3600) / 60;
    let se = rem % 60;
    let (y, mo, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", y, mo, d, h, mi, se)
}

#[derive(Debug, Clone)]
pub struct AccountQuota {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub account_label: String,
    pub plan: String,
    pub mode: String,
    pub used: f64,
    pub limit: f64,
    pub unit: String,
    pub cycle_type: String,
    pub custom_cycle_hours: f64,
    pub next_reset_at: Option<String>,
    pub auto_reset: bool,
    pub pinned_to_taskbar: bool,
    pub warn_threshold: f64,
    pub notes: String,
    pub history: Vec<JsonValue>,
    pub last_updated_at: Option<String>,
}

impl AccountQuota {
    pub fn short_label(&self) -> &str {
        match self.provider.as_str() {
            "claude" => "Claude",
            "chatgpt" => "GPT",
            "gemini" | "antigravity" => "Gemini",
            "cursor" => "Cursor",
            _ => if self.name.is_empty() { "AI" } else { self.name.as_str() },
        }
    }

    #[allow(dead_code)]
    pub fn accent_color(&self) -> &'static str {
        match self.provider.as_str() {
            "antigravity" => "#38BDF8",
            "chatgpt" => "#10B981",
            "claude" => "#F59E0B",
            "gemini" => "#818CF8",
            "cursor" => "#A78BFA",
            _ => "#94A3B8",
        }
    }

    pub fn cycle_seconds(&self) -> i64 {
        match self.cycle_type.as_str() {
            "3h" => 3 * 3600,
            "5h" => 5 * 3600,
            "daily" => 24 * 3600,
            "weekly" => 7 * 24 * 3600,
            "monthly" => 30 * 24 * 3600,
            "custom" => (self.custom_cycle_hours.max(0.25) * 3600.0) as i64,
            _ => 5 * 3600,
        }
    }

    pub fn effective_limit(&self) -> f64 {
        if self.mode == "percent" {
            100.0
        } else {
            self.limit.max(1.0)
        }
    }

    pub fn percent_used(&self) -> f64 {
        ((self.used / self.effective_limit()) * 100.0).clamp(0.0, 100.0)
    }

    pub fn status_color(&self) -> &'static str {
        let pct = self.percent_used();
        if pct >= 95.0 {
            "#FB7185" // Soft coral rose (critical)
        } else if pct >= self.warn_threshold {
            "#FBBF24" // Warm amber gold (warning)
        } else {
            // Refined pastel-luminous brand tones for dark Windows 11 taskbar
            match self.provider.as_str() {
                "claude" => "#FDBA74",              // Soft Claude peach-amber
                "chatgpt" => "#34D399",             // Soft Mint emerald
                "gemini" | "antigravity" => "#60A5FA", // Luminous Gemini sky blue
                "cursor" => "#C084FC",              // Soft violet
                _ => "#38BDF8",                     // Fluent sky
            }
        }
    }

    pub fn formatted_countdown_compact(&self, now_secs: i64) -> String {
        let Some(ref iso) = self.next_reset_at else {
            return "--".into();
        };
        let Some(reset_secs) = parse_iso_secs(iso) else {
            return "--".into();
        };
        let rem = (reset_secs - now_secs).max(0);
        if rem <= 0 {
            return "0m".into();
        }
        let days = rem / 86400;
        let rem = rem % 86400;
        let hours = rem / 3600;
        let rem = rem % 3600;
        let mins = rem / 60;
        let secs = rem % 60;
        if days > 0 {
            format!("{}d{}h", days, hours)
        } else if hours > 0 {
            format!("{}h{:02}m", hours, mins)
        } else {
            format!("{}m{:02}s", mins, secs)
        }
    }

    pub fn adjust_usage(&mut self, delta: f64, now_secs: i64) {
        if self.used == 0.0 && self.next_reset_at.is_none() {
            self.next_reset_at = Some(format_iso_secs(now_secs + self.cycle_seconds()));
        }
        let lim = self.effective_limit();
        self.used = ((self.used + delta) * 100.0).round() / 100.0;
        self.used = self.used.clamp(0.0, lim);
        self.last_updated_at = Some(format_iso_secs(now_secs));
    }

    pub fn check_auto_reset(&mut self, now_secs: i64) -> bool {
        if !self.auto_reset {
            return false;
        }
        let Some(ref iso) = self.next_reset_at else {
            return false;
        };
        let Some(reset_secs) = parse_iso_secs(iso) else {
            return false;
        };
        if now_secs < reset_secs {
            return false;
        }
        if self.used > 0.0 {
            let mut h = BTreeMap::new();
            h.insert("timestamp".into(), JsonValue::String(format_iso_secs(reset_secs)));
            h.insert("used".into(), JsonValue::Number(self.used));
            h.insert("limit".into(), JsonValue::Number(self.effective_limit()));
            h.insert("percent".into(), JsonValue::Number((self.percent_used() * 10.0).round() / 10.0));
            h.insert("note".into(), JsonValue::String("Tự động reset chu kỳ".into()));
            self.history.push(JsonValue::Object(h));
            if self.history.len() > 50 {
                let drain = self.history.len() - 50;
                self.history.drain(0..drain);
            }
        }
        self.used = 0.0;
        let step = self.cycle_seconds().max(60);
        let mut next = reset_secs + step;
        while next <= now_secs {
            next += step;
        }
        self.next_reset_at = Some(format_iso_secs(next));
        self.last_updated_at = Some(format_iso_secs(now_secs));
        true
    }

    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("id".into(), JsonValue::String(self.id.clone()));
        m.insert("provider".into(), JsonValue::String(self.provider.clone()));
        m.insert("name".into(), JsonValue::String(self.name.clone()));
        m.insert("account_label".into(), JsonValue::String(self.account_label.clone()));
        m.insert("plan".into(), JsonValue::String(self.plan.clone()));
        m.insert("mode".into(), JsonValue::String(self.mode.clone()));
        m.insert("used".into(), JsonValue::Number(self.used));
        m.insert("limit".into(), JsonValue::Number(self.limit));
        m.insert("unit".into(), JsonValue::String(self.unit.clone()));
        m.insert("cycle_type".into(), JsonValue::String(self.cycle_type.clone()));
        m.insert("custom_cycle_hours".into(), JsonValue::Number(self.custom_cycle_hours));
        m.insert(
            "next_reset_at".into(),
            self.next_reset_at.clone().map(JsonValue::String).unwrap_or(JsonValue::Null),
        );
        m.insert("auto_reset".into(), JsonValue::Bool(self.auto_reset));
        m.insert("pinned_to_taskbar".into(), JsonValue::Bool(self.pinned_to_taskbar));
        m.insert("warn_threshold".into(), JsonValue::Number(self.warn_threshold));
        m.insert("notes".into(), JsonValue::String(self.notes.clone()));
        m.insert("history".into(), JsonValue::Array(self.history.clone()));
        m.insert(
            "last_updated_at".into(),
            self.last_updated_at.clone().map(JsonValue::String).unwrap_or(JsonValue::Null),
        );
        JsonValue::Object(m)
    }

    pub fn from_json(v: &JsonValue, idx: usize) -> Self {
        let get_str = |k: &str, def: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or(def).to_string();
        let get_f64 = |k: &str, def: f64| v.get(k).and_then(|x| x.as_f64()).unwrap_or(def);
        let get_bool = |k: &str, def: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(def);
        Self {
            id: get_str("id", &format!("acc{}", idx)),
            provider: get_str("provider", "other"),
            name: get_str("name", "AI Account"),
            account_label: get_str("account_label", ""),
            plan: get_str("plan", ""),
            mode: get_str("mode", "percent"),
            used: get_f64("used", 0.0),
            limit: get_f64("limit", 100.0),
            unit: get_str("unit", "%"),
            cycle_type: get_str("cycle_type", "5h"),
            custom_cycle_hours: get_f64("custom_cycle_hours", 5.0),
            next_reset_at: v.get("next_reset_at").and_then(|x| x.as_str()).map(|s| s.to_string()),
            auto_reset: get_bool("auto_reset", true),
            pinned_to_taskbar: get_bool("pinned_to_taskbar", true),
            warn_threshold: get_f64("warn_threshold", 80.0),
            notes: get_str("notes", ""),
            history: v.get("history").and_then(|x| x.as_array()).cloned().unwrap_or_default(),
            last_updated_at: v.get("last_updated_at").and_then(|x| x.as_str()).map(|s| s.to_string()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub show_taskbar_pill: bool,
    pub pill_anchor: String,
    pub pill_x: Option<i32>,
    pub pill_y: Option<i32>,
    pub pill_opacity: f64,
    pub start_minimized: bool,
    pub always_on_top_pill: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_taskbar_pill: true,
            pill_anchor: "taskbar_right".into(),
            pill_x: None,
            pill_y: None,
            pill_opacity: 0.96,
            start_minimized: false,
            always_on_top_pill: true,
        }
    }
}

impl AppSettings {
    pub fn to_json(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert("show_taskbar_pill".into(), JsonValue::Bool(self.show_taskbar_pill));
        m.insert("pill_anchor".into(), JsonValue::String(self.pill_anchor.clone()));
        m.insert("pill_x".into(), self.pill_x.map(|v| JsonValue::Number(v as f64)).unwrap_or(JsonValue::Null));
        m.insert("pill_y".into(), self.pill_y.map(|v| JsonValue::Number(v as f64)).unwrap_or(JsonValue::Null));
        m.insert("pill_opacity".into(), JsonValue::Number(self.pill_opacity));
        m.insert("start_minimized".into(), JsonValue::Bool(self.start_minimized));
        m.insert("always_on_top_pill".into(), JsonValue::Bool(self.always_on_top_pill));
        JsonValue::Object(m)
    }

    pub fn from_json(v: &JsonValue) -> Self {
        let def = Self::default();
        Self {
            show_taskbar_pill: v.get("show_taskbar_pill").and_then(|x| x.as_bool()).unwrap_or(def.show_taskbar_pill),
            pill_anchor: v.get("pill_anchor").and_then(|x| x.as_str()).unwrap_or(&def.pill_anchor).to_string(),
            pill_x: v.get("pill_x").and_then(|x| x.as_f64()).map(|n| n as i32),
            pill_y: v.get("pill_y").and_then(|x| x.as_f64()).map(|n| n as i32),
            pill_opacity: v.get("pill_opacity").and_then(|x| x.as_f64()).unwrap_or(def.pill_opacity),
            start_minimized: v.get("start_minimized").and_then(|x| x.as_bool()).unwrap_or(def.start_minimized),
            always_on_top_pill: v.get("always_on_top_pill").and_then(|x| x.as_bool()).unwrap_or(def.always_on_top_pill),
        }
    }
}

pub fn create_default_accounts(now_secs: i64) -> Vec<AccountQuota> {
    let ts = format_iso_secs(now_secs);
    vec![
        AccountQuota {
            id: "claude01".into(),
            provider: "claude".into(),
            name: "Claude".into(),
            account_label: "Claude Pro".into(),
            plan: "Pro".into(),
            mode: "percent".into(),
            used: 68.0,
            limit: 100.0,
            unit: "%".into(),
            cycle_type: "5h".into(),
            custom_cycle_hours: 5.0,
            next_reset_at: Some(format_iso_secs(now_secs + 2 * 3600 + 15 * 60)),
            auto_reset: true,
            pinned_to_taskbar: true,
            warn_threshold: 80.0,
            notes: "Chu kỳ session 5 giờ của Claude Pro".into(),
            history: vec![],
            last_updated_at: Some(ts.clone()),
        },
        AccountQuota {
            id: "chatgpt01".into(),
            provider: "chatgpt".into(),
            name: "GPT".into(),
            account_label: "Plus Account".into(),
            plan: "Plus".into(),
            mode: "count".into(),
            used: 42.0,
            limit: 80.0,
            unit: "msg".into(),
            cycle_type: "3h".into(),
            custom_cycle_hours: 3.0,
            next_reset_at: Some(format_iso_secs(now_secs + 1 * 3600 + 50 * 60)),
            auto_reset: true,
            pinned_to_taskbar: true,
            warn_threshold: 80.0,
            notes: "Giới hạn 80 tin nhắn / 3 giờ".into(),
            history: vec![],
            last_updated_at: Some(ts.clone()),
        },
        AccountQuota {
            id: "gemini01".into(),
            provider: "gemini".into(),
            name: "Gemini".into(),
            account_label: "Tài khoản chính".into(),
            plan: "Pro".into(),
            mode: "percent".into(),
            used: 35.0,
            limit: 100.0,
            unit: "%".into(),
            cycle_type: "5h".into(),
            custom_cycle_hours: 5.0,
            next_reset_at: Some(format_iso_secs(now_secs + 3 * 3600 + 45 * 60)),
            auto_reset: true,
            pinned_to_taskbar: true,
            warn_threshold: 80.0,
            notes: "Hạn mức quota làm việc 5 giờ".into(),
            history: vec![],
            last_updated_at: Some(ts),
        },
    ]
}

pub struct UsageStore {
    pub path: PathBuf,
}

impl UsageStore {
    pub fn new(path: PathBuf) -> Self {
        if let Some(p) = path.parent() {
            let _ = fs::create_dir_all(p);
        }
        Self { path }
    }

    pub fn load(&self) -> (Vec<AccountQuota>, AppSettings) {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            let accounts = create_default_accounts(now_local_secs());
            let settings = AppSettings::default();
            self.save(&accounts, &settings);
            return (accounts, settings);
        };
        let Ok(root) = parse_json(&raw) else {
            return (create_default_accounts(now_local_secs()), AppSettings::default());
        };
        let mut accounts = Vec::new();
        if let Some(arr) = root.get("accounts").and_then(|v| v.as_array()) {
            for (i, item) in arr.iter().enumerate() {
                accounts.push(AccountQuota::from_json(item, i));
            }
        }
        if accounts.is_empty() {
            accounts = create_default_accounts(now_local_secs());
        }
        let settings = root
            .get("settings")
            .map(AppSettings::from_json)
            .unwrap_or_default();
        (accounts, settings)
    }

    pub fn save(&self, accounts: &[AccountQuota], settings: &AppSettings) {
        let mut root = BTreeMap::new();
        root.insert("version".into(), JsonValue::Number(1.0));
        root.insert("settings".into(), settings.to_json());
        root.insert(
            "accounts".into(),
            JsonValue::Array(accounts.iter().map(|a| a.to_json()).collect()),
        );
        let text = JsonValue::Object(root).to_pretty_string();
        let tmp = self.path.with_extension("tmp");
        if fs::write(&tmp, text).is_ok() {
            let _ = fs::rename(&tmp, &self.path);
        }
    }

    pub fn mtime_nanos(&self) -> u128 {
        fs::metadata(&self.path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }
}
