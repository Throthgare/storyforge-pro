use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutosaveManager {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub max_autosaves: usize,
    pub autosave_directory: PathBuf,
    pub autosaves: Vec<AutosaveEntry>,
    #[serde(skip)]
    pub last_autosave: Option<Instant>,
    pub project_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutosaveEntry {
    pub id: String,
    pub timestamp: String,
    pub file_path: PathBuf,
    pub size_bytes: u64,
    pub description: String,
}

impl AutosaveManager {
    pub fn new(autosave_directory: PathBuf, project_name: String) -> Self {
        Self {
            enabled: true,
            interval_seconds: 300, // 5 minutes default
            max_autosaves: 10,
            autosave_directory,
            autosaves: Vec::new(),
            last_autosave: None,
            project_name,
        }
    }

    pub fn set_interval(&mut self, seconds: u64) {
        self.interval_seconds = seconds;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn set_max_autosaves(&mut self, max: usize) {
        self.max_autosaves = max;
        self.cleanup_old_autosaves();
    }

    pub fn should_autosave(&self) -> bool {
        if !self.enabled {
            return false;
        }

        if let Some(last) = self.last_autosave {
            last.elapsed() >= Duration::from_secs(self.interval_seconds)
        } else {
            true
        }
    }

    pub fn create_autosave(
        &mut self,
        project: &crate::project::Project,
        description: String,
    ) -> Result<String, String> {
        if !self.enabled {
            return Err("Autosave is disabled".to_string());
        }

        // Create autosave directory if it doesn't exist
        if !self.autosave_directory.exists() {
            fs::create_dir_all(&self.autosave_directory)
                .map_err(|e| format!("Failed to create autosave directory: {}", e))?;
        }

        // Generate autosave ID and filename
        let id = format!("autosave_{}", chrono::Utc::now().timestamp_millis());
        let filename = format!("{}_{}.json", self.project_name, id);
        let file_path = self.autosave_directory.join(&filename);

        // Save project to autosave file
        project
            .save_to_file(&file_path)
            .map_err(|e| format!("Failed to create autosave: {}", e))?;

        // Get file size
        let size_bytes = fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0);

        // Create autosave entry
        let entry = AutosaveEntry {
            id: id.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            file_path: file_path.clone(),
            size_bytes,
            description,
        };

        self.autosaves.insert(0, entry);
        self.last_autosave = Some(Instant::now());

        // Cleanup old autosaves
        self.cleanup_old_autosaves();

        Ok(id)
    }

    pub fn load_autosave(&self, id: &str) -> Result<crate::project::Project, String> {
        let entry = self
            .autosaves
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("Autosave {} not found", id))?;

        crate::project::Project::load_from_file(&entry.file_path)
            .map_err(|e| format!("Failed to load autosave: {}", e))
    }

    pub fn delete_autosave(&mut self, id: &str) -> Result<(), String> {
        let pos = self
            .autosaves
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| format!("Autosave {} not found", id))?;

        let entry = &self.autosaves[pos];

        // Delete the file
        if entry.file_path.exists() {
            fs::remove_file(&entry.file_path)
                .map_err(|e| format!("Failed to delete autosave file: {}", e))?;
        }

        self.autosaves.remove(pos);
        Ok(())
    }

    pub fn get_latest_autosave(&self) -> Option<&AutosaveEntry> {
        self.autosaves.first()
    }

    pub fn get_autosave(&self, id: &str) -> Option<&AutosaveEntry> {
        self.autosaves.iter().find(|e| e.id == id)
    }

    pub fn get_all_autosaves(&self) -> Vec<&AutosaveEntry> {
        self.autosaves.iter().collect()
    }

    pub fn get_autosave_count(&self) -> usize {
        self.autosaves.len()
    }

    pub fn get_total_autosave_size(&self) -> u64 {
        self.autosaves.iter().map(|e| e.size_bytes).sum()
    }

    pub fn cleanup_old_autosaves(&mut self) {
        // Remove autosaves beyond max limit
        while self.autosaves.len() > self.max_autosaves {
            if let Some(oldest) = self.autosaves.pop() {
                // Delete the file
                if oldest.file_path.exists() {
                    let _ = fs::remove_file(&oldest.file_path);
                }
            }
        }

        // Also clean up orphaned files
        self.cleanup_orphaned_files();
    }

    fn cleanup_orphaned_files(&mut self) {
        let autosave_ids: std::collections::HashSet<_> =
            self.autosaves.iter().map(|e| e.file_path.clone()).collect();

        if let Ok(entries) = fs::read_dir(&self.autosave_directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && !autosave_ids.contains(&path) {
                    let _ = fs::remove_file(&path);
                }
            }
        }
    }

    pub fn clear_all_autosaves(&mut self) -> Result<(), String> {
        for entry in &self.autosaves {
            if entry.file_path.exists() {
                fs::remove_file(&entry.file_path)
                    .map_err(|e| format!("Failed to delete autosave file: {}", e))?;
            }
        }

        self.autosaves.clear();
        self.last_autosave = None;
        Ok(())
    }

    pub fn export_autosave(&self, id: &str, destination: &PathBuf) -> Result<(), String> {
        let entry = self
            .get_autosave(id)
            .ok_or_else(|| format!("Autosave {} not found", id))?;

        fs::copy(&entry.file_path, destination)
            .map_err(|e| format!("Failed to copy autosave file: {}", e))?;

        Ok(())
    }

    pub fn import_autosave(
        &mut self,
        source: &PathBuf,
        description: String,
    ) -> Result<String, String> {
        // Validate that it's a valid project file
        let _project = crate::project::Project::load_from_file(source)
            .map_err(|e| format!("Invalid project file: {}", e))?;

        // Copy to autosave directory
        let id = format!("autosave_{}", chrono::Utc::now().timestamp_millis());
        let filename = format!("{}_{}.json", self.project_name, id);
        let destination = self.autosave_directory.join(&filename);

        fs::copy(source, &destination).map_err(|e| format!("Failed to copy file: {}", e))?;

        let size_bytes = fs::metadata(&destination).map(|m| m.len()).unwrap_or(0);

        let entry = AutosaveEntry {
            id: id.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            file_path: destination,
            size_bytes,
            description,
        };

        self.autosaves.insert(0, entry);
        self.last_autosave = Some(Instant::now());

        self.cleanup_old_autosaves();

        Ok(id)
    }

    pub fn get_autosave_statistics(&self) -> AutosaveStatistics {
        AutosaveStatistics {
            total_autosaves: self.autosaves.len(),
            total_size_bytes: self.get_total_autosave_size(),
            oldest_autosave: self.autosaves.last().map(|e| e.timestamp.clone()),
            newest_autosave: self.autosaves.first().map(|e| e.timestamp.clone()),
            average_size_bytes: if self.autosaves.is_empty() {
                0
            } else {
                self.get_total_autosave_size() / self.autosaves.len() as u64
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutosaveStatistics {
    pub total_autosaves: usize,
    pub total_size_bytes: u64,
    pub oldest_autosave: Option<String>,
    pub newest_autosave: Option<String>,
    pub average_size_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;
    use tempfile::TempDir;

    #[test]
    fn test_autosave_manager_creation() {
        let temp_dir = TempDir::new().unwrap();
        let manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        assert!(manager.enabled);
        assert_eq!(manager.interval_seconds, 300);
    }

    #[test]
    fn test_should_autosave() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        assert!(manager.should_autosave());

        manager.last_autosave = Some(Instant::now());
        assert!(!manager.should_autosave());
    }

    #[test]
    fn test_create_autosave() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        let project = Project::new("Test Project".to_string());
        let id = manager
            .create_autosave(&project, "Test autosave".to_string())
            .unwrap();

        assert!(!id.is_empty());
        assert_eq!(manager.get_autosave_count(), 1);
    }

    #[test]
    fn test_load_autosave() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        let mut project = Project::new("Test Project".to_string());
        project.name = "Original Name".to_string();
        let id = manager
            .create_autosave(&project, "Test autosave".to_string())
            .unwrap();

        let loaded = manager.load_autosave(&id).unwrap();
        assert_eq!(loaded.name, "Original Name");
    }

    #[test]
    fn test_delete_autosave() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        let project = Project::new("Test Project".to_string());
        let id = manager
            .create_autosave(&project, "Test autosave".to_string())
            .unwrap();

        manager.delete_autosave(&id).unwrap();
        assert_eq!(manager.get_autosave_count(), 0);
    }

    #[test]
    fn test_max_autosaves() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());
        manager.set_max_autosaves(3);

        let project = Project::new("Test Project".to_string());
        for i in 0..5 {
            manager
                .create_autosave(&project, format!("Autosave {}", i))
                .unwrap();
        }

        assert!(manager.get_autosave_count() <= 3);
    }

    #[test]
    fn test_autosave_statistics() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        let project = Project::new("Test Project".to_string());
        manager
            .create_autosave(&project, "Test 1".to_string())
            .unwrap();
        manager
            .create_autosave(&project, "Test 2".to_string())
            .unwrap();

        let stats = manager.get_autosave_statistics();
        assert_eq!(stats.total_autosaves, 2);
        assert!(stats.newest_autosave.is_some());
    }

    #[test]
    fn test_clear_all_autosaves() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager =
            AutosaveManager::new(temp_dir.path().to_path_buf(), "test_project".to_string());

        let project = Project::new("Test Project".to_string());
        manager
            .create_autosave(&project, "Test".to_string())
            .unwrap();

        manager.clear_all_autosaves().unwrap();
        assert_eq!(manager.get_autosave_count(), 0);
    }
}
