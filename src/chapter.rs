/*
 * Chapter Node Module for StoryForge Rust
 * Enhanced node system with multiple types, hierarchy, research links
 */

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use egui::{Color32, Vec2, Pos2, Rect, Stroke, Shape};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodeType {
    Chapter,
    Character,
    Location,
    Idea,
    Section,
    Part,
}

impl NodeType {
    pub fn color(&self) -> Color32 {
        match self {
            NodeType::Chapter => Color32::from_rgb(33, 150, 243),    // Blue
            NodeType::Character => Color32::from_rgb(244, 67, 54),   // Red
            NodeType::Location => Color32::from_rgb(76, 175, 80),    // Green
            NodeType::Idea => Color32::from_rgb(255, 235, 59),       // Yellow
            NodeType::Section => Color32::from_rgb(233, 30, 99),     // Pink
            NodeType::Part => Color32::from_rgb(0, 188, 210),        // Cyan
        }
    }
    
    pub fn title(&self) -> &'static str {
        match self {
            NodeType::Chapter => "Chapter",
            NodeType::Character => "Character",
            NodeType::Location => "Location",
            NodeType::Idea => "Idea",
            NodeType::Section => "Section",
            NodeType::Part => "Part",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodeStatus {
    Draft,
    InProgress,
    Complete,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodePriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub node_type: NodeType,
    pub status: NodeStatus,
    pub priority: NodePriority,
    pub progress: i32,
    pub position: Vec2,
    pub size: Vec2,
    
    // Hierarchy
    pub parent_id: Option<Uuid>,
    pub children_ids: Vec<Uuid>,
    pub collapsed: bool,
    
    // Research links
    pub research_links: Vec<Uuid>,
    
    // Metadata
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
    pub word_count: u32,
    
    // Visual state
    pub selected: bool,
    pub hover: bool,
}

impl Default for Chapter {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title: "New Chapter".to_string(),
            content: String::new(),
            node_type: NodeType::Chapter,
            status: NodeStatus::Draft,
            priority: NodePriority::Medium,
            progress: 0,
            position: Vec2::ZERO,
            size: Vec2::new(120.0, 120.0),
            parent_id: None,
            children_ids: Vec::new(),
            collapsed: false,
            research_links: Vec::new(),
            created: now,
            modified: now,
            word_count: 0,
            selected: false,
            hover: false,
        }
    }
}

impl Chapter {
    pub fn new(node_type: NodeType, title: String) -> Self {
        let mut chapter = Self::default();
        chapter.node_type = node_type;
        chapter.title = title;
        chapter
    }
    
    pub fn with_position(mut self, position: Vec2) -> Self {
        self.position = position;
        self
    }
    
    pub fn set_title(&mut self, title: String) {
        self.title = title.clone();
        self.modified = Utc::now();
    }
    
    pub fn set_content(&mut self, content: String) {
        self.content = content.clone();
        self.word_count = self.content.split_whitespace().count() as u32;
        self.modified = Utc::now();
    }
    
    pub fn add_child(&mut self, child_id: Uuid) {
        if !self.children_ids.contains(&child_id) {
            self.children_ids.push(child_id);
        }
    }
    
    pub fn remove_child(&mut self, child_id: Uuid) {
        self.children_ids.retain(|&id| id != child_id);
    }
    
    pub fn set_parent(&mut self, parent_id: Option<Uuid>) {
        self.parent_id = parent_id;
    }
    
    pub fn toggle_collapse(&mut self) {
        self.collapsed = !self.collapsed;
    }
    
    pub fn add_research_link(&mut self, research_id: Uuid) {
        if !self.research_links.contains(&research_id) {
            self.research_links.push(research_id);
        }
    }
    
    pub fn remove_research_link(&mut self, research_id: Uuid) {
        self.research_links.retain(|&id| id != research_id);
    }
    
    pub fn get_bounds(&self) -> Rect {
        Rect::from_center_size(self.position.to_pos2(), self.size)
    }
    
    pub fn contains_point(&self, point: Pos2) -> bool {
        self.get_bounds().contains(point)
    }
    
    pub fn get_color(&self) -> Color32 {
        let base_color = self.node_type.color();
        
        // Apply status modifications
        match self.status {
            NodeStatus::Complete => Color32::from_rgb(
                (base_color.r() as f32 * 1.2).min(255.0) as u8,
                (base_color.g() as f32 * 1.2).min(255.0) as u8,
                (base_color.b() as f32 * 1.2).min(255.0) as u8,
            ),
            NodeStatus::InProgress => Color32::from_rgb(
                (base_color.r() as f32 * 0.8) as u8,
                (base_color.g() as f32 * 0.8) as u8,
                (base_color.b() as f32 * 0.8) as u8,
            ),
            NodeStatus::Draft => base_color,
        }
    }
    
    pub fn should_show_collapse_indicator(&self) -> bool {
        !self.children_ids.is_empty()
    }
    
    pub fn get_collapse_text(&self) -> &'static str {
        if self.collapsed { "▶" } else { "▼" }
    }
    
    pub fn should_show_research_badge(&self) -> bool {
        !self.research_links.is_empty()
    }
    
    pub fn get_research_count(&self) -> usize {
        self.research_links.len()
    }
}

// Node shape drawing functions
pub fn draw_node_shape(chapter: &Chapter, ui: &mut egui::Ui) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let rect = chapter.get_bounds();
    let color = chapter.get_color();
    
    match chapter.node_type {
        NodeType::Chapter => {
            // Circle
            shapes.push(Shape::circle_stroke(
                rect.center(),
                rect.width() / 2.0,
                Stroke::new(2.0, color),
            ));
        }
        NodeType::Character => {
            // Square
            shapes.push(Shape::rect_stroke(
                rect,
                0.0,
                Stroke::new(2.0, color),
            ));
        }
        NodeType::Location => {
            // Hexagon
            shapes.push(Shape::convex_polygon_stroke(
                create_hexagon_points(rect.center(), rect.width() / 2.0),
                Stroke::new(2.0, color),
            ));
        }
        NodeType::Idea => {
            // Star
            shapes.push(Shape::convex_polygon_stroke(
                create_star_points(rect.center(), rect.width() / 2.0),
                Stroke::new(2.0, color),
            ));
        }
        NodeType::Section => {
            // Rounded rectangle
            shapes.push(Shape::rect_stroke(
                rect,
                15.0,
                Stroke::new(2.0, color),
            ));
        }
        NodeType::Part => {
            // Diamond
            shapes.push(Shape::convex_polygon_stroke(
                create_diamond_points(rect.center(), rect.width() / 2.0),
                Stroke::new(2.0, color),
            ));
        }
    }
    
    shapes
}

fn create_hexagon_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    (0..6)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 6.0;
            let x = center.x + radius * (angle - std::f32::consts::PI / 2.0).cos();
            let y = center.y + radius * (angle - std::f32::consts::PI / 2.0).sin();
            Pos2::new(x, y)
        })
        .collect()
}

fn create_star_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    (0..10)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { radius } else { radius * 0.5 };
            let x = center.x + r * (angle - std::f32::consts::PI / 2.0).cos();
            let y = center.y + r * (angle - std::f32::consts::PI / 2.0).sin();
            Pos2::new(x, y)
        })
        .collect()
}

fn create_diamond_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(center.x, center.y - radius),      // Top
        Pos2::new(center.x + radius, center.y),      // Right
        Pos2::new(center.x, center.y + radius),      // Bottom
        Pos2::new(center.x - radius, center.y),      // Left
    ]
}