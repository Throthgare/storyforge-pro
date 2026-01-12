use egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::PI;

/// Apply hover glow to a rect (multi-ring shadow).
pub fn apply_hover_glow(painter: &egui::Painter, rect: Rect, base_color: Color32, intensity: f32) {
    let radius = rect.width().min(rect.height()) / 2.0 + 8.0;
    for i in 0..3 {
        let ring_radius = radius + (i as f32 * 4.0);
        let alpha = (intensity * (4.0 - i as f32) / 4.0) as u8;
        painter.circle_stroke(
            rect.center(),
            ring_radius,
            Stroke::new(2.0, Color32::from_rgba_premultiplied(base_color.r(), base_color.g(), base_color.b(), alpha)),
        );
    }
}

/// Pulsing selection outline (sin-wave animation).
pub fn apply_selection_pulse(painter: &egui::Painter, rect: Rect, color: Color32, time: f32) {
    let pulse = ((time * 0.005).sin() + 1.0) / 2.0;  // 0–1
    let intensity = 100.0 + (pulse * 80.0);
    let stroke_color = Color32::from_rgb(intensity as u8, intensity as u8, intensity as u8);
    painter.rect_stroke(rect.expand(2.0), 4.0, Stroke::new(3.0, stroke_color));
}

/// Render badges (e.g., status dot, progress arc).
pub fn render_status_badge(painter: &egui::Painter, pos: Pos2, status: &str) {
    let color = match status {
        "pending" => Color32::GRAY,
        "in_progress" => Color32::YELLOW,
        "completed" => Color32::GREEN,
        _ => Color32::LIGHT_GRAY,
    };
    painter.circle_filled(pos, 6.0, color);
}

pub fn render_progress_arc(painter: &egui::Painter, center: Pos2, radius: f32, progress: f32, color: Color32) {
    let start_angle = PI / 2.0;
    let end_angle = start_angle - (progress * 2.0 * PI);

    let points: Vec<Pos2> = (0..=20).map(|i| {
        let t = i as f32 / 20.0;
        let angle = start_angle + t * (end_angle - start_angle);
        center + Vec2::new(radius * angle.cos(), -radius * angle.sin())
    }).collect();

    painter.add(Shape::line(points, Stroke::new(3.0, color)));
}
