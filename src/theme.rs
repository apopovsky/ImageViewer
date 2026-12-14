#![allow(dead_code)]
use eframe::egui::{self, Color32, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2};
use image::DynamicImage;

// ── Studio Pro Darkroom Palette ───────────────────────────────────────────────
pub const BG_CANVAS: Color32 = Color32::from_rgb(19, 19, 22); // #131316
pub const BG_PANEL: Color32 = Color32::from_rgb(27, 27, 32); // #1B1B20
pub const BG_FILMSTRIP: Color32 = Color32::from_rgb(23, 23, 27); // #17171B
pub const BG_STATUS: Color32 = Color32::from_rgb(20, 20, 24); // #141418
pub const BG_CARD: Color32 = Color32::from_rgb(34, 34, 40); // #222228
pub const BG_CONTROL: Color32 = Color32::from_rgb(37, 37, 44); // #25252C
pub const BG_CONTROL_HOVER: Color32 = Color32::from_rgb(48, 48, 58); // #30303A
pub const BG_SEGMENT_TRACK: Color32 = Color32::from_rgb(20, 20, 25); // #141419

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(43, 43, 51); // #2B2B33
pub const BORDER_STRONG: Color32 = Color32::from_rgb(60, 60, 72); // #3C3C48

pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11); // #F59E0B
pub const ACCENT_AMBER_TEXT: Color32 = Color32::from_rgb(251, 191, 36); // #FBBF24
pub const ACCENT_AMBER_FILL: Color32 = Color32::from_rgba_premultiplied(54, 38, 14, 255);
pub const ACCENT_AMBER_STROKE: Color32 = Color32::from_rgb(180, 116, 16);

pub const ACCENT_GREEN: Color32 = Color32::from_rgb(28, 125, 76);
pub const ACCENT_RED: Color32 = Color32::from_rgb(215, 75, 82);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 238, 242);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(164, 168, 180);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(112, 116, 128);

// ── Vector Icons ──────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    FolderOpen,
    SingleView,
    GalleryGrid,
    RotateLeft,
    RotateRight,
    FlipH,
    FlipV,
    Crop,
    Resize,
    OpenWith,
    Copy,
    Info,
    Trash,
    Settings,
    Filmstrip,
    Checkerboard,
    Fullscreen,
    FullscreenExit,
    ChevronLeft,
    ChevronRight,
    ZoomIn,
    ZoomOut,
    Undo,
    Close,
    MapPin,
    Search,
    Sliders,
    Straighten,
    Markup,
    MagicWand,
    OcrText,
    Export,
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.16).clamp(1.25, 1.85), color);
    let thin = Stroke::new((s * 0.13).clamp(1.0, 1.5), color);

    match icon {
        Icon::FolderOpen => {
            let r = Rect::from_center_size(c + Vec2::new(0.0, s * 0.12), Vec2::new(s * 1.5, s * 1.05));
            painter.rect_stroke(r, Rounding::same(2.0), stroke);
            let tab = [
                Pos2::new(r.min.x, r.min.y),
                Pos2::new(r.min.x, r.min.y - s * 0.28),
                Pos2::new(r.min.x + s * 0.58, r.min.y - s * 0.28),
                Pos2::new(r.min.x + s * 0.78, r.min.y),
            ];
            painter.add(egui::Shape::line(tab.to_vec(), stroke));
        }
        Icon::SingleView => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.45, s * 1.15));
            painter.rect_stroke(r, Rounding::same(2.0), stroke);
            painter.circle_filled(Pos2::new(r.min.x + s * 0.42, r.min.y + s * 0.36), s * 0.14, color);
            let mtn = vec![
                Pos2::new(r.min.x + s * 0.15, r.max.y - s * 0.15),
                Pos2::new(r.min.x + s * 0.55, r.center().y + s * 0.05),
                Pos2::new(r.min.x + s * 0.82, r.center().y + s * 0.26),
                Pos2::new(r.max.x - s * 0.40, r.center().y - s * 0.08),
                Pos2::new(r.max.x - s * 0.15, r.max.y - s * 0.15),
            ];
            painter.add(egui::Shape::line(mtn, thin));
        }
        Icon::GalleryGrid => {
            let gap = s * 0.22;
            let cell = s * 0.58;
            for ry in [-1.0_f32, 1.0] {
                for rx in [-1.0_f32, 1.0] {
                    let center = c + Vec2::new(rx * (cell * 0.5 + gap * 0.5), ry * (cell * 0.5 + gap * 0.5));
                    let r = Rect::from_center_size(center, Vec2::splat(cell));
                    painter.rect_stroke(r, Rounding::same(1.5), stroke);
                }
            }
        }
        Icon::RotateLeft => {
            draw_arc(painter, c, s * 0.68, -0.35 * std::f32::consts::PI, 1.25 * std::f32::consts::PI, stroke);
            let tip = c + Vec2::new(-s * 0.48, -s * 0.48);
            painter.line_segment([tip, tip + Vec2::new(s * 0.38, -s * 0.04)], stroke);
            painter.line_segment([tip, tip + Vec2::new(s * 0.04, s * 0.38)], stroke);
        }
        Icon::RotateRight => {
            draw_arc(painter, c, s * 0.68, -0.25 * std::f32::consts::PI, 1.35 * std::f32::consts::PI, stroke);
            let tip = c + Vec2::new(s * 0.48, -s * 0.48);
            painter.line_segment([tip, tip + Vec2::new(-s * 0.38, -s * 0.04)], stroke);
            painter.line_segment([tip, tip + Vec2::new(-s * 0.04, s * 0.38)], stroke);
        }
        Icon::FlipH => {
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.72), Pos2::new(c.x, c.y + s * 0.72)], thin);
            let left = vec![
                Pos2::new(c.x - s * 0.22, c.y - s * 0.52),
                Pos2::new(c.x - s * 0.76, c.y),
                Pos2::new(c.x - s * 0.22, c.y + s * 0.52),
                Pos2::new(c.x - s * 0.22, c.y - s * 0.52),
            ];
            let right = vec![
                Pos2::new(c.x + s * 0.22, c.y - s * 0.52),
                Pos2::new(c.x + s * 0.76, c.y),
                Pos2::new(c.x + s * 0.22, c.y + s * 0.52),
                Pos2::new(c.x + s * 0.22, c.y - s * 0.52),
            ];
            painter.add(egui::Shape::line(left, stroke));
            painter.add(egui::Shape::line(right, stroke));
        }
        Icon::FlipV => {
            painter.line_segment([Pos2::new(c.x - s * 0.72, c.y), Pos2::new(c.x + s * 0.72, c.y)], thin);
            let top = vec![
                Pos2::new(c.x - s * 0.52, c.y - s * 0.22),
                Pos2::new(c.x, c.y - s * 0.76),
                Pos2::new(c.x + s * 0.52, c.y - s * 0.22),
                Pos2::new(c.x - s * 0.52, c.y - s * 0.22),
            ];
            let bot = vec![
                Pos2::new(c.x - s * 0.52, c.y + s * 0.22),
                Pos2::new(c.x, c.y + s * 0.76),
                Pos2::new(c.x + s * 0.52, c.y + s * 0.22),
                Pos2::new(c.x - s * 0.52, c.y + s * 0.22),
            ];
            painter.add(egui::Shape::line(top, stroke));
            painter.add(egui::Shape::line(bot, stroke));
        }
        Icon::Crop => {
            let a = s * 0.48;
            let b = s * 0.78;
            // Left vertical + bottom horizontal
            painter.line_segment([Pos2::new(c.x - a, c.y - b), Pos2::new(c.x - a, c.y + a)], stroke);
            painter.line_segment([Pos2::new(c.x - a, c.y + a), Pos2::new(c.x + b, c.y + a)], stroke);
            // Top horizontal + right vertical
            painter.line_segment([Pos2::new(c.x - b, c.y - a), Pos2::new(c.x + a, c.y - a)], stroke);
            painter.line_segment([Pos2::new(c.x + a, c.y - a), Pos2::new(c.x + a, c.y + b)], stroke);
        }
        Icon::Resize => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.35));
            painter.rect_stroke(r, Rounding::same(2.0), thin);
            let p1 = Pos2::new(r.max.x - s * 0.25, r.min.y + s * 0.25);
            let p2 = Pos2::new(r.min.x + s * 0.25, r.max.y - s * 0.25);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p1, p1 + Vec2::new(-s * 0.34, 0.0)], stroke);
            painter.line_segment([p1, p1 + Vec2::new(0.0, s * 0.34)], stroke);
            painter.line_segment([p2, p2 + Vec2::new(s * 0.34, 0.0)], stroke);
            painter.line_segment([p2, p2 + Vec2::new(0.0, -s * 0.34)], stroke);
        }
        Icon::OpenWith => {
            let r = Rect::from_center_size(c + Vec2::new(-s * 0.08, s * 0.08), Vec2::splat(s * 1.15));
            // Open box (left, bottom, partial top/right)
            painter.line_segment([Pos2::new(r.min.x, r.min.y), Pos2::new(r.min.x, r.max.y)], stroke);
            painter.line_segment([Pos2::new(r.min.x, r.max.y), Pos2::new(r.max.x, r.max.y)], stroke);
            painter.line_segment([Pos2::new(r.max.x, r.max.y), Pos2::new(r.max.x, r.center().y)], stroke);
            painter.line_segment([Pos2::new(r.min.x, r.min.y), Pos2::new(r.center().x, r.min.y)], stroke);
            let tip = Pos2::new(c.x + s * 0.68, c.y - s * 0.68);
            painter.line_segment([c - Vec2::new(s * 0.05, -s * 0.05), tip], stroke);
            painter.line_segment([tip, tip + Vec2::new(-s * 0.42, 0.0)], stroke);
            painter.line_segment([tip, tip + Vec2::new(0.0, s * 0.42)], stroke);
        }
        Icon::Copy => {
            let front = Rect::from_center_size(c + Vec2::new(s * 0.16, s * 0.16), Vec2::new(s * 0.96, s * 1.1));
            let back = Rect::from_center_size(c + Vec2::new(-s * 0.18, -s * 0.18), Vec2::new(s * 0.96, s * 1.1));
            painter.rect_stroke(front, Rounding::same(2.0), stroke);
            painter.line_segment([Pos2::new(back.min.x, back.max.y - s * 0.2), Pos2::new(back.min.x, back.min.y)], stroke);
            painter.line_segment([Pos2::new(back.min.x, back.min.y), Pos2::new(back.max.x - s * 0.2, back.min.y)], stroke);
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.72, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.30), s * 0.10, color);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.04), Pos2::new(c.x, c.y + s * 0.38)], stroke);
        }
        Icon::Trash => {
            let y_top = c.y - s * 0.44;
            painter.line_segment([Pos2::new(c.x - s * 0.64, y_top), Pos2::new(c.x + s * 0.64, y_top)], stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.26, y_top - s * 0.22), Pos2::new(c.x + s * 0.26, y_top - s * 0.22)], stroke);
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.48, y_top),
                Pos2::new(c.x + s * 0.48, c.y + s * 0.68),
            );
            painter.rect_stroke(body, Rounding::same(1.5), stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.18, y_top + s * 0.22), Pos2::new(c.x - s * 0.18, c.y + s * 0.46)], thin);
            painter.line_segment([Pos2::new(c.x + s * 0.18, y_top + s * 0.22), Pos2::new(c.x + s * 0.18, c.y + s * 0.46)], thin);
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.34, stroke);
            let outer = s * 0.72;
            let inner = s * 0.54;
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let dir = Vec2::new(ang.cos(), ang.sin());
                painter.line_segment([c + dir * inner, c + dir * outer], stroke);
            }
        }
        Icon::Filmstrip => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.55, s * 1.10));
            painter.rect_stroke(r, Rounding::same(2.0), stroke);
            let x1 = r.min.x + r.width() / 3.0;
            let x2 = r.min.x + 2.0 * r.width() / 3.0;
            painter.line_segment([Pos2::new(x1, r.min.y), Pos2::new(x1, r.max.y)], thin);
            painter.line_segment([Pos2::new(x2, r.min.y), Pos2::new(x2, r.max.y)], thin);
        }
        Icon::Checkerboard => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 1.32));
            painter.rect_stroke(r, Rounding::same(2.0), thin);
            let half = r.width() * 0.5;
            painter.rect_filled(Rect::from_min_size(r.min, Vec2::splat(half)), 0.0, color);
            painter.rect_filled(Rect::from_min_size(r.center(), Vec2::splat(half)), 0.0, color);
        }
        Icon::Fullscreen => {
            let a = s * 0.68;
            let b = s * 0.26;
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = c + Vec2::new(sx * a, sy * a);
                painter.line_segment([corner, corner + Vec2::new(-sx * b, 0.0)], stroke);
                painter.line_segment([corner, corner + Vec2::new(0.0, -sy * b)], stroke);
            }
        }
        Icon::FullscreenExit => {
            let a = s * 0.26;
            let b = s * 0.68;
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = c + Vec2::new(sx * a, sy * a);
                painter.line_segment([corner, Pos2::new(c.x + sx * b, corner.y)], stroke);
                painter.line_segment([corner, Pos2::new(corner.x, c.y + sy * b)], stroke);
            }
        }
        Icon::ChevronLeft => {
            let pts = vec![
                Pos2::new(c.x + s * 0.24, c.y - s * 0.54),
                Pos2::new(c.x - s * 0.28, c.y),
                Pos2::new(c.x + s * 0.24, c.y + s * 0.54),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::ChevronRight => {
            let pts = vec![
                Pos2::new(c.x - s * 0.24, c.y - s * 0.54),
                Pos2::new(c.x + s * 0.28, c.y),
                Pos2::new(c.x - s * 0.24, c.y + s * 0.54),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::ZoomIn => {
            painter.line_segment([Pos2::new(c.x - s * 0.55, c.y), Pos2::new(c.x + s * 0.55, c.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.55), Pos2::new(c.x, c.y + s * 0.55)], stroke);
        }
        Icon::ZoomOut => {
            painter.line_segment([Pos2::new(c.x - s * 0.55, c.y), Pos2::new(c.x + s * 0.55, c.y)], stroke);
        }
        Icon::Undo => {
            draw_arc(painter, c + Vec2::new(0.0, s * 0.08), s * 0.56, -0.8 * std::f32::consts::PI, 0.35 * std::f32::consts::PI, stroke);
            let tip = c + Vec2::new(-s * 0.55, -s * 0.24);
            painter.line_segment([tip, tip + Vec2::new(s * 0.36, -s * 0.14)], stroke);
            painter.line_segment([tip, tip + Vec2::new(s * 0.10, s * 0.36)], stroke);
        }
        Icon::Close => {
            let a = s * 0.52;
            painter.line_segment([c + Vec2::new(-a, -a), c + Vec2::new(a, a)], stroke);
            painter.line_segment([c + Vec2::new(a, -a), c + Vec2::new(-a, a)], stroke);
        }
        Icon::MapPin => {
            painter.circle_stroke(c + Vec2::new(0.0, -s * 0.20), s * 0.42, stroke);
            painter.circle_filled(c + Vec2::new(0.0, -s * 0.20), s * 0.13, color);
            let tip = Pos2::new(c.x, c.y + s * 0.72);
            painter.line_segment([c + Vec2::new(-s * 0.36, 0.0), tip], stroke);
            painter.line_segment([c + Vec2::new(s * 0.36, 0.0), tip], stroke);
        }
        Icon::Search => {
            let cc = c + Vec2::new(-s * 0.14, -s * 0.14);
            painter.circle_stroke(cc, s * 0.46, stroke);
            painter.line_segment([cc + Vec2::new(s * 0.33, s * 0.33), c + Vec2::new(s * 0.68, s * 0.68)], stroke);
        }
        Icon::Sliders => {
            for (dy, knob_x) in [(-s * 0.46, -s * 0.22), (0.0, s * 0.28), (s * 0.46, -s * 0.08)] {
                painter.line_segment(
                    [Pos2::new(c.x - s * 0.72, c.y + dy), Pos2::new(c.x + s * 0.72, c.y + dy)],
                    thin,
                );
                painter.circle_filled(Pos2::new(c.x + knob_x, c.y + dy), s * 0.17, color);
            }
        }
        Icon::Straighten => {
            let r = Rect::from_center_size(c, Vec2::new(s * 1.45, s * 0.92));
            painter.rect_stroke(r, Rounding::same(2.0), stroke);
            painter.line_segment([Pos2::new(c.x - s * 0.62, c.y), Pos2::new(c.x + s * 0.62, c.y)], thin);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.25), Pos2::new(c.x, c.y + s * 0.25)], thin);
        }
        Icon::Markup => {
            // Diagonal pencil
            let p1 = c + Vec2::new(-s * 0.56, s * 0.56);
            let p2 = c + Vec2::new(s * 0.46, -s * 0.46);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p1, p1 + Vec2::new(s * 0.32, -s * 0.06)], thin);
            painter.line_segment([p1, p1 + Vec2::new(s * 0.06, -s * 0.32)], thin);
            painter.circle_filled(p2, s * 0.14, color);
        }
        Icon::MagicWand => {
            painter.line_segment([c + Vec2::new(-s * 0.62, s * 0.62), c + Vec2::new(s * 0.26, -s * 0.26)], stroke);
            let sp = c + Vec2::new(s * 0.42, -s * 0.42);
            painter.line_segment([sp + Vec2::new(0.0, -s * 0.30), sp + Vec2::new(0.0, s * 0.30)], thin);
            painter.line_segment([sp + Vec2::new(-s * 0.30, 0.0), sp + Vec2::new(s * 0.30, 0.0)], thin);
            painter.circle_filled(c + Vec2::new(-s * 0.25, -s * 0.48), s * 0.10, color);
        }
        Icon::OcrText => {
            let b = s * 0.68;
            let k = s * 0.28;
            // Corner brackets
            for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = c + Vec2::new(sx * b, sy * b);
                painter.line_segment([corner, corner + Vec2::new(-sx * k, 0.0)], thin);
                painter.line_segment([corner, corner + Vec2::new(0.0, -sy * k)], thin);
            }
            // "T" inside
            painter.line_segment([Pos2::new(c.x - s * 0.34, c.y - s * 0.28), Pos2::new(c.x + s * 0.34, c.y - s * 0.28)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.28), Pos2::new(c.x, c.y + s * 0.38)], stroke);
        }
        Icon::Export => {
            let box_r = Rect::from_min_max(
                Pos2::new(c.x - s * 0.62, c.y - s * 0.05),
                Pos2::new(c.x + s * 0.62, c.y + s * 0.68),
            );
            painter.line_segment([Pos2::new(box_r.min.x, box_r.min.y), Pos2::new(box_r.min.x, box_r.max.y)], stroke);
            painter.line_segment([Pos2::new(box_r.min.x, box_r.max.y), Pos2::new(box_r.max.x, box_r.max.y)], stroke);
            painter.line_segment([Pos2::new(box_r.max.x, box_r.max.y), Pos2::new(box_r.max.x, box_r.min.y)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y + s * 0.28), Pos2::new(c.x, c.y - s * 0.66)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.66), Pos2::new(c.x - s * 0.28, c.y - s * 0.36)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - s * 0.66), Pos2::new(c.x + s * 0.28, c.y - s * 0.36)], stroke);
        }
    }
}

fn draw_arc(painter: &egui::Painter, center: Pos2, radius: f32, start_rad: f32, end_rad: f32, stroke: Stroke) {
    let steps = 16;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_rad + (end_rad - start_rad) * t;
        pts.push(center + Vec2::new(a.cos() * radius, a.sin() * radius));
    }
    painter.add(egui::Shape::line(pts, stroke));
}

// ── Studio Pro Custom Widgets ─────────────────────────────────────────────────

/// Crisp icon-only toolbar button (borderless by default, rounded hover/active state)
pub fn icon_button(ui: &mut Ui, icon: Icon, size: Vec2, active: bool, danger: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = if active {
            ACCENT_AMBER_FILL
        } else if hovered {
            if danger {
                Color32::from_rgba_unmultiplied(215, 75, 82, 42)
            } else {
                BG_CONTROL_HOVER
            }
        } else {
            Color32::TRANSPARENT
        };
        let fg = if active {
            ACCENT_AMBER_TEXT
        } else if hovered && danger {
            Color32::from_rgb(248, 130, 136)
        } else if hovered {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };

        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
        }
        if active {
            ui.painter().rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, ACCENT_AMBER_STROKE));
        }

        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
        paint_icon(ui.painter(), icon_rect, icon, fg);
    }
    resp
}

/// Crisp icon + label toolbar button (with optional amber active underline/pill)
pub fn icon_label_button(ui: &mut Ui, icon: Icon, label: &str, height: f32, active: bool, outlined: bool) -> Response {
    let font = egui::FontId::proportional(13.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, TEXT_PRIMARY);
    let pad_x = 10.0;
    let icon_w = 15.0;
    let gap = 7.0;
    let total_w = pad_x + icon_w + gap + galley.size().x + pad_x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::click());

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let bg = if active {
            ACCENT_AMBER_FILL
        } else if hovered {
            BG_CONTROL_HOVER
        } else if outlined {
            BG_CONTROL
        } else {
            Color32::TRANSPARENT
        };

        let stroke = if active {
            Stroke::new(1.0_f32, ACCENT_AMBER_STROKE)
        } else if outlined {
            Stroke::new(1.0_f32, if hovered { BORDER_STRONG } else { BORDER_SUBTLE })
        } else {
            Stroke::NONE
        };

        let fg = if active {
            ACCENT_AMBER_TEXT
        } else if hovered {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };

        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
        }
        if stroke != Stroke::NONE {
            ui.painter().rect_stroke(rect, Rounding::same(6.0), stroke);
        }
        if active {
            // Subtle warm amber bottom accent line like Studio Pro
            let y = rect.max.y - 1.5;
            ui.painter().line_segment(
                [Pos2::new(rect.min.x + 8.0, y), Pos2::new(rect.max.x - 8.0, y)],
                Stroke::new(2.0_f32, ACCENT_AMBER),
            );
        }

        let icon_center = Pos2::new(rect.min.x + pad_x + icon_w * 0.5, rect.center().y);
        paint_icon(ui.painter(), Rect::from_center_size(icon_center, Vec2::splat(icon_w)), icon, fg);

        let text_pos = Pos2::new(
            rect.min.x + pad_x + icon_w + gap,
            rect.center().y - galley.size().y * 0.5,
        );
        ui.painter().galley(text_pos, galley, fg);
    }
    resp
}

/// Custom amber-accented logarithmic zoom slider matching Studio Pro
pub fn amber_zoom_slider(ui: &mut Ui, value: &mut f32, min: f32, max: f32, width: f32) -> Response {
    let height = 22.0;
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());

    let log_min = min.ln();
    let log_max = max.ln();
    let pad = 6.0;
    let track_min_x = rect.min.x + pad;
    let track_max_x = rect.max.x - pad;
    let track_w = (track_max_x - track_min_x).max(1.0);

    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_min_x) / track_w).clamp(0.0, 1.0);
            let new_val = (log_min + t * (log_max - log_min)).exp().clamp(min, max);
            if (*value - new_val).abs() > 1e-4 {
                *value = new_val;
                resp.mark_changed();
            }
        }
    }

    if ui.is_rect_visible(rect) {
        let t = (((*value).clamp(min, max).ln() - log_min) / (log_max - log_min)).clamp(0.0, 1.0);
        let cy = rect.center().y;
        let thumb_x = track_min_x + t * track_w;

        // Track background
        let bg_track = Rect::from_min_max(Pos2::new(track_min_x, cy - 2.0), Pos2::new(track_max_x, cy + 2.0));
        ui.painter().rect_filled(bg_track, Rounding::same(2.0), Color32::from_rgb(52, 52, 62));

        // Active amber fill
        let fill_track = Rect::from_min_max(Pos2::new(track_min_x, cy - 2.0), Pos2::new(thumb_x, cy + 2.0));
        ui.painter().rect_filled(fill_track, Rounding::same(2.0), ACCENT_AMBER);

        // Thumb circle
        let radius = if resp.hovered() || resp.dragged() { 6.0 } else { 5.0 };
        ui.painter().circle_filled(Pos2::new(thumb_x, cy), radius, ACCENT_AMBER_TEXT);
        ui.painter().circle_stroke(Pos2::new(thumb_x, cy), radius, Stroke::new(1.0_f32, BG_STATUS));
    }

    resp
}

/// Draw a sleek Studio Pro section card container
pub fn studio_card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::none()
        .fill(BG_CARD)
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(10.0))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Small uppercase section label inside a Studio Pro card
pub fn card_header(ui: &mut Ui, title: &str) {
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .size(10.5)
            .strong()
            .color(TEXT_MUTED),
    );
    ui.add_space(4.0);
}

/// Pill badge (for Exposure values, Format tags, etc.)
pub fn pill_badge(ui: &mut Ui, text: &str, highlight: bool) {
    let (bg, border, fg) = if highlight {
        (ACCENT_AMBER_FILL, ACCENT_AMBER_STROKE, ACCENT_AMBER_TEXT)
    } else {
        (BG_CONTROL, BORDER_SUBTLE, TEXT_PRIMARY)
    };
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(5.0))
        .inner_margin(egui::Margin::symmetric(7.0, 2.5))
        .stroke(Stroke::new(1.0_f32, border))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(egui::RichText::new(text).size(11.5).color(fg))
                    .wrap_mode(egui::TextWrapMode::Extend),
            );
        });
}

// ── Live RGB Histogram ────────────────────────────────────────────────────────
#[derive(Clone)]
pub struct RgbHistogram {
    pub r: [f32; 64],
    pub g: [f32; 64],
    pub b: [f32; 64],
}

impl RgbHistogram {
    pub fn from_image(img: &DynamicImage) -> Self {
        let mut r_bins = [0u32; 64];
        let mut g_bins = [0u32; 64];
        let mut b_bins = [0u32; 64];

        let rgb = img.to_rgb8();
        let raw = rgb.as_raw();
        let total_pixels = (raw.len() / 3).max(1);
        // Sample up to ~60,000 pixels evenly for instant O(1) histogram calculation
        let stride = (total_pixels / 60_000).max(1);

        let mut i = 0usize;
        while i < total_pixels {
            let off = i * 3;
            r_bins[(raw[off] >> 2) as usize] += 1;
            g_bins[(raw[off + 1] >> 2) as usize] += 1;
            b_bins[(raw[off + 2] >> 2) as usize] += 1;
            i += stride;
        }

        // Ignore extreme 0 and 63 clipping spikes when normalizing so midtones stay readable
        let mut peak = 1u32;
        for idx in 1..63 {
            peak = peak.max(r_bins[idx]).max(g_bins[idx]).max(b_bins[idx]);
        }
        if peak <= 1 {
            for idx in 0..64 {
                peak = peak.max(r_bins[idx]).max(g_bins[idx]).max(b_bins[idx]);
            }
        }
        let peak_f = peak.max(1) as f32;

        let mut r = [0.0f32; 64];
        let mut g = [0.0f32; 64];
        let mut b = [0.0f32; 64];
        for idx in 0..64 {
            r[idx] = (r_bins[idx] as f32 / peak_f).min(1.0);
            g[idx] = (g_bins[idx] as f32 / peak_f).min(1.0);
            b[idx] = (b_bins[idx] as f32 / peak_f).min(1.0);
        }

        Self { r, g, b }
    }

    pub fn paint(&self, ui: &mut Ui, height: f32) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, Rounding::same(6.0), BG_STATUS);
        painter.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, BORDER_SUBTLE));

        // Subtle vertical quartile grid lines
        for q in 1..4 {
            let x = rect.min.x + rect.width() * (q as f32 / 4.0);
            painter.line_segment(
                [Pos2::new(x, rect.min.y + 4.0), Pos2::new(x, rect.max.y - 4.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 10)),
            );
        }

        let inner = rect.shrink2(Vec2::new(4.0, 5.0));
        let draw_channel = |bins: &[f32; 64], fill: Color32, line: Color32| {
            let mut pts = Vec::with_capacity(64);
            for (i, &v) in bins.iter().enumerate() {
                let x = inner.min.x + (i as f32 / 63.0) * inner.width();
                let y = inner.max.y - v * inner.height();
                pts.push(Pos2::new(x, y));
            }
            // Subtle vertical fill bars
            let bar_w = (inner.width() / 64.0).max(1.5);
            for p in &pts {
                let bar = Rect::from_min_max(Pos2::new(p.x - bar_w * 0.5, p.y), Pos2::new(p.x + bar_w * 0.5, inner.max.y));
                painter.rect_filled(bar, 0.0, fill);
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, line)));
        };

        draw_channel(
            &self.b,
            Color32::from_rgba_unmultiplied(59, 130, 246, 42),
            Color32::from_rgba_unmultiplied(96, 165, 250, 200),
        );
        draw_channel(
            &self.g,
            Color32::from_rgba_unmultiplied(34, 197, 94, 42),
            Color32::from_rgba_unmultiplied(74, 222, 128, 200),
        );
        draw_channel(
            &self.r,
            Color32::from_rgba_unmultiplied(239, 68, 68, 42),
            Color32::from_rgba_unmultiplied(248, 113, 113, 210),
        );
    }
}
