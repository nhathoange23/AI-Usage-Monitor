//! Native Win32 GDI/GDI+ Dashboard Window modeled after claude-keeper:
//! Per-Monitor DPI V2 aware, ClearType Vietnamese typography, and anti-aliased Donut Gauges.

use std::cell::RefCell;

use crate::gdi::{GdiPlusSession, WindowCanvas};
use crate::local_sync::{get_live_dashboard_data, trigger_agy_refresh, QuotaWindow};
use crate::models::{now_local_secs, AccountQuota};
use crate::win32::*;

const WS_OVERLAPPED: DWORD = 0x0000_0000;
const WS_CAPTION: DWORD = 0x00C0_0000;
const WS_SYSMENU: DWORD = 0x0008_0000;
const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
const WM_CLOSE: UINT = 0x0010;

const LOGICAL_CLIENT_W: f32 = 468.0;
const LOGICAL_CLIENT_H: f32 = 576.0;

struct Palette {
    bg: &'static str,
    card: &'static str,
    border: &'static str,
    btn: &'static str,
    btn_hover: &'static str,
    text: &'static str,
    muted: &'static str,
    track: &'static str,
}

const DARK: Palette = Palette {
    bg: "#000000",
    card: "#0D0D0D",
    border: "#222222",
    btn: "#161616",
    btn_hover: "#262626",
    text: "#F8FAFC",
    muted: "#94A3B8",
    track: "#1F1F1F",
};

const LIGHT: Palette = Palette {
    bg: "#F1F5F9",
    card: "#FFFFFF",
    border: "#CBD5E1",
    btn: "#E2E8F0",
    btn_hover: "#CBD5E1",
    text: "#0F172A",
    muted: "#475569",
    track: "#E2E8F0",
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnHit {
    None,
    Refresh,
    Theme,
}

struct DashState {
    hwnd: HWND,
    gdi: GdiPlusSession,
    dark_mode: bool,
    refresh_rect: (i32, i32, i32, i32),
    theme_rect: (i32, i32, i32, i32),
    hover: BtnHit,
    accounts_snapshot: Vec<AccountQuota>,
}

thread_local! {
    static DASH: RefCell<Option<DashState>> = const { RefCell::new(None) };
}

fn gauge_color(rem_pct: f64, default_hex: &'static str) -> &'static str {
    if rem_pct <= 5.0 {
        "#FB7185"
    } else if rem_pct <= 20.0 {
        "#FBBF24"
    } else {
        default_hex
    }
}

fn in_rect(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool {
    x >= r.0 && x <= r.2 && y >= r.1 && y <= r.3
}

fn outer_size_for_dpi(style: DWORD, dpi: u32) -> (i32, i32) {
    let s = (dpi as f32 / 96.0).clamp(1.0, 3.0);
    let cw = (LOGICAL_CLIENT_W * s).round() as i32;
    let ch = (LOGICAL_CLIENT_H * s).round() as i32;
    let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
    adjust_window_rect_for_dpi(&mut rc, style, 0, dpi);
    (rc.right - rc.left, rc.bottom - rc.top)
}

fn paint_dashboard(st: &mut DashState, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    if hdc.is_null() {
        return;
    }

    // Always query live client dimensions & monitor DPI so multi-monitor moves never ghost or clip
    let mut crc = RECT::default();
    unsafe { GetClientRect(hwnd, &mut crc) };
    let w = (crc.right - crc.left).max(1);
    let h = (crc.bottom - crc.top).max(1);
    let dpi = get_dpi_for_window(hwnd);
    let s = (dpi as f32 / 96.0).clamp(1.0, 3.0);

    let pal = if st.dark_mode { &DARK } else { &LIGHT };
    let now = now_local_secs();
    let live = get_live_dashboard_data();

    let find_acc = |prov: &str| -> Option<&AccountQuota> {
        st.accounts_snapshot.iter().find(|a| a.provider == prov)
    };

    let gem_5h = live.agy.as_ref().and_then(|a| a.gemini_5h.clone()).or_else(|| {
        find_acc("gemini").map(|a| QuotaWindow {
            used_pct: a.percent_used(),
            reset_utc_secs: None,
        })
    });
    let gem_wk = live.agy.as_ref().and_then(|a| a.gemini_weekly.clone());

    let cl_5h = live.agy.as_ref().and_then(|a| a.third_party_5h.clone()).or_else(|| {
        find_acc("claude").map(|a| QuotaWindow {
            used_pct: a.percent_used(),
            reset_utc_secs: None,
        })
    });
    let cl_wk = live.agy.as_ref().and_then(|a| a.third_party_weekly.clone());

    let gpt_5h = live.codex.as_ref().and_then(|c| c.primary.clone()).or_else(|| {
        find_acc("chatgpt").map(|a| QuotaWindow {
            used_pct: a.percent_used(),
            reset_utc_secs: None,
        })
    });
    let gpt_wk = live.codex.as_ref().and_then(|c| c.secondary.clone());

    let pad = (16.0 * s).round();
    let gap = (12.0 * s).round();
    let header_h = (52.0 * s).round();

    // Button rects
    let btn_h = (30.0 * s).round() as i32;
    let theme_w = (88.0 * s).round() as i32;
    let refresh_w = (88.0 * s).round() as i32;
    let btn_y = (16.0 * s).round() as i32;
    let theme_x = w - (pad as i32) - theme_w;
    let refresh_x = theme_x - (8.0 * s).round() as i32 - refresh_w;
    st.theme_rect = (theme_x, btn_y, theme_x + theme_w, btn_y + btn_h);
    st.refresh_rect = (refresh_x, btn_y, refresh_x + refresh_w, btn_y + btn_h);

    {
        let mut c = WindowCanvas::begin(hdc, w, h, &mut st.gdi);
        c.clear(pal.bg);

        // Header Title & Subtitle (generous vertical height so Vietnamese diacritics never clip)
        let title_max_w = ((refresh_x as f32) - pad - 8.0 * s).max(120.0 * s);
        c.draw_text("AI Usage Monitor", pad, (10.0 * s).round(), title_max_w, (26.0 * s).round(), pal.text, 17.0 * s, true, STRING_ALIGNMENT_NEAR);
        c.draw_text("Antigravity · Codex · Real-time GDI+", pad, (36.0 * s).round(), title_max_w, (20.0 * s).round(), pal.muted, 11.0 * s, false, STRING_ALIGNMENT_NEAR);

        // Refresh button
        let r_bg = if st.hover == BtnHit::Refresh { pal.btn_hover } else { pal.btn };
        c.fill_rounded_rect(refresh_x as f32, btn_y as f32, refresh_w as f32, btn_h as f32, 6.0 * s, r_bg);
        c.draw_rounded_rect(refresh_x as f32, btn_y as f32, refresh_w as f32, btn_h as f32, 6.0 * s, pal.border, 1.0);
        c.draw_text("Làm mới", refresh_x as f32, btn_y as f32, refresh_w as f32, btn_h as f32, pal.text, 12.0 * s, true, STRING_ALIGNMENT_CENTER);

        // Theme button
        let t_bg = if st.hover == BtnHit::Theme { pal.btn_hover } else { pal.btn };
        c.fill_rounded_rect(theme_x as f32, btn_y as f32, theme_w as f32, btn_h as f32, 6.0 * s, t_bg);
        c.draw_rounded_rect(theme_x as f32, btn_y as f32, theme_w as f32, btn_h as f32, 6.0 * s, pal.border, 1.0);
        let t_lbl = if st.dark_mode { "Nền Sáng" } else { "Nền Tối" };
        c.draw_text(t_lbl, theme_x as f32, btn_y as f32, theme_w as f32, btn_h as f32, pal.text, 12.0 * s, true, STRING_ALIGNMENT_CENTER);

        // 3 Cards (Gemini, Claude & GPT, Codex GPT)
        let cards: [(&str, &str, Option<QuotaWindow>, Option<QuotaWindow>); 3] = [
            ("Gemini Models (Antigravity)", "#60A5FA", gem_5h, gem_wk),
            ("Claude & GPT (Antigravity)", "#FDBA74", cl_5h, cl_wk),
            ("GPT (Codex CLI)", "#34D399", gpt_5h, gpt_wk),
        ];

        let card_w = (w as f32 - pad * 2.0).max(160.0);
        let card_h = (158.0 * s).round();
        let mut cy = pad + header_h;

        for (title, accent, w5, ww) in cards {
            c.fill_rounded_rect(pad, cy, card_w, card_h, 10.0 * s, pal.card);
            c.draw_rounded_rect(pad, cy, card_w, card_h, 10.0 * s, pal.border, 1.0);

            // Card Header
            c.draw_text(title, pad + (14.0 * s).round(), cy + (8.0 * s).round(), card_w - (28.0 * s).round(), (24.0 * s).round(), pal.text, 13.0 * s, true, STRING_ALIGNMENT_NEAR);
            c.draw_line(pad + (14.0 * s).round(), cy + (36.0 * s).round(), pad + card_w - (14.0 * s).round(), cy + (36.0 * s).round(), pal.border, 1.0);

            // Vertical divider between 5h & Weekly gauges
            let mid_x = (pad + card_w / 2.0).round();
            c.draw_line(mid_x, cy + (44.0 * s).round(), mid_x, cy + card_h - (12.0 * s).round(), pal.border, 1.0);

            let gauge_sz = (74.0 * s).round();
            let thick = (7.5 * s).max(4.0);

            let draw_col = |c: &mut WindowCanvas, col_x: f32, col_w: f32, label: &str, win: &Option<QuotaWindow>| {
                let gx = (col_x + (col_w - gauge_sz) / 2.0).round();
                let gy = (cy + 44.0 * s).round();
                let meta_y = (gy + gauge_sz + 4.0 * s).round();
                let meta_h = (24.0 * s).round();
                if let Some(q) = win {
                    let rem = q.remaining_pct();
                    let clr = gauge_color(rem, accent);
                    c.draw_donut_gauge(gx, gy, gauge_sz, thick, rem as f32, pal.track, clr);
                    let pct_txt = format!("{}%", rem.round() as i32);
                    c.draw_text(&pct_txt, gx, gy, gauge_sz, gauge_sz, clr, 16.0 * s, true, STRING_ALIGNMENT_CENTER);
                    let meta = format!("{} · {}", label, q.formatted_countdown(now));
                    c.draw_text(&meta, col_x + 4.0 * s, meta_y, col_w - 8.0 * s, meta_h, pal.muted, 11.5 * s, false, STRING_ALIGNMENT_CENTER);
                } else {
                    c.draw_donut_gauge(gx, gy, gauge_sz, thick, 0.0, pal.track, pal.track);
                    c.draw_text("--", gx, gy, gauge_sz, gauge_sz, pal.muted, 15.0 * s, true, STRING_ALIGNMENT_CENTER);
                    c.draw_text(label, col_x + 4.0 * s, meta_y, col_w - 8.0 * s, meta_h, pal.muted, 11.5 * s, false, STRING_ALIGNMENT_CENTER);
                }
            };

            draw_col(&mut c, pad, card_w / 2.0, "Phiên 5 giờ", &w5);
            draw_col(&mut c, mid_x, card_w / 2.0, "Giới hạn tuần", &ww);

            cy += card_h + gap;
        }
    }

    unsafe { EndPaint(hwnd, &ps) };
}

unsafe extern "system" fn dash_wndproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        return 1;
    }
    if msg == WM_DPICHANGED {
        // Resize cleanly to Windows-suggested monitor rect when dragging across monitors with different DPIs
        if lparam != 0 {
            let suggested = &*(lparam as *const RECT);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
        return 0;
    }
    if msg == WM_SIZE {
        InvalidateRect(hwnd, std::ptr::null(), 0);
        return 0;
    }

    let handled = DASH.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else { return None };
        let Some(st) = opt.as_mut() else { return None };
        match msg {
            WM_PAINT => {
                paint_dashboard(st, hwnd);
                Some(0)
            }
            WM_MOUSEMOVE => {
                let mx = (lparam as i16) as i32;
                let my = ((lparam >> 16) as i16) as i32;
                let hit = if in_rect(mx, my, st.refresh_rect) {
                    BtnHit::Refresh
                } else if in_rect(mx, my, st.theme_rect) {
                    BtnHit::Theme
                } else {
                    BtnHit::None
                };
                if hit != st.hover {
                    st.hover = hit;
                    let cur = if hit == BtnHit::None { IDC_ARROW } else { IDC_HAND };
                    SetCursor(LoadCursorW(std::ptr::null_mut(), cur as *const u16));
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                Some(0)
            }
            WM_LBUTTONUP => {
                let mx = (lparam as i16) as i32;
                let my = ((lparam >> 16) as i16) as i32;
                if in_rect(mx, my, st.refresh_rect) {
                    trigger_agy_refresh();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                } else if in_rect(mx, my, st.theme_rect) {
                    st.dark_mode = !st.dark_mode;
                    apply_dark_titlebar(hwnd, st.dark_mode);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                Some(0)
            }
            WM_CLOSE => {
                ShowWindow(hwnd, SW_HIDE);
                trim_working_set();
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

pub fn show_or_focus_dashboard(accounts: &[AccountQuota], hicon: HICON) {
    let existing = DASH.with(|cell| {
        if let Ok(mut opt) = cell.try_borrow_mut() {
            if let Some(st) = opt.as_mut() {
                st.accounts_snapshot = accounts.to_vec();
                return Some(st.hwnd);
            }
        }
        None
    });

    if let Some(hwnd) = existing {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
        return;
    }

    let tray_hwnd = get_taskbar_hwnd();
    let initial_dpi = get_dpi_for_window(tray_hwnd);
    let scale = (initial_dpi as f32 / 96.0).clamp(1.0, 3.0);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE;
    let (w, h) = outer_size_for_dpi(style, initial_dpi);

    let wa = get_work_area();
    let x = (wa.right - w - (16.0 * scale) as i32).max(16);
    let y = (wa.bottom - h - (16.0 * scale) as i32).max(16);

    let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let cls = to_wide("AIUsageMonitorDashClass");
    let title = to_wide("AI Usage Monitor");

    let wc = WNDCLASSW {
        style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(dash_wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: hicon,
        hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16) },
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: cls.as_ptr(),
    };
    unsafe { RegisterClassW(&wc) };

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            x, y, w, h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null_mut(),
        )
    };
    // Re-adjust once hwnd exists in case target monitor DPI differs from primary
    let real_dpi = get_dpi_for_window(hwnd);
    if real_dpi != initial_dpi {
        let (rw, rh) = outer_size_for_dpi(style, real_dpi);
        unsafe {
            SetWindowPos(hwnd, std::ptr::null_mut(), x, y, rw, rh, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    apply_rounded_corners(hwnd);
    apply_dark_titlebar(hwnd, true);

    DASH.with(|cell| {
        *cell.borrow_mut() = Some(DashState {
            hwnd,
            gdi: GdiPlusSession::new(),
            dark_mode: true,
            refresh_rect: (0, 0, 0, 0),
            theme_rect: (0, 0, 0, 0),
            hover: BtnHit::None,
            accounts_snapshot: accounts.to_vec(),
        });
    });

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

pub fn refresh_dashboard_if_visible(accounts: &[AccountQuota]) {
    DASH.with(|cell| {
        if let Ok(mut opt) = cell.try_borrow_mut() {
            if let Some(st) = opt.as_mut() {
                st.accounts_snapshot = accounts.to_vec();
                if !st.hwnd.is_null() && unsafe { IsWindowVisible(st.hwnd) != 0 } {
                    unsafe { InvalidateRect(st.hwnd, std::ptr::null(), 0) };
                }
            }
        }
    });
}
