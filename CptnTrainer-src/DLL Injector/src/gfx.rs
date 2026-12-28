// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Smooth shapes for the launcher's window, through GDI+: rounded
//! panels, gradients, lines and the header's picture. Coordinates are
//! device pixels, colours the window's own `COLORREF`.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{COLORREF, RECT};
use windows_sys::Win32::Graphics::Gdi::HDC;
use windows_sys::Win32::Graphics::GdiPlus::*;

/// Starts GDI+ for the life of the process.
pub fn start() -> bool {
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    let mut token = 0usize;
    // SAFETY: both structures outlive the call; no output is asked for.
    unsafe { GdiplusStartup(&mut token, &input, null_mut()) == 0 }
}

/// How a shape is filled.
#[derive(Clone, Copy)]
pub enum Fill {
    Flat(COLORREF),
    /// A colour let through, 0.0 invisible to 1.0 solid.
    Veil(COLORREF, f32),
    Across(COLORREF, COLORREF),
    Down(COLORREF, COLORREF),
}

fn argb(color: COLORREF, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    a << 24 | (color & 0xFF) << 16 | (color & 0xFF00) | (color >> 16) & 0xFF
}

/// A drawing surface over a device context; what is drawn is on the
/// context once it is dropped, so text can follow.
pub struct Canvas(*mut GpGraphics);

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: ours, or null, which GDI+ refuses without harm.
        unsafe { GdipDeleteGraphics(self.0) };
    }
}

struct Brush(*mut GpBrush);

impl Brush {
    /// `(l, t, r, b)` is where a gradient begins and ends.
    unsafe fn new(fill: Fill, (l, t, r, b): (f32, f32, f32, f32)) -> Self {
        let solid = |color: u32| {
            let mut brush: *mut GpSolidFill = null_mut();
            GdipCreateSolidFill(color, &mut brush);
            Brush(brush.cast())
        };
        let line = |to: PointF, a: COLORREF, z: COLORREF| {
            let from = PointF { X: l, Y: t };
            let mut brush: *mut GpLineGradient = null_mut();
            GdipCreateLineBrush(&from, &to, argb(a, 1.0), argb(z, 1.0), WrapModeTileFlipXY, &mut brush);
            Brush(brush.cast())
        };
        match fill {
            Fill::Flat(c) => solid(argb(c, 1.0)),
            Fill::Veil(c, a) => solid(argb(c, a)),
            Fill::Across(a, z) => line(PointF { X: r.max(l + 1.0), Y: t }, a, z),
            Fill::Down(a, z) => line(PointF { X: l, Y: b.max(t + 1.0) }, a, z),
        }
    }
}

impl Drop for Brush {
    fn drop(&mut self) {
        // SAFETY: created above, deleted once.
        unsafe { GdipDeleteBrush(self.0) };
    }
}

impl Canvas {
    pub unsafe fn new(dc: HDC) -> Self {
        let mut graphics = null_mut();
        GdipCreateFromHDC(dc, &mut graphics);
        GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
        GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
        Canvas(graphics)
    }

    unsafe fn round_path(rect: &RECT, radius: i32) -> *mut GpPath {
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let d = (radius * 2).min(w).min(h).max(1);
        let mut path = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        GdipAddPathArcI(path, rect.left, rect.top, d, d, 180.0, 90.0);
        GdipAddPathArcI(path, rect.right - d, rect.top, d, d, 270.0, 90.0);
        GdipAddPathArcI(path, rect.right - d, rect.bottom - d, d, d, 0.0, 90.0);
        GdipAddPathArcI(path, rect.left, rect.bottom - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }

    pub unsafe fn round(&self, rect: &RECT, radius: i32, fill: Fill) {
        if rect.right <= rect.left || rect.bottom <= rect.top {
            return;
        }
        let path = Self::round_path(rect, radius);
        let span = (rect.left as f32, rect.top as f32, rect.right as f32, rect.bottom as f32);
        let brush = Brush::new(fill, span);
        GdipFillPath(self.0, brush.0, path);
        GdipDeletePath(path);
    }

    pub unsafe fn outline(&self, rect: &RECT, radius: i32, color: COLORREF, width: f32) {
        let path = Self::round_path(rect, radius);
        let pen = pen(color, width);
        GdipDrawPath(self.0, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }

    pub unsafe fn disc(&self, cx: f32, cy: f32, radius: f32, fill: Fill) {
        let (l, t) = (cx - radius, cy - radius);
        let brush = Brush::new(fill, (l, t, cx + radius, cy + radius));
        GdipFillEllipse(self.0, brush.0, l, t, radius * 2.0, radius * 2.0);
    }

    pub unsafe fn polygon(&self, points: &[(f32, f32)], fill: Fill) {
        let mut span = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let points: Vec<PointF> = points
            .iter()
            .map(|&(x, y)| {
                span = (span.0.min(x), span.1.min(y), span.2.max(x), span.3.max(y));
                PointF { X: x, Y: y }
            })
            .collect();
        let brush = Brush::new(fill, span);
        GdipFillPolygon(self.0, brush.0, points.as_ptr(), points.len() as i32, FillModeAlternate);
    }

    /// A line through the points, round at its ends.
    pub unsafe fn stroke(&self, points: &[(f32, f32)], color: COLORREF, width: f32) {
        let pen = pen(color, width);
        for pair in points.windows(2) {
            GdipDrawLine(self.0, pen, pair[0].0, pair[0].1, pair[1].0, pair[1].1);
        }
        GdipDeletePen(pen);
    }

    pub unsafe fn image(&self, image: &Image, x: i32, y: i32, side: i32) {
        GdipDrawImageRectI(self.0, image.0, x, y, side, side);
    }
}

unsafe fn pen(color: COLORREF, width: f32) -> *mut GpPen {
    let mut pen = null_mut();
    GdipCreatePen1(argb(color, 1.0), width, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    pen
}

/// A picture read from a file's bytes; it lives as long as the process.
pub struct Image(*mut GpImage);

impl Image {
    pub fn read(bytes: &'static [u8]) -> Option<Self> {
        // SAFETY: the stream copies the bytes; GDI+ keeps its own reference
        // to it for as long as the picture lives.
        unsafe {
            let stream = windows_sys::Win32::UI::Shell::SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
            if stream.is_null() {
                return None;
            }
            let mut bitmap: *mut GpBitmap = null_mut();
            let status = GdipCreateBitmapFromStream(stream, &mut bitmap);
            (status == 0 && !bitmap.is_null()).then_some(Image(bitmap.cast()))
        }
    }
}
