use crate::chapter::{Chapter, NodeType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationMode {
    pub active: bool,
    pub current_index: usize,
    pub chapters: Vec<PresentationChapter>,
    pub settings: PresentationSettings,
    pub history: Vec<usize>,
    pub history_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationChapter {
    pub chapter_id: Uuid,
    pub title: String,
    pub content: String,
    pub node_type: NodeType,
    pub children: Vec<usize>, // Indices of child chapters
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationSettings {
    pub auto_advance: bool,
    pub auto_advance_seconds: u32,
    pub show_node_diagram: bool,
    pub show_connections: bool,
    pub show_research: bool,
    pub full_screen: bool,
    pub display_mode: DisplayMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    TextOnly,
    NodeOnly,
    SplitView,
    Outline,
}

impl PresentationMode {
    pub fn new() -> Self {
        Self {
            active: false,
            current_index: 0,
            chapters: Vec::new(),
            settings: PresentationSettings::default(),
            history: Vec::new(),
            history_index: 0,
        }
    }

    pub fn start(&mut self, chapters: &[Chapter]) {
        self.active = true;
        self.current_index = 0;
        self.chapters = self.prepare_chapters(chapters);
        self.history = vec![0];
        self.history_index = 0;
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.chapters.clear();
        self.history.clear();
    }

    pub fn prepare_chapters(&self, chapters: &[Chapter]) -> Vec<PresentationChapter> {
        let mut presentation_chapters = Vec::new();
        let mut id_to_index: HashMap<Uuid, usize> = HashMap::new();

        // First pass: create presentation chapters
        for chapter in chapters {
            if chapter.node_type == NodeType::Chapter || chapter.node_type == NodeType::Part {
                let index = presentation_chapters.len();
                id_to_index.insert(chapter.id, index);

                let pres_chapter = PresentationChapter {
                    chapter_id: chapter.id,
                    title: chapter.title.clone(),
                    content: chapter.content.clone(),
                    node_type: chapter.node_type,
                    children: Vec::new(),
                };
                presentation_chapters.push(pres_chapter);
            }
        }

        // Second pass: link children
        for chapter in chapters {
            if let Some(&index) = id_to_index.get(&chapter.id) {
                if let Some(parent_id) = chapter.parent_id {
                    if let Some(&parent_index) = id_to_index.get(&parent_id) {
                        if parent_index < presentation_chapters.len() {
                            presentation_chapters[parent_index].children.push(index);
                        }
                    }
                }
            }
        }

        presentation_chapters
    }

    pub fn next(&mut self) -> bool {
        if !self.active || self.current_index >= self.chapters.len() - 1 {
            return false;
        }

        self.current_index += 1;
        self.history.truncate(self.history_index + 1);
        self.history.push(self.current_index);
        self.history_index = self.history.len() - 1;
        true
    }

    pub fn previous(&mut self) -> bool {
        if !self.active || self.current_index == 0 {
            return false;
        }

        self.current_index -= 1;
        self.history.truncate(self.history_index + 1);
        self.history.push(self.current_index);
        self.history_index = self.history.len() - 1;
        true
    }

    pub fn go_to_index(&mut self, index: usize) -> bool {
        if !self.active || index >= self.chapters.len() {
            return false;
        }

        self.current_index = index;
        self.history.truncate(self.history_index + 1);
        self.history.push(self.current_index);
        self.history_index = self.history.len() - 1;
        true
    }

    pub fn go_to_id(&mut self, chapter_id: Uuid) -> bool {
        if let Some(index) = self
            .chapters
            .iter()
            .position(|c| c.chapter_id == chapter_id)
        {
            self.go_to_index(index);
            true
        } else {
            false
        }
    }

    pub fn go_to_first(&mut self) -> bool {
        self.go_to_index(0)
    }

    pub fn go_to_last(&mut self) -> bool {
        if self.chapters.is_empty() {
            return false;
        }
        self.go_to_index(self.chapters.len() - 1)
    }

    pub fn navigate_history_back(&mut self) -> bool {
        if !self.active || self.history_index == 0 {
            return false;
        }

        self.history_index -= 1;
        self.current_index = self.history[self.history_index];
        true
    }

    pub fn navigate_history_forward(&mut self) -> bool {
        if !self.active || self.history_index >= self.history.len() - 1 {
            return false;
        }

        self.history_index += 1;
        self.current_index = self.history[self.history_index];
        true
    }

    pub fn get_current_chapter(&self) -> Option<&PresentationChapter> {
        if self.active && self.current_index < self.chapters.len() {
            self.chapters.get(self.current_index)
        } else {
            None
        }
    }

    pub fn get_next_chapter(&self) -> Option<&PresentationChapter> {
        if self.active && self.current_index + 1 < self.chapters.len() {
            self.chapters.get(self.current_index + 1)
        } else {
            None
        }
    }

    pub fn get_previous_chapter(&self) -> Option<&PresentationChapter> {
        if self.active && self.current_index > 0 {
            self.chapters.get(self.current_index - 1)
        } else {
            None
        }
    }

    pub fn get_child_chapters(&self) -> Vec<&PresentationChapter> {
        if let Some(current) = self.get_current_chapter() {
            current
                .children
                .iter()
                .filter_map(|&index| self.chapters.get(index))
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn get_outline(&self) -> Vec<(usize, String, NodeType)> {
        self.chapters
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.title.clone(), c.node_type))
            .collect()
    }

    pub fn get_progress(&self) -> f64 {
        if self.chapters.is_empty() {
            return 0.0;
        }
        (self.current_index as f64 + 1.0) / self.chapters.len() as f64
    }

    pub fn get_current_position(&self) -> (usize, usize) {
        (self.current_index, self.chapters.len())
    }

    pub fn get_navigation_info(&self) -> NavigationInfo {
        NavigationInfo {
            current_index: self.current_index,
            total_chapters: self.chapters.len(),
            progress: self.get_progress(),
            can_go_back: self.current_index > 0,
            can_go_forward: self.current_index < self.chapters.len() - 1,
            has_children: !self.get_child_chapters().is_empty(),
        }
    }

    pub fn search(&self, query: &str) -> Vec<usize> {
        let query_lower = query.to_lowercase();
        self.chapters
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.title.to_lowercase().contains(&query_lower)
                    || c.content.to_lowercase().contains(&query_lower)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn jump_to_next_child(&mut self) -> bool {
        let children = self.get_child_chapters();
        if children.is_empty() {
            return false;
        }

        let first_child_id = children[0].chapter_id;
        self.go_to_id(first_child_id)
    }

    pub fn jump_to_parent(&mut self, parent_map: &HashMap<Uuid, Option<Uuid>>) -> bool {
        if let Some(current) = self.get_current_chapter() {
            if let Some(Some(parent_id)) = parent_map.get(&current.chapter_id) {
                self.go_to_id(*parent_id)
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn jump_to_sibling(&mut self, direction: Direction) -> bool {
        if let Some(current) = self.get_current_chapter() {
            let current_level = self.get_chapter_level(current.chapter_id);

            match direction {
                Direction::Next => {
                    for i in (self.current_index + 1)..self.chapters.len() {
                        if self.get_chapter_level(self.chapters[i].chapter_id) == current_level {
                            return self.go_to_index(i);
                        }
                    }
                }
                Direction::Previous => {
                    for i in (0..self.current_index).rev() {
                        if self.get_chapter_level(self.chapters[i].chapter_id) == current_level {
                            return self.go_to_index(i);
                        }
                    }
                }
            }
        }
        false
    }

    fn get_chapter_level(&self, chapter_id: Uuid) -> u32 {
        let mut level = 0;
        let mut current_id = Some(chapter_id);

        while let Some(id) = current_id {
            if let Some(chapter) = self.chapters.iter().find(|c| c.chapter_id == id) {
                current_id = self.find_parent_id(chapter.chapter_id);
                if current_id.is_some() {
                    level += 1;
                }
            } else {
                break;
            }
        }

        level
    }

    fn find_parent_id(&self, chapter_id: Uuid) -> Option<Uuid> {
        for chapter in &self.chapters {
            if chapter
                .children
                .iter()
                .any(|&i| self.chapters[i].chapter_id == chapter_id)
            {
                return Some(chapter.chapter_id);
            }
        }
        None
    }

    pub fn get_statistics(&self) -> PresentationStatistics {
        PresentationStatistics {
            total_chapters: self.chapters.len(),
            current_position: self.current_index,
            total_words: self
                .chapters
                .iter()
                .map(|c| c.content.split_whitespace().count())
                .sum(),
            total_characters: self
                .chapters
                .iter()
                .map(|c| c.content.chars().count())
                .sum(),
            average_words_per_chapter: if self.chapters.is_empty() {
                0
            } else {
                self.chapters
                    .iter()
                    .map(|c| c.content.split_whitespace().count())
                    .sum::<usize>()
                    / self.chapters.len()
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationInfo {
    pub current_index: usize,
    pub total_chapters: usize,
    pub progress: f64,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub has_children: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Next,
    Previous,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationStatistics {
    pub total_chapters: usize,
    pub current_position: usize,
    pub total_words: usize,
    pub total_characters: usize,
    pub average_words_per_chapter: usize,
}

impl Default for PresentationMode {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for PresentationSettings {
    fn default() -> Self {
        Self {
            auto_advance: false,
            auto_advance_seconds: 30,
            show_node_diagram: true,
            show_connections: true,
            show_research: false,
            full_screen: false,
            display_mode: DisplayMode::SplitView,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::{Chapter, NodeType};

    #[test]
    fn test_presentation_creation() {
        let mut presentation = PresentationMode::new();
        assert!(!presentation.active);
        assert_eq!(presentation.current_index, 0);
    }

    #[test]
    fn test_start_presentation() {
        let mut presentation = PresentationMode::new();
        let chapters = vec![
            Chapter::new(NodeType::Chapter, "Chapter 1".to_string()),
            Chapter::new(NodeType::Chapter, "Chapter 2".to_string()),
        ];

        presentation.start(&chapters);
        assert!(presentation.active);
        assert_eq!(presentation.chapters.len(), 2);
    }

    #[test]
    fn test_navigation() {
        let mut presentation = PresentationMode::new();
        let chapters = vec![
            Chapter::new("Chapter 1".to_string(), NodeType::Chapter),
            Chapter::new("Chapter 2".to_string(), NodeType::Chapter),
            Chapter::new("Chapter 3".to_string(), NodeType::Chapter),
        ];

        presentation.start(&chapters);
        assert!(presentation.next());
        assert_eq!(presentation.current_index, 1);
        assert!(presentation.previous());
        assert_eq!(presentation.current_index, 0);
    }

    #[test]
    fn test_progress() {
        let mut presentation = PresentationMode::new();
        let chapters = vec![
            Chapter::new("Chapter 1".to_string(), NodeType::Chapter),
            Chapter::new("Chapter 2".to_string(), NodeType::Chapter),
        ];

        presentation.start(&chapters);
        let progress = presentation.get_progress();
        assert_eq!(progress, 0.5);
    }

    #[test]
    fn test_search() {
        let mut presentation = PresentationMode::new();
        let mut chapters = vec![
            Chapter::new("Introduction".to_string(), NodeType::Chapter),
            Chapter::new("Chapter 1".to_string(), NodeType::Chapter),
        ];
        chapters[0].content = "This is the intro".to_string();
        chapters[1].content = "This is chapter one".to_string();

        presentation.start(&chapters);
        let results = presentation.search("intro");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0], 0);
    }

    #[test]
    fn test_navigation_info() {
        let mut presentation = PresentationMode::new();
        let chapters = vec![
            Chapter::new(NodeType::Chapter, "Chapter 1".to_string()),
            Chapter::new(NodeType::Chapter, "Chapter 2".to_string()),
        ];

        presentation.start(&chapters);
        let info = presentation.get_navigation_info();
        assert_eq!(info.total_chapters, 2);
        assert_eq!(info.progress, 0.5);
        assert!(!info.can_go_back);
        assert!(info.can_go_forward);
    }
}
