use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};
use rayon::prelude::*;

use crate::text_render::{composite_rgba, render_text_bitmap};

// ── Light & Color Adjustments ────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct AdjustParams {
    /// -100.0 ..= 100.0
    pub brightness: f32,
    /// -100.0 ..= 100.0
    pub contrast: f32,
    /// -100.0 ..= 100.0
    pub saturation: f32,
    /// -2.0 ..= 2.0 EV
    pub exposure: f32,
    /// -100.0 ..= 100.0 (cool .. warm)
    pub temperature: f32,
    /// -100.0 ..= 100.0 (green .. magenta)
    pub tint: f32,
    /// 0.0 ..= 100.0
    pub sharpness: f32,
    pub grayscale: bool,
}

impl Default for AdjustParams {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 0.0,
            saturation: 0.0,
            exposure: 0.0,
            temperature: 0.0,
            tint: 0.0,
            sharpness: 0.0,
            grayscale: false,
        }
    }
}

impl AdjustParams {
    pub fn is_identity(&self) -> bool {
        self.brightness.abs() < 0.05
            && self.contrast.abs() < 0.05
            && self.saturation.abs() < 0.05
            && self.exposure.abs() < 0.005
            && self.temperature.abs() < 0.05
            && self.tint.abs() < 0.05
            && self.sharpness < 0.05
            && !self.grayscale
    }
}

#[derive(Default)]
pub struct AdjustState {
    pub active: bool,
    pub params: AdjustParams,
    pub last_rendered_params: Option<AdjustParams>,
    pub show_before: bool,
    pub base_snapshot: Option<Arc<DynamicImage>>,
    pub preview_base: Option<Arc<DynamicImage>>,
    pub preview_texture: Option<egui::TextureHandle>,
}

impl AdjustState {
    pub fn reset(&mut self) {
        self.active = false;
        self.params = AdjustParams::default();
        self.last_rendered_params = None;
        self.show_before = false;
        self.base_snapshot = None;
        self.preview_base = None;
        self.preview_texture = None;
    }

    pub fn open(&mut self, current: Arc<DynamicImage>) {
        self.reset();
        self.active = true;
        // Build a fast preview copy (<= 1400px long edge) for smooth real-time sliders
        let (w, h) = current.dimensions();
        let preview = if w.max(h) > 1400 {
            Arc::new(current.resize(1400, 1400, FilterType::Triangle))
        } else {
            Arc::clone(&current)
        };
        self.base_snapshot = Some(current);
        self.preview_base = Some(preview);
    }
}

pub fn apply_adjustments(img: &DynamicImage, p: &AdjustParams) -> DynamicImage {
    if p.is_identity() {
        return img.clone();
    }

    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let src = rgba.as_raw();
    let mut dst = vec![0u8; src.len()];

    let exp_mult = 2.0_f32.powf(p.exposure);
    let bright_add = p.brightness / 255.0 * 1.1;
    let c = (p.contrast / 100.0).clamp(-1.0, 1.0);
    let contrast_factor = if c >= 0.0 {
        1.0 + c * 1.5
    } else {
        1.0 + c * 0.85
    };
    let sat_factor = if p.grayscale {
        0.0
    } else {
        (1.0 + p.saturation / 100.0).max(0.0)
    };
    let temp = p.temperature / 100.0 * 0.16;
    let tint = p.tint / 100.0 * 0.14;

    dst.par_chunks_exact_mut(4)
        .zip(src.par_chunks_exact(4))
        .for_each(|(out_px, in_px)| {
            let mut r = in_px[0] as f32 / 255.0;
            let mut g = in_px[1] as f32 / 255.0;
            let mut b = in_px[2] as f32 / 255.0;

            // Exposure
            r *= exp_mult;
            g *= exp_mult;
            b *= exp_mult;

            // Temperature (warm/cool) & Tint (green/magenta)
            r += temp + tint * 0.5;
            g -= tint * 0.7;
            b -= temp - tint * 0.5;

            // Brightness
            r += bright_add;
            g += bright_add;
            b += bright_add;

            // Contrast around 0.5
            r = (r - 0.5) * contrast_factor + 0.5;
            g = (g - 0.5) * contrast_factor + 0.5;
            b = (b - 0.5) * contrast_factor + 0.5;

            // Saturation / Grayscale (Rec.709 luma)
            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            r = luma + (r - luma) * sat_factor;
            g = luma + (g - luma) * sat_factor;
            b = luma + (b - luma) * sat_factor;

            out_px[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            out_px[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            out_px[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            out_px[3] = in_px[3];
        });

    let mut out_img = RgbaImage::from_raw(w, h, dst).unwrap_or(rgba);

    // Unsharp mask if sharpness > 0
    if p.sharpness > 0.5 {
        let amount = (p.sharpness / 100.0) * 1.4;
        let blurred = image::imageops::blur(&out_img, 1.2);
        let b_raw = blurred.as_raw();
        let o_raw = out_img.as_mut();
        o_raw
            .par_chunks_exact_mut(4)
            .zip(b_raw.par_chunks_exact(4))
            .for_each(|(o, bl)| {
                for ch in 0..3 {
                    let v = o[ch] as f32 + amount * (o[ch] as f32 - bl[ch] as f32);
                    o[ch] = v.round().clamp(0.0, 255.0) as u8;
                }
            });
    }

    DynamicImage::ImageRgba8(out_img)
}

/// Computes auto-levels parameters (exposure/contrast/saturation) based on 1st–99th percentile luminance.
pub fn compute_auto_enhance_params(img: &DynamicImage) -> AdjustParams {
    let small = if img.width().max(img.height()) > 512 {
        img.resize(512, 512, FilterType::Triangle).to_rgba8()
    } else {
        img.to_rgba8()
    };

    let mut hist = [0u64; 256];
    let mut total = 0u64;
    for px in small.pixels() {
        if px[3] < 16 {
            continue;
        }
        let luma = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32)
            .round()
            .clamp(0.0, 255.0) as usize;
        hist[luma] += 1;
        total += 1;
    }

    if total == 0 {
        return AdjustParams::default();
    }

    let low_target = total / 100;
    let high_target = total * 99 / 100;
    let mut acc = 0u64;
    let mut low = 0usize;
    let mut high = 255usize;
    for (i, &c) in hist.iter().enumerate() {
        acc += c;
        if acc <= low_target {
            low = i;
        }
        if acc <= high_target {
            high = i;
        }
    }

    let mid = (low + high) as f32 * 0.5;
    let span = (high.saturating_sub(low)).max(1) as f32;

    let brightness = ((128.0 - mid) * 0.35).clamp(-35.0, 35.0);
    let contrast = (((235.0 - span) / 235.0) * 45.0).clamp(0.0, 35.0);

    AdjustParams {
        brightness,
        contrast,
        saturation: 12.0,
        exposure: 0.0,
        temperature: 0.0,
        tint: 0.0,
        sharpness: 10.0,
        grayscale: false,
    }
}

// ── Free Rotation / Straighten ───────────────────────────────────────────────

pub struct StraightenState {
    pub active: bool,
    pub angle_deg: f32,
    pub auto_crop: bool,
    pub last_rendered_key: Option<(i32, bool)>,
    pub base_snapshot: Option<Arc<DynamicImage>>,
    pub preview_base: Option<Arc<DynamicImage>>,
    pub preview_texture: Option<egui::TextureHandle>,
}

impl Default for StraightenState {
    fn default() -> Self {
        Self {
            active: false,
            angle_deg: 0.0,
            auto_crop: true,
            last_rendered_key: None,
            base_snapshot: None,
            preview_base: None,
            preview_texture: None,
        }
    }
}

impl StraightenState {
    pub fn reset(&mut self) {
        self.active = false;
        self.angle_deg = 0.0;
        self.auto_crop = true;
        self.last_rendered_key = None;
        self.base_snapshot = None;
        self.preview_base = None;
        self.preview_texture = None;
    }

    pub fn open(&mut self, current: Arc<DynamicImage>) {
        self.reset();
        self.active = true;
        let (w, h) = current.dimensions();
        let preview = if w.max(h) > 1400 {
            Arc::new(current.resize(1400, 1400, FilterType::Triangle))
        } else {
            Arc::clone(&current)
        };
        self.base_snapshot = Some(current);
        self.preview_base = Some(preview);
    }
}

/// Rotates image clockwise by `angle_deg` using bilinear sampling.
/// When `auto_crop` is true, crops to the largest inscribed same-aspect rectangle with no empty corners.
pub fn rotate_free(img: &DynamicImage, angle_deg: f32, auto_crop: bool) -> DynamicImage {
    if angle_deg.abs() < 0.01 {
        return img.clone();
    }

    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let wf = w as f32;
    let hf = h as f32;

    let rad = angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let abs_cos = cos_a.abs();
    let abs_sin = sin_a.abs();

    let (out_w, out_h) = if auto_crop {
        let kx = wf / (wf * abs_cos + hf * abs_sin).max(1e-5);
        let ky = hf / (wf * abs_sin + hf * abs_cos).max(1e-5);
        let k = kx.min(ky).clamp(0.05, 1.0);
        (
            ((wf * k).floor() as u32).max(1),
            ((hf * k).floor() as u32).max(1),
        )
    } else {
        (
            ((wf * abs_cos + hf * abs_sin).ceil() as u32).max(1),
            ((wf * abs_sin + hf * abs_cos).ceil() as u32).max(1),
        )
    };

    let src_cx = (wf - 1.0) * 0.5;
    let src_cy = (hf - 1.0) * 0.5;
    let dst_cx = (out_w as f32 - 1.0) * 0.5;
    let dst_cy = (out_h as f32 - 1.0) * 0.5;

    let src_raw = rgba.as_raw();
    let mut dst_raw = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    let row_bytes = (out_w as usize) * 4;

    dst_raw
        .par_chunks_exact_mut(row_bytes)
        .enumerate()
        .for_each(|(y, row)| {
            let dy = y as f32 - dst_cy;
            for x in 0..out_w as usize {
                let dx = x as f32 - dst_cx;
                // Inverse rotation (-angle_deg)
                let sx = dx * cos_a + dy * sin_a + src_cx;
                let sy = -dx * sin_a + dy * cos_a + src_cy;

                let base = x * 4;
                if sx < 0.0 || sy < 0.0 || sx > wf - 1.0 || sy > hf - 1.0 {
                    row[base..base + 4].copy_from_slice(&[0, 0, 0, 0]);
                    continue;
                }

                let x0 = sx.floor() as u32;
                let y0 = sy.floor() as u32;
                let x1 = (x0 + 1).min(w - 1);
                let y1 = (y0 + 1).min(h - 1);
                let fx = sx - x0 as f32;
                let fy = sy - y0 as f32;

                let idx = |ix: u32, iy: u32| -> usize { ((iy * w + ix) as usize) * 4 };
                let i00 = idx(x0, y0);
                let i10 = idx(x1, y0);
                let i01 = idx(x0, y1);
                let i11 = idx(x1, y1);

                let w00 = (1.0 - fx) * (1.0 - fy);
                let w10 = fx * (1.0 - fy);
                let w01 = (1.0 - fx) * fy;
                let w11 = fx * fy;

                for ch in 0..4 {
                    let v = src_raw[i00 + ch] as f32 * w00
                        + src_raw[i10 + ch] as f32 * w10
                        + src_raw[i01 + ch] as f32 * w01
                        + src_raw[i11 + ch] as f32 * w11;
                    row[base + ch] = v.round().clamp(0.0, 255.0) as u8;
                }
            }
        });

    DynamicImage::ImageRgba8(RgbaImage::from_raw(out_w, out_h, dst_raw).unwrap_or(rgba))
}

// ── Markup, Censor (Blur/Pixelate), Text, Emojis & Stickers ──────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupTool {
    Arrow,
    Rect,
    Circle,
    Freehand,
    Blur,
    Pixelate,
    Text,
    Emoji,
    Sticker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickerDragMode {
    Move,
    ResizeBR,
}

pub struct PlacedSticker {
    pub image: Arc<RgbaImage>,
    pub texture: Option<egui::TextureHandle>,
    /// Normalized [x0, y0, x1, y1] in image space (0..1)
    pub rect_norm: [f32; 4],
    pub aspect: f32,
    pub drag_mode: Option<StickerDragMode>,
    pub drag_start_rect: [f32; 4],
    pub drag_start_pointer: [f32; 2],
}

pub struct MarkupState {
    pub active: bool,
    pub tool: MarkupTool,
    pub color: [u8; 4],
    pub stroke_width: f32,
    pub censor_strength: f32,
    pub text_input: String,
    pub font_size: f32,
    pub emoji_input: String,
    pub emoji_size: f32,
    pub drag_start_norm: Option<[f32; 2]>,
    pub drag_current_norm: Option<[f32; 2]>,
    pub freehand_points_norm: Vec<[f32; 2]>,
    pub sticker: Option<PlacedSticker>,
}

impl Default for MarkupState {
    fn default() -> Self {
        Self {
            active: false,
            tool: MarkupTool::Arrow,
            color: [239, 68, 68, 255], // Crisp red
            stroke_width: 6.0,
            censor_strength: 16.0,
            text_input: String::new(),
            font_size: 48.0,
            emoji_input: "🔥".to_string(),
            emoji_size: 128.0,
            drag_start_norm: None,
            drag_current_norm: None,
            freehand_points_norm: Vec::new(),
            sticker: None,
        }
    }
}

impl MarkupState {
    pub fn reset(&mut self) {
        self.active = false;
        self.drag_start_norm = None;
        self.drag_current_norm = None;
        self.freehand_points_norm.clear();
        self.sticker = None;
    }

    pub fn place_sticker_image(&mut self, img: RgbaImage, canvas_w: u32, canvas_h: u32) {
        let (sw, sh) = img.dimensions();
        if sw == 0 || sh == 0 {
            return;
        }
        let cw = canvas_w.max(1) as f32;
        let ch = canvas_h.max(1) as f32;
        let aspect = sw as f32 / sh as f32;

        // Place centered at ~24% of the canvas's smaller dimension
        let target_h_px = (cw.min(ch) * 0.26).max(32.0);
        let target_w_px = target_h_px * aspect;
        let nw = (target_w_px / cw).clamp(0.05, 0.75);
        let nh = (target_h_px / ch).clamp(0.05, 0.75);

        self.sticker = Some(PlacedSticker {
            image: Arc::new(img),
            texture: None,
            rect_norm: [0.5 - nw * 0.5, 0.5 - nh * 0.5, 0.5 + nw * 0.5, 0.5 + nh * 0.5],
            aspect,
            drag_mode: None,
            drag_start_rect: [0.0; 4],
            drag_start_pointer: [0.0; 2],
        });
    }
}

fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, color: [u8; 4], coverage: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let sa = (color[3] as f32 / 255.0) * coverage.clamp(0.0, 1.0);
    if sa <= 0.0 {
        return;
    }
    let dp = img.get_pixel(x as u32, y as u32);
    let da = dp[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return;
    }
    let r = ((color[0] as f32 * sa + dp[0] as f32 * da * (1.0 - sa)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let g = ((color[1] as f32 * sa + dp[1] as f32 * da * (1.0 - sa)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let b = ((color[2] as f32 * sa + dp[2] as f32 * da * (1.0 - sa)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    img.put_pixel(x as u32, y as u32, Rgba([r, g, b, a]));
}

fn dist_to_segment(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-6 {
        return ((px - x0).powi(2) + (py - y0).powi(2)).sqrt();
    }
    let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
    let cx = x0 + t * dx;
    let cy = y0 + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

pub fn draw_segment(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, stroke_w: f32, color: [u8; 4]) {
    let radius = (stroke_w * 0.5).max(0.75);
    let min_x = (x0.min(x1) - radius - 2.0).floor().max(0.0) as i32;
    let max_x = (x0.max(x1) + radius + 2.0).ceil().min(img.width() as f32 - 1.0) as i32;
    let min_y = (y0.min(y1) - radius - 2.0).floor().max(0.0) as i32;
    let max_y = (y0.max(y1) + radius + 2.0).ceil().min(img.height() as f32 - 1.0) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let d = dist_to_segment(x as f32, y as f32, x0, y0, x1, y1);
            if d <= radius + 1.0 {
                let cov = (radius + 0.5 - d).clamp(0.0, 1.0);
                blend_pixel(img, x, y, color, cov);
            }
        }
    }
}

pub fn draw_arrow(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, stroke_w: f32, color: [u8; 4]) {
    draw_segment(img, x0, y0, x1, y1, stroke_w, color);
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 2.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let head_len = (stroke_w * 3.6).min(len * 0.45).max(4.0);
    let angle = 28.0_f32.to_radians();
    let (s, c) = angle.sin_cos();

    let lx = x1 - head_len * (ux * c - uy * s);
    let ly = y1 - head_len * (ux * s + uy * c);
    let rx = x1 - head_len * (ux * c + uy * s);
    let ry = y1 - head_len * (-ux * s + uy * c);

    draw_segment(img, x1, y1, lx, ly, stroke_w, color);
    draw_segment(img, x1, y1, rx, ry, stroke_w, color);
}

pub fn draw_rect_outline(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, stroke_w: f32, color: [u8; 4]) {
    let lx = x0.min(x1);
    let rx = x0.max(x1);
    let ty = y0.min(y1);
    let by = y0.max(y1);
    draw_segment(img, lx, ty, rx, ty, stroke_w, color);
    draw_segment(img, rx, ty, rx, by, stroke_w, color);
    draw_segment(img, rx, by, lx, by, stroke_w, color);
    draw_segment(img, lx, by, lx, ty, stroke_w, color);
}

pub fn draw_ellipse_outline(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, stroke_w: f32, color: [u8; 4]) {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let rx = ((x1 - x0).abs() * 0.5).max(1.0);
    let ry = ((y1 - y0).abs() * 0.5).max(1.0);
    let steps = ((rx + ry) * 1.5).clamp(32.0, 240.0) as usize;
    let mut prev = (cx + rx, cy);
    for i in 1..=steps {
        let theta = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let cur = (cx + rx * theta.cos(), cy + ry * theta.sin());
        draw_segment(img, prev.0, prev.1, cur.0, cur.1, stroke_w, color);
        prev = cur;
    }
}

pub fn apply_pixelate_region(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, block_size: u32) {
    let (w, h) = img.dimensions();
    let bx0 = (x0.min(x1).floor().max(0.0) as u32).min(w);
    let by0 = (y0.min(y1).floor().max(0.0) as u32).min(h);
    let bx1 = (x0.max(x1).ceil().max(0.0) as u32).min(w);
    let by1 = (y0.max(y1).ceil().max(0.0) as u32).min(h);
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }
    let bs = block_size.clamp(4, 128);
    let mut y = by0;
    while y < by1 {
        let ye = (y + bs).min(by1);
        let mut x = bx0;
        while x < bx1 {
            let xe = (x + bs).min(bx1);
            let mut sum = [0u64; 4];
            let mut cnt = 0u64;
            for py in y..ye {
                for px in x..xe {
                    let p = img.get_pixel(px, py);
                    for c in 0..4 {
                        sum[c] += p[c] as u64;
                    }
                    cnt += 1;
                }
            }
            if cnt > 0 {
                let avg = Rgba([
                    (sum[0] / cnt) as u8,
                    (sum[1] / cnt) as u8,
                    (sum[2] / cnt) as u8,
                    (sum[3] / cnt) as u8,
                ]);
                for py in y..ye {
                    for px in x..xe {
                        img.put_pixel(px, py, avg);
                    }
                }
            }
            x = xe;
        }
        y = ye;
    }
}

pub fn apply_blur_region(img: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, sigma: f32) {
    let (w, h) = img.dimensions();
    let bx0 = (x0.min(x1).floor().max(0.0) as u32).min(w);
    let by0 = (y0.min(y1).floor().max(0.0) as u32).min(h);
    let bx1 = (x0.max(x1).ceil().max(0.0) as u32).min(w);
    let by1 = (y0.max(y1).ceil().max(0.0) as u32).min(h);
    let rw = bx1.saturating_sub(bx0);
    let rh = by1.saturating_sub(by0);
    if rw < 2 || rh < 2 {
        return;
    }
    let sub = image::imageops::crop_imm(img, bx0, by0, rw, rh).to_image();
    let blurred = image::imageops::blur(&sub, sigma.clamp(2.0, 40.0));
    for py in 0..rh {
        for px in 0..rw {
            img.put_pixel(bx0 + px, by0 + py, *blurred.get_pixel(px, py));
        }
    }
}

pub fn stamp_sticker_on_image(base: &DynamicImage, sticker: &PlacedSticker) -> DynamicImage {
    let mut dst = base.to_rgba8();
    let (iw, ih) = dst.dimensions();
    let x0 = (sticker.rect_norm[0] * iw as f32).round() as i32;
    let y0 = (sticker.rect_norm[1] * ih as f32).round() as i32;
    let tw = ((sticker.rect_norm[2] - sticker.rect_norm[0]).abs() * iw as f32)
        .round()
        .max(2.0) as u32;
    let th = ((sticker.rect_norm[3] - sticker.rect_norm[1]).abs() * ih as f32)
        .round()
        .max(2.0) as u32;

    let scaled = image::imageops::resize(sticker.image.as_ref(), tw, th, FilterType::Lanczos3);
    composite_rgba(&mut dst, &scaled, x0, y0);
    DynamicImage::ImageRgba8(dst)
}

pub fn build_text_or_emoji_sticker(
    text: &str,
    font_size_px: f32,
    color: [u8; 4],
    is_emoji: bool,
) -> Result<RgbaImage, String> {
    render_text_bitmap(text, font_size_px, color, is_emoji)
}

// ── Optimized Export + Privacy (EXIF/GPS Strip) ──────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Jpeg,
    Png,
    WebP,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 3] = [Self::Jpeg, Self::Png, Self::WebP];

    pub fn label(self) -> &'static str {
        match self {
            Self::Jpeg => "JPEG (.jpg)",
            Self::Png => "PNG (.png)",
            Self::WebP => "WebP (.webp)",
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::WebP => "webp",
        }
    }

    pub fn supports_quality(self) -> bool {
        matches!(self, Self::Jpeg)
    }
}

pub struct ExportDialogState {
    pub open: bool,
    pub format: ExportFormat,
    pub quality: u8,
    pub strip_metadata: bool,
    pub estimated_bytes: Option<usize>,
    pub last_estimate_key: Option<(ExportFormat, u8, bool, u32, u32, usize)>,
}

impl Default for ExportDialogState {
    fn default() -> Self {
        Self {
            open: false,
            format: ExportFormat::Jpeg,
            quality: 88,
            strip_metadata: true,
            estimated_bytes: None,
            last_estimate_key: None,
        }
    }
}

impl ExportDialogState {
    pub fn open_for_path(&mut self, path: &Path) {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        self.format = match ext.as_str() {
            "png" => ExportFormat::Png,
            "webp" => ExportFormat::WebP,
            _ => ExportFormat::Jpeg,
        };
        self.open = true;
        self.estimated_bytes = None;
        self.last_estimate_key = None;
    }
}

/// Extracts raw APP1 EXIF segment (including 0xFF 0xE1 + 2-byte length) from an original JPEG file.
fn extract_jpeg_exif_segment(original_path: &Path) -> Option<Vec<u8>> {
    let bytes = std::fs::read(original_path).ok()?;
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xFF {
            break;
        }
        let marker = bytes[i + 1];
        if marker == 0xDA || marker == 0xD9 {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if seg_len < 2 || i + 2 + seg_len > bytes.len() {
            break;
        }
        if marker == 0xE1
            && seg_len >= 8
            && &bytes[i + 4..i + 10] == b"Exif\0\0"
        {
            return Some(bytes[i..i + 2 + seg_len].to_vec());
        }
        i += 2 + seg_len;
    }
    None
}

pub fn encode_export_bytes(
    img: &DynamicImage,
    format: ExportFormat,
    quality: u8,
    strip_metadata: bool,
    original_path: Option<&Path>,
) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    match format {
        ExportFormat::Jpeg => {
            let rgb = crate::editor::flatten_to_rgb_white(img);
            let mut cursor = Cursor::new(&mut buf);
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut cursor,
                quality.clamp(1, 100),
            );
            enc.encode_image(&rgb)
                .map_err(|e| format!("JPEG encode error: {e}"))?;

            // If user opted to keep EXIF and source was a JPEG with EXIF, splice APP1 after SOI
            if !strip_metadata {
                if let Some(orig) = original_path {
                    if let Some(exif_seg) = extract_jpeg_exif_segment(orig) {
                        if buf.len() >= 2 && buf[0] == 0xFF && buf[1] == 0xD8 {
                            let mut with_exif = Vec::with_capacity(buf.len() + exif_seg.len());
                            with_exif.extend_from_slice(&buf[..2]);
                            with_exif.extend_from_slice(&exif_seg);
                            with_exif.extend_from_slice(&buf[2..]);
                            buf = with_exif;
                        }
                    }
                }
            }
        }
        ExportFormat::Png => {
            let mut cursor = Cursor::new(&mut buf);
            img.write_to(&mut cursor, ImageFormat::Png)
                .map_err(|e| format!("PNG encode error: {e}"))?;
        }
        ExportFormat::WebP => {
            let mut cursor = Cursor::new(&mut buf);
            img.write_to(&mut cursor, ImageFormat::WebP)
                .map_err(|e| format!("WebP encode error: {e}"))?;
        }
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_img() -> DynamicImage {
        let mut rgba = RgbaImage::new(40, 20);
        for y in 0..20 {
            for x in 0..40 {
                rgba.put_pixel(x, y, Rgba([80 + x as u8 * 3, 60 + y as u8 * 5, 140, 255]));
            }
        }
        DynamicImage::ImageRgba8(rgba)
    }

    #[test]
    fn adjustments_and_auto_enhance_run_cleanly() {
        let img = sample_img();
        let params = AdjustParams {
            brightness: 15.0,
            contrast: 20.0,
            saturation: -10.0,
            exposure: 0.25,
            temperature: 10.0,
            tint: -5.0,
            sharpness: 25.0,
            grayscale: false,
        };
        let out = apply_adjustments(&img, &params);
        assert_eq!(out.dimensions(), (40, 20));

        let auto = compute_auto_enhance_params(&img);
        assert!(!auto.is_identity());
    }

    #[test]
    fn straighten_auto_crop_removes_empty_corners() {
        let img = sample_img();
        let cropped = rotate_free(&img, 10.0, true);
        let (cw, ch) = cropped.dimensions();
        assert!(cw < 40 && ch < 20);
        // Corners must remain opaque when auto-cropped
        let rgba = cropped.to_rgba8();
        assert_eq!(rgba.get_pixel(0, 0)[3], 255);
        assert_eq!(rgba.get_pixel(cw - 1, ch - 1)[3], 255);

        let full = rotate_free(&img, 10.0, false);
        assert!(full.width() >= 40 && full.height() >= 20);
    }

    #[test]
    fn markup_primitives_and_censor_work() {
        let mut rgba = sample_img().to_rgba8();
        draw_arrow(&mut rgba, 2.0, 2.0, 30.0, 15.0, 3.0, [255, 0, 0, 255]);
        draw_rect_outline(&mut rgba, 5.0, 5.0, 20.0, 15.0, 2.0, [0, 255, 0, 255]);
        draw_ellipse_outline(&mut rgba, 10.0, 3.0, 35.0, 18.0, 2.0, [0, 0, 255, 255]);
        apply_pixelate_region(&mut rgba, 0.0, 0.0, 12.0, 12.0, 4);
        apply_blur_region(&mut rgba, 20.0, 5.0, 38.0, 18.0, 3.0);
        assert_eq!(rgba.dimensions(), (40, 20));
    }

    #[test]
    fn export_encoding_respects_quality() {
        let img = sample_img();
        let low = encode_export_bytes(&img, ExportFormat::Jpeg, 30, true, None).unwrap();
        let high = encode_export_bytes(&img, ExportFormat::Jpeg, 95, true, None).unwrap();
        assert!(low.len() < high.len());
        let png = encode_export_bytes(&img, ExportFormat::Png, 90, true, None).unwrap();
        assert!(!png.is_empty());
        let webp = encode_export_bytes(&img, ExportFormat::WebP, 90, true, None).unwrap();
        assert!(!webp.is_empty());
    }
}
