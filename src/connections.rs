use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStyle {
    pub name: String,
    pub line_style: LineStyle,
    pub default_color: String,
    pub default_width: f32,
    pub supports_animation: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineStyle {
    Straight,
    Curved,
    Dashed,
    Dotted,
    Animated,
}

impl LineStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            LineStyle::Straight => "straight",
            LineStyle::Curved => "curved",
            LineStyle::Dashed => "dashed",
            LineStyle::Dotted => "dotted",
            LineStyle::Animated => "animated",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "straight" => Some(LineStyle::Straight),
            "curved" => Some(LineStyle::Curved),
            "dashed" => Some(LineStyle::Dashed),
            "dotted" => Some(LineStyle::Dotted),
            "animated" => Some(LineStyle::Animated),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionRenderer {
    pub styles: Vec<ConnectionStyle>,
    pub animation_speed: f32,
    pub dash_length: f32,
    pub gap_length: f32,
}

impl ConnectionRenderer {
    pub fn new() -> Self {
        let styles = vec![
            ConnectionStyle {
                name: "Straight".to_string(),
                line_style: LineStyle::Straight,
                default_color: "#808080".to_string(),
                default_width: 2.0,
                supports_animation: false,
            },
            ConnectionStyle {
                name: "Curved".to_string(),
                line_style: LineStyle::Curved,
                default_color: "#808080".to_string(),
                default_width: 2.0,
                supports_animation: false,
            },
            ConnectionStyle {
                name: "Dashed".to_string(),
                line_style: LineStyle::Dashed,
                default_color: "#808080".to_string(),
                default_width: 2.0,
                supports_animation: false,
            },
            ConnectionStyle {
                name: "Dotted".to_string(),
                line_style: LineStyle::Dotted,
                default_color: "#808080".to_string(),
                default_width: 2.0,
                supports_animation: false,
            },
            ConnectionStyle {
                name: "Animated".to_string(),
                line_style: LineStyle::Animated,
                default_color: "#4A90E2".to_string(),
                default_width: 2.0,
                supports_animation: true,
            },
        ];

        Self {
            styles,
            animation_speed: 1.0,
            dash_length: 10.0,
            gap_length: 5.0,
        }
    }

    pub fn get_style(&self, name: &str) -> Option<&ConnectionStyle> {
        self.styles.iter().find(|s| s.name == name)
    }

    pub fn get_style_by_type(&self, line_style: LineStyle) -> Option<&ConnectionStyle> {
        self.styles.iter().find(|s| s.line_style == line_style)
    }

    pub fn add_style(&mut self, style: ConnectionStyle) {
        if !self.styles.iter().any(|s| s.name == style.name) {
            self.styles.push(style);
        }
    }

    pub fn remove_style(&mut self, name: &str) -> bool {
        let pos = self.styles.iter().position(|s| s.name == name);
        if let Some(pos) = pos {
            self.styles.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn get_available_styles(&self) -> Vec<&ConnectionStyle> {
        self.styles.iter().collect()
    }

    pub fn get_animated_styles(&self) -> Vec<&ConnectionStyle> {
        self.styles.iter().filter(|s| s.supports_animation).collect()
    }

    pub fn set_animation_speed(&mut self, speed: f32) {
        self.animation_speed = speed.max(0.1).min(10.0);
    }

    pub fn set_dash_pattern(&mut self, dash_length: f32, gap_length: f32) {
        self.dash_length = dash_length.max(1.0);
        self.gap_length = gap_length.max(1.0);
    }

    pub fn render_connection(
        &self,
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
        style: &str,
        color: &str,
        width: f32,
        animation_offset: f32,
    ) -> ConnectionRenderData {
        let connection_style = self.get_style(style)
            .unwrap_or_else(|| self.get_style("Curved").unwrap());

        let mut points = Vec::new();
        let mut segments = Vec::new();

        match connection_style.line_style {
            LineStyle::Straight => {
                points.push((from_x, from_y));
                points.push((to_x, to_y));
                
                segments.push(ConnectionSegment {
                    start: (from_x, from_y),
                    end: (to_x, to_y),
                    style: connection_style.line_style,
                    color: color.to_string(),
                    width,
                    dash_length: self.dash_length,
                    gap_length: self.gap_length,
                    animation_offset,
                });
            }
            LineStyle::Curved => {
                // Calculate control points for smooth curve
                let dx = to_x - from_x;
                let dy = to_y - from_y;
                
                let mid_x = (from_x + to_x) / 2.0;
                let mid_y = (from_y + to_y) / 2.0;
                
                // Add curve
                let control_x = mid_x - dy * 0.2;
                let control_y = mid_y + dx * 0.2;
                
                points.push((from_x, from_y));
                points.push((control_x, control_y));
                points.push((to_x, to_y));
                
                segments.push(ConnectionSegment {
                    start: (from_x, from_y),
                    end: (to_x, to_y),
                    control: Some((control_x, control_y)),
                    style: connection_style.line_style,
                    color: color.to_string(),
                    width,
                    dash_length: self.dash_length,
                    gap_length: self.gap_length,
                    animation_offset,
                });
            }
            LineStyle::Dashed => {
                points.push((from_x, from_y));
                points.push((to_x, to_y));
                
                segments.push(ConnectionSegment {
                    start: (from_x, from_y),
                    end: (to_x, to_y),
                    style: connection_style.line_style,
                    color: color.to_string(),
                    width,
                    dash_length: self.dash_length,
                    gap_length: self.gap_length,
                    animation_offset,
                });
            }
            LineStyle::Dotted => {
                points.push((from_x, from_y));
                points.push((to_x, to_y));
                
                segments.push(ConnectionSegment {
                    start: (from_x, from_y),
                    end: (to_x, to_y),
                    style: connection_style.line_style,
                    color: color.to_string(),
                    width,
                    dash_length: 3.0,
                    gap_length: 3.0,
                    animation_offset,
                });
            }
            LineStyle::Animated => {
                // Animated curved line with moving dashes
                let dx = to_x - from_x;
                let dy = to_y - from_y;
                
                let mid_x = (from_x + to_x) / 2.0;
                let mid_y = (from_y + to_y) / 2.0;
                
                let control_x = mid_x - dy * 0.2;
                let control_y = mid_y + dx * 0.2;
                
                points.push((from_x, from_y));
                points.push((control_x, control_y));
                points.push((to_x, to_y));
                
                segments.push(ConnectionSegment {
                    start: (from_x, from_y),
                    end: (to_x, to_y),
                    control: Some((control_x, control_y)),
                    style: connection_style.line_style,
                    color: color.to_string(),
                    width,
                    dash_length: self.dash_length,
                    gap_length: self.gap_length,
                    animation_offset,
                });
            }
        }

        ConnectionRenderData {
            points,
            segments,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionSegment {
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub control: Option<(f32, f32)>,
    pub style: LineStyle,
    pub color: String,
    pub width: f32,
    pub dash_length: f32,
    pub gap_length: f32,
    pub animation_offset: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionRenderData {
    pub points: Vec<(f32, f32)>,
    pub segments: Vec<ConnectionSegment>,
}

impl Default for ConnectionRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionManager {
    pub renderer: ConnectionRenderer,
    pub animated_connections: Vec<AnimatedConnection>,
    pub animation_time: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimatedConnection {
    pub source_id: u32,
    pub target_id: u32,
    pub start_time: f32,
    pub duration: f32,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            renderer: ConnectionRenderer::new(),
            animated_connections: Vec::new(),
            animation_time: 0.0,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        self.animation_time += delta_time * self.renderer.animation_speed;
    }

    pub fn add_animated_connection(&mut self, source_id: u32, target_id: u32, duration: f32) {
        self.animated_connections.push(AnimatedConnection {
            source_id,
            target_id,
            start_time: self.animation_time,
            duration,
        });
    }

    pub fn remove_animated_connection(&mut self, source_id: u32, target_id: u32) -> bool {
        let pos = self.animated_connections.iter()
            .position(|c| c.source_id == source_id && c.target_id == target_id);
        
        if let Some(pos) = pos {
            self.animated_connections.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn get_animation_offset(&self, source_id: u32, target_id: u32) -> Option<f32> {
        self.animated_connections.iter()
            .find(|c| c.source_id == source_id && c.target_id == target_id)
            .map(|c| {
                let elapsed = self.animation_time - c.start_time;
                (elapsed / c.duration) % 1.0
            })
    }

    pub fn render_all_connections(
        &self,
        chapters: &[crate::chapter::Chapter],
    ) -> Vec<ConnectionRenderData> {
        let mut render_data = Vec::new();

        for chapter in chapters {
            for connection in &chapter.connections {
                if let Some(target_chapter) = chapters.iter().find(|c| c.id == connection.target_id) {
                    let animation_offset = self.get_animation_offset(chapter.id, connection.target_id)
                        .unwrap_or(0.0);

                    let data = self.renderer.render_connection(
                        chapter.x,
                        chapter.y,
                        target_chapter.x,
                        target_chapter.y,
                        &connection.style,
                        &connection.color,
                        connection.width,
                        animation_offset,
                    );

                    render_data.push(data);
                }
            }
        }

        render_data
    }

    pub fn get_connection_path(
        &self,
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
        style: &str,
    ) -> Vec<(f32, f32)> {
        let connection_style = self.renderer.get_style(style)
            .unwrap_or_else(|| self.renderer.get_style("Curved").unwrap());

        match connection_style.line_style {
            LineStyle::Straight | LineStyle::Dashed | LineStyle::Dotted => {
                vec![(from_x, from_y), (to_x, to_y)]
            }
            LineStyle::Curved | LineStyle::Animated => {
                let dx = to_x - from_x;
                let dy = to_y - from_y;
                let mid_x = (from_x + to_x) / 2.0;
                let mid_y = (from_y + to_y) / 2.0;
                let control_x = mid_x - dy * 0.2;
                let control_y = mid_y + dx * 0.2;
                
                // Generate bezier curve points
                let mut points = Vec::new();
                for t in 0..=20 {
                    let t = t as f32 / 20.0;
                    let x = (1.0 - t).powi(2) * from_x + 
                            2.0 * (1.0 - t) * t * control_x + 
                            t.powi(2) * to_x;
                    let y = (1.0 - t).powi(2) * from_y + 
                            2.0 * (1.0 - t) * t * control_y + 
                            t.powi(2) * to_y;
                    points.push((x, y));
                }
                points
            }
        }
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
    fn test_connection_renderer_creation() {
        let renderer = ConnectionRenderer::new();
        assert_eq!(renderer.styles.len(), 5);
        assert!(renderer.get_style("Curved").is_some());
    }

    #[test]
    fn test_line_style_conversion() {
        assert_eq!(LineStyle::Straight.as_str(), "straight");
        assert_eq!(LineStyle::from_str("curved"), Some(LineStyle::Curved));
        assert_eq!(LineStyle::from_str("invalid"), None);
    }

    #[test]
    fn test_render_connection() {
        let renderer = ConnectionRenderer::new();
        let data = renderer.render_connection(0.0, 0.0, 100.0, 100.0, "Curved", "#000000", 2.0, 0.0);
        assert!(!data.points.is_empty());
        assert!(!data.segments.is_empty());
    }

    #[test]
    fn test_connection_manager() {
        let mut manager = ConnectionManager::new();
        manager.add_animated_connection(1, 2, 1.0);
        
        manager.update(0.5);
        
        let offset = manager.get_animation_offset(1, 2);
        assert!(offset.is_some());
    }

    #[test]
    fn test_connection_path() {
        let manager = ConnectionManager::new();
        let path = manager.get_connection_path(0.0, 0.0, 100.0, 100.0, "Curved");
        assert!(!path.is_empty());
        assert_eq!(path[0], (0.0, 0.0));
    }
}