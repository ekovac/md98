//! Cached GDI resources, `GetTextExtentExPointA` measurer, and viewport-only double-buffered renderer.
//!
//! Strictly enforces zero per-frame GDI allocations to protect Windows 98 SE's 16-bit GDI heap
//! and 40 MB RAM ceiling.

#![cfg(windows)]

use crate::types::FontSpec;
use crate::win32_ffi::*;
use core::cell::RefCell;
use core::ptr;
use md98_core::{
    rgb, utf8_to_cp1252, utf8_to_cp1252_into, DocumentLayout, DrawOp, FontStyle, TextMeasurer,
    ThemePalette,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct GdiStats {
    pub objects_created: u32,
    pub objects_deleted: u32,
    pub dcs_created: u32,
    pub dcs_deleted: u32,
    pub paint_count: u32,
    pub backbuffer_reallocs: u32,
}

impl GdiStats {
    pub fn live_objects(&self) -> i32 {
        self.objects_created as i32 - self.objects_deleted as i32
    }

    pub fn live_dcs(&self) -> i32 {
        self.dcs_created as i32 - self.dcs_deleted as i32
    }
}

/// Pre-created & cached `HFONT`, `HBRUSH`, `HPEN` handles plus a reusable measurement `HDC`.
pub struct GdiCache {
    pub editor_font: HFONT,
    editor_spec: FontSpec,
    preview_spec: FontSpec,
    dpi_y: i32,
    fonts: Vec<(FontStyle, HFONT, bool)>,
    brushes: Vec<(COLORREF, HBRUSH)>,
    pens: Vec<((COLORREF, i32), HPEN)>,
    pub white_brush: HBRUSH,
    pub splitter_brush: HBRUSH,
    pub dark_splitter_brush: HBRUSH,
    measure_dc: HDC,
    measure_scratch_cp1252: RefCell<Vec<u8>>,
    measure_scratch_u16: RefCell<Vec<u16>>,
    pub stats: GdiStats,
}

impl GdiCache {
    pub fn new(editor_spec: &FontSpec, preview_spec: &FontSpec) -> Self {
        let mut stats = GdiStats::default();
        let screen_dc = unsafe { GetDC(ptr::null_mut()) };
        let dpi_y = if !screen_dc.is_null() {
            let d = unsafe { GetDeviceCaps(screen_dc, LOGPIXELSY) };
            if d > 0 { d } else { 96 }
        } else {
            96
        };
        let measure_dc = unsafe { CreateCompatibleDC(screen_dc) };
        if !screen_dc.is_null() {
            unsafe { ReleaseDC(ptr::null_mut(), screen_dc) };
        }
        stats.dcs_created += 1;

        let mut cache = Self {
            editor_font: ptr::null_mut(),
            editor_spec: editor_spec.clone(),
            preview_spec: preview_spec.clone(),
            dpi_y,
            fonts: Vec::with_capacity(32),
            brushes: Vec::with_capacity(24),
            pens: Vec::with_capacity(24),
            white_brush: ptr::null_mut(),
            splitter_brush: ptr::null_mut(),
            dark_splitter_brush: ptr::null_mut(),
            measure_dc,
            measure_scratch_cp1252: RefCell::new(Vec::with_capacity(256)),
            measure_scratch_u16: RefCell::new(Vec::with_capacity(256)),
            stats,
        };

        let ed_px = cache.pt_to_px(editor_spec.point_size);
        cache.editor_font =
            cache.create_font_raw(&editor_spec.face, -ed_px, FW_NORMAL, false, false, false, false);
        cache.white_brush = cache.create_brush(rgb(0xFF, 0xFF, 0xFF));
        cache.splitter_brush = cache.create_brush(rgb(0xC0, 0xC0, 0xC0));
        cache.dark_splitter_brush = cache.create_brush(rgb(0x3C, 0x3C, 0x3C));

        // Pre-populate core brushes & pens for BOTH Light and Dark themes so toggling
        // dark mode or painting allocates ZERO GDI objects.
        for theme in [ThemePalette::LIGHT, ThemePalette::DARK] {
            for &c in &[
                theme.bg,
                theme.code_bg,
                theme.inline_code_bg,
                theme.quote_bar,
                theme.quote_bg,
                theme.table_header_bg,
                theme.table_stripe_bg,
            ] {
                let _ = cache.get_or_create_brush(c);
            }
            for &(c, w) in &[
                (theme.code_border, 1),
                (theme.rule, 1),
                (theme.rule, 2),
                (theme.table_border, 1),
            ] {
                let _ = cache.get_or_create_pen(c, w);
            }
        }

        cache.prepopulate_preview_fonts();
        cache
    }

    fn pt_to_px(&self, pt: u16) -> i32 {
        unsafe { MulDiv(pt as i32, self.dpi_y, 72).max(8) }
    }

    fn prepopulate_preview_fonts(&mut self) {
        let presets = [
            FontStyle::default(),
            FontStyle { bold: true, ..FontStyle::default() },
            FontStyle { italic: true, ..FontStyle::default() },
            FontStyle { bold: true, italic: true, ..FontStyle::default() },
            FontStyle { strikethrough: true, ..FontStyle::default() },
            FontStyle { link: true, ..FontStyle::default() },
            FontStyle { monospace: true, ..FontStyle::default() },
            FontStyle { monospace: true, bold: true, ..FontStyle::default() },
            FontStyle { heading: 1, bold: true, ..FontStyle::default() },
            FontStyle { heading: 2, bold: true, ..FontStyle::default() },
            FontStyle { heading: 3, bold: true, ..FontStyle::default() },
            FontStyle { heading: 4, bold: true, ..FontStyle::default() },
            FontStyle { heading: 5, bold: true, ..FontStyle::default() },
            FontStyle { heading: 6, bold: true, ..FontStyle::default() },
        ];
        for s in presets {
            let _ = self.get_or_create_font(s);
        }
    }

    /// Create a new editor `HFONT` and return the old handle so the caller can `WM_SETFONT`
    /// BEFORE deleting the previous handle via `delete_font()`.
    pub fn replace_editor_font(&mut self, spec: &FontSpec) -> HFONT {
        self.editor_spec = spec.clone();
        let px = self.pt_to_px(spec.point_size);
        let new_font = self.create_font_raw(&spec.face, -px, FW_NORMAL, false, false, false, false);
        let old = self.editor_font;
        self.editor_font = new_font;
        old
    }

    pub fn delete_font(&mut self, hfont: HFONT) {
        if !hfont.is_null() {
            unsafe {
                DeleteObject(hfont);
            }
            self.stats.objects_deleted += 1;
        }
    }

    /// Rebuild cached preview fonts for a new base face/size with zero GDI handle leaks.
    pub fn set_preview_font(&mut self, spec: &FontSpec) {
        for &(_, h, _) in &self.fonts {
            if !h.is_null() {
                unsafe {
                    DeleteObject(h);
                }
                self.stats.objects_deleted += 1;
            }
        }
        self.fonts.clear();
        self.preview_spec = spec.clone();
        self.prepopulate_preview_fonts();
    }

    fn is_truetype_font(&self, hfont: HFONT) -> bool {
        if self.measure_dc.is_null() || hfont.is_null() {
            return false;
        }
        unsafe {
            let old = SelectObject(self.measure_dc, hfont);
            let mut tm: TEXTMETRICA = core::mem::zeroed();
            let ok = GetTextMetricsA(self.measure_dc, &mut tm);
            SelectObject(self.measure_dc, old);
            ok != 0 && (tm.tmPitchAndFamily & TMPF_TRUETYPE) != 0
        }
    }

    fn create_font_raw(
        &mut self,
        face: &str,
        height: i32,
        weight: i32,
        italic: bool,
        underline: bool,
        strikeout: bool,
        fixed: bool,
    ) -> HFONT {
        let mut lf: LOGFONTA = unsafe { core::mem::zeroed() };
        lf.lfHeight = height;
        lf.lfWeight = weight;
        lf.lfItalic = if italic { 1 } else { 0 };
        lf.lfUnderline = if underline { 1 } else { 0 };
        lf.lfStrikeOut = if strikeout { 1 } else { 0 };
        lf.lfCharSet = DEFAULT_CHARSET as u8;
        lf.lfOutPrecision = OUT_DEFAULT_PRECIS as u8;
        lf.lfClipPrecision = CLIP_DEFAULT_PRECIS as u8;
        lf.lfQuality = DEFAULT_QUALITY as u8;
        lf.lfPitchAndFamily = if fixed {
            (FIXED_PITCH | FF_MODERN) as u8
        } else {
            (DEFAULT_PITCH | FF_SWISS) as u8
        };
        let bytes = utf8_to_cp1252(face);
        let n = bytes.len().min(31);
        lf.lfFaceName[..n].copy_from_slice(&bytes[..n]);
        let h = unsafe { CreateFontIndirectA(&lf) };
        if !h.is_null() {
            self.stats.objects_created += 1;
        }
        h
    }

    fn create_brush(&mut self, color: COLORREF) -> HBRUSH {
        let h = unsafe { CreateSolidBrush(color) };
        if !h.is_null() {
            self.stats.objects_created += 1;
        }
        h
    }

    pub fn get_or_create_font(&mut self, style: FontStyle) -> HFONT {
        for &(s, h, _) in &self.fonts {
            if s == style {
                return h;
            }
        }
        let base_px = self.pt_to_px(self.preview_spec.point_size);
        let height = match style.heading {
            1 => -(base_px * 170 / 100).max(base_px + 4),
            2 => -(base_px * 143 / 100).max(base_px + 3),
            3 => -(base_px * 122 / 100).max(base_px + 2),
            4 => -(base_px * 108 / 100).max(base_px + 1),
            5 => -base_px,
            6 => -(base_px * 93 / 100).max(8),
            _ if style.monospace => -(base_px - 1).max(8),
            _ => -base_px,
        };
        let weight = if style.bold || style.heading > 0 {
            FW_BOLD
        } else {
            FW_NORMAL
        };
        let face = if style.monospace {
            String::from("Courier New")
        } else {
            self.preview_spec.face.clone()
        };
        let h = self.create_font_raw(
            &face,
            height,
            weight,
            style.italic,
            style.link,
            style.strikethrough,
            style.monospace,
        );
        let is_tt = self.is_truetype_font(h);
        self.fonts.push((style, h, is_tt));
        h
    }

    pub fn lookup_font(&self, style: FontStyle) -> (HFONT, bool) {
        for &(s, h, is_tt) in &self.fonts {
            if s == style {
                return (h, is_tt);
            }
        }
        self.fonts
            .first()
            .map(|&(_, h, is_tt)| (h, is_tt))
            .unwrap_or((ptr::null_mut(), false))
    }

    pub fn get_or_create_brush(&mut self, color: COLORREF) -> HBRUSH {
        for &(c, h) in &self.brushes {
            if c == color {
                return h;
            }
        }
        let h = self.create_brush(color);
        self.brushes.push((color, h));
        h
    }

    pub fn lookup_brush(&self, color: COLORREF) -> HBRUSH {
        for &(c, h) in &self.brushes {
            if c == color {
                return h;
            }
        }
        self.white_brush
    }

    pub fn get_or_create_pen(&mut self, color: COLORREF, width: i32) -> HPEN {
        let key = (color, width.max(1));
        for &(k, h) in &self.pens {
            if k == key {
                return h;
            }
        }
        let h = unsafe { CreatePen(PS_SOLID, key.1, key.0) };
        if !h.is_null() {
            self.stats.objects_created += 1;
        }
        self.pens.push((key, h));
        h
    }

    pub fn lookup_pen(&self, color: COLORREF, width: i32) -> HPEN {
        let key = (color, width.max(1));
        for &(k, h) in &self.pens {
            if k == key {
                return h;
            }
        }
        self.pens.first().map(|&(_, h)| h).unwrap_or(ptr::null_mut())
    }

    /// Ensure every font/brush/pen referenced by a laid-out document is cached BEFORE `WM_PAINT`.
    pub fn precache_for_layout(&mut self, layout: &DocumentLayout) {
        for op in &layout.ops {
            match *op {
                DrawOp::FillRect { color, .. } => {
                    let _ = self.get_or_create_brush(color);
                }
                DrawOp::StrokeRect { color, width, .. } | DrawOp::Line { color, width, .. } => {
                    let _ = self.get_or_create_pen(color, width);
                }
                DrawOp::TextRun { style, .. } => {
                    let _ = self.get_or_create_font(style);
                }
                DrawOp::Checkbox { .. } => {}
            }
        }
    }

    /// Measure the approximate pixel width of `cols` characters in the active editor font.
    pub fn measure_editor_columns(&self, cols: usize) -> i32 {
        let mut sz = SIZE { cx: 80, cy: 14 };
        if !self.measure_dc.is_null() && !self.editor_font.is_null() {
            unsafe {
                let old = SelectObject(self.measure_dc, self.editor_font);
                let mut fit: i32 = 0;
                let sample = b"0123456789";
                GetTextExtentExPointA(
                    self.measure_dc,
                    sample.as_ptr(),
                    sample.len() as i32,
                    32767,
                    &mut fit,
                    ptr::null_mut(),
                    &mut sz,
                );
                SelectObject(self.measure_dc, old);
            }
        }
        ((sz.cx.max(40) as i64 * cols as i64 + 9) / 10) as i32
    }

    pub fn measure_text(&self, text: &str, style: FontStyle) -> (i32, i32) {
        let (hfont, is_tt) = self.lookup_font(style);
        let mut sz = SIZE { cx: 0, cy: 14 };
        if !self.measure_dc.is_null() && !hfont.is_null() {
            unsafe {
                let old = SelectObject(self.measure_dc, hfont);
                let mut fit: i32 = 0;
                if is_tt {
                    let mut scratch = self.measure_scratch_u16.borrow_mut();
                    scratch.clear();
                    scratch.extend(text.encode_utf16());
                    if scratch.is_empty() {
                        let sample: [u16; 2] = [b'A' as u16, b'g' as u16];
                        GetTextExtentPoint32W(self.measure_dc, sample.as_ptr(), 2, &mut sz);
                        sz.cx = 0;
                    } else {
                        let len = scratch.len().min(4096) as i32;
                        GetTextExtentPoint32W(self.measure_dc, scratch.as_ptr(), len, &mut sz);
                    }
                } else {
                    let mut scratch = self.measure_scratch_cp1252.borrow_mut();
                    scratch.clear();
                    utf8_to_cp1252_into(text, &mut scratch);
                    if scratch.is_empty() {
                        GetTextExtentExPointA(
                            self.measure_dc,
                            b"Ag".as_ptr(),
                            2,
                            0,
                            &mut fit,
                            ptr::null_mut(),
                            &mut sz,
                        );
                        sz.cx = 0;
                    } else {
                        GetTextExtentExPointA(
                            self.measure_dc,
                            scratch.as_ptr(),
                            scratch.len() as i32,
                            32767,
                            &mut fit,
                            ptr::null_mut(),
                            &mut sz,
                        );
                    }
                }
                SelectObject(self.measure_dc, old);
            }
        }
        (sz.cx.max(0), sz.cy.max(12))
    }
}

impl Drop for GdiCache {
    fn drop(&mut self) {
        unsafe {
            if !self.editor_font.is_null() {
                DeleteObject(self.editor_font);
                self.stats.objects_deleted += 1;
            }
            if !self.white_brush.is_null() {
                DeleteObject(self.white_brush);
                self.stats.objects_deleted += 1;
            }
            if !self.splitter_brush.is_null() {
                DeleteObject(self.splitter_brush);
                self.stats.objects_deleted += 1;
            }
            if !self.dark_splitter_brush.is_null() {
                DeleteObject(self.dark_splitter_brush);
                self.stats.objects_deleted += 1;
            }
            for &(_, h, _) in &self.fonts {
                if !h.is_null() {
                    DeleteObject(h);
                    self.stats.objects_deleted += 1;
                }
            }
            for &(_, h) in &self.brushes {
                if !h.is_null() {
                    DeleteObject(h);
                    self.stats.objects_deleted += 1;
                }
            }
            for &(_, h) in &self.pens {
                if !h.is_null() {
                    DeleteObject(h);
                    self.stats.objects_deleted += 1;
                }
            }
            if !self.measure_dc.is_null() {
                DeleteDC(self.measure_dc);
                self.stats.dcs_deleted += 1;
            }
        }
    }
}

/// Wrapper implementing `md98_core::TextMeasurer` using `GdiCache::measure_text` (`GetTextExtentExPointA`).
pub struct Win32Measurer<'a> {
    pub cache: &'a GdiCache,
}

impl<'a> TextMeasurer for Win32Measurer<'a> {
    fn measure(&self, text: &str, style: FontStyle) -> (i32, i32) {
        self.cache.measure_text(text, style)
    }
}

/// Viewport-only offscreen backbuffer (`CreateCompatibleBitmap` sized strictly to visible preview pane).
pub struct ViewportBackBuffer {
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    width: i32,
    height: i32,
}

impl ViewportBackBuffer {
    pub fn new() -> Self {
        Self {
            mem_dc: ptr::null_mut(),
            bitmap: ptr::null_mut(),
            old_bitmap: ptr::null_mut(),
            width: 0,
            height: 0,
        }
    }

    pub fn ensure(&mut self, hdc: HDC, w: i32, h: i32, stats: &mut GdiStats) -> HDC {
        let w = w.max(1);
        let h = h.max(1);
        if self.mem_dc.is_null() {
            self.mem_dc = unsafe { CreateCompatibleDC(hdc) };
            stats.dcs_created += 1;
        }
        if self.bitmap.is_null() || self.width != w || self.height != h {
            self.release_bitmap(stats);
            let bmp = unsafe { CreateCompatibleBitmap(hdc, w, h) };
            if !bmp.is_null() {
                stats.objects_created += 1;
                stats.backbuffer_reallocs += 1;
                self.old_bitmap = unsafe { SelectObject(self.mem_dc, bmp) };
                self.bitmap = bmp;
                self.width = w;
                self.height = h;
            }
        }
        self.mem_dc
    }

    fn release_bitmap(&mut self, stats: &mut GdiStats) {
        if !self.bitmap.is_null() {
            unsafe {
                if !self.old_bitmap.is_null() {
                    SelectObject(self.mem_dc, self.old_bitmap);
                    self.old_bitmap = ptr::null_mut();
                }
                DeleteObject(self.bitmap);
            }
            stats.objects_deleted += 1;
            self.bitmap = ptr::null_mut();
            self.width = 0;
            self.height = 0;
        }
    }

    pub fn destroy(&mut self, stats: &mut GdiStats) {
        self.release_bitmap(stats);
        if !self.mem_dc.is_null() {
            unsafe { DeleteDC(self.mem_dc) };
            stats.dcs_deleted += 1;
            self.mem_dc = ptr::null_mut();
        }
    }
}

/// Paint visible `DrawOp`s into the viewport-sized backbuffer and `BitBlt` to screen.
pub fn paint_preview(
    hdc: HDC,
    view_w: i32,
    view_h: i32,
    scroll_x: i32,
    scroll_y: i32,
    bg_color: COLORREF,
    layout: &DocumentLayout,
    cache: &mut GdiCache,
    backbuf: &mut ViewportBackBuffer,
) {
    if view_w <= 0 || view_h <= 0 {
        return;
    }
    let mem_dc = backbuf.ensure(hdc, view_w, view_h, &mut cache.stats);
    if mem_dc.is_null() {
        return;
    }
    cache.stats.paint_count += 1;

    unsafe {
        let full = RECT {
            left: 0,
            top: 0,
            right: view_w,
            bottom: view_h,
        };
        FillRect(mem_dc, &full, cache.lookup_brush(bg_color));
        SetBkMode(mem_dc, TRANSPARENT);

        let vis_top = scroll_y - 32;
        let vis_bot = scroll_y + view_h + 32;
        let null_brush = GetStockObject(NULL_BRUSH);

        for op in &layout.ops {
            let (y0, y1) = op.y_bounds();
            if y1 < vis_top || y0 > vis_bot {
                continue;
            }
            match *op {
                DrawOp::FillRect { x, y, w, h, color } => {
                    let rc = RECT {
                        left: x - scroll_x,
                        top: y - scroll_y,
                        right: x + w - scroll_x,
                        bottom: y + h - scroll_y,
                    };
                    FillRect(mem_dc, &rc, cache.lookup_brush(color));
                }
                DrawOp::StrokeRect { x, y, w, h, color, width } => {
                    let pen = cache.lookup_pen(color, width);
                    let old_p = SelectObject(mem_dc, pen);
                    let old_b = SelectObject(mem_dc, null_brush);
                    Rectangle(
                        mem_dc,
                        x - scroll_x,
                        y - scroll_y,
                        x + w - scroll_x,
                        y + h - scroll_y,
                    );
                    SelectObject(mem_dc, old_b);
                    SelectObject(mem_dc, old_p);
                }
                DrawOp::Line { x1, y1, x2, y2, color, width } => {
                    let pen = cache.lookup_pen(color, width);
                    let old_p = SelectObject(mem_dc, pen);
                    MoveToEx(mem_dc, x1 - scroll_x, y1 - scroll_y, ptr::null_mut());
                    LineTo(mem_dc, x2 - scroll_x, y2 - scroll_y);
                    SelectObject(mem_dc, old_p);
                }
                DrawOp::TextRun {
                    x,
                    y,
                    cp1252_offset,
                    cp1252_len,
                    utf16_offset,
                    utf16_len,
                    style,
                    color,
                    ..
                } => {
                    if utf16_len == 0 && cp1252_len == 0 {
                        continue;
                    }
                    let (font, is_tt) = cache.lookup_font(style);
                    let old_f = SelectObject(mem_dc, font);
                    SetTextColor(mem_dc, color);
                    if is_tt && utf16_len > 0 {
                        let units = layout.text_utf16(utf16_offset, utf16_len);
                        // Stay safely under Win98's ~8,192-char single TextOutW limit
                        let mut cur_x = x - scroll_x;
                        for chunk in units.chunks(4096) {
                            TextOutW(mem_dc, cur_x, y - scroll_y, chunk.as_ptr(), chunk.len() as i32);
                            if units.len() > 4096 {
                                let mut csz = SIZE::default();
                                GetTextExtentPoint32W(
                                    mem_dc,
                                    chunk.as_ptr(),
                                    chunk.len() as i32,
                                    &mut csz,
                                );
                                cur_x += csz.cx;
                            }
                        }
                    } else if cp1252_len > 0 {
                        let bytes = layout.text_cp1252(cp1252_offset, cp1252_len);
                        TextOutA(mem_dc, x - scroll_x, y - scroll_y, bytes.as_ptr(), bytes.len() as i32);
                    }
                    SelectObject(mem_dc, old_f);
                }
                DrawOp::Checkbox { x, y, size, checked } => {
                    let mut rc = RECT {
                        left: x - scroll_x,
                        top: y - scroll_y,
                        right: x + size - scroll_x,
                        bottom: y + size - scroll_y,
                    };
                    let state = DFCS_BUTTONCHECK | if checked { DFCS_CHECKED } else { 0 };
                    DrawFrameControl(mem_dc, &mut rc, DFC_BUTTON, state);
                }
            }
        }

        BitBlt(hdc, 0, 0, view_w, view_h, mem_dc, 0, 0, SRCCOPY);
    }
}
