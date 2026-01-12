use egui::{Color32, Painter, Pos2, Stroke, Vec2};

pub struct PreviewLine {
    pub start: Pos2,
    pub end: Pos2,
    pub color: Color32,
    pub dashed: bool,
}

impl PreviewLine {
    pub fn new(start: Pos2, end: Pos2, color: Color32, dashed: bool) -> Self {
        Self { start, end, color, dashed }
    }

    pub fn render(&self, painter: &Painter) {
        if self.dashed {
            self.render_dashed_line(painter);
        } else {
            let stroke = Stroke::new(2.0, self.color);
            painter.line_segment([self.start, self.end], stroke);
        }
    }

    fn render_dashed_line(&self, painter: &Painter) {
        let stroke = Stroke::new(2.0, self.color);
        let dash_length = 5.0;
        let gap_length = 5.0;

        let direction = self.end - self.start;
        let length = direction.length();
        let unit_direction = direction / length;

        let mut current_pos = self.start;
        let mut remaining_length = length;
        let mut draw_dash = true;

        while remaining_length > 0.0 {
            let segment_length = if draw_dash { dash_length } else { gap_length };
            let actual_length = if segment_length < remaining_length { segment_length } else { remaining_length };

            if draw_dash {
                let end_pos = current_pos + unit_direction * actual_length;
                painter.line_segment([current_pos, end_pos], stroke);
            }

            current_pos += unit_direction * actual_length;
            remaining_length -= actual_length;
            draw_dash = !draw_dash;
        }
    }
}
