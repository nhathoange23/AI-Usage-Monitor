//! Zero-crate Win32, GDI, GDI+, Shell, and DWM FFI bindings for Windows.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::fs;
use std::path::Path;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HFONT = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HMENU = *mut c_void;
pub type HANDLE = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type COLORREF = u32;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

pub const CS_VREDRAW: UINT = 0x0001;
pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_DBLCLKS: UINT = 0x0008;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_CLIPSIBLINGS: DWORD = 0x0400_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const LWA_ALPHA: DWORD = 0x0000_0002;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_RESTORE: i32 = 9;

pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const HWND_TOPMOST: HWND = -1isize as HWND;
pub const HWND_NOTOPMOST: HWND = -2isize as HWND;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_USER: UINT = 0x0400;
pub const WM_TRAYICON: UINT = WM_USER + 20;

pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;

pub const IMAGE_ICON: UINT = 1;
pub const LR_LOADFROMFILE: UINT = 0x0000_0010;
pub const LR_DEFAULTSIZE: UINT = 0x0000_0040;
pub const IDC_ARROW: usize = 32512;
pub const IDC_HAND: usize = 32649;
pub const IDC_SIZEALL: usize = 32646;
pub const IDI_APPLICATION: usize = 32512;

pub const TPM_LEFTALIGN: UINT = 0x0000;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const MF_STRING: UINT = 0x0000;
pub const MF_SEPARATOR: UINT = 0x0800;
pub const MF_CHECKED: UINT = 0x0008;

pub const TME_LEAVE: DWORD = 0x0000_0002;
pub const SPI_GETWORKAREA: UINT = 0x0030;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: DWORD = 20;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: DWORD = 33;
pub const DWMWCP_ROUND: i32 = 2;

pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const TRANSPARENT: i32 = 1;
pub const CLEARTYPE_QUALITY: DWORD = 5;
pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;
pub const DT_LEFT: UINT = 0x0000_0000;
pub const DT_CENTER: UINT = 0x0000_0001;
pub const DT_RIGHT: UINT = 0x0000_0002;
pub const DT_VCENTER: UINT = 0x0000_0004;
pub const DT_SINGLELINE: UINT = 0x0000_0020;
pub const DT_NOPREFIX: UINT = 0x0000_0800;

pub const SMOOTHING_MODE_ANTIALIAS: i32 = 4;
pub const PIXEL_OFFSET_MODE_HIGH_QUALITY: i32 = 2;
pub const FILL_MODE_WINDING: i32 = 1;
pub const UNIT_PIXEL: i32 = 2;
pub const TEXT_RENDERING_HINT_ANTIALIAS_GRID_FIT: i32 = 3;
pub const TEXT_RENDERING_HINT_CLEARTYPE_GRID_FIT: i32 = 5;
pub const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x0000_1000;
pub const FONT_STYLE_REGULAR: i32 = 0;
pub const FONT_STYLE_BOLD: i32 = 1;
pub const STRING_ALIGNMENT_NEAR: i32 = 0;
pub const STRING_ALIGNMENT_CENTER: i32 = 1;
pub const STRING_ALIGNMENT_FAR: i32 = 2;

pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const AC_SRC_OVER: u8 = 0x00;
pub const AC_SRC_ALPHA: u8 = 0x01;
pub const DIB_RGB_COLORS: UINT = 0;
pub const BI_RGB: DWORD = 0;

pub const STARTF_USESHOWWINDOW: DWORD = 0x0000_0001;
pub const STARTF_USESTDHANDLES: DWORD = 0x0000_0100;
pub const CREATE_NO_WINDOW_FLAG: DWORD = 0x0800_0000;
pub const EXTENDED_STARTUPINFO_PRESENT: DWORD = 0x0008_0000;
pub const PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE: usize = 0x0002_0016;
pub const HANDLE_FLAG_INHERIT: DWORD = 0x0000_0001;
pub const INFINITE_WAIT: DWORD = 0xFFFF_FFFF;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [DWORD; 1],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct LOGFONTW {
    pub lfHeight: i32,
    pub lfWidth: i32,
    pub lfEscapement: i32,
    pub lfOrientation: i32,
    pub lfWeight: i32,
    pub lfItalic: u8,
    pub lfUnderline: u8,
    pub lfStrikeOut: u8,
    pub lfCharSet: u8,
    pub lfOutPrecision: u8,
    pub lfClipPrecision: u8,
    pub lfQuality: u8,
    pub lfPitchAndFamily: u8,
    pub lfFaceName: [u16; 32],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: DWORD,
    pub dwFlags: DWORD,
    pub hwndTrack: HWND,
    pub dwHoverTime: DWORD,
}

#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: UINT,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct SYSTEMTIME {
    pub wYear: WORD,
    pub wMonth: WORD,
    pub wDayOfWeek: WORD,
    pub wDay: WORD,
    pub wHour: WORD,
    pub wMinute: WORD,
    pub wSecond: WORD,
    pub wMilliseconds: WORD,
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: UINT,
    pub DebugEventCallback: *mut c_void,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn SetParent(hWndChild: HWND, hWndNewParent: HWND) -> HWND;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn SetWindowPos(hWnd: HWND, hWndInsertAfter: HWND, X: i32, Y: i32, cx: i32, cy: i32, uFlags: UINT) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn AdjustWindowRectEx(lpRect: *mut RECT, dwStyle: DWORD, bMenu: BOOL, dwExStyle: DWORD) -> BOOL;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn FindWindowExW(hWndParent: HWND, hWndChildAfter: HWND, lpszClass: *const u16, lpszWindow: *const u16) -> HWND;
    pub fn SystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: *mut c_void, fWinIni: UINT) -> BOOL;
    pub fn SetLayeredWindowAttributes(hwnd: HWND, crKey: COLORREF, bAlpha: u8, dwFlags: DWORD) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn LoadImageW(hInst: HINSTANCE, name: *const u16, r#type: UINT, cx: i32, cy: i32, fuLoad: UINT) -> HANDLE;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn GetClassNameW(hWnd: HWND, lpClassName: *mut u16, nMaxCount: i32) -> i32;
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn CreateDesktopW(
        lpszDesktop: *const u16,
        lpszDevice: *const u16,
        pDevmode: *mut c_void,
        dwFlags: DWORD,
        dwDesiredAccess: DWORD,
        lpsa: *const SECURITY_ATTRIBUTES,
    ) -> HANDLE;
    pub fn CloseDesktop(hDesktop: HANDLE) -> BOOL;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: COLORREF,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn BitBlt(
        hdc: HDC, x: i32, y: i32, cx: i32, cy: i32,
        hdcSrc: HDC, x1: i32, y1: i32, rop: DWORD,
    ) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn CreateFontW(
        cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32, cWeight: i32,
        bItalic: DWORD, bUnderline: DWORD, bStrikeOut: DWORD, iCharSet: DWORD,
        iOutPrecision: DWORD, iClipPrecision: DWORD, iQuality: DWORD, iPitchAndFamily: DWORD,
        pszFaceName: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *const NOTIFYICONDATAW) -> BOOL;
}

#[repr(C)]
pub struct SECURITY_ATTRIBUTES {
    pub nLength: DWORD,
    pub lpSecurityDescriptor: *mut c_void,
    pub bInheritHandle: BOOL,
}

#[repr(C)]
pub struct STARTUPINFOW {
    pub cb: DWORD,
    pub lpReserved: *mut u16,
    pub lpDesktop: *mut u16,
    pub lpTitle: *mut u16,
    pub dwX: DWORD,
    pub dwY: DWORD,
    pub dwXSize: DWORD,
    pub dwYSize: DWORD,
    pub dwXCountChars: DWORD,
    pub dwYCountChars: DWORD,
    pub dwFillAttribute: DWORD,
    pub dwFlags: DWORD,
    pub wShowWindow: WORD,
    pub cbReserved2: WORD,
    pub lpReserved2: *mut u8,
    pub hStdInput: HANDLE,
    pub hStdOutput: HANDLE,
    pub hStdError: HANDLE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct COORD {
    pub X: i16,
    pub Y: i16,
}

#[repr(C)]
pub struct STARTUPINFOEXW {
    pub StartupInfo: STARTUPINFOW,
    pub lpAttributeList: *mut c_void,
}

#[repr(C)]
pub struct PROCESS_INFORMATION {
    pub hProcess: HANDLE,
    pub hThread: HANDLE,
    pub dwProcessId: DWORD,
    pub dwThreadId: DWORD,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessWorkingSetSize(hProcess: HANDLE, dwMinimumWorkingSetSize: usize, dwMaximumWorkingSetSize: usize) -> BOOL;
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(hModule: HINSTANCE, lpProcName: *const u8) -> *const c_void;
    pub fn CreatePipe(
        hReadPipe: *mut HANDLE,
        hWritePipe: *mut HANDLE,
        lpPipeAttributes: *const SECURITY_ATTRIBUTES,
        nSize: DWORD,
    ) -> BOOL;
    pub fn SetHandleInformation(hObject: HANDLE, dwMask: DWORD, dwFlags: DWORD) -> BOOL;
    pub fn CreateProcessW(
        lpApplicationName: *const u16,
        lpCommandLine: *mut u16,
        lpProcessAttributes: *const SECURITY_ATTRIBUTES,
        lpThreadAttributes: *const SECURITY_ATTRIBUTES,
        bInheritHandles: BOOL,
        dwCreationFlags: DWORD,
        lpEnvironment: *mut c_void,
        lpCurrentDirectory: *const u16,
        lpStartupInfo: *const STARTUPINFOW,
        lpProcessInformation: *mut PROCESS_INFORMATION,
    ) -> BOOL;
    pub fn ReadFile(
        hFile: HANDLE,
        lpBuffer: *mut u8,
        nNumberOfBytesToRead: DWORD,
        lpNumberOfBytesRead: *mut DWORD,
        lpOverlapped: *mut c_void,
    ) -> BOOL;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;
    pub fn TerminateProcess(hProcess: HANDLE, uExitCode: UINT) -> BOOL;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn InitializeProcThreadAttributeList(
        lpAttributeList: *mut c_void,
        dwAttributeCount: DWORD,
        dwFlags: DWORD,
        lpSize: *mut usize,
    ) -> BOOL;
    pub fn UpdateProcThreadAttribute(
        lpAttributeList: *mut c_void,
        dwFlags: DWORD,
        Attribute: usize,
        lpValue: *mut c_void,
        cbSize: usize,
        lpPreviousValue: *mut c_void,
        lpReturnSize: *mut usize,
    ) -> BOOL;
    pub fn DeleteProcThreadAttributeList(lpAttributeList: *mut c_void);
}

pub struct ConPtyApi {
    pub CreatePseudoConsole: unsafe extern "system" fn(COORD, HANDLE, HANDLE, DWORD, *mut HANDLE) -> i32,
    pub ClosePseudoConsole: unsafe extern "system" fn(HANDLE),
}

unsafe impl Sync for ConPtyApi {}
unsafe impl Send for ConPtyApi {}

pub fn conpty_api() -> Option<&'static ConPtyApi> {
    static API: std::sync::OnceLock<Option<ConPtyApi>> = std::sync::OnceLock::new();
    API.get_or_init(|| unsafe {
        let lib = to_wide("kernel32.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if h.is_null() {
            return None;
        }
        let p_create = GetProcAddress(h, b"CreatePseudoConsole\0".as_ptr());
        let p_close = GetProcAddress(h, b"ClosePseudoConsole\0".as_ptr());
        if p_create.is_null() || p_close.is_null() {
            return None;
        }
        Some(ConPtyApi {
            CreatePseudoConsole: std::mem::transmute(p_create),
            ClosePseudoConsole: std::mem::transmute(p_close),
        })
    })
    .as_ref()
}

pub struct GdiPlusApi {
    pub GdiplusStartup: unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32,
    pub GdiplusShutdown: unsafe extern "system" fn(usize),
    pub GdipCreateFromHDC: unsafe extern "system" fn(HDC, *mut *mut c_void) -> i32,
    pub GdipDeleteGraphics: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipSetSmoothingMode: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipSetPixelOffsetMode: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipCreateSolidFill: unsafe extern "system" fn(u32, *mut *mut c_void) -> i32,
    pub GdipDeleteBrush: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipCreatePen1: unsafe extern "system" fn(u32, f32, i32, *mut *mut c_void) -> i32,
    pub GdipDeletePen: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipCreatePath: unsafe extern "system" fn(i32, *mut *mut c_void) -> i32,
    pub GdipDeletePath: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipAddPathArc: unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, f32, f32) -> i32,
    pub GdipClosePathFigure: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipFillPath: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
    pub GdipDrawPath: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
    pub GdipFillEllipse: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,
    pub GdipDrawLine: unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32,
    pub GdipGraphicsClear: unsafe extern "system" fn(*mut c_void, u32) -> i32,
    pub GdipSetTextRenderingHint: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipCreateFontFamilyFromName: unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut c_void) -> i32,
    pub GdipDeleteFontFamily: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipCreateFont: unsafe extern "system" fn(*mut c_void, f32, i32, i32, *mut *mut c_void) -> i32,
    pub GdipCreateFontFromLogfontW: unsafe extern "system" fn(HDC, *const LOGFONTW, *mut *mut c_void) -> i32,
    pub GdipDeleteFont: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipCreateStringFormat: unsafe extern "system" fn(i32, u16, *mut *mut c_void) -> i32,
    pub GdipDeleteStringFormat: unsafe extern "system" fn(*mut c_void) -> i32,
    pub GdipSetStringFormatAlign: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipSetStringFormatLineAlign: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipSetStringFormatFlags: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipDrawString: unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        i32,
        *mut c_void,
        *const RectF,
        *mut c_void,
        *mut c_void,
    ) -> i32,
    pub GdipDrawArc: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) -> i32,
    pub GdipSetPenStartCap: unsafe extern "system" fn(*mut c_void, i32) -> i32,
    pub GdipSetPenEndCap: unsafe extern "system" fn(*mut c_void, i32) -> i32,
}

unsafe impl Sync for GdiPlusApi {}
unsafe impl Send for GdiPlusApi {}

pub fn gdiplus_api() -> Option<&'static GdiPlusApi> {
    static API: std::sync::OnceLock<Option<GdiPlusApi>> = std::sync::OnceLock::new();
    API.get_or_init(|| unsafe {
        let lib_name = to_wide("gdiplus.dll");
        let h = LoadLibraryW(lib_name.as_ptr());
        if h.is_null() {
            return None;
        }
        macro_rules! load_fn {
            ($name:literal) => {{
                let p = GetProcAddress(h, concat!($name, "\0").as_ptr());
                if p.is_null() {
                    return None;
                }
                std::mem::transmute(p)
            }};
        }
        Some(GdiPlusApi {
            GdiplusStartup: load_fn!("GdiplusStartup"),
            GdiplusShutdown: load_fn!("GdiplusShutdown"),
            GdipCreateFromHDC: load_fn!("GdipCreateFromHDC"),
            GdipDeleteGraphics: load_fn!("GdipDeleteGraphics"),
            GdipSetSmoothingMode: load_fn!("GdipSetSmoothingMode"),
            GdipSetPixelOffsetMode: load_fn!("GdipSetPixelOffsetMode"),
            GdipCreateSolidFill: load_fn!("GdipCreateSolidFill"),
            GdipDeleteBrush: load_fn!("GdipDeleteBrush"),
            GdipCreatePen1: load_fn!("GdipCreatePen1"),
            GdipDeletePen: load_fn!("GdipDeletePen"),
            GdipCreatePath: load_fn!("GdipCreatePath"),
            GdipDeletePath: load_fn!("GdipDeletePath"),
            GdipAddPathArc: load_fn!("GdipAddPathArc"),
            GdipClosePathFigure: load_fn!("GdipClosePathFigure"),
            GdipFillPath: load_fn!("GdipFillPath"),
            GdipDrawPath: load_fn!("GdipDrawPath"),
            GdipFillEllipse: load_fn!("GdipFillEllipse"),
            GdipDrawLine: load_fn!("GdipDrawLine"),
            GdipGraphicsClear: load_fn!("GdipGraphicsClear"),
            GdipSetTextRenderingHint: load_fn!("GdipSetTextRenderingHint"),
            GdipCreateFontFamilyFromName: load_fn!("GdipCreateFontFamilyFromName"),
            GdipDeleteFontFamily: load_fn!("GdipDeleteFontFamily"),
            GdipCreateFont: load_fn!("GdipCreateFont"),
            GdipCreateFontFromLogfontW: load_fn!("GdipCreateFontFromLogfontW"),
            GdipDeleteFont: load_fn!("GdipDeleteFont"),
            GdipCreateStringFormat: load_fn!("GdipCreateStringFormat"),
            GdipDeleteStringFormat: load_fn!("GdipDeleteStringFormat"),
            GdipSetStringFormatAlign: load_fn!("GdipSetStringFormatAlign"),
            GdipSetStringFormatLineAlign: load_fn!("GdipSetStringFormatLineAlign"),
            GdipSetStringFormatFlags: load_fn!("GdipSetStringFormatFlags"),
            GdipDrawString: load_fn!("GdipDrawString"),
            GdipDrawArc: load_fn!("GdipDrawArc"),
            GdipSetPenStartCap: load_fn!("GdipSetPenStartCap"),
            GdipSetPenEndCap: load_fn!("GdipSetPenEndCap"),
        })
    })
    .as_ref()
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn write_wide_buf(s: &str, buf: &mut [u16]) {
    buf.fill(0);
    let max_len = buf.len().saturating_sub(1);
    for (dst, src) in buf.iter_mut().take(max_len).zip(s.encode_utf16()) {
        *dst = src;
    }
}

pub fn get_work_area() -> RECT {
    let mut rc = RECT::default();
    unsafe {
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut RECT as *mut c_void, 0) != 0 {
            return rc;
        }
        let w = GetSystemMetrics(0);
        let h = GetSystemMetrics(1);
        RECT { left: 0, top: 0, right: w, bottom: (h - 48).max(100) }
    }
}

pub fn get_taskbar_hwnd() -> HWND {
    let cls = to_wide("Shell_TrayWnd");
    unsafe { FindWindowW(cls.as_ptr(), std::ptr::null()) }
}

pub fn get_taskbar_rect() -> RECT {
    let cls = to_wide("Shell_TrayWnd");
    let mut rc = RECT::default();
    unsafe {
        let hwnd = FindWindowW(cls.as_ptr(), std::ptr::null());
        if !hwnd.is_null() && GetWindowRect(hwnd, &mut rc) != 0 {
            return rc;
        }
        let w = GetSystemMetrics(0);
        let h = GetSystemMetrics(1);
        RECT { left: 0, top: (h - 48).max(0), right: w, bottom: h }
    }
}

pub fn get_tray_notify_rect() -> Option<RECT> {
    let tray_cls = to_wide("Shell_TrayWnd");
    let notify_cls = to_wide("TrayNotifyWnd");
    unsafe {
        let tray = FindWindowW(tray_cls.as_ptr(), std::ptr::null());
        if tray.is_null() {
            return None;
        }
        let notify = FindWindowExW(tray, std::ptr::null_mut(), notify_cls.as_ptr(), std::ptr::null());
        if notify.is_null() {
            return None;
        }
        let mut rc = RECT::default();
        if GetWindowRect(notify, &mut rc) != 0 {
            Some(rc)
        } else {
            None
        }
    }
}

pub fn enable_per_monitor_dpi_v2() {
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (DPI_AWARENESS_CONTEXT)-4
    type SetDpiCtxFn = unsafe extern "system" fn(isize) -> BOOL;
    unsafe {
        let lib = to_wide("user32.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !p.is_null() {
                let func: SetDpiCtxFn = std::mem::transmute(p);
                if func(-4isize) != 0 {
                    return;
                }
            }
        }
        SetProcessDPIAware();
    }
}

pub fn get_dpi_for_window(hwnd: HWND) -> u32 {
    type GetDpiFn = unsafe extern "system" fn(HWND) -> UINT;
    unsafe {
        if !hwnd.is_null() {
            let lib = to_wide("user32.dll");
            let h = LoadLibraryW(lib.as_ptr());
            if !h.is_null() {
                let p = GetProcAddress(h, b"GetDpiForWindow\0".as_ptr());
                if !p.is_null() {
                    let func: GetDpiFn = std::mem::transmute(p);
                    let dpi = func(hwnd);
                    if dpi >= 72 && dpi <= 480 {
                        return dpi;
                    }
                }
            }
        }
    }
    96
}

pub fn adjust_window_rect_for_dpi(rc: &mut RECT, style: DWORD, ex_style: DWORD, dpi: u32) {
    type AdjustDpiFn = unsafe extern "system" fn(*mut RECT, DWORD, BOOL, DWORD, UINT) -> BOOL;
    unsafe {
        let lib = to_wide("user32.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"AdjustWindowRectExForDpi\0".as_ptr());
            if !p.is_null() {
                let func: AdjustDpiFn = std::mem::transmute(p);
                if func(rc, style, 0, ex_style, dpi) != 0 {
                    return;
                }
            }
        }
        AdjustWindowRectEx(rc, style, 0, ex_style);
    }
}

pub fn apply_dark_titlebar(hwnd: HWND, dark: bool) {
    if hwnd.is_null() {
        return;
    }
    type DwmSetAttrFn = unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> i32;
    let val: i32 = if dark { 1 } else { 0 };
    unsafe {
        let lib = to_wide("dwmapi.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"DwmSetWindowAttribute\0".as_ptr());
            if !p.is_null() {
                let func: DwmSetAttrFn = std::mem::transmute(p);
                let _ = func(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &val as *const i32 as *const c_void,
                    std::mem::size_of::<i32>() as DWORD,
                );
            }
        }
    }
}

pub fn apply_rounded_corners(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    type DwmSetAttrFn = unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> i32;
    let pref = DWMWCP_ROUND;
    unsafe {
        let lib = to_wide("dwmapi.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if !h.is_null() {
            let p = GetProcAddress(h, b"DwmSetWindowAttribute\0".as_ptr());
            if !p.is_null() {
                let func: DwmSetAttrFn = std::mem::transmute(p);
                let _ = func(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &pref as *const i32 as *const c_void,
                    std::mem::size_of::<i32>() as DWORD,
                );
            }
        }
    }
}

pub fn is_fullscreen_or_taskbar_hidden() -> bool {
    let tray_cls = to_wide("Shell_TrayWnd");
    unsafe {
        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);

        // 1. Check if Windows taskbar itself is hidden or slid off-screen (auto-hide)
        let tray = FindWindowW(tray_cls.as_ptr(), std::ptr::null());
        if !tray.is_null() {
            if IsWindowVisible(tray) == 0 {
                return true;
            }
            let mut trc = RECT::default();
            if GetWindowRect(tray, &mut trc) != 0 && trc.top >= screen_h - 2 {
                return true;
            }
        }

        // 2. Check if foreground window covers the entire primary monitor (fullscreen app/video/game)
        let fg = GetForegroundWindow();
        if fg.is_null() || fg == tray {
            return false;
        }
        let mut cls_buf = [0u16; 64];
        let len = GetClassNameW(fg, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
        if len > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
            if cls == "Progman" || cls == "WorkerW" || cls == "Shell_TrayWnd" || cls == "AIUsageMonitorGdiPillClass" {
                return false;
            }
        }
        let mut rc = RECT::default();
        if GetWindowRect(fg, &mut rc) != 0 {
            return rc.left <= 0 && rc.top <= 0 && rc.right >= screen_w && rc.bottom >= screen_h;
        }
        false
    }
}

pub fn trim_working_set() {
    unsafe {
        let h = GetCurrentProcess();
        let _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
    }
}

/// Generate a crisp 32x32 32-bit RGBA `.ico` file if it doesn't exist yet.
pub fn ensure_app_icon(path: &Path) {
    if path.exists() {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    const SIZE: usize = 32;
    let mut pixels = vec![0u8; SIZE * SIZE * 4];
    let cx = (SIZE as f64 - 1.0) / 2.0;
    let cy = (SIZE as f64 - 1.0) / 2.0;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = dx.hypot(dy);
            let (mut r, mut g, mut b, mut a) = (0u8, 0u8, 0u8, 0u8);

            if dist <= 15.0 {
                (r, g, b, a) = (0, 0, 0, 255); // Pure black logo background
                if dist >= 13.4 {
                    (r, g, b, a) = (48, 48, 48, 255); // Subtle dark charcoal rim
                } else if (8.5..=12.0).contains(&dist) {
                    let angle = (dy.atan2(dx).to_degrees() + 360.0) % 360.0;
                    if angle <= 250.0 || angle >= 315.0 {
                        (r, g, b, a) = (225, 225, 225, 255); // Crisp monochrome gauge arc
                    }
                } else if dist <= 3.8 {
                    (r, g, b, a) = (240, 240, 240, 255);
                }
            }

            let row = SIZE - 1 - y;
            let idx = (row * SIZE + x) * 4;
            pixels[idx] = b;
            pixels[idx + 1] = g;
            pixels[idx + 2] = r;
            pixels[idx + 3] = a;
        }
    }

    let and_mask = vec![0u8; SIZE * 4];
    let mut out = Vec::with_capacity(6 + 16 + 40 + pixels.len() + and_mask.len());
    let img_len = (40 + pixels.len() + and_mask.len()) as u32;

    // ICONDIR
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY
    out.push(SIZE as u8);
    out.push(SIZE as u8);
    out.push(0);
    out.push(0);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&img_len.to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(SIZE as u32).to_le_bytes());
    out.extend_from_slice(&((SIZE * 2) as u32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((pixels.len() + and_mask.len()) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&pixels);
    out.extend_from_slice(&and_mask);

    let _ = fs::write(path, out);
}
