use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchDatabase {
    pub characters: HashMap<String, Character>,
    pub locations: HashMap<String, Location>,
    pub items: HashMap<String, Item>,
    pub concepts: HashMap<String, Concept>,
    pub notes: HashMap<String, Note>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub description: String,
    pub personality: String,
    pub background: String,
    pub appearance: String,
    pub motivations: String,
    pub conflicts: String,
    pub relationships: HashMap<String, String>, // character_id -> relationship description
    pub tags: Vec<String>,
    pub linked_chapters: Vec<Uuid>,
    pub images: Vec<String>,
    pub created_at: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub description: String,
    pub atmosphere: String,
    pub significance: String,
    pub history: String,
    pub geography: String,
    pub linked_locations: Vec<String>, // location_ids
    pub tags: Vec<String>,
    pub linked_chapters: Vec<Uuid>,
    pub images: Vec<String>,
    pub created_at: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub properties: String,
    pub significance: String,
    pub owner: Option<String>,    // character_id
    pub location: Option<String>, // location_id
    pub tags: Vec<String>,
    pub linked_chapters: Vec<Uuid>,
    pub images: Vec<String>,
    pub created_at: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Concept {
    pub id: String,
    pub name: String,
    pub description: String,
    pub details: String,
    pub examples: Vec<String>,
    pub related_concepts: Vec<String>,
    pub tags: Vec<String>,
    pub linked_chapters: Vec<Uuid>,
    pub created_at: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub category: String,
    pub priority: NotePriority,
    pub tags: Vec<String>,
    pub linked_chapters: Vec<Uuid>,
    pub linked_research: Vec<String>, // research item ids
    pub created_at: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotePriority {
    Low,
    Medium,
    High,
    Critical,
}

impl Character {
    pub fn new(name: String) -> Self {
        let id = format!("char_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id: id.clone(),
            name,
            aliases: Vec::new(),
            description: String::new(),
            personality: String::new(),
            background: String::new(),
            appearance: String::new(),
            motivations: String::new(),
            conflicts: String::new(),
            relationships: HashMap::new(),
            tags: Vec::new(),
            linked_chapters: Vec::new(),
            images: Vec::new(),
            created_at: now.clone(),
            modified_at: now,
        }
    }

    pub fn add_alias(&mut self, alias: String) {
        if !self.aliases.contains(&alias) {
            self.aliases.push(alias);
            self.update_modified();
        }
    }

    pub fn add_relationship(&mut self, character_id: String, description: String) {
        self.relationships.insert(character_id, description);
        self.update_modified();
    }

    pub fn link_chapter(&mut self, chapter_id: Uuid) {
        if !self.linked_chapters.contains(&chapter_id) {
            self.linked_chapters.push(chapter_id);
            self.update_modified();
        }
    }

    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
        self.linked_chapters.retain(|&id| id != chapter_id);
        self.update_modified();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl Location {
    pub fn new(name: String) -> Self {
        let id = format!("loc_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id: id.clone(),
            name,
            aliases: Vec::new(),
            description: String::new(),
            atmosphere: String::new(),
            significance: String::new(),
            history: String::new(),
            geography: String::new(),
            linked_locations: Vec::new(),
            tags: Vec::new(),
            linked_chapters: Vec::new(),
            images: Vec::new(),
            created_at: now.clone(),
            modified_at: now,
        }
    }

    pub fn add_alias(&mut self, alias: String) {
        if !self.aliases.contains(&alias) {
            self.aliases.push(alias);
            self.update_modified();
        }
    }

    pub fn link_location(&mut self, location_id: String) {
        if !self.linked_locations.contains(&location_id) {
            self.linked_locations.push(location_id);
            self.update_modified();
        }
    }

    pub fn link_chapter(&mut self, chapter_id: Uuid) {
        if !self.linked_chapters.contains(&chapter_id) {
            self.linked_chapters.push(chapter_id);
            self.update_modified();
        }
    }

    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
        self.linked_chapters.retain(|&id| id != chapter_id);
        self.update_modified();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl Item {
    pub fn new(name: String) -> Self {
        let id = format!("item_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id: id.clone(),
            name,
            description: String::new(),
            category: String::new(),
            properties: String::new(),
            significance: String::new(),
            owner: None,
            location: None,
            tags: Vec::new(),
            linked_chapters: Vec::new(),
            images: Vec::new(),
            created_at: now.clone(),
            modified_at: now,
        }
    }

    pub fn link_chapter(&mut self, chapter_id: Uuid) {
        if !self.linked_chapters.contains(&chapter_id) {
            self.linked_chapters.push(chapter_id);
            self.update_modified();
        }
    }

    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
        self.linked_chapters.retain(|&id| id != chapter_id);
        self.update_modified();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl Concept {
    pub fn new(name: String) -> Self {
        let id = format!(
            "concept_{}",
            uuid::Uuid::new_v4().to_string().replace("-", "")
        );
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id: id.clone(),
            name,
            description: String::new(),
            details: String::new(),
            examples: Vec::new(),
            related_concepts: Vec::new(),
            tags: Vec::new(),
            linked_chapters: Vec::new(),
            created_at: now.clone(),
            modified_at: now,
        }
    }

    pub fn add_example(&mut self, example: String) {
        if !self.examples.contains(&example) {
            self.examples.push(example);
            self.update_modified();
        }
    }

    pub fn link_concept(&mut self, concept_id: String) {
        if !self.related_concepts.contains(&concept_id) {
            self.related_concepts.push(concept_id);
            self.update_modified();
        }
    }

    pub fn link_chapter(&mut self, chapter_id: Uuid) {
        if !self.linked_chapters.contains(&chapter_id) {
            self.linked_chapters.push(chapter_id);
            self.update_modified();
        }
    }

    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
        self.linked_chapters.retain(|&id| id != chapter_id);
        self.update_modified();
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl Note {
    pub fn new(title: String) -> Self {
        let id = format!("note_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        let now = chrono::Utc::now().to_rfc3339();

        Self {
            id: id.clone(),
            title,
            content: String::new(),
            category: "General".to_string(),
            priority: NotePriority::Medium,
            tags: Vec::new(),
            linked_chapters: Vec::new(),
            linked_research: Vec::new(),
            created_at: now.clone(),
            modified_at: now,
        }
    }

    pub fn link_chapter(&mut self, chapter_id: Uuid) {
        if !self.linked_chapters.contains(&chapter_id) {
            self.linked_chapters.push(chapter_id);
            self.update_modified();
        }
    }

    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
        self.linked_chapters.retain(|&id| id != chapter_id);
        self.update_modified();
    }

    pub fn link_research(&mut self, research_id: String) {
        if !self.linked_research.contains(&research_id) {
            self.linked_research.push(research_id);
            self.update_modified();
        }
    }

    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.update_modified();
        }
    }

    fn update_modified(&mut self) {
        self.modified_at = chrono::Utc::now().to_rfc3339();
    }
}

impl ResearchDatabase {
    pub fn new() -> Self {
        Self {
            characters: HashMap::new(),
            locations: HashMap::new(),
            items: HashMap::new(),
            concepts: HashMap::new(),
            notes: HashMap::new(),
        }
    }

    pub fn add_character(&mut self, character: Character) -> String {
        let id = character.id.clone();
        self.characters.insert(id.clone(), character);
        id
    }

    pub fn get_character(&self, id: &str) -> Option<&Character> {
        self.characters.get(id)
    }

    pub fn get_character_mut(&mut self, id: &str) -> Option<&mut Character> {
        self.characters.get_mut(id)
    }

    pub fn remove_character(&mut self, id: &str) -> bool {
        self.characters.remove(id).is_some()
    }

    pub fn add_location(&mut self, location: Location) -> String {
        let id = location.id.clone();
        self.locations.insert(id.clone(), location);
        id
    }

    pub fn get_location(&self, id: &str) -> Option<&Location> {
        self.locations.get(id)
    }

    pub fn get_location_mut(&mut self, id: &str) -> Option<&mut Location> {
        self.locations.get_mut(id)
    }

    pub fn remove_location(&mut self, id: &str) -> bool {
        self.locations.remove(id).is_some()
    }

    pub fn add_item(&mut self, item: Item) -> String {
        let id = item.id.clone();
        self.items.insert(id.clone(), item);
        id
    }

    pub fn get_item(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    pub fn get_item_mut(&mut self, id: &str) -> Option<&mut Item> {
        self.items.get_mut(id)
    }

    pub fn remove_item(&mut self, id: &str) -> bool {
        self.items.remove(id).is_some()
    }

    pub fn add_concept(&mut self, concept: Concept) -> String {
        let id = concept.id.clone();
        self.concepts.insert(id.clone(), concept);
        id
    }

    pub fn get_concept(&self, id: &str) -> Option<&Concept> {
        self.concepts.get(id)
    }

    pub fn get_concept_mut(&mut self, id: &str) -> Option<&mut Concept> {
        self.concepts.get_mut(id)
    }

    pub fn remove_concept(&mut self, id: &str) -> bool {
        self.concepts.remove(id).is_some()
    }

    pub fn add_note(&mut self, note: Note) -> String {
        let id = note.id.clone();
        self.notes.insert(id.clone(), note);
        id
    }

    pub fn get_note(&self, id: &str) -> Option<&Note> {
        self.notes.get(id)
    }

    pub fn get_note_mut(&mut self, id: &str) -> Option<&mut Note> {
        self.notes.get_mut(id)
    }

    pub fn remove_note(&mut self, id: &str) -> bool {
        self.notes.remove(id).is_some()
    }

    pub fn search(&self, query: &str) -> Vec<ResearchResult> {
        let mut results = Vec::new();
        let query_lower = query.to_lowercase();

        // Search characters
        for (id, char) in &self.characters {
            if char.name.to_lowercase().contains(&query_lower)
                || char.description.to_lowercase().contains(&query_lower)
                || char.personality.to_lowercase().contains(&query_lower)
                || char
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query_lower))
            {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Character,
                    title: char.name.clone(),
                    description: char.description.clone(),
                });
            }
        }

        // Search locations
        for (id, loc) in &self.locations {
            if loc.name.to_lowercase().contains(&query_lower)
                || loc.description.to_lowercase().contains(&query_lower)
                || loc
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query_lower))
            {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Location,
                    title: loc.name.clone(),
                    description: loc.description.clone(),
                });
            }
        }

        // Search items
        for (id, item) in &self.items {
            if item.name.to_lowercase().contains(&query_lower)
                || item.description.to_lowercase().contains(&query_lower)
                || item
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query_lower))
            {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Item,
                    title: item.name.clone(),
                    description: item.description.clone(),
                });
            }
        }

        // Search concepts
        for (id, concept) in &self.concepts {
            if concept.name.to_lowercase().contains(&query_lower)
                || concept.description.to_lowercase().contains(&query_lower)
                || concept
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query_lower))
            {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Concept,
                    title: concept.name.clone(),
                    description: concept.description.clone(),
                });
            }
        }

        // Search notes
        for (id, note) in &self.notes {
            if note.title.to_lowercase().contains(&query_lower)
                || note.content.to_lowercase().contains(&query_lower)
                || note
                    .tags
                    .iter()
                    .any(|t| t.to_lowercase().contains(&query_lower))
            {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Note,
                    title: note.title.clone(),
                    description: note.content.clone(),
                });
            }
        }

        results
    }

    pub fn get_research_for_chapter(&self, chapter_id: Uuid) -> Vec<ResearchResult> {
        let mut results = Vec::new();

        // Find linked characters
        for (id, char) in &self.characters {
            if char.linked_chapters.contains(&chapter_id) {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Character,
                    title: char.name.clone(),
                    description: char.description.clone(),
                });
            }
        }

        // Find linked locations
        for (id, loc) in &self.locations {
            if loc.linked_chapters.contains(&chapter_id) {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Location,
                    title: loc.name.clone(),
                    description: loc.description.clone(),
                });
            }
        }

        // Find linked items
        for (id, item) in &self.items {
            if item.linked_chapters.contains(&chapter_id) {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Item,
                    title: item.name.clone(),
                    description: item.description.clone(),
                });
            }
        }

        // Find linked concepts
        for (id, concept) in &self.concepts {
            if concept.linked_chapters.contains(&chapter_id) {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Concept,
                    title: concept.name.clone(),
                    description: concept.description.clone(),
                });
            }
        }

        // Find linked notes
        for (id, note) in &self.notes {
            if note.linked_chapters.contains(&chapter_id) {
                results.push(ResearchResult {
                    id: id.clone(),
                    item_type: ResearchItemType::Note,
                    title: note.title.clone(),
                    description: note.content.clone(),
                });
            }
        }

        results
    }

    pub fn get_all_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = Vec::new();
        let mut tag_set: std::collections::HashSet<_> = std::collections::HashSet::new();

        for char in self.characters.values() {
            for tag in &char.tags {
                if tag_set.insert(tag.clone()) {
                    tags.push(tag.clone());
                }
            }
        }

        for loc in self.locations.values() {
            for tag in &loc.tags {
                if tag_set.insert(tag.clone()) {
                    tags.push(tag.clone());
                }
            }
        }

        for item in self.items.values() {
            for tag in &item.tags {
                if tag_set.insert(tag.clone()) {
                    tags.push(tag.clone());
                }
            }
        }

        for concept in self.concepts.values() {
            for tag in &concept.tags {
                if tag_set.insert(tag.clone()) {
                    tags.push(tag.clone());
                }
            }
        }

        for note in self.notes.values() {
            for tag in &note.tags {
                if tag_set.insert(tag.clone()) {
                    tags.push(tag.clone());
                }
            }
        }

        tags.sort();
        tags
    }

    pub fn get_statistics(&self) -> ResearchStatistics {
        ResearchStatistics {
            total_characters: self.characters.len(),
            total_locations: self.locations.len(),
            total_items: self.items.len(),
            total_concepts: self.concepts.len(),
            total_notes: self.notes.len(),
            total_tags: self.get_all_tags().len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchResult {
    pub id: String,
    pub item_type: ResearchItemType,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResearchItemType {
    Character,
    Location,
    Item,
    Concept,
    Note,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchStatistics {
    pub total_characters: usize,
    pub total_locations: usize,
    pub total_items: usize,
    pub total_concepts: usize,
    pub total_notes: usize,
    pub total_tags: usize,
}

impl Default for ResearchDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_character_creation() {
        let character = Character::new("John Doe".to_string());
        assert_eq!(character.name, "John Doe");
        assert!(!character.id.is_empty());
    }

    #[test]
    fn test_database_creation() {
        let db = ResearchDatabase::new();
        assert_eq!(db.characters.len(), 0);
        assert_eq!(db.locations.len(), 0);
    }

    #[test]
    fn test_add_character() {
        let mut db = ResearchDatabase::new();
        let character = Character::new("Jane Doe".to_string());
        let id = db.add_character(character);
        assert_eq!(db.characters.len(), 1);
        assert_eq!(db.get_character(&id).unwrap().name, "Jane Doe");
    }

    #[test]
    fn test_link_chapter() {
        let mut db = ResearchDatabase::new();
        let mut character = Character::new("Test Character".to_string());
        let chapter_id1 = Uuid::new_v4();
        let chapter_id2 = Uuid::new_v4();
        character.link_chapter(chapter_id1);
        character.link_chapter(chapter_id2);
        assert_eq!(character.linked_chapters.len(), 2);
    }

    #[test]
    fn test_search() {
        let mut db = ResearchDatabase::new();
        let mut character = Character::new("Hero".to_string());
        character.description = "Main protagonist".to_string();
        db.add_character(character);

        let results = db.search("hero");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Hero");
    }

    #[test]
    fn test_get_research_for_chapter() {
        let mut db = ResearchDatabase::new();
        let mut character = Character::new("Test Character".to_string());
        let chapter_id = Uuid::new_v4();
        character.link_chapter(chapter_id);
        db.add_character(character);

        let results = db.get_research_for_chapter(chapter_id);
        assert_eq!(results.len(), 1);
    }
}
