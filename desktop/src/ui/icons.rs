//! Crisp, uniform-stroke (`1.5px`) vector painter icons for HungerStrike.
//!
//! Replaces raw Unicode arrows/bullets/symbols so every icon renders identically
//! across Windows, macOS, and Linux with zero missing-glyph (`?`) tofu fallbacks.

use std::f32::consts::TAU;

use bevy_egui::egui::{self, pos2, vec2, Color32, Pos2, Rect, Stroke, Vec2};

/// Available vector icons rendered via egui's tessellated painter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    OrbitLeft,
    OrbitRight,
    ZoomIn,
    ZoomOut,
    ResetView,
    Plus,
    Minus,
    Check,
    Alert,
    Info,
    Keyboard,
    Copy,
    Folder,
    ArrowRight,
}

/// Draw `icon` centered inside `rect` using `color` and a uniform stroke weight.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let r = (rect.width().min(rect.height()) * 0.42).max(3.0);
    let stroke = Stroke::new(1.6_f32, color);
    let thin = Stroke::new(1.4_f32, color);

    match icon {
        Icon::OrbitLeft => {
            paint_arc(painter, center, r * 0.86, -0.35, 4.35, stroke, false);
            let tip = arc_point(center, r * 0.86, 4.35, false);
            painter.line_segment([tip, tip + vec2(r * 0.45, -r * 0.16)], stroke);
            painter.line_segment([tip, tip + vec2(r * 0.08, -r * 0.48)], stroke);
        }
        Icon::OrbitRight => {
            // Exact horizontal mirror of OrbitLeft so both orbit arrows are symmetric.
            paint_arc(painter, center, r * 0.86, -0.35, 4.35, stroke, true);
            let tip = arc_point(center, r * 0.86, 4.35, true);
            painter.line_segment([tip, tip + vec2(-r * 0.45, -r * 0.16)], stroke);
            painter.line_segment([tip, tip + vec2(-r * 0.08, -r * 0.48)], stroke);
        }
        Icon::ZoomIn => {
            let lens_center = center + vec2(-r * 0.16, -r * 0.16);
            let lens_r = r * 0.62;
            painter.circle_stroke(lens_center, lens_r, stroke);
            let handle_start = lens_center + vec2(lens_r * 0.72, lens_r * 0.72);
            let handle_end = center + vec2(r * 0.88, r * 0.88);
            painter.line_segment([handle_start, handle_end], stroke);
            let arm = lens_r * 0.48;
            painter.line_segment(
                [lens_center - vec2(arm, 0.0), lens_center + vec2(arm, 0.0)],
                thin,
            );
            painter.line_segment(
                [lens_center - vec2(0.0, arm), lens_center + vec2(0.0, arm)],
                thin,
            );
        }
        Icon::ZoomOut => {
            let lens_center = center + vec2(-r * 0.16, -r * 0.16);
            let lens_r = r * 0.62;
            painter.circle_stroke(lens_center, lens_r, stroke);
            let handle_start = lens_center + vec2(lens_r * 0.72, lens_r * 0.72);
            let handle_end = center + vec2(r * 0.88, r * 0.88);
            painter.line_segment([handle_start, handle_end], stroke);
            let arm = lens_r * 0.48;
            painter.line_segment(
                [lens_center - vec2(arm, 0.0), lens_center + vec2(arm, 0.0)],
                thin,
            );
        }
        Icon::ResetView => {
            // Crisp viewfinder corners + center dot
            let d = r * 0.82;
            let leg = r * 0.36;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = center + vec2(sx * d, sy * d);
                painter.line_segment([corner, corner + vec2(-sx * leg, 0.0)], stroke);
                painter.line_segment([corner, corner + vec2(0.0, -sy * leg)], stroke);
            }
            painter.circle_filled(center, (r * 0.20).max(1.5), color);
        }
        Icon::Plus => {
            let arm = r * 0.72;
            painter.line_segment([center - vec2(arm, 0.0), center + vec2(arm, 0.0)], stroke);
            painter.line_segment([center - vec2(0.0, arm), center + vec2(0.0, arm)], stroke);
        }
        Icon::Minus => {
            let arm = r * 0.72;
            painter.line_segment([center - vec2(arm, 0.0), center + vec2(arm, 0.0)], stroke);
        }
        Icon::Check => {
            let a = center + vec2(-r * 0.68, r * 0.05);
            let b = center + vec2(-r * 0.16, r * 0.56);
            let c = center + vec2(r * 0.72, -r * 0.52);
            painter.line_segment([a, b], stroke);
            painter.line_segment([b, c], stroke);
        }
        Icon::Alert => {
            let top = center + vec2(0.0, -r * 0.82);
            let left = center + vec2(-r * 0.84, r * 0.70);
            let right = center + vec2(r * 0.84, r * 0.70);
            painter.line_segment([top, right], stroke);
            painter.line_segment([right, left], stroke);
            painter.line_segment([left, top], stroke);
            painter.line_segment(
                [center + vec2(0.0, -r * 0.26), center + vec2(0.0, r * 0.20)],
                thin,
            );
            painter.circle_filled(center + vec2(0.0, r * 0.44), 1.3, color);
        }
        Icon::Info => {
            painter.circle_stroke(center, r * 0.84, stroke);
            painter.circle_filled(center + vec2(0.0, -r * 0.34), 1.3, color);
            painter.line_segment(
                [center + vec2(0.0, -r * 0.04), center + vec2(0.0, r * 0.42)],
                thin,
            );
        }
        Icon::Keyboard => {
            let box_rect = Rect::from_center_size(center, vec2(r * 1.9, r * 1.3));
            painter.rect_stroke(box_rect, 2.0, thin, egui::StrokeKind::Inside);
            for dx in [-0.46, 0.0, 0.46] {
                painter.circle_filled(center + vec2(dx * r, -r * 0.22), 1.1, color);
            }
            painter.line_segment(
                [
                    center + vec2(-r * 0.45, r * 0.26),
                    center + vec2(r * 0.45, r * 0.26),
                ],
                thin,
            );
        }
        Icon::Copy => {
            let front =
                Rect::from_center_size(center + vec2(r * 0.16, r * 0.16), vec2(r * 1.1, r * 1.25));
            painter.rect_stroke(front, 1.5, thin, egui::StrokeKind::Inside);
            let back_min = center + vec2(-r * 0.72, -r * 0.78);
            painter.line_segment([back_min, back_min + vec2(r * 0.95, 0.0)], thin);
            painter.line_segment([back_min, back_min + vec2(0.0, r * 1.10)], thin);
        }
        Icon::Folder => {
            let left = center.x - r * 0.82;
            let right = center.x + r * 0.82;
            let top = center.y - r * 0.62;
            let mid = center.y - r * 0.34;
            let bottom = center.y + r * 0.68;
            let pts = [
                pos2(left, bottom),
                pos2(left, top),
                pos2(center.x - r * 0.18, top),
                pos2(center.x, mid),
                pos2(right, mid),
                pos2(right, bottom),
                pos2(left, bottom),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), thin));
        }
        Icon::ArrowRight => {
            let l = center - vec2(r * 0.70, 0.0);
            let tip = center + vec2(r * 0.70, 0.0);
            painter.line_segment([l, tip], stroke);
            painter.line_segment([tip, tip + vec2(-r * 0.42, -r * 0.40)], stroke);
            painter.line_segment([tip, tip + vec2(-r * 0.42, r * 0.40)], stroke);
        }
    }
}

/// Allocate an inline square icon in `ui` and paint it.
pub fn inline(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint(ui.painter(), rect, icon, color);
    response
}

/// Draw a small solid circular status indicator (replaces raw Unicode `●` / `•`).
pub fn status_dot(ui: &mut egui::Ui, radius: f32, color: Color32) {
    let size = (radius * 2.0 + 4.0).max(8.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

/// Draw a rounded color legend swatch (replaces raw Unicode `■`).
pub fn legend_swatch(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter().rect_filled(rect, 2.5, color);
}

fn arc_point(center: Pos2, radius: f32, angle: f32, mirror_x: bool) -> Pos2 {
    let dx = radius * angle.cos();
    let x = if mirror_x {
        center.x - dx
    } else {
        center.x + dx
    };
    pos2(x, center.y + radius * angle.sin())
}

fn paint_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_rad: f32,
    end_rad: f32,
    stroke: Stroke,
    mirror_x: bool,
) {
    let steps = 16;
    let span = end_rad - start_rad;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let angle = (start_rad + span * t) % TAU;
        points.push(arc_point(center, radius, angle, mirror_x));
    }
    painter.add(egui::Shape::line(points, stroke));
}
