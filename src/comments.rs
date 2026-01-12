use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub chapter_id: Uuid,
    pub author: String,
    pub text: String,
    pub created_at: String,
    pub modified_at: String,
    pub position: (f32, f32), // Position relative to chapter
    pub resolved: bool,
    pub priority: CommentPriority,
    pub tags: Vec<String>,
    pub replies: Vec<CommentReply>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommentPriority {
    Low,
    Medium,
    High,
    Urgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentReply {
    pub id: String,
    pub author: String,
    pub text: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentBox {
    pub id: String,
    pub chapter_id: Option<Uuid>,
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub title: String,
    pub content: String,
    pub author: String,
    pub created_at: String,
    pub modified_at: String,
    pub color: String,
    pub expanded: bool,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub chapter_id: Uuid,
    pub text_range: (usize, usize),
    pub text: String,
    pub author: String,
    pub created_at: String,
    pub color: String,
}

impl Comment {
    pub fn new(chapter_id: Uuid, author: String, text: String) -> Self {
        let id = format!(
            "comment_{}",
            uuid::Uuid::new_v4().to_string().replace("-", "")
        );
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id,
            chapter_id,
            author,
            text,
            created_at: now.clone(),
            modified_at: now,
            position: (0.0, 0.0),
            resolved: false,
            priority: CommentPriority::Medium,
            tags: Vec::new(),
            replies: Vec::new(),
        }
    }

    pub fn add_reply(&mut self, author: String, text: String) -> String {
        let id = format!(
            "reply_{}",
            uuid::Uuid::new_v4().to_string().replace("-", "")
        );
        let now = chrono::Utc::now().to_rfc3339();

        self.replies.push(CommentReply {
            id: id.clone(),
            author,
            text,
            created_at: now,
        });

        self.update_modified();
        id
    }

    pub fn remove_reply(&mut self, reply_id: &str) -> bool {
        let removed = self.replies.iter().position(|r| r.id == reply_id).is_some();
        if removed {
            self.replies.retain(|r| r.id != reply_id);
            self.update_modified();
        }
        removed
    }

    pub fn resolve(&mut self) {
        self.resolved = true;
        self.update_modified();
    }

    pub fn unresolve(&mut self) {
        self.resolved = false;
        self.update_modified();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
        self.update_modified();
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.position = (x, y);
        self.update_modified();
    }

    pub fn set_priority(&mut self, priority: CommentPriority) {
        self.priority = priority;
        self.update_modified();
    }

    pub fn get_reply_count(&self) -> usize {
        self.replies.len()
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl CommentBox {
    pub fn new(chapter_id: Option<Uuid>, title: String, content: String, author: String) -> Self {
        let id = format!(
            "commentbox_{}",
            uuid::Uuid::new_v4().to_string().replace("-", "")
        );
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id,
            chapter_id,
            position: (100.0, 100.0),
            size: (300.0, 200.0),
            title,
            content,
            author,
            created_at: now.clone(),
            modified_at: now,
            color: "#FFD700".to_string(),
            expanded: true,
            visible: true,
        }
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.position = (x, y);
        self.update_modified();
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.size = (width, height);
        self.update_modified();
    }

    pub fn set_color(&mut self, color: String) {
        self.color = color;
        self.update_modified();
    }

    pub fn toggle_expand(&mut self) {
        self.expanded = !self.expanded;
        self.update_modified();
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
        self.update_modified();
    }

    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        let (pos_x, pos_y) = self.position;
        let (width, height) = self.size;

        x >= pos_x && x <= pos_x + width && y >= pos_y && y <= pos_y + height
    }

    pub fn update_content(&mut self, content: String) {
        self.content = content;
        self.update_modified();
    }

    pub fn update_title(&mut self, title: String) {
        self.title = title;
        self.update_modified();
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl Annotation {
    pub fn new(chapter_id: Uuid, text_range: (usize, usize), text: String, author: String) -> Self {
        let id = format!(
            "annotation_{}",
            uuid::Uuid::new_v4().to_string().replace("-", "")
        );
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id,
            chapter_id,
            text_range,
            text,
            author,
            created_at: now,
            color: "#FFFF00".to_string(),
        }
    }

    pub fn set_color(&mut self, color: String) {
        self.color = color;
    }

    pub fn overlaps_with(&self, start: usize, end: usize) -> bool {
        let (ann_start, ann_end) = self.text_range;
        !(ann_end <= start || ann_start >= end)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentManager {
    pub comments: HashMap<String, Comment>,
    pub comment_boxes: HashMap<String, CommentBox>,
    pub annotations: HashMap<String, Annotation>,
}

impl CommentManager {
    pub fn new() -> Self {
        Self {
            comments: HashMap::new(),
            comment_boxes: HashMap::new(),
            annotations: HashMap::new(),
        }
    }

    // Comment management
    pub fn add_comment(&mut self, comment: Comment) -> String {
        let id = comment.id.clone();
        self.comments.insert(id.clone(), comment);
        id
    }

    pub fn get_comment(&self, id: &str) -> Option<&Comment> {
        self.comments.get(id)
    }

    pub fn get_comment_mut(&mut self, id: &str) -> Option<&mut Comment> {
        self.comments.get_mut(id)
    }

    pub fn remove_comment(&mut self, id: &str) -> bool {
        self.comments.remove(id).is_some()
    }

    pub fn get_comments_for_chapter(&self, chapter_id: Uuid) -> Vec<&Comment> {
        self.comments
            .values()
            .filter(|c| c.chapter_id == chapter_id)
            .collect()
    }

    pub fn get_unresolved_comments(&self) -> Vec<&Comment> {
        self.comments.values().filter(|c| !c.resolved).collect()
    }

    pub fn get_comments_by_priority(&self, priority: CommentPriority) -> Vec<&Comment> {
        self.comments
            .values()
            .filter(|c| c.priority == priority)
            .collect()
    }

    pub fn get_comments_by_tag(&self, tag: &str) -> Vec<&Comment> {
        self.comments
            .values()
            .filter(|c| c.tags.contains(&tag.to_string()))
            .collect()
    }

    pub fn search_comments(&self, query: &str) -> Vec<&Comment> {
        let query_lower = query.to_lowercase();
        self.comments
            .values()
            .filter(|c| {
                c.text.to_lowercase().contains(&query_lower)
                    || c.author.to_lowercase().contains(&query_lower)
                    || c.tags
                        .iter()
                        .any(|t| t.to_lowercase().contains(&query_lower))
            })
            .collect()
    }

    // Comment box management
    pub fn add_comment_box(&mut self, comment_box: CommentBox) -> String {
        let id = comment_box.id.clone();
        self.comment_boxes.insert(id.clone(), comment_box);
        id
    }

    pub fn get_comment_box(&self, id: &str) -> Option<&CommentBox> {
        self.comment_boxes.get(id)
    }

    pub fn get_comment_box_mut(&mut self, id: &str) -> Option<&mut CommentBox> {
        self.comment_boxes.get_mut(id)
    }

    pub fn remove_comment_box(&mut self, id: &str) -> bool {
        self.comment_boxes.remove(id).is_some()
    }

    pub fn get_comment_boxes_for_chapter(&self, chapter_id: Uuid) -> Vec<&CommentBox> {
        self.comment_boxes
            .values()
            .filter(|b| b.chapter_id == Some(chapter_id))
            .collect()
    }

    pub fn get_visible_comment_boxes(&self) -> Vec<&CommentBox> {
        self.comment_boxes.values().filter(|b| b.visible).collect()
    }

    pub fn get_comment_box_at_position(&self, x: f32, y: f32) -> Option<&CommentBox> {
        self.comment_boxes
            .values()
            .find(|b| b.visible && b.contains_point(x, y))
    }

    // Annotation management
    pub fn add_annotation(&mut self, annotation: Annotation) -> String {
        let id = annotation.id.clone();
        self.annotations.insert(id.clone(), annotation);
        id
    }

    pub fn get_annotation(&self, id: &str) -> Option<&Annotation> {
        self.annotations.get(id)
    }

    pub fn get_annotation_mut(&mut self, id: &str) -> Option<&mut Annotation> {
        self.annotations.get_mut(id)
    }

    pub fn remove_annotation(&mut self, id: &str) -> bool {
        self.annotations.remove(id).is_some()
    }

    pub fn get_annotations_for_chapter(&self, chapter_id: Uuid) -> Vec<&Annotation> {
        self.annotations
            .values()
            .filter(|a| a.chapter_id == chapter_id)
            .collect()
    }

    pub fn get_annotations_at_position(
        &self,
        chapter_id: Uuid,
        position: usize,
    ) -> Vec<&Annotation> {
        self.annotations
            .values()
            .filter(|a| a.chapter_id == chapter_id && a.overlaps_with(position, position))
            .collect()
    }

    pub fn search_annotations(&self, query: &str) -> Vec<&Annotation> {
        let query_lower = query.to_lowercase();
        self.annotations
            .values()
            .filter(|a| {
                a.text.to_lowercase().contains(&query_lower)
                    || a.author.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    // Statistics
    pub fn get_statistics(&self) -> CommentStatistics {
        CommentStatistics {
            total_comments: self.comments.len(),
            unresolved_comments: self.get_unresolved_comments().len(),
            total_comment_boxes: self.comment_boxes.len(),
            visible_comment_boxes: self.get_visible_comment_boxes().len(),
            total_annotations: self.annotations.len(),
            total_replies: self.comments.values().map(|c| c.get_reply_count()).sum(),
        }
    }

    pub fn export_to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn import_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let imported: CommentManager = serde_json::from_str(json)?;

        self.comments.extend(imported.comments);
        self.comment_boxes.extend(imported.comment_boxes);
        self.annotations.extend(imported.annotations);

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentStatistics {
    pub total_comments: usize,
    pub unresolved_comments: usize,
    pub total_comment_boxes: usize,
    pub visible_comment_boxes: usize,
    pub total_annotations: usize,
    pub total_replies: usize,
}

impl Default for CommentManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comment_creation() {
        let chapter_id = uuid::Uuid::new_v4();
        let comment = Comment::new(chapter_id, "Author".to_string(), "Test comment".to_string());
        assert_eq!(comment.chapter_id, chapter_id);
        assert_eq!(comment.author, "Author");
        assert!(!comment.resolved);
    }

    #[test]
    fn test_comment_replies() {
        let chapter_id = uuid::Uuid::new_v4();
        let mut comment =
            Comment::new(chapter_id, "Author".to_string(), "Test comment".to_string());
        let reply_id = comment.add_reply("Replier".to_string(), "Reply text".to_string());
        assert_eq!(comment.get_reply_count(), 1);
        assert!(comment.remove_reply(&reply_id));
        assert_eq!(comment.get_reply_count(), 0);
    }

    #[test]
    fn test_comment_resolution() {
        let mut comment = Comment::new(1, "Author".to_string(), "Test comment".to_string());
        comment.resolve();
        assert!(comment.resolved);
        comment.unresolve();
        assert!(!comment.resolved);
    }

    #[test]
    fn test_comment_box_creation() {
        let comment_box = CommentBox::new(
            Some(1),
            "Title".to_string(),
            "Content".to_string(),
            "Author".to_string(),
        );
        assert_eq!(comment_box.chapter_id, Some(1));
        assert_eq!(comment_box.title, "Title");
        assert!(comment_box.visible);
    }

    #[test]
    fn test_comment_box_contains_point() {
        let mut comment_box = CommentBox::new(
            Some(1),
            "Title".to_string(),
            "Content".to_string(),
            "Author".to_string(),
        );
        comment_box.set_position(100.0, 100.0);
        comment_box.set_size(200.0, 100.0);

        assert!(comment_box.contains_point(150.0, 150.0));
        assert!(!comment_box.contains_point(50.0, 50.0));
    }

    #[test]
    fn test_annotation_creation() {
        let annotation = Annotation::new(1, (0, 10), "Text".to_string(), "Author".to_string());
        assert_eq!(annotation.chapter_id, 1);
        assert_eq!(annotation.text_range, (0, 10));
    }

    #[test]
    fn test_annotation_overlap() {
        let annotation = Annotation::new(1, (10, 20), "Text".to_string(), "Author".to_string());
        assert!(annotation.overlaps_with(5, 15));
        assert!(annotation.overlaps_with(15, 25));
        assert!(!annotation.overlaps_with(0, 5));
    }

    #[test]
    fn test_comment_manager() {
        let mut manager = CommentManager::new();
        let comment = Comment::new(1, "Author".to_string(), "Test".to_string());
        manager.add_comment(comment);

        assert_eq!(manager.comments.len(), 1);
        assert_eq!(manager.get_comments_for_chapter(1).len(), 1);
    }

    #[test]
    fn test_comment_statistics() {
        let mut manager = CommentManager::new();
        let comment = Comment::new(1, "Author".to_string(), "Test".to_string());
        manager.add_comment(comment);

        let stats = manager.get_statistics();
        assert_eq!(stats.total_comments, 1);
        assert_eq!(stats.unresolved_comments, 1);
    }
}
