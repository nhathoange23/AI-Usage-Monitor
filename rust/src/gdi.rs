//! Safe RAII wrapper around Windows GDI (gdi32.dll) and GDI+ (gdiplus.dll)
//! for per-pixel transparent layered text rendering on the Windows Taskbar.

use std::collections::HashMap;
use std::ffi::c_void;

use crate::win32::*;

pub fn hex_to_argb(hex: &str, alpha: u8) -> u32 {
    let h = hex.trim_start_matches('#');
    let r = u32::from_str_radix(&h[0..2], 16).unwrap_or(0);
    let g = u32::from_str_radix(&h[2..4], 16).unwrap_or(0);
    let b = u32::from_str_radix(&h[4..6], 16).unwrap_or(0);
    ((alpha as u32) << 24) | (r << 16) | (g << 8) | b
}

pub struct GdiPlusSession {
    token: usize,
    started: bool,
    font_family: *mut c_void,
    gdip_fonts: HashMap<(u32, i32), *mut c_void>,
    formats: HashMap<i32, *mut c_void>,
}

impl GdiPlusSession {
    pub fn new() -> Self {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: std::ptr::null_mut(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        let mut font_family: *mut c_void = std::ptr::null_mut();
        let started = if let Some(api) = gdiplus_api() {
            let ok = unsafe { (api.GdiplusStartup)(&mut token, &input, std::ptr::null_mut()) == 0 };
            if ok {
                let face = to_wide("Segoe UI");
                unsafe {
                    let _ = (api.GdipCreateFontFamilyFromName)(
                        face.as_ptr(),
                        std::ptr::null_mut(),
                        &mut font_family,
                    );
                }
            }
            ok
        } else {
            false
        };
        Self {
            token,
            started,
            font_family,
            gdip_fonts: HashMap::new(),
            formats: HashMap::new(),
        }
    }

    #[allow(dead_code)]
    pub fn is_started(&self) -> bool {
        self.started
    }

    pub fn get_gdip_font(&mut self, hdc: HDC, px_size: f32, bold: bool) -> *mut c_void {
        let px = px_size.round().max(9.0) as i32;
        let weight = if bold { FW_BOLD } else { FW_NORMAL };
        let key = (px as u32, weight);
        if let Some(&f) = self.gdip_fonts.get(&key) {
            return f;
        }
        let Some(api) = gdiplus_api() else { return std::ptr::null_mut() };
        let mut lf = LOGFONTW {
            lfHeight: -px,
            lfWidth: 0,
            lfEscapement: 0,
            lfOrientation: 0,
            lfWeight: weight,
            lfItalic: 0,
            lfUnderline: 0,
            lfStrikeOut: 0,
            lfCharSet: 1, // DEFAULT_CHARSET
            lfOutPrecision: 0,
            lfClipPrecision: 0,
            lfQuality: CLEARTYPE_QUALITY as u8,
            lfPitchAndFamily: 0,
            lfFaceName: [0; 32],
        };
        write_wide_buf("Segoe UI", &mut lf.lfFaceName);

        let mut font: *mut c_void = std::ptr::null_mut();
        unsafe {
            if !hdc.is_null() {
                let _ = (api.GdipCreateFontFromLogfontW)(hdc, &lf, &mut font);
            }
            if font.is_null() && !self.font_family.is_null() {
                let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
                let _ = (api.GdipCreateFont)(self.font_family, px as f32, style, UNIT_PIXEL, &mut font);
            }
        }
        if !font.is_null() {
            self.gdip_fonts.insert(key, font);
        }
        font
    }

    pub fn get_format(&mut self, align: i32) -> *mut c_void {
        if let Some(&fmt) = self.formats.get(&align) {
            return fmt;
        }
        let Some(api) = gdiplus_api() else { return std::ptr::null_mut() };
        let mut fmt: *mut c_void = std::ptr::null_mut();
        unsafe {
            if (api.GdipCreateStringFormat)(STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut fmt) == 0 && !fmt.is_null() {
                (api.GdipSetStringFormatFlags)(fmt, STRING_FORMAT_FLAGS_NO_WRAP);
                (api.GdipSetStringFormatAlign)(fmt, align);
                (api.GdipSetStringFormatLineAlign)(fmt, STRING_ALIGNMENT_CENTER);
                self.formats.insert(align, fmt);
            }
        }
        fmt
    }
}

impl Drop for GdiPlusSession {
    fn drop(&mut self) {
        if let Some(api) = gdiplus_api() {
            unsafe {
                for &f in self.gdip_fonts.values() {
                    if !f.is_null() {
                        (api.GdipDeleteFont)(f);
                    }
                }
                self.gdip_fonts.clear();
                for &fmt in self.formats.values() {
                    if !fmt.is_null() {
                        (api.GdipDeleteStringFormat)(fmt);
                    }
                }
                self.formats.clear();
                if !self.font_family.is_null() {
                    (api.GdipDeleteFontFamily)(self.font_family);
                    self.font_family = std::ptr::null_mut();
                }
                if self.started {
                    (api.GdiplusShutdown)(self.token);
                    self.started = false;
                }
            }
        }
    }
}

/// 32-bit ARGB offscreen surface for per-pixel transparent UpdateLayeredWindow rendering.
pub struct LayeredSurface<'a> {
    screen_dc: HDC,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    graphics: *mut c_void,
    width: i32,
    height: i32,
    session: &'a mut GdiPlusSession,
}

impl<'a> LayeredSurface<'a> {
    pub fn new(width: i32, height: i32, session: &'a mut GdiPlusSession) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                    biWidth: w,
                    biHeight: -h, // top-down 32bpp DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [0],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            let old_bitmap = SelectObject(mem_dc, bitmap);

            let mut graphics: *mut c_void = std::ptr::null_mut();
            if let Some(api) = gdiplus_api() {
                if (api.GdipCreateFromHDC)(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
                    (api.GdipSetSmoothingMode)(graphics, SMOOTHING_MODE_ANTIALIAS);
                    (api.GdipSetPixelOffsetMode)(graphics, PIXEL_OFFSET_MODE_HIGH_QUALITY);
                    (api.GdipSetTextRenderingHint)(graphics, TEXT_RENDERING_HINT_ANTIALIAS_GRID_FIT);
                    // Alpha = 1 (visually 100% transparent, while keeping mouse hit-testing active)
                    (api.GdipGraphicsClear)(graphics, 0x0100_0000);
                }
            }

            Self {
                screen_dc,
                mem_dc,
                bitmap,
                old_bitmap,
                graphics,
                width: w,
                height: h,
                session,
            }
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        hex_color: &str,
        px_size: f32,
        bold: bool,
        align: i32,
    ) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() {
            return;
        }
        let font = self.session.get_gdip_font(self.mem_dc, px_size, bold);
        let fmt = self.session.get_format(align);
        if font.is_null() || fmt.is_null() {
            return;
        }
        let wide = to_wide(text);
        let len = (wide.len().saturating_sub(1)) as i32;
        let rect = RectF { x, y, width: w, height: h };
        unsafe {
            let mut brush: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreateSolidFill)(hex_to_argb(hex_color, 255), &mut brush) == 0 && !brush.is_null() {
                (api.GdipDrawString)(self.graphics, wide.as_ptr(), len, font, &rect, fmt, brush);
                (api.GdipDeleteBrush)(brush);
            }
        }
    }

    pub fn commit(&self, hwnd: HWND, x: i32, y: i32) {
        if hwnd.is_null() || self.mem_dc.is_null() {
            return;
        }
        let pt_dst = POINT { x, y };
        let size = SIZE { cx: self.width, cy: self.height };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                self.screen_dc,
                &pt_dst,
                &size,
                self.mem_dc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }
}

impl Drop for LayeredSurface<'_> {
    fn drop(&mut self) {
        unsafe {
            if !self.graphics.is_null() {
                if let Some(api) = gdiplus_api() {
                    (api.GdipDeleteGraphics)(self.graphics);
                }
            }
            if !self.mem_dc.is_null() {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.mem_dc, self.old_bitmap);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.mem_dc);
            }
            if !self.screen_dc.is_null() {
                ReleaseDC(std::ptr::null_mut(), self.screen_dc);
            }
        }
    }
}

/// Double-buffered GDI+ surface for standard WM_PAINT windows (Dashboard with donut gauges & cards).
pub struct WindowCanvas<'a> {
    target_hdc: HDC,
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    graphics: *mut c_void,
    width: i32,
    height: i32,
    session: &'a mut GdiPlusSession,
}

impl<'a> WindowCanvas<'a> {
    pub fn begin(target_hdc: HDC, width: i32, height: i32, session: &'a mut GdiPlusSession) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        unsafe {
            let mem_dc = CreateCompatibleDC(target_hdc);
            let bitmap = CreateCompatibleBitmap(target_hdc, w, h);
            let old_bitmap = SelectObject(mem_dc, bitmap);

            let mut graphics: *mut c_void = std::ptr::null_mut();
            if let Some(api) = gdiplus_api() {
                if (api.GdipCreateFromHDC)(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
                    (api.GdipSetSmoothingMode)(graphics, SMOOTHING_MODE_ANTIALIAS);
                    (api.GdipSetPixelOffsetMode)(graphics, PIXEL_OFFSET_MODE_HIGH_QUALITY);
                    (api.GdipSetTextRenderingHint)(graphics, TEXT_RENDERING_HINT_CLEARTYPE_GRID_FIT);
                }
            }
            Self {
                target_hdc,
                mem_dc,
                bitmap,
                old_bitmap,
                graphics,
                width: w,
                height: h,
                session,
            }
        }
    }

    pub fn clear(&mut self, hex_color: &str) {
        let Some(api) = gdiplus_api() else { return };
        if !self.graphics.is_null() {
            unsafe { (api.GdipGraphicsClear)(self.graphics, hex_to_argb(hex_color, 255)) };
        }
    }

    unsafe fn rounded_path(api: &GdiPlusApi, x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
        let mut path: *mut c_void = std::ptr::null_mut();
        (api.GdipCreatePath)(FILL_MODE_WINDING, &mut path);
        let rad = r.min(w / 2.0).min(h / 2.0).max(0.5);
        let d = rad * 2.0;
        (api.GdipAddPathArc)(path, x, y, d, d, 180.0, 90.0);
        (api.GdipAddPathArc)(path, x + w - d, y, d, d, 270.0, 90.0);
        (api.GdipAddPathArc)(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        (api.GdipAddPathArc)(path, x, y + h - d, d, d, 90.0, 90.0);
        (api.GdipClosePathFigure)(path);
        path
    }

    pub fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, hex_color: &str) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() || w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            let path = Self::rounded_path(api, x, y, w, h, r);
            let mut brush: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreateSolidFill)(hex_to_argb(hex_color, 255), &mut brush) == 0 && !brush.is_null() {
                (api.GdipFillPath)(self.graphics, brush, path);
                (api.GdipDeleteBrush)(brush);
            }
            (api.GdipDeletePath)(path);
        }
    }

    pub fn draw_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, hex_color: &str, width: f32) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() || w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            let path = Self::rounded_path(api, x, y, w, h, r);
            let mut pen: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreatePen1)(hex_to_argb(hex_color, 255), width, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
                (api.GdipDrawPath)(self.graphics, pen, path);
                (api.GdipDeletePen)(pen);
            }
            (api.GdipDeletePath)(path);
        }
    }

    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, hex_color: &str, width: f32) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() {
            return;
        }
        unsafe {
            let mut pen: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreatePen1)(hex_to_argb(hex_color, 255), width, UNIT_PIXEL, &mut pen) == 0 && !pen.is_null() {
                (api.GdipDrawLine)(self.graphics, pen, x1, y1, x2, y2);
                (api.GdipDeletePen)(pen);
            }
        }
    }

    /// Draw an anti-aliased circular donut gauge (track ring + remaining % arc).
    pub fn draw_donut_gauge(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        thickness: f32,
        remaining_pct: f32,
        track_hex: &str,
        fill_hex: &str,
    ) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() {
            return;
        }
        let pad = thickness / 2.0 + 1.0;
        let d = (size - pad * 2.0).max(4.0);
        let pct = remaining_pct.clamp(0.0, 100.0);
        unsafe {
            // Full background ring
            let mut track_pen: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreatePen1)(hex_to_argb(track_hex, 255), thickness, UNIT_PIXEL, &mut track_pen) == 0
                && !track_pen.is_null()
            {
                (api.GdipDrawArc)(self.graphics, track_pen, x + pad, y + pad, d, d, 0.0, 360.0);
                (api.GdipDeletePen)(track_pen);
            }
            // Foreground remaining arc (starts at 12 o'clock = -90 deg, sweeps clockwise)
            if pct > 0.5 {
                let mut fill_pen: *mut c_void = std::ptr::null_mut();
                if (api.GdipCreatePen1)(hex_to_argb(fill_hex, 255), thickness, UNIT_PIXEL, &mut fill_pen) == 0
                    && !fill_pen.is_null()
                {
                    // LineCapRound = 2
                    (api.GdipSetPenStartCap)(fill_pen, 2);
                    (api.GdipSetPenEndCap)(fill_pen, 2);
                    let sweep = 360.0 * (pct / 100.0);
                    (api.GdipDrawArc)(self.graphics, fill_pen, x + pad, y + pad, d, d, -90.0, sweep);
                    (api.GdipDeletePen)(fill_pen);
                }
            }
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        hex_color: &str,
        px_size: f32,
        bold: bool,
        align: i32,
    ) {
        let Some(api) = gdiplus_api() else { return };
        if self.graphics.is_null() {
            return;
        }
        let font = self.session.get_gdip_font(self.mem_dc, px_size, bold);
        let fmt = self.session.get_format(align);
        if font.is_null() || fmt.is_null() {
            return;
        }
        let wide = to_wide(text);
        let len = (wide.len().saturating_sub(1)) as i32;
        let rect = RectF { x, y, width: w, height: h };
        unsafe {
            let mut brush: *mut c_void = std::ptr::null_mut();
            if (api.GdipCreateSolidFill)(hex_to_argb(hex_color, 255), &mut brush) == 0 && !brush.is_null() {
                (api.GdipDrawString)(self.graphics, wide.as_ptr(), len, font, &rect, fmt, brush);
                (api.GdipDeleteBrush)(brush);
            }
        }
    }
}

impl Drop for WindowCanvas<'_> {
    fn drop(&mut self) {
        unsafe {
            if !self.graphics.is_null() {
                if let Some(api) = gdiplus_api() {
                    (api.GdipDeleteGraphics)(self.graphics);
                }
            }
            if !self.mem_dc.is_null() {
                BitBlt(self.target_hdc, 0, 0, self.width, self.height, self.mem_dc, 0, 0, SRCCOPY);
                if !self.old_bitmap.is_null() {
                    SelectObject(self.mem_dc, self.old_bitmap);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.mem_dc);
            }
        }
    }
}
