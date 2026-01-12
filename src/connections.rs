use egui::{Color32, Pos2, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use uuid::Uuid;

/// Represents a connection between two chapter nodes
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Connection {
    pub id: Uuid,
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub style: ConnectionStyle,
    pub color: Color32,
    pub thickness: f32,
    pub show_arrow: bool,
    pub hovered: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ConnectionStyle {
    Straight,
    Curved,
    Dashed,
}

impl Default for Connection {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            source_id: Uuid::nil(),
            target_id: Uuid::nil(),
            style: ConnectionStyle::Curved,
            color: Color32::GRAY,
            thickness: 2.0,
            show_arrow: true,
            hovered: false,
            selected: false,
        }
    }
}

impl Connection {
    pub fn new(source_id: Uuid, target_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            source_id,
            target_id,
            style: ConnectionStyle::Curved,
            color: Color32::GRAY,
            thickness: 2.0,
            show_arrow: true,
            hovered: false,
            selected: false,
        }
    }

    pub fn render(&self, painter: &egui::Painter, start: Pos2, end: Pos2, zoom: f32) {
        let mut thickness = self.thickness * zoom;
        if self.hovered {
            thickness *= 1.5;
        }
        if self.selected {
            thickness *= 1.25;
        }

        let stroke = Stroke::new(thickness, self.color);

        // Draw line/path
        match self.style {
            ConnectionStyle::Curved => {
                // Simple curved line using quadratic bezier approximation
                let mid = (start + end.to_vec2()) / 2.0;
                let control = mid + Vec2::new((end.y - start.y) * 0.2, (start.x - end.x) * 0.2);
                let control_pos = Pos2::new(control.x, control.y);

                // Generate points along the quadratic bezier curve
                let mut points = Vec::new();
                for i in 0..=20 {
                    let t = i as f32 / 20.0;
                    let x = (1.0 - t).powi(2) * start.x + 2.0 * (1.0 - t) * t * control_pos.x + t.powi(2) * end.x;
                    let y = (1.0 - t).powi(2) * start.y + 2.0 * (1.0 - t) * t * control_pos.y + t.powi(2) * end.y;
                    points.push(Pos2::new(x, y));
                }

                painter.add(Shape::line(points, stroke));
            }
            ConnectionStyle::Straight => {
                painter.line_segment([start, end], stroke);
            }
            ConnectionStyle::Dashed => {
                // Simple dashed line implementation
                let dash_length = 10.0;
                let gap_length = 5.0;
                let total_length = (end - start).length();
                let direction = (end - start).normalized();
                let pattern_length = dash_length + gap_length;

                let mut current_pos = start;
                let mut remaining_length = total_length;

                while remaining_length > 0.0 {
                    let segment_length = remaining_length.min(dash_length);
                    let segment_end = current_pos + direction * segment_length;
                    painter.line_segment([current_pos, segment_end], stroke);
                    current_pos += direction * pattern_length;
                    remaining_length -= pattern_length;
                }
            }
        }

        // Add arrows if enabled
        if self.show_arrow {
            let angle = (end - start).angle();
            let arrow_points = [
                end,
                end - Vec2::angled(angle - PI / 6.0) * 15.0,
                end - Vec2::angled(angle + PI / 6.0) * 15.0,
            ];
            painter.add(Shape::convex_polygon(arrow_points.to_vec(), self.color, Stroke::NONE));
        }
    }
}

// Basic connection manager for simple operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionManager {
    pub connections: Vec<Connection>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Vec::new(),
        }
    }

    pub fn add_connection(&mut self, connection: Connection) {
        self.connections.push(connection);
    }

    pub fn remove_connection(&mut self, connection_id: Uuid) {
        self.connections.retain(|c| c.id != connection_id);
    }

    pub fn get_connections_for_node(&self, node_id: Uuid) -> Vec<&Connection> {
        self.connections
            .iter()
            .filter(|c| c.source_id == node_id || c.target_id == node_id)
            .collect()
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_creation() {
        let source_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let connection = Connection::new(source_id, target_id);

        assert_eq!(connection.source_id, source_id);
        assert_eq!(connection.target_id, target_id);
        assert_eq!(connection.style, ConnectionStyle::Curved);
        assert_eq!(connection.thickness, 2.0);
    }

    #[test]
    fn test_connection_manager() {
        let mut manager = ConnectionManager::new();
        let source_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        let connection = Connection::new(source_id, target_id);

        manager.add_connection(connection.clone());
        assert_eq!(manager.connections.len(), 1);

        let found_connections = manager.get_connections_for_node(source_id);
        assert_eq!(found_connections.len(), 1);
        assert_eq!(found_connections[0].id, connection.id);
    }
}
