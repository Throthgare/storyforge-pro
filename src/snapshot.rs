use crate::project::Project;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: Uuid,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub project_data: String, // Serialized project data
    pub size_bytes: u64,
    pub auto_created: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotManager {
    pub snapshots: Vec<Snapshot>,
    pub max_snapshots: usize,
    pub auto_snapshot_enabled: bool,
    pub auto_snapshot_interval_hours: u32,
    pub last_auto_snapshot: Option<DateTime<Utc>>,
}

impl SnapshotManager {
    pub fn new() -> Self {
        Self {
            snapshots: Vec::new(),
            max_snapshots: 50,
            auto_snapshot_enabled: true,
            auto_snapshot_interval_hours: 24,
            last_auto_snapshot: None,
        }
    }

    pub fn create_snapshot(
        &mut self,
        project: &Project,
        description: String,
    ) -> Result<Uuid, String> {
        let id = Uuid::new_v4();

        let project_data = serde_json::to_string(project)
            .map_err(|e| format!("Failed to serialize project: {}", e))?;

        let size_bytes = project_data.len() as u64;

        let snapshot = Snapshot {
            id: id.clone(),
            description,
            created_at: Utc::now(),
            project_data,
            size_bytes,
            auto_created: false,
        };

        self.snapshots.push(snapshot);
        self.cleanup_old_snapshots();

        Ok(id)
    }

    pub fn create_auto_snapshot(&mut self, project: &Project) -> Result<Option<Uuid>, String> {
        if !self.auto_snapshot_enabled {
            return Ok(None);
        }

        let now = Utc::now();

        // Check if we need to create an auto snapshot
        if let Some(last) = self.last_auto_snapshot {
            let hours_elapsed = (now - last).num_hours() as u32;
            if hours_elapsed < self.auto_snapshot_interval_hours {
                return Ok(None);
            }
        }

        let description = format!("Auto-snapshot: {}", now.format("%Y-%m-%d %H:%M"));
        let id = self.create_snapshot(project, description)?;

        // Mark as auto-created
        if let Some(snapshot) = self.snapshots.iter_mut().find(|s| s.id == id) {
            snapshot.auto_created = true;
        }

        self.last_auto_snapshot = Some(now);
        Ok(Some(id))
    }

    pub fn restore_snapshot(
        &mut self,
        project: &mut Project,
        snapshot_id: Uuid,
    ) -> Result<(), String> {
        let snapshot = self
            .snapshots
            .iter()
            .find(|s| s.id == snapshot_id)
            .ok_or_else(|| format!("Snapshot {} not found", snapshot_id.to_string()))?;

        let restored_project: Project = serde_json::from_str(&snapshot.project_data)
            .map_err(|e| format!("Failed to deserialize snapshot: {}", e))?;

        *project = restored_project;
        Ok(())
    }

    pub fn delete_snapshot(&mut self, snapshot_id: Uuid) -> Result<(), String> {
        let pos = self
            .snapshots
            .iter()
            .position(|s| s.id == snapshot_id)
            .ok_or_else(|| format!("Snapshot {} not found", snapshot_id.to_string()))?;

        self.snapshots.remove(pos);
        Ok(())
    }

    pub fn get_snapshot(&self, snapshot_id: Uuid) -> Option<&Snapshot> {
        self.snapshots.iter().find(|s| s.id == snapshot_id)
    }

    pub fn get_all_snapshots(&self) -> Vec<&Snapshot> {
        self.snapshots.iter().collect()
    }

    pub fn get_auto_snapshots(&self) -> Vec<&Snapshot> {
        self.snapshots.iter().filter(|s| s.auto_created).collect()
    }

    pub fn get_manual_snapshots(&self) -> Vec<&Snapshot> {
        self.snapshots.iter().filter(|s| !s.auto_created).collect()
    }

    pub fn get_snapshot_count(&self) -> usize {
        self.snapshots.len()
    }

    pub fn get_total_size(&self) -> u64 {
        self.snapshots.iter().map(|s| s.size_bytes).sum()
    }

    pub fn cleanup_old_snapshots(&mut self) {
        // Keep at most max_snapshots
        if self.snapshots.len() > self.max_snapshots {
            // Remove oldest snapshots first, but keep manual snapshots
            let mut auto_snapshots: Vec<_> =
                self.snapshots.iter().filter(|s| s.auto_created).collect();

            auto_snapshots.sort_by_key(|s| s.created_at);

            let excess = self.snapshots.len() - self.max_snapshots;
            let to_remove: Vec<Uuid> = auto_snapshots.iter().take(excess).map(|s| s.id).collect();
            self.snapshots.retain(|s| !to_remove.contains(&s.id));
        }
    }

    pub fn clear_all_snapshots(&mut self) {
        self.snapshots.clear();
        self.last_auto_snapshot = None;
    }

    pub fn clear_auto_snapshots(&mut self) {
        self.snapshots.retain(|s| !s.auto_created);
    }

    pub fn export_snapshot(&self, snapshot_id: Uuid) -> Result<String, String> {
        let snapshot = self
            .get_snapshot(snapshot_id)
            .ok_or_else(|| format!("Snapshot {} not found", snapshot_id.to_string()))?;

        Ok(snapshot.project_data.clone())
    }

    pub fn import_snapshot(
        &mut self,
        project_data: String,
        description: String,
    ) -> Result<Uuid, String> {
        let id = Uuid::new_v4();
        let size_bytes = project_data.len() as u64;

        let snapshot = Snapshot {
            id: id.clone(),
            description: format!("Imported: {}", description),
            created_at: Utc::now(),
            project_data,
            size_bytes,
            auto_created: false,
        };

        self.snapshots.push(snapshot);
        self.cleanup_old_snapshots();

        Ok(id)
    }

    pub fn compare_snapshots(
        &self,
        snapshot_id_1: Uuid,
        snapshot_id_2: Uuid,
    ) -> Result<SnapshotComparison, String> {
        let snapshot1 = self
            .get_snapshot(snapshot_id_1)
            .ok_or_else(|| format!("Snapshot {} not found", snapshot_id_1.to_string()))?;

        let snapshot2 = self
            .get_snapshot(snapshot_id_2)
            .ok_or_else(|| format!("Snapshot {} not found", snapshot_id_2.to_string()))?;

        let project1: Project = serde_json::from_str(&snapshot1.project_data)
            .map_err(|e| format!("Failed to deserialize snapshot 1: {}", e))?;

        let project2: Project = serde_json::from_str(&snapshot2.project_data)
            .map_err(|e| format!("Failed to deserialize snapshot 2: {}", e))?;

        let comparison = SnapshotComparison {
            snapshot1_id: snapshot_id_1.to_string(),
            snapshot2_id: snapshot_id_2.to_string(),
            chapter_count_diff: project2.chapters.len() as i32 - project1.chapters.len() as i32,
            word_count_diff: project2.get_total_word_count() as i32
                - project1.get_total_word_count() as i32,
            character_count_diff: project2.get_total_character_count() as i32
                - project1.get_total_character_count() as i32,
            modified_diff: (snapshot2.created_at - snapshot1.created_at).num_days(),
        };

        Ok(comparison)
    }

    pub fn set_max_snapshots(&mut self, max: usize) {
        self.max_snapshots = max;
        self.cleanup_old_snapshots();
    }

    pub fn enable_auto_snapshot(&mut self, enabled: bool) {
        self.auto_snapshot_enabled = enabled;
    }

    pub fn set_auto_snapshot_interval(&mut self, hours: u32) {
        self.auto_snapshot_interval_hours = hours;
    }

    pub fn check_and_create_auto_snapshot(
        &mut self,
        project: &Project,
    ) -> Result<Option<Uuid>, String> {
        self.create_auto_snapshot(project)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotComparison {
    pub snapshot1_id: String,
    pub snapshot2_id: String,
    pub chapter_count_diff: i32,
    pub word_count_diff: i32,
    pub character_count_diff: i32,
    pub modified_diff: i64, // days
}

impl Default for SnapshotManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::Chapter;
    use crate::chapter::NodeType;
    use crate::project::Project;

    #[test]
    fn test_snapshot_creation() {
        let mut manager = SnapshotManager::new();
        let project = Project::new("Test Project".to_string());

        let id = manager
            .create_snapshot(&project, "Test snapshot".to_string())
            .unwrap();
        assert!(!id.is_empty());
        assert_eq!(manager.get_snapshot_count(), 1);
    }

    #[test]
    fn test_snapshot_restoration() {
        let mut manager = SnapshotManager::new();
        let mut project = Project::new("Test Project".to_string());
        let chapter = Chapter::new(NodeType::Chapter, "Chapter 1".to_string());
        project.add_chapter(chapter);

        let snapshot_id = manager
            .create_snapshot(&project, "Before changes".to_string())
            .unwrap();

        // Modify project
        project.name = "Modified Project".to_string();

        // Restore snapshot
        manager.restore_snapshot(&mut project, snapshot_id).unwrap();

        assert_eq!(project.name, "Test Project".to_string());
    }

    #[test]
    fn test_auto_snapshot() {
        let mut manager = SnapshotManager::new();
        let project = Project::new("Test Project".to_string());

        manager.auto_snapshot_interval_hours = 0; // Force auto snapshot
        let id = manager.create_auto_snapshot(&project).unwrap();

        assert!(id.is_some());
    }

    #[test]
    fn test_snapshot_deletion() {
        let mut manager = SnapshotManager::new();
        let project = Project::new("Test Project".to_string());

        let id = manager
            .create_snapshot(&project, "Test snapshot".to_string())
            .unwrap();
        manager.delete_snapshot(id).unwrap();

        assert_eq!(manager.get_snapshot_count(), 0);
    }

    #[test]
    fn test_snapshot_cleanup() {
        let mut manager = SnapshotManager::new();
        manager.max_snapshots = 3;
        let project = Project::new("Test Project".to_string());

        for i in 0..5 {
            manager
                .create_snapshot(&project, format!("Snapshot {}", i))
                .unwrap();
        }

        // Should have at most max_snapshots
        assert!(manager.get_snapshot_count() <= manager.max_snapshots);
    }

    #[test]
    fn test_snapshot_comparison() {
        let mut manager = SnapshotManager::new();
        let mut project1 = Project::new("Test Project".to_string());
        let chapter1 = Chapter::new(NodeType::Chapter, "Chapter 1".to_string());
        project1.add_chapter(chapter1);

        let id1 = manager
            .create_snapshot(&project1, "Version 1".to_string())
            .unwrap();

        // Modify project
        let chapter2 = Chapter::new(NodeType::Chapter, "Chapter 2".to_string());
        project1.add_chapter(chapter2);

        let id2 = manager
            .create_snapshot(&project1, "Version 2".to_string())
            .unwrap();

        let comparison = manager.compare_snapshots(id1, id2).unwrap();
        assert_eq!(comparison.chapter_count_diff, 1);
    }
}
