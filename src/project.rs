use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use std::fs;
use std::io;

use crate::chapter::{Chapter, NodeType};
use crate::research::ResearchDatabase;
use crate::daily_stats::DailyStats;
use crate::snapshot::SnapshotManager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub version: String,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub chapters: Vec<Chapter>,
    pub research: ResearchDatabase,
    pub stats: DailyStats,
    pub snapshots: SnapshotManager,
    pub settings: ProjectSettings,
    pub metadata: ProjectMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub autosave_enabled: bool,
    pub autosave_interval_minutes: u32,
    pub auto_backup_enabled: bool,
    pub theme: String,
    pub font_family: String,
    pub font_size: u32,
    pub spell_check_enabled: bool,
    pub word_count_goal: u32,
    pub daily_goal_enabled: bool,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            autosave_enabled: true,
            autosave_interval_minutes: 5,
            auto_backup_enabled: true,
            theme: "dark".to_string(),
            font_family: "Arial".to_string(),
            font_size: 12,
            spell_check_enabled: true,
            word_count_goal: 2000,
            daily_goal_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub author: String,
    pub description: String,
    pub genre: String,
    pub tags: Vec<String>,
    pub notes: String,
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        Self {
            author: String::new(),
            description: String::new(),
            genre: String::new(),
            tags: Vec::new(),
            notes: String::new(),
        }
    }
}

impl Project {
    pub fn new(name: String) -> Self {
        let now = Utc::now();
        Self {
            name,
            version: "3.0.0".to_string(),
            created_at: now,
            modified_at: now,
            chapters: Vec::new(),
            research: ResearchDatabase::new(),
            stats: DailyStats::new(),
            snapshots: SnapshotManager::new(),
            settings: ProjectSettings::default(),
            metadata: ProjectMetadata::default(),
        }
    }

    pub fn add_chapter(&mut self, mut chapter: Chapter) -> usize {
        chapter.id = self.chapters.len() as u32;
        chapter.modified_at = Utc::now();
        self.chapters.push(chapter);
        self.modified_at = Utc::now();
        self.chapters.len() - 1
    }

    pub fn get_chapter(&self, id: u32) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }

    pub fn get_chapter_mut(&mut self, id: u32) -> Option<&mut Chapter> {
        self.chapters.iter_mut().find(|c| c.id == id)
    }

    pub fn remove_chapter(&mut self, id: u32) -> bool {
        if let Some(pos) = self.chapters.iter().position(|c| c.id == id) {
            self.chapters.remove(pos);
            self.modified_at = Utc::now();
            true
        } else {
            false
        }
    }

    pub fn update_chapter(&mut self, id: u32, chapter: Chapter) -> bool {
        if let Some(existing) = self.get_chapter_mut(id) {
            *existing = chapter;
            self.modified_at = Utc::now();
            true
        } else {
            false
        }
    }

    pub fn get_chapters_by_type(&self, node_type: NodeType) -> Vec<&Chapter> {
        self.chapters
            .iter()
            .filter(|c| c.node_type == node_type)
            .collect()
    }

    pub fn get_root_chapters(&self) -> Vec<&Chapter> {
        self.chapters
            .iter()
            .filter(|c| c.parent.is_none())
            .collect()
    }

    pub fn get_total_word_count(&self) -> u32 {
        self.chapters.iter().map(|c| c.word_count()).sum()
    }

    pub fn get_total_character_count(&self) -> u32 {
        self.chapters.iter().map(|c| c.content.chars().count() as u32).sum()
    }

    pub fn create_snapshot(&mut self, description: String) -> Result<String, String> {
        let snapshot_id = self.snapshots.create_snapshot(self, description)?;
        self.modified_at = Utc::now();
        Ok(snapshot_id)
    }

    pub fn restore_snapshot(&mut self, snapshot_id: &str) -> Result<(), String> {
        self.snapshots.restore_snapshot(self, snapshot_id)?;
        self.modified_at = Utc::now();
        Ok(())
    }

    pub fn update_daily_stats(&mut self, words_written: u32) {
        let today = Utc::now().date_naive();
        self.stats.record_words(today, words_written);
        self.modified_at = Utc::now();
    }

    pub fn save_to_file(&self, path: &PathBuf) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn load_from_file(path: &PathBuf) -> io::Result<Self> {
        let json = fs::read_to_string(path)?;
        let mut project: Self = serde_json::from_str(&json)?;
        project.modified_at = Utc::now();
        Ok(project)
    }

    pub fn export_to_markdown(&self) -> String {
        let mut markdown = String::new();
        markdown.push_str(&format!("# {}\n\n", self.name));
        
        if !self.metadata.author.is_empty() {
            markdown.push_str(&format!("**Author:** {}\n\n", self.metadata.author));
        }
        
        if !self.metadata.description.is_empty() {
            markdown.push_str(&format!("{}\n\n", self.metadata.description));
        }

        // Export chapters in order
        for chapter in &self.chapters {
            if chapter.node_type == NodeType::Chapter {
                markdown.push_str(&format!("## {}\n\n", chapter.title));
                markdown.push_str(&format!("{}\n\n", chapter.content));
            }
        }

        markdown
    }

    pub fn export_to_html(&self) -> String {
        let mut html = String::new();
        
        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html>\n");
        html.push_str("<head>\n");
        html.push_str("<meta charset=&quot;UTF-8&quot;>\n");
        html.push_str(&format!("<title>{}</title>\n", self.name));
        html.push_str("<style>\n");
        html.push_str("body { font-family: Arial, sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; }\n");
        html.push_str("h1, h2 { color: #333; }\n");
        html.push_str(".chapter { margin-bottom: 40px; }\n");
        html.push_str(".metadata { color: #666; font-style: italic; }\n");
        html.push_str("</style>\n");
        html.push_str("</head>\n");
        html.push_str("<body>\n");
        html.push_str(&format!("<h1>{}</h1>\n", self.name));
        
        if !self.metadata.author.is_empty() {
            html.push_str(&format!("<p class=&quot;metadata&quot;>Author: {}</p>\n", self.metadata.author));
        }
        
        if !self.metadata.description.is_empty() {
            html.push_str(&format!("<p>{}</p>\n", self.metadata.description));
        }

        html.push_str("<hr>\n");

        // Export chapters
        for chapter in &self.chapters {
            if chapter.node_type == NodeType::Chapter {
                html.push_str("<div class=&quot;chapter&quot;>\n");
                html.push_str(&format!("<h2>{}</h2>\n", chapter.title));
                
                if chapter.word_count() > 0 {
                    html.push_str(&format!("<p class=&quot;metadata&quot;>Word count: {}</p>\n", chapter.word_count()));
                }
                
                html.push_str(&format!("<p>{}</p>\n", chapter.content.replace("\n", "<br>\n")));
                html.push_str("</div>\n");
            }
        }

        html.push_str("</body>\n");
        html.push_str("</html>\n");

        html
    }

    pub fn export_to_csv(&self) -> String {
        let mut csv = String::new();
        csv.push_str("ID,Type,Title,Word Count,Status,Priority\n");

        for chapter in &self.chapters {
            csv.push_str(&format!(
                "{},{},{},{},{},{}\n",
                chapter.id,
                format!("{:?}", chapter.node_type),
                chapter.title.replace(",", ";"),
                chapter.word_count(),
                format!("{:?}", chapter.status),
                format!("{:?}", chapter.priority)
            ));
        }

        csv
    }

    pub fn export_to_text(&self) -> String {
        let mut text = String::new();
        
        text.push_str(&format!("{}\n", self.name));
        text.push_str(&format!("{}\n", "=".repeat(self.name.len())));
        
        if !self.metadata.author.is_empty() {
            text.push_str(&format!("By: {}\n\n", self.metadata.author));
        }
        
        if !self.metadata.description.is_empty() {
            text.push_str(&format!("{}\n\n", self.metadata.description));
        }

        // Export chapters
        for chapter in &self.chapters {
            if chapter.node_type == NodeType::Chapter {
                text.push_str(&format!("\n{}\n", chapter.title));
                text.push_str(&format!("{}\n\n", "-".repeat(chapter.title.len())));
                text.push_str(&format!("{}\n\n", chapter.content));
            }
        }

        text
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Check for duplicate IDs
        let ids: Vec<u32> = self.chapters.iter().map(|c| c.id).collect();
        let unique_ids: std::collections::HashSet<_> = ids.iter().collect();
        if unique_ids.len() != ids.len() {
            errors.push("Duplicate chapter IDs found".to_string());
        }

        // Check parent references
        for chapter in &self.chapters {
            if let Some(parent_id) = chapter.parent {
                if !ids.contains(&parent_id) {
                    errors.push(format!("Chapter {} has invalid parent reference {}", chapter.id, parent_id));
                }
            }
        }

        // Check connection references
        for chapter in &self.chapters {
            for conn in &chapter.connections {
                if !ids.contains(&conn.target_id) {
                    errors.push(format!("Chapter {} has invalid connection to {}", chapter.id, conn.target_id));
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_creation() {
        let project = Project::new("Test Project".to_string());
        assert_eq!(project.name, "Test Project");
        assert_eq!(project.version, "3.0.0");
        assert!(project.chapters.is_empty());
    }

    #[test]
    fn test_add_chapter() {
        let mut project = Project::new("Test Project".to_string());
        let chapter = Chapter::new("Chapter 1".to_string(), NodeType::Chapter);
        let id = project.add_chapter(chapter);
        assert_eq!(project.chapters.len(), 1);
        assert_eq!(id, 0);
    }

    #[test]
    fn test_word_count() {
        let mut project = Project::new("Test Project".to_string());
        let mut chapter1 = Chapter::new("Chapter 1".to_string(), NodeType::Chapter);
        chapter1.content = "Hello world".to_string();
        let mut chapter2 = Chapter::new("Chapter 2".to_string(), NodeType::Chapter);
        chapter2.content = "This is a test".to_string();
        
        project.add_chapter(chapter1);
        project.add_chapter(chapter2);
        
        assert_eq!(project.get_total_word_count(), 6);
    }
}