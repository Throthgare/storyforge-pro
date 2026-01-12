use crate::chapter::{Chapter, NodeType};
use egui::{Color32, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: TemplateCategory,
    pub chapters: Vec<TemplateChapter>,
    pub connections: Vec<TemplateConnection>,
    pub metadata: TemplateMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateChapter {
    pub title: String,
    pub node_type: NodeType,
    pub position: (f32, f32),
    pub content: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateConnection {
    pub from_title: String,
    pub to_title: String,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateMetadata {
    pub author: String,
    pub difficulty: Difficulty,
    pub estimated_words: u32,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemplateCategory {
    Novel,
    Screenplay,
    ShortStory,
    Series,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

#[derive(Clone, Debug)]
pub struct TemplateManager {
    templates: HashMap<String, StoryTemplate>,
}

impl TemplateManager {
    pub fn new() -> Self {
        let mut manager = Self {
            templates: HashMap::new(),
        };
        manager.load_builtin_templates();
        manager
    }

    fn load_builtin_templates(&mut self) {
        // Three-Act Structure Template
        let three_act = StoryTemplate {
            id: "three_act_structure".to_string(),
            name: "Three-Act Structure".to_string(),
            description: "Classic three-act structure with setup, confrontation, and resolution".to_string(),
            category: TemplateCategory::Novel,
            chapters: vec![
                TemplateChapter {
                    title: "Act I: Setup".to_string(),
                    node_type: NodeType::Part,
                    position: (400.0, 100.0),
                    content: "Introduction of main characters, setting, and the inciting incident.".to_string(),
                    notes: "Approximately 25% of your story".to_string(),
                },
                TemplateChapter {
                    title: "Inciting Incident".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 200.0),
                    content: "The event that disrupts the protagonist's ordinary world and sets the story in motion.".to_string(),
                    notes: "Must happen within the first 10-15% of the story".to_string(),
                },
                TemplateChapter {
                    title: "Plot Point 1".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 200.0),
                    content: "Major turning point that propels the protagonist into the main conflict.".to_string(),
                    notes: "End of Act I".to_string(),
                },
                TemplateChapter {
                    title: "Act II: Confrontation".to_string(),
                    node_type: NodeType::Part,
                    position: (400.0, 350.0),
                    content: "The protagonist faces obstacles and develops the story through rising action.".to_string(),
                    notes: "Approximately 50% of your story".to_string(),
                },
                TemplateChapter {
                    title: "Midpoint".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 450.0),
                    content: "Major revelation or event that shifts the story's direction and raises stakes.".to_string(),
                    notes: "Center of the story - should be a significant moment".to_string(),
                },
                TemplateChapter {
                    title: "Plot Point 2".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 550.0),
                    content: "The lowest point for the protagonist, leading to the final confrontation.".to_string(),
                    notes: "End of Act II - all seems lost".to_string(),
                },
                TemplateChapter {
                    title: "Act III: Resolution".to_string(),
                    node_type: NodeType::Part,
                    position: (400.0, 700.0),
                    content: "The climax, falling action, and resolution of the story.".to_string(),
                    notes: "Approximately 25% of your story".to_string(),
                },
                TemplateChapter {
                    title: "Climax".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 800.0),
                    content: "The final confrontation where the protagonist faces the main conflict directly.".to_string(),
                    notes: "Highest point of tension and emotion".to_string(),
                },
                TemplateChapter {
                    title: "Resolution".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 900.0),
                    content: "The aftermath of the climax and the new normal for the protagonist.".to_string(),
                    notes: "Tie up loose ends and show character growth".to_string(),
                },
            ],
            connections: vec![
                TemplateConnection {
                    from_title: "Act I: Setup".to_string(),
                    to_title: "Inciting Incident".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Inciting Incident".to_string(),
                    to_title: "Plot Point 1".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Plot Point 1".to_string(),
                    to_title: "Act II: Confrontation".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Act II: Confrontation".to_string(),
                    to_title: "Midpoint".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Midpoint".to_string(),
                    to_title: "Plot Point 2".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Plot Point 2".to_string(),
                    to_title: "Act III: Resolution".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Act III: Resolution".to_string(),
                    to_title: "Climax".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Climax".to_string(),
                    to_title: "Resolution".to_string(),
                    style: "curved".to_string(),
                },
            ],
            metadata: TemplateMetadata {
                author: "Classic Structure".to_string(),
                difficulty: Difficulty::Beginner,
                estimated_words: 80000,
                genres: vec!["All".to_string()],
                tags: vec!["structure".to_string(), "classic".to_string(), "three-act".to_string()],
            },
        };

        self.templates.insert(three_act.id.clone(), three_act);

        // Hero's Journey Template
        let hero_journey = StoryTemplate {
            id: "heros_journey".to_string(),
            name: "Hero's Journey".to_string(),
            description: "Joseph Campbell's monomyth structure following the hero's transformation"
                .to_string(),
            category: TemplateCategory::Novel,
            chapters: vec![
                TemplateChapter {
                    title: "Ordinary World".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 100.0),
                    content: "The hero's normal life before the adventure begins.".to_string(),
                    notes: "Establish the hero's starting point".to_string(),
                },
                TemplateChapter {
                    title: "Call to Adventure".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 150.0),
                    content: "The hero is presented with a challenge or opportunity.".to_string(),
                    notes: "The inciting incident".to_string(),
                },
                TemplateChapter {
                    title: "Refusal of the Call".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 200.0),
                    content: "The hero initially hesitates or rejects the adventure.".to_string(),
                    notes: "Shows fear or reluctance".to_string(),
                },
                TemplateChapter {
                    title: "Meeting the Mentor".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 300.0),
                    content: "The hero encounters a mentor who provides guidance or tools."
                        .to_string(),
                    notes: "Establish the mentor figure".to_string(),
                },
                TemplateChapter {
                    title: "Crossing the Threshold".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 400.0),
                    content: "The hero leaves the ordinary world and enters the special world."
                        .to_string(),
                    notes: "Point of no return".to_string(),
                },
                TemplateChapter {
                    title: "Tests, Allies, Enemies".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 500.0),
                    content: "The hero faces challenges and makes allies and enemies.".to_string(),
                    notes: "Exploration of the new world".to_string(),
                },
                TemplateChapter {
                    title: "Approach to Inmost Cave".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 600.0),
                    content: "The hero prepares for the major challenge or ordeal.".to_string(),
                    notes: "Building tension and anticipation".to_string(),
                },
                TemplateChapter {
                    title: "The Ordeal".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 700.0),
                    content: "The hero faces a life-or-death situation at the story's climax."
                        .to_string(),
                    notes: "The central crisis of the story".to_string(),
                },
                TemplateChapter {
                    title: "Reward (Seizing the Sword)".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 800.0),
                    content: "The hero survives and gains something important.".to_string(),
                    notes: "Celebration and reflection".to_string(),
                },
                TemplateChapter {
                    title: "The Road Back".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 900.0),
                    content: "The hero must return to the ordinary world with the reward."
                        .to_string(),
                    notes: "Journey home with new complications".to_string(),
                },
                TemplateChapter {
                    title: "Resurrection".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 1000.0),
                    content: "Final test where the hero is transformed and reborn.".to_string(),
                    notes: "Final climax and purification".to_string(),
                },
                TemplateChapter {
                    title: "Return with Elixir".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 1100.0),
                    content: "The hero returns home transformed and shares the reward.".to_string(),
                    notes: "Resolution and restoration of balance".to_string(),
                },
            ],
            connections: vec![
                TemplateConnection {
                    from_title: "Ordinary World".to_string(),
                    to_title: "Call to Adventure".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Call to Adventure".to_string(),
                    to_title: "Refusal of the Call".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Refusal of the Call".to_string(),
                    to_title: "Meeting the Mentor".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Meeting the Mentor".to_string(),
                    to_title: "Crossing the Threshold".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Crossing the Threshold".to_string(),
                    to_title: "Tests, Allies, Enemies".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Tests, Allies, Enemies".to_string(),
                    to_title: "Approach to Inmost Cave".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Approach to Inmost Cave".to_string(),
                    to_title: "The Ordeal".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "The Ordeal".to_string(),
                    to_title: "Reward (Seizing the Sword)".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Reward (Seizing the Sword)".to_string(),
                    to_title: "The Road Back".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "The Road Back".to_string(),
                    to_title: "Resurrection".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Resurrection".to_string(),
                    to_title: "Return with Elixir".to_string(),
                    style: "curved".to_string(),
                },
            ],
            metadata: TemplateMetadata {
                author: "Joseph Campbell".to_string(),
                difficulty: Difficulty::Intermediate,
                estimated_words: 100000,
                genres: vec![
                    "Fantasy".to_string(),
                    "Adventure".to_string(),
                    "Mythology".to_string(),
                ],
                tags: vec![
                    "myth".to_string(),
                    "adventure".to_string(),
                    "transformation".to_string(),
                ],
            },
        };

        self.templates.insert(hero_journey.id.clone(), hero_journey);

        // Save the Cat Template
        let save_cat = StoryTemplate {
            id: "save_the_cat".to_string(),
            name: "Save the Cat".to_string(),
            description: "Blake Snyder's screenwriting structure for compelling storytelling"
                .to_string(),
            category: TemplateCategory::Screenplay,
            chapters: vec![
                TemplateChapter {
                    title: "Opening Image".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 100.0),
                    content: "A visual that represents the struggle and tone of the story."
                        .to_string(),
                    notes: "Set the mood and theme".to_string(),
                },
                TemplateChapter {
                    title: "Theme Stated".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 200.0),
                    content: "Someone (usually not the hero) states the theme.".to_string(),
                    notes: "Subtle introduction of the story's message".to_string(),
                },
                TemplateChapter {
                    title: "Set-Up".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 250.0),
                    content: "Establish the hero's world and flaws before the adventure."
                        .to_string(),
                    notes: "Show what's missing in hero's life".to_string(),
                },
                TemplateChapter {
                    title: "Catalyst".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 300.0),
                    content: "Life-changing event that disrupts the status quo.".to_string(),
                    notes: "The inciting incident".to_string(),
                },
                TemplateChapter {
                    title: "Debate".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 400.0),
                    content: "The hero hesitates, fearing the journey ahead.".to_string(),
                    notes: "Show the stakes and fear".to_string(),
                },
                TemplateChapter {
                    title: "Break into Two".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 500.0),
                    content: "The hero leaves the comfortable world and enters the adventure."
                        .to_string(),
                    notes: "Point of no return".to_string(),
                },
                TemplateChapter {
                    title: "B Story".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 600.0),
                    content: "Introduction of a secondary story, often a love story.".to_string(),
                    notes: "Carries the theme".to_string(),
                },
                TemplateChapter {
                    title: "Fun and Games".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 650.0),
                    content: "The hero explores the new world and faces challenges.".to_string(),
                    notes: "The promise of the premise".to_string(),
                },
                TemplateChapter {
                    title: "Midpoint".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 700.0),
                    content: "False victory or defeat that raises the stakes.".to_string(),
                    notes: "Story direction changes".to_string(),
                },
                TemplateChapter {
                    title: "Bad Guys Close In".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 800.0),
                    content: "The hero faces internal and external pressures.".to_string(),
                    notes: "Building tension and crisis".to_string(),
                },
                TemplateChapter {
                    title: "All Is Lost".to_string(),
                    node_type: NodeType::Chapter,
                    position: (200.0, 900.0),
                    content: "The hero hits rock bottom and experiences a major loss.".to_string(),
                    notes: "The lowest point".to_string(),
                },
                TemplateChapter {
                    title: "Dark Night of the Soul".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 950.0),
                    content: "The hero processes the loss and finds hope.".to_string(),
                    notes: "Internal reflection".to_string(),
                },
                TemplateChapter {
                    title: "Break into Three".to_string(),
                    node_type: NodeType::Chapter,
                    position: (600.0, 1000.0),
                    content:
                        "The hero finds the solution and prepares for the final confrontation."
                            .to_string(),
                    notes: "Turning point toward resolution".to_string(),
                },
                TemplateChapter {
                    title: "Finale".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 1100.0),
                    content: "The hero faces the final challenge and triumphs.".to_string(),
                    notes: "Climax and resolution".to_string(),
                },
                TemplateChapter {
                    title: "Final Image".to_string(),
                    node_type: NodeType::Chapter,
                    position: (400.0, 1200.0),
                    content: "A visual contrast to the opening, showing the hero's transformation."
                        .to_string(),
                    notes: "Demonstrate the change".to_string(),
                },
            ],
            connections: vec![
                TemplateConnection {
                    from_title: "Opening Image".to_string(),
                    to_title: "Theme Stated".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Theme Stated".to_string(),
                    to_title: "Set-Up".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Set-Up".to_string(),
                    to_title: "Catalyst".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Catalyst".to_string(),
                    to_title: "Debate".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Debate".to_string(),
                    to_title: "Break into Two".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Break into Two".to_string(),
                    to_title: "B Story".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "B Story".to_string(),
                    to_title: "Fun and Games".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Fun and Games".to_string(),
                    to_title: "Midpoint".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Midpoint".to_string(),
                    to_title: "Bad Guys Close In".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Bad Guys Close In".to_string(),
                    to_title: "All Is Lost".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "All Is Lost".to_string(),
                    to_title: "Dark Night of the Soul".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Dark Night of the Soul".to_string(),
                    to_title: "Break into Three".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Break into Three".to_string(),
                    to_title: "Finale".to_string(),
                    style: "curved".to_string(),
                },
                TemplateConnection {
                    from_title: "Finale".to_string(),
                    to_title: "Final Image".to_string(),
                    style: "curved".to_string(),
                },
            ],
            metadata: TemplateMetadata {
                author: "Blake Snyder".to_string(),
                difficulty: Difficulty::Intermediate,
                estimated_words: 90000,
                genres: vec!["Screenplay".to_string(), "Commercial".to_string()],
                tags: vec![
                    "screenwriting".to_string(),
                    "structure".to_string(),
                    "commercial".to_string(),
                ],
            },
        };

        self.templates.insert(save_cat.id.clone(), save_cat);
    }

    pub fn get_template(&self, id: &str) -> Option<&StoryTemplate> {
        self.templates.get(id)
    }

    pub fn get_all_templates(&self) -> Vec<&StoryTemplate> {
        self.templates.values().collect()
    }

    pub fn get_templates_by_category(&self, category: TemplateCategory) -> Vec<&StoryTemplate> {
        self.templates
            .values()
            .filter(|t| t.category == category)
            .collect()
    }

    pub fn add_template(&mut self, template: StoryTemplate) -> Result<(), String> {
        if self.templates.contains_key(&template.id) {
            return Err(format!("Template with id {} already exists", template.id));
        }
        self.templates.insert(template.id.clone(), template);
        Ok(())
    }

    pub fn remove_template(&mut self, id: &str) -> bool {
        self.templates.remove(id).is_some()
    }

    pub fn apply_template(
        &self,
        id: &str,
    ) -> Result<(Vec<Chapter>, Vec<crate::connections::Connection>), String> {
        let template = self
            .get_template(id)
            .ok_or_else(|| format!("Template {} not found", id))?;

        let mut chapters = Vec::new();
        let mut title_to_id: HashMap<String, Uuid> = HashMap::new();

        // Create chapters
        for template_chapter in &template.chapters {
            let mut chapter =
                Chapter::new(template_chapter.node_type, template_chapter.title.clone());
            chapter.position = Vec2::new(template_chapter.position.0, template_chapter.position.1);
            chapter.content = template_chapter.content.clone();
            // id is already set in Chapter::new()

            title_to_id.insert(template_chapter.title.clone(), chapter.id);
            chapters.push(chapter);
        }

        // Create connections
        let mut connections = Vec::new();
        for template_conn in &template.connections {
            if let (Some(&from_id), Some(&to_id)) = (
                title_to_id.get(&template_conn.from_title),
                title_to_id.get(&template_conn.to_title),
            ) {
                connections.push(crate::connections::Connection {
                    hovered: false,
                    selected: false,
                    id: Uuid::new_v4(),
                    source_id: from_id,
                    target_id: to_id,
                    style: crate::connections::ConnectionStyle::Curved,
                    color: Color32::GRAY,
                    thickness: 2.0,
                    show_arrow: true,
                });
            }
        }

        Ok((chapters, connections))
    }

    pub fn search_templates(&self, query: &str) -> Vec<&StoryTemplate> {
        let query_lower = query.to_lowercase();
        self.templates
            .values()
            .filter(|t| {
                t.name.to_lowercase().contains(&query_lower)
                    || t.description.to_lowercase().contains(&query_lower)
                    || t.metadata
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(&query_lower))
                    || t.metadata
                        .genres
                        .iter()
                        .any(|genre| genre.to_lowercase().contains(&query_lower))
            })
            .collect()
    }
}

impl Default for TemplateManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_manager_creation() {
        let manager = TemplateManager::new();
        assert!(manager.get_all_templates().len() > 0);
    }

    #[test]
    fn test_get_template() {
        let manager = TemplateManager::new();
        let template = manager.get_template("three_act_structure");
        assert!(template.is_some());
        assert_eq!(template.unwrap().name, "Three-Act Structure");
    }

    #[test]
    fn test_apply_template() {
        let manager = TemplateManager::new();
        let (chapters, connections) = manager.apply_template("three_act_structure").unwrap();
        assert!(chapters.len() > 0);
        assert!(connections.len() > 0);
    }

    #[test]
    fn test_search_templates() {
        let manager = TemplateManager::new();
        let results = manager.search_templates("three");
        assert!(results.len() > 0);
    }

    #[test]
    fn test_add_custom_template() {
        let mut manager = TemplateManager::new();
        let template = StoryTemplate {
            id: "custom".to_string(),
            name: "Custom Template".to_string(),
            description: "A custom template".to_string(),
            category: TemplateCategory::Custom,
            chapters: vec![],
            connections: vec![],
            metadata: TemplateMetadata {
                author: "User".to_string(),
                difficulty: Difficulty::Beginner,
                estimated_words: 0,
                genres: vec![],
                tags: vec![],
            },
        };

        manager.add_template(template).unwrap();
        assert!(manager.get_template("custom").is_some());
    }
}
