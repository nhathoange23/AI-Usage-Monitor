//! Ultra-lightweight Rust + Windows GDI/GDI+ transparent text Taskbar & System Tray Monitor.
//! Permanently pinned next to the Windows system tray, DPI-scaled to match the Taskbar clock.

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod dashboard_win;
mod gdi;
mod json_mini;
mod local_sync;
mod models;
mod win32;

use std::cell::RefCell;
use std::env;
use std::path::PathBuf;

use gdi::{GdiPlusSession, LayeredSurface};
use models::{now_local_secs, AccountQuota, AppSettings, UsageStore};
use win32::*;

const CLR_TEXT: &str = "#F8FAFC";
const CLR_MUTED: &str = "#CBD5E1";

const TIMER_TICK_ID: usize = 1;
const TIMER_AUTOCLOSE_ID: usize = 2;

const CMD_OPEN_DASHBOARD: usize = 2001;
const CMD_TOGGLE_PILL: usize = 2002;
const CMD_EXIT: usize = 2099;

struct AppState {
    store: UsageStore,
    accounts: Vec<AccountQuota>,
    settings: AppSettings,
    last_mtime: u128,
    gdi: GdiPlusSession,
    hwnd: HWND,
    parent_tray: HWND,
    hicon: HICON,
    win_x: i32,
    win_y: i32,
    width: i32,
    height: i32,
    scale: f32,
    tick_count: u64,
    item_rects: Vec<(String, i32, i32)>, // (account_id, x1, x2)
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn signed_loword(v: isize) -> i32 {
    (v as i16) as i32
}

fn signed_hiword(v: isize) -> i32 {
    ((v >> 16) as i16) as i32
}

impl AppState {
    fn pinned_accounts(&self) -> Vec<AccountQuota> {
        let mut pinned: Vec<AccountQuota> = self
            .accounts
            .iter()
            .filter(|a| a.pinned_to_taskbar)
            .take(6)
            .cloned()
            .collect();
        if pinned.is_empty() && !self.accounts.is_empty() {
            pinned = self.accounts.iter().take(3).cloned().collect();
        }
        pinned
    }

    fn item_width_for(label: &str, scale: f32) -> i32 {
        // Fit longer names like "Claude" / "Gemini" comfortably alongside "100%"
        let base = if label.len() <= 3 { 72.0 } else { 96.0 };
        (base * scale).round() as i32
    }

    fn compute_position(&mut self) {
        let tray_hwnd = get_taskbar_hwnd();
        if !tray_hwnd.is_null() && !self.hwnd.is_null() && tray_hwnd != self.parent_tray {
            unsafe { SetParent(self.hwnd, tray_hwnd) };
            self.parent_tray = tray_hwnd;
        }
        let tb = get_taskbar_rect();
        let tb_h = (tb.bottom - tb.top).max(40);
        // Prefer exact Per-Monitor DPI of the taskbar, fallback to taskbar height ratio
        let dpi = get_dpi_for_window(tray_hwnd);
        let scale = if dpi >= 96 {
            (dpi as f32 / 96.0).clamp(1.0, 3.0)
        } else {
            (tb_h as f32 / 48.0).clamp(1.0, 2.5)
        };
        self.scale = scale;

        let bar_h = (38.0 * scale).round() as i32;
        let pad_x = (6.0 * scale).round() as i32;
        let gap = (14.0 * scale).round() as i32;

        let pinned = self.pinned_accounts();
        self.item_rects.clear();
        let mut x = pad_x;
        if pinned.is_empty() {
            x += (110.0 * scale).round() as i32;
        } else {
            for (idx, acc) in pinned.iter().enumerate() {
                if idx > 0 {
                    x += gap;
                }
                let iw = Self::item_width_for(acc.short_label(), scale);
                self.item_rects.push((acc.id.clone(), x, x + iw));
                x += iw;
            }
        }
        let w = (x + pad_x).max((100.0 * scale).round() as i32);
        let h = bar_h;
        self.width = w;
        self.height = h;

        // Always pinned directly to the left of the Windows system tray chevron
        let margin = (8.0 * scale).round() as i32;
        let mut wx = if let Some(notify) = get_tray_notify_rect() {
            if notify.left > tb.left + w + margin {
                notify.left - w - margin
            } else {
                tb.right - w - (220.0 * scale).round() as i32
            }
        } else {
            tb.right - w - (220.0 * scale).round() as i32
        };
        let mut wy = tb.top + ((tb_h - h) / 2).max(0);

        wx = wx.clamp(0, (tb.right - w - 4).max(0));
        wy = wy.clamp(0, (tb.bottom - h).max(0));
        // Store coordinates relative to Shell_TrayWnd (native taskbar child!)
        self.win_x = (wx - tb.left).max(0);
        self.win_y = (wy - tb.top).max(0);
    }

    fn render(&mut self) {
        if self.hwnd.is_null() || !self.settings.show_taskbar_pill {
            return;
        }
        let now = now_local_secs();
        let pinned = self.pinned_accounts();
        let item_rects = self.item_rects.clone();
        let w = self.width;
        let h = self.height;
        let wx = self.win_x;
        let wy = self.win_y;
        let scale = self.scale;
        let hwnd = self.hwnd;

        let font_top = 13.0 * scale; // ~19.5px at 150% DPI (matches Windows 11 Taskbar clock)
        let font_bot = 12.0 * scale; // ~18.0px at 150% DPI
        let row_h = (h as f32) / 2.0;

        let mut surface = LayeredSurface::new(w, h, &mut self.gdi);
        if pinned.is_empty() {
            surface.draw_text("AI Usage", 4.0, 0.0, (w - 8) as f32, h as f32, CLR_TEXT, font_top, true, STRING_ALIGNMENT_CENTER);
        } else {
            for (_idx, (aid, x1, x2)) in item_rects.iter().enumerate() {
                let Some(acc) = pinned.iter().find(|a| &a.id == aid) else { continue };
                let fx = *x1 as f32;
                let iw = (*x2 - *x1) as f32;
                let pct_w = 42.0 * scale;
                let name_w = (iw - pct_w + 4.0 * scale).max(28.0 * scale);

                // Line 1: Name (left) + Percentage (right, status-colored)
                surface.draw_text(
                    acc.short_label(),
                    fx,
                    0.0,
                    name_w,
                    row_h,
                    CLR_TEXT,
                    font_top,
                    false,
                    STRING_ALIGNMENT_NEAR,
                );

                let rem_pct = (100.0 - acc.percent_used()).clamp(0.0, 100.0);
                let pct_str = format!("{}%", rem_pct.round() as i32);
                surface.draw_text(
                    &pct_str,
                    fx + iw - pct_w,
                    0.0,
                    pct_w,
                    row_h,
                    acc.status_color(),
                    font_top,
                    true,
                    STRING_ALIGNMENT_FAR,
                );

                // Line 2: Countdown right-aligned cleanly underneath
                let cd = acc.formatted_countdown_compact(now);
                surface.draw_text(
                    &cd,
                    fx,
                    row_h,
                    iw,
                    row_h,
                    CLR_MUTED,
                    font_bot,
                    false,
                    STRING_ALIGNMENT_FAR,
                );
            }
        }
        surface.commit(hwnd, wx, wy);
    }

    fn build_tooltip(&self) -> String {
        if self.accounts.is_empty() {
            return "AI Usage Monitor (Rust GDI+)".into();
        }
        let parts: Vec<String> = self
            .accounts
            .iter()
            .take(4)
            .map(|a| {
                let rem = (100.0 - a.percent_used()).clamp(0.0, 100.0).round() as i32;
                format!("{} {}%", a.short_label(), rem)
            })
            .collect();
        format!("AI Remaining: {}", parts.join(" | ")).chars().take(126).collect()
    }

    fn make_nid(&self, flags: UINT) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as DWORD,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: flags,
            uCallbackMessage: WM_TRAYICON,
            hIcon: self.hicon,
            szTip: [0; 128],
            dwState: 0,
            dwStateMask: 0,
            szInfo: [0; 256],
            uTimeoutOrVersion: 0,
            szInfoTitle: [0; 64],
            dwInfoFlags: 0,
            guidItem: [0; 16],
            hBalloonIcon: std::ptr::null_mut(),
        };
        write_wide_buf(&self.build_tooltip(), &mut nid.szTip);
        nid
    }

    fn update_tray_tooltip(&self) {
        if !self.hwnd.is_null() {
            let nid = self.make_nid(NIF_TIP);
            unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
        }
    }

    fn save(&mut self) {
        self.store.save(&self.accounts, &self.settings);
        self.last_mtime = self.store.mtime_nanos();
    }

    fn reload_if_changed(&mut self) -> bool {
        let mtime = self.store.mtime_nanos();
        if mtime > self.last_mtime {
            self.last_mtime = mtime;
            let old_show = self.settings.show_taskbar_pill;
            let (accs, sets) = self.store.load();
            self.accounts = accs;
            self.settings = sets;

            if self.settings.show_taskbar_pill != old_show {
                unsafe {
                    ShowWindow(
                        self.hwnd,
                        if self.settings.show_taskbar_pill { SW_SHOWNOACTIVATE } else { SW_HIDE },
                    );
                }
            }
            self.compute_position();
            return true;
        }
        false
    }

    fn open_dashboard(&self) {
        dashboard_win::show_or_focus_dashboard(&self.accounts, self.hicon);
    }

    fn toggle_pill_visibility(&mut self) {
        self.settings.show_taskbar_pill = !self.settings.show_taskbar_pill;
        self.save();
        unsafe {
            ShowWindow(
                self.hwnd,
                if self.settings.show_taskbar_pill { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
        if self.settings.show_taskbar_pill {
            self.compute_position();
            self.render();
        }
    }

    fn show_context_menu(&self) {
        unsafe {
            let menu = CreatePopupMenu();
            let add_item = |id: usize, text: &str, checked: bool| {
                let w = to_wide(text);
                let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
                AppendMenuW(menu, flags, id, w.as_ptr());
            };
            add_item(CMD_OPEN_DASHBOARD, "Mở Dashboard quản lý", false);
            add_item(CMD_TOGGLE_PILL, "Hiện chữ trên Taskbar (Đã ghim cố định)", self.settings.show_taskbar_pill);
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            add_item(CMD_EXIT, "Thoát", false);

            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON, pt.x, pt.y, 0, self.hwnd, std::ptr::null());
            PostMessageW(self.hwnd, 0, 0, 0);
            DestroyMenu(menu);
        }
    }

    fn hit_test_account(&self, x: i32) -> Option<String> {
        for (aid, x1, x2) in &self.item_rects {
            if x >= *x1 && x <= *x2 {
                return Some(aid.clone());
            }
        }
        None
    }

    fn adjust_account(&mut self, account_id: &str, delta: f64) {
        let now = now_local_secs();
        if let Some(acc) = self.accounts.iter_mut().find(|a| a.id == account_id) {
            acc.adjust_usage(delta, now);
            self.save();
            self.update_tray_tooltip();
            self.render();
        }
    }

    fn on_tick(&mut self) {
        self.tick_count += 1;
        let reloaded = self.reload_if_changed();
        let now = now_local_secs();
        let mut changed = false;
        for acc in &mut self.accounts {
            if acc.check_auto_reset(now) {
                changed = true;
            }
        }
        // Sync real-time usage from local CLI/app logs every 5 seconds
        if self.tick_count % 5 == 1 {
            if local_sync::sync_from_local_logs(&mut self.accounts, now) {
                changed = true;
            }
        }
        if changed {
            self.save();
        }
        self.update_tray_tooltip();
        if self.settings.show_taskbar_pill {
            self.compute_position();
            self.render();
        }
        dashboard_win::refresh_dashboard_if_visible(&self.accounts);
        if reloaded || self.tick_count % 60 == 0 {
            trim_working_set();
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        return 1;
    }
    let handled = STATE.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return None;
        };
        let Some(st) = opt.as_mut() else {
            return None;
        };
        match msg {
            WM_TIMER => {
                if wparam == TIMER_TICK_ID {
                    st.on_tick();
                } else if wparam == TIMER_AUTOCLOSE_ID {
                    PostMessageW(hwnd, 0x0010 /* WM_CLOSE */, 0, 0);
                }
                Some(0)
            }
            WM_LBUTTONUP => {
                // Locked in place: clicking opens Dashboard directly (no dragging)
                st.open_dashboard();
                Some(0)
            }
            WM_MOUSEWHEEL => {
                let delta = signed_hiword(wparam as isize);
                let mut pt = POINT { x: signed_loword(lparam), y: signed_hiword(lparam) };
                ScreenToClient(hwnd, &mut pt);
                if let Some(aid) = st.hit_test_account(pt.x) {
                    st.adjust_account(&aid, if delta > 0 { 5.0 } else { -5.0 });
                }
                Some(0)
            }
            WM_RBUTTONUP => {
                st.show_context_menu();
                Some(0)
            }
            WM_TRAYICON => {
                let ev = (lparam & 0xFFFF) as UINT;
                if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                    st.open_dashboard();
                } else if ev == WM_RBUTTONUP {
                    st.show_context_menu();
                }
                Some(0)
            }
            WM_COMMAND => {
                match wparam & 0xFFFF {
                    CMD_OPEN_DASHBOARD => st.open_dashboard(),
                    CMD_TOGGLE_PILL => st.toggle_pill_visibility(),
                    CMD_EXIT => {
                        PostMessageW(hwnd, 0x0010 /* WM_CLOSE */, 0, 0);
                    }
                    _ => {}
                }
                Some(0)
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_TICK_ID);
                let nid = st.make_nid(0);
                Shell_NotifyIconW(NIM_DELETE, &nid);
                PostQuitMessage(0);
                Some(0)
            }
            _ => None,
        }
    });

    match handled {
        Some(res) => res,
        None => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn resolve_project_root() -> PathBuf {
    let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let dir = exe.parent().unwrap_or_else(|| std::path::Path::new(".")).to_path_buf();
    if dir.join("data").exists() {
        return dir;
    }
    let mut cur = dir.as_path();
    for _ in 0..4 {
        if let Some(p) = cur.parent() {
            if p.join("data").exists() {
                return p.to_path_buf();
            }
            cur = p;
        }
    }
    dir
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut custom_data: Option<PathBuf> = None;
    let mut auto_exit_ms: Option<u32> = None;
    let mut open_dashboard = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--data" if i + 1 < args.len() => {
                custom_data = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--auto-exit-ms" if i + 1 < args.len() => {
                auto_exit_ms = args[i + 1].parse().ok();
                i += 2;
            }
            "--open" => {
                open_dashboard = true;
                i += 1;
            }
            _ => i += 1,
        }
    }

    enable_per_monitor_dpi_v2();

    let project_root = resolve_project_root();
    let data_path = custom_data.unwrap_or_else(|| project_root.join("data").join("usage_data.json"));
    let store = UsageStore::new(data_path);
    let (mut accounts, settings) = store.load();
    local_sync::start_agy_background_poller();
    if local_sync::sync_from_local_logs(&mut accounts, now_local_secs()) {
        store.save(&accounts, &settings);
    }
    let last_mtime = store.mtime_nanos();
    let icon_path = store.path.parent().unwrap_or(&project_root).join("app_icon.ico");
    ensure_app_icon(&icon_path);

    let gdi = GdiPlusSession::new();
    let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let class_name = to_wide("AIUsageMonitorGdiPillClass");
    let win_title = to_wide("AIUsageMonitorGdiPill");

    let wc = WNDCLASSW {
        style: CS_DBLCLKS,
        lpfnWndProc: Some(wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: std::ptr::null_mut(),
        hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_HAND as *const u16) },
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class_name.as_ptr(),
    };
    unsafe { RegisterClassW(&wc) };

    let tray_hwnd = get_taskbar_hwnd();
    let mut state = AppState {
        store,
        accounts,
        settings,
        last_mtime,
        gdi,
        hwnd: std::ptr::null_mut(),
        parent_tray: tray_hwnd,
        hicon: std::ptr::null_mut(),
        win_x: 0,
        win_y: 0,
        width: 300,
        height: 44,
        scale: 1.0,
        tick_count: 0,
        item_rects: Vec::new(),
    };
    state.compute_position();

    let ex_style = WS_EX_TOOLWINDOW | WS_EX_LAYERED;
    let style = WS_POPUP | WS_CLIPSIBLINGS | if state.settings.show_taskbar_pill { WS_VISIBLE } else { 0 };
    let should_open_dash = open_dashboard && !state.settings.start_minimized;

    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            win_title.as_ptr(),
            style,
            state.win_x, state.win_y, state.width, state.height,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null_mut(),
        )
    };
    if !tray_hwnd.is_null() && !hwnd.is_null() {
        unsafe { SetParent(hwnd, tray_hwnd) };
    }
    state.hwnd = hwnd;

    let icon_w = to_wide(&icon_path.to_string_lossy());
    let mut hicon = unsafe { LoadImageW(std::ptr::null_mut(), icon_w.as_ptr(), IMAGE_ICON, 0, 0, LR_LOADFROMFILE | LR_DEFAULTSIZE) };
    if hicon.is_null() {
        hicon = unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION as *const u16) };
    }
    state.hicon = hicon;

    let nid = state.make_nid(NIF_MESSAGE | NIF_ICON | NIF_TIP);
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &nid);
        SetTimer(hwnd, TIMER_TICK_ID, 1000, std::ptr::null_mut());
        if let Some(ms) = auto_exit_ms {
            SetTimer(hwnd, TIMER_AUTOCLOSE_ID, ms, std::ptr::null_mut());
        }
    }
    state.render();
    if should_open_dash {
        state.open_dashboard();
    }

    STATE.with(|cell| {
        *cell.borrow_mut() = Some(state);
    });

    trim_working_set();

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    STATE.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gdi::hex_to_argb;
    use crate::models::{days_from_civil, format_iso_secs, parse_iso_secs};

    #[test]
    fn test_color_conversions() {
        assert_eq!(hex_to_argb("#38BDF8", 255), 0xFF38BDF8);
        assert_eq!(hex_to_argb("#10B981", 128), 0x8010B981);
    }

    #[test]
    fn test_iso_datetime_roundtrip() {
        let s = "2026-12-15T18:30:45";
        let secs = parse_iso_secs(s).unwrap();
        assert_eq!(format_iso_secs(secs), s);
        assert_eq!(days_from_civil(1970, 1, 1), 0);
    }

    #[test]
    fn test_auto_reset_and_countdown() {
        let base = parse_iso_secs("2026-12-15T10:00:00").unwrap();
        let mut accs = models::create_default_accounts(base);
        assert_eq!(accs[0].short_label(), "Claude");
        assert_eq!(accs[1].short_label(), "GPT");
        assert_eq!(accs[2].short_label(), "Gemini");
        let cl = &mut accs[0];
        assert_eq!(cl.formatted_countdown_compact(base), "2h15m");
        assert!(!cl.check_auto_reset(base + 2 * 3600));
        assert!(cl.check_auto_reset(base + 3 * 3600));
        assert_eq!(cl.used, 0.0);
        assert_eq!(cl.history.len(), 1);
    }

    #[test]
    fn test_store_json_roundtrip() {
        let tmp = env::temp_dir().join("ai_usage_rust_test.json");
        let _ = std::fs::remove_file(&tmp);
        let store = UsageStore::new(tmp.clone());
        let (mut accs, mut sets) = store.load();
        assert_eq!(accs.len(), 3);
        accs[0].used = 88.0;
        sets.pill_anchor = "taskbar_right".into();
        store.save(&accs, &sets);

        let (accs2, sets2) = store.load();
        assert_eq!(accs2[0].used, 88.0);
        assert_eq!(sets2.pill_anchor, "taskbar_right");
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_gdiplus_layered_text_render() {
        let mut gdi = GdiPlusSession::new();
        assert!(gdi.is_started());
        let mut surface = LayeredSurface::new(150, 52, &mut gdi);
        surface.draw_text("Claude", 0.0, 0.0, 90.0, 26.0, CLR_TEXT, 19.0, false, STRING_ALIGNMENT_NEAR);
        surface.draw_text("68%", 90.0, 0.0, 60.0, 26.0, "#10B981", 19.0, true, STRING_ALIGNMENT_FAR);
        surface.draw_text("2h04m", 0.0, 26.0, 150.0, 26.0, CLR_MUTED, 18.0, false, STRING_ALIGNMENT_FAR);
    }

    #[test]
    fn test_parse_codex_rate_limits() {
        let sample = r#"{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":47.5,"window_minutes":300,"resets_at":1765800000}}}}"#;
        let parsed = local_sync::parse_codex_rate_limits(sample).unwrap();
        assert_eq!(parsed.0, 47.5);
        assert_eq!(parsed.1, Some(1765800000));
    }

    #[test]
    fn test_parse_agy_usage_json() {
        let sample = r#"{"status":"SUCCESS","command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"id":"gemini-5h","window":"5h","remaining_fraction":0.77,"reset_time":"2026-12-15T15:48:00Z"}]},{"name":"Claude and GPT models","buckets":[{"id":"3p-5h","window":"5h","remaining_fraction":1.0,"reset_time":"2026-12-15T17:00:00Z"}]}]}}}"#;
        let snap = local_sync::parse_agy_usage_json(sample).unwrap();
        let g = snap.gemini_5h.unwrap();
        assert_eq!(g.used_pct, 23.0);
        assert!(g.reset_utc_secs.is_some());
        let c = snap.third_party_5h.unwrap();
        assert_eq!(c.used_pct, 0.0);
    }
}
