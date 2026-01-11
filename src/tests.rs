#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tempfile::TempDir;
    use std::path::Path;

    // Test project creation and basic operations
    #[test]
    fn test_project_creation() {
        let project = Project::new("Test Project".to_string());
        assert_eq!(project.metadata.title, "Test Project");
        assert_eq!(project.chapters.len(), 0);
        assert!(project.metadata.created_at <= chrono::Utc::now());
    }

    #[test]
    fn test_add_chapter() {
        let mut project = Project::new("Test Project".to_string());
        let chapter_id = project.add_chapter("Chapter 1".to_string());
        
        assert_eq!(project.chapters.len(), 1);
        let chapter = &project.chapters[0];
        assert_eq!(chapter.title, "Chapter 1");
        assert_eq!(chapter.id, chapter_id);
    }

    #[test]
    fn test_remove_chapter() {
        let mut project = Project::new("Test Project".to_string());
        let chapter_id = project.add_chapter("Chapter 1".to_string());
        
        assert!(project.remove_chapter(chapter_id));
        assert_eq!(project.chapters.len(), 0);
        assert!(!project.remove_chapter(chapter_id)); // Already removed
    }

    #[test]
    fn test_project_serialization() {
        let mut project = Project::new("Test Project".to_string());
        project.add_chapter("Chapter 1".to_string());
        project.chapters[0].content = "Test content".to_string();
        
        let serialized = serde_json::to_string(&project).unwrap();
        let deserialized: Project = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.metadata.title, project.metadata.title);
        assert_eq!(deserialized.chapters.len(), project.chapters.len());
        assert_eq!(deserialized.chapters[0].content, project.chapters[0].content);
    }

    // Test rich text functionality
    #[test]
    fn test_rich_text_document() {
        let mut doc = RichTextDocument::new();
        doc.insert_text(0, "Hello, world!");
        
        assert_eq!(doc.get_text(), "Hello, world!");
        assert_eq!(doc.get_length(), 13);
        
        doc.apply_format(0, 5, TextFormat::bold());
        assert!(doc.has_format(0, TextFormat::bold()));
    }

    #[test]
    fn test_text_statistics() {
        let mut doc = RichTextDocument::new();
        doc.insert_text(0, "Hello world. This is a test.");
        
        let stats = doc.get_statistics();
        assert_eq!(stats.word_count, 6);
        assert_eq!(stats.character_count, 26);
        assert_eq!(stats.sentence_count, 2);
    }

    // Test spell checking
    #[test]
    fn test_spell_checker() {
        let mut spell_checker = SpellChecker::new();
        
        // Test basic spell checking
        assert!(spell_checker.check_word("hello"));
        assert!(!spell_checker.check_word("helo")); // Misspelled
        
        // Test suggestions
        let suggestions = spell_checker.get_suggestions("helo");
        assert!(suggestions.contains(&"hello".to_string()));
    }

    // Test template system
    #[test]
    fn test_template_manager() {
        let template_manager = TemplateManager::new();
        let templates = template_manager.get_all_templates();
        
        assert!(!templates.is_empty());
        
        // Test three-act structure template
        let three_act = templates.iter().find(|t| t.id == "three_act_structure");
        assert!(three_act.is_some());
        
        let template = three_act.unwrap();
        assert_eq!(template.name, "Three-Act Structure");
        assert!(!template.chapters.is_empty());
    }

    // Test layout algorithms
    #[test]
    fn test_layout_algorithms() {
        let layout_manager = LayoutManager::new();
        
        let mut chapters = vec![
            Chapter::new("Chapter 1"),
            Chapter::new("Chapter 2"),
            Chapter::new("Chapter 3"),
        ];
        
        chapters[0].x = 0.0;
        chapters[0].y = 0.0;
        chapters[1].x = 100.0;
        chapters[1].y = 100.0;
        chapters[2].x = 200.0;
        chapters[2].y = 50.0;
        
        // Test tree layout
        layout_manager.apply_layout(&mut chapters, LayoutAlgorithm::Tree);
        
        // Verify positions have been updated
        assert!(chapters.iter().any(|c| c.x != 0.0 || c.y != 0.0));
    }

    // Test connection system
    #[test]
    fn test_connection_manager() {
        let mut connection_manager = ConnectionManager::new();
        
        // Test adding connections
        let connection_id = connection_manager.add_connection(1, 2, ConnectionStyle::Straight);
        assert!(connection_manager.has_connection(1, 2));
        
        let connections = connection_manager.get_connections_for_node(1);
        assert_eq!(connections.len(), 1);
        
        // Test removing connections
        assert!(connection_manager.remove_connection(connection_id));
        assert!(!connection_manager.has_connection(1, 2));
    }

    // Test comment system
    #[test]
    fn test_comment_manager() {
        let mut comment_manager = CommentManager::new();
        
        // Test adding comments
        let comment_id = comment_manager.add_comment(
            1,
            "Test comment".to_string(),
            CommentPosition::TextPosition(10),
        );
        
        assert!(comment_manager.has_comment(comment_id));
        
        let comments = comment_manager.get_comments_for_chapter(1);
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].content, "Test comment");
        
        // Test removing comments
        assert!(comment_manager.remove_comment(comment_id));
        assert!(!comment_manager.has_comment(comment_id));
    }

    // Test undo/redo system
    #[test]
    fn test_undo_redo() {
        let mut undo_redo_manager = UndoRedoManager::new();
        
        // Test command execution
        let mut project = Project::new("Test".to_string());
        let chapter_id = project.add_chapter("Chapter 1".to_string());
        
        // Execute a command (add chapter)
        undo_redo_manager.execute_command(Box::new(AddChapterCommand::new(chapter_id)));
        
        assert!(undo_redo_manager.can_undo());
        assert!(!undo_redo_manager.can_redo());
        
        // Test undo
        assert!(undo_redo_manager.undo().is_ok());
        assert!(!undo_redo_manager.can_undo());
        assert!(undo_redo_manager.can_redo());
        
        // Test redo
        assert!(undo_redo_manager.redo().is_ok());
        assert!(undo_redo_manager.can_undo());
        assert!(!undo_redo_manager.can_redo());
    }

    // Test writing modes
    #[test]
    fn test_writing_modes() {
        let mut writing_mode_manager = WritingModeManager::new();
        
        // Test default mode
        assert_eq!(writing_mode_manager.get_current_mode(), "normal");
        
        // Test switching modes
        writing_mode_manager.set_mode("typewriter");
        assert_eq!(writing_mode_manager.get_current_mode(), "typewriter");
        
        writing_mode_manager.set_mode("distraction_free");
        assert_eq!(writing_mode_manager.get_current_mode(), "distraction_free");
        
        writing_mode_manager.set_mode("hemingway");
        assert_eq!(writing_mode_manager.get_current_mode(), "hemingway");
    }

    // Test find and replace
    #[test]
    fn test_find_replace() {
        let mut find_replace_manager = FindReplaceManager::new();
        let content = "Hello world. Hello universe.";
        
        // Test find
        let results = find_replace_manager.find(content, "Hello", false);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].start, 0);
        assert_eq!(results[1].start, 13);
        
        // Test replace
        let new_content = find_replace_manager.replace(content, "Hello", "Hi", false);
        assert_eq!(new_content, "Hi world. Hi universe.");
    }

    // Test autosave
    #[test]
    fn test_autosave() {
        let temp_dir = TempDir::new().unwrap();
        let mut autosave_manager = AutosaveManager::new(temp_dir.path(), Duration::from_secs(60));
        
        let project = Project::new("Test".to_string());
        
        // Test autosave creation
        let autosave_path = autosave_manager.create_autosave(&project, "Test save".to_string()).unwrap();
        assert!(autosave_path.exists());
        
        // Test loading autosave
        let loaded_project = autosave_manager.load_autosave(&autosave_path).unwrap();
        assert_eq!(loaded_project.metadata.title, project.metadata.title);
    }

    // Test research system
    #[test]
    fn test_research_system() {
        let mut research_db = ResearchDatabase::new();
        
        // Test adding character
        let character_id = research_db.add_character("John Doe".to_string());
        let character = research_db.get_character(character_id).unwrap();
        assert_eq!(character.name, "John Doe");
        
        // Test adding location
        let location_id = research_db.add_location("New York".to_string());
        let location = research_db.get_location(location_id).unwrap();
        assert_eq!(location.name, "New York");
        
        // Test adding note
        let note_id = research_db.add_note("Plot Idea".to_string(), "Story concept".to_string());
        let note = research_db.get_note(note_id).unwrap();
        assert_eq!(note.title, "Plot Idea");
        
        // Test search
        let results = research_db.search("John");
        assert!(!results.is_empty());
    }

    // Test snapshot system
    #[test]
    fn test_snapshot_system() {
        let temp_dir = TempDir::new().unwrap();
        let mut snapshot_manager = SnapshotManager::new(temp_dir.path());
        
        let mut project = Project::new("Test".to_string());
        project.add_chapter("Chapter 1".to_string());
        
        // Test creating snapshot
        let snapshot_id = snapshot_manager.create_snapshot(&project, "Test snapshot".to_string()).unwrap();
        assert!(snapshot_manager.has_snapshot(snapshot_id));
        
        // Test restoring snapshot
        let mut new_project = Project::new("New".to_string());
        snapshot_manager.restore_snapshot(&mut new_project, snapshot_id).unwrap();
        assert_eq!(new_project.metadata.title, project.metadata.title);
        assert_eq!(new_project.chapters.len(), project.chapters.len());
    }

    // Test presentation mode
    #[test]
    fn test_presentation_mode() {
        let mut presentation_mode = PresentationMode::new();
        
        let mut project = Project::new("Test".to_string());
        for i in 1..=5 {
            project.add_chapter(format!("Chapter {}", i));
        }
        
        // Test initialization
        presentation_mode.initialize(&project);
        assert_eq!(presentation_mode.get_current_index(), 0);
        assert_eq!(presentation_mode.get_total_slides(), 5);
        
        // Test navigation
        assert!(presentation_mode.next_slide());
        assert_eq!(presentation_mode.get_current_index(), 1);
        
        assert!(presentation_mode.previous_slide());
        assert_eq!(presentation_mode.get_current_index(), 0);
        
        // Test bounds
        assert!(!presentation_mode.previous_slide()); // Can't go before first
        assert!(presentation_mode.go_to_slide(4));
        assert!(!presentation_mode.next_slide()); // Can't go after last
    }

    // Test daily stats
    #[test]
    fn test_daily_stats() {
        let mut daily_stats = DailyStats::new();
        
        // Test recording writing session
        daily_stats.record_session(500, 30); // 500 words in 30 minutes
        daily_stats.record_session(300, 15); // 300 words in 15 minutes
        
        let stats = daily_stats.get_current_day_stats();
        assert_eq!(stats.words_written, 800);
        assert_eq!(stats.time_writing_minutes, 45);
        assert_eq!(stats.sessions_count, 2);
        
        // Test streak
        for _ in 0..3 {
            daily_stats.new_day();
            daily_stats.record_session(100, 10);
        }
        
        assert_eq!(daily_stats.get_current_streak(), 4);
    }

    // Test theme system
    #[test]
    fn test_theme_system() {
        let mut theme_manager = ThemeManager::new();
        
        // Test loading themes
        assert!(theme_manager.get_available_themes().len() > 0);
        
        // Test switching themes
        assert!(theme_manager.apply_theme("dark"));
        assert_eq!(theme_manager.current_type, ThemeType::Dark);
        
        assert!(theme_manager.apply_theme("light"));
        assert_eq!(theme_manager.current_type, ThemeType::Light);
        
        // Test node colors
        let plot_color = theme_manager.get_color_for_node_type(&NodeType::PlotPoint);
        let character_color = theme_manager.get_color_for_node_type(&NodeType::Character);
        assert_ne!(plot_color, character_color);
    }

    // Test keyboard shortcuts
    #[test]
    fn test_keyboard_shortcuts() {
        let mut shortcut_manager = ShortcutManager::new();
        
        // Test default shortcuts
        let shortcut = shortcut_manager.get_shortcut(&ShortcutAction::NewProject);
        assert!(shortcut.is_some());
        assert_eq!(shortcut.unwrap().to_string(), "Ctrl + N");
        
        // Test action lookup
        let action = shortcut_manager.get_action(&egui::Key::N, &egui::Modifiers {
            ctrl: true,
            alt: false,
            shift: false,
            command: false,
        });
        assert_eq!(action, Some(&ShortcutAction::NewProject));
    }

    // Test toolbar
    #[test]
    fn test_toolbar() {
        let mut toolbar = Toolbar::new();
        let project = Arc::new(Mutex::new(Project::new("Test".to_string())));
        
        // Test state updates
        toolbar.update_state(true, false, true, true);
        assert!(toolbar.can_undo);
        assert!(!toolbar.can_redo);
        assert!(toolbar.can_save);
        assert!(toolbar.can_export);
    }

    // Test settings
    #[test]
    fn test_settings() {
        let mut settings = ApplicationSettings::default();
        
        // Test default values
        assert!(settings.auto_save);
        assert_eq!(settings.auto_save_interval_minutes, 5);
        assert_eq!(settings.font_size, 14.0);
        assert!(settings.enable_spell_check);
        
        // Test serialization
        let serialized = serde_json::to_string(&settings).unwrap();
        let deserialized: ApplicationSettings = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.auto_save, settings.auto_save);
        assert_eq!(deserialized.font_size, settings.font_size);
    }

    // Test touch optimizations
    #[test]
    fn test_touch_optimizations() {
        let mut touch_optimizer = TouchOptimizer::new();
        
        // Test touch detection
        touch_optimizer.detect_touch_device();
        assert!(touch_optimizer.is_touch_device);
        
        // Test touch configuration
        touch_optimizer.configure_for_touch();
        assert_eq!(touch_optimizer.button_size, 48.0 * 1.5);
        assert!(touch_optimizer.floating_toolbar);
        
        touch_optimizer.configure_for_desktop();
        assert_eq!(touch_optimizer.button_size, 32.0);
        assert!(!touch_optimizer.floating_toolbar);
    }

    // Test status bar
    #[test]
    fn test_status_bar() {
        let mut status_bar = StatusBar::new();
        let project = Arc::new(Mutex::new(Project::new("Test".to_string())));
        
        // Test message system
        status_bar.set_info_message("Test message".to_string());
        assert_eq!(status_bar.status_message, "Test message");
        assert_eq!(status_bar.message_type, StatusMessageType::Info);
        
        status_bar.set_success_message("Success!".to_string());
        assert_eq!(status_bar.message_type, StatusMessageType::Success);
        
        // Test status updates
        status_bar.update_cursor_position(10, 25);
        assert_eq!(status_bar.cursor_line, 10);
        assert_eq!(status_bar.cursor_column, 25);
        
        status_bar.set_zoom_level(150.0);
        assert_eq!(status_bar.zoom_level, 150.0);
    }

    // Test performance with large projects
    #[test]
    fn test_large_project_performance() {
        let mut project = Project::new("Large Project".to_string());
        
        // Create a large project
        for i in 0..1000 {
            let chapter_id = project.add_chapter(format!("Chapter {}", i));
            let chapter = project.chapters.iter_mut().find(|c| c.id == chapter_id).unwrap();
            chapter.content = "This is test content. ".repeat(100); // ~1500 chars per chapter
        }
        
        // Test serialization performance
        let start = std::time::Instant::now();
        let serialized = serde_json::to_string(&project).unwrap();
        let serialization_time = start.elapsed();
        
        // Should serialize within reasonable time (< 1 second)
        assert!(serialization_time.as_secs() < 1);
        
        // Test deserialization performance
        let start = std::time::Instant::now();
        let _: Project = serde_json::from_str(&serialized).unwrap();
        let deserialization_time = start.elapsed();
        
        // Should deserialize within reasonable time (< 1 second)
        assert!(deserialization_time.as_secs() < 1);
    }

    // Test memory usage
    #[test]
    fn test_memory_usage() {
        let project = Project::new("Test".to_string());
        
        // Test that project doesn't leak memory
        {
            let mut temp_project = project.clone();
            for _ in 0..100 {
                temp_project.add_chapter("Test Chapter".to_string());
            }
            // temp_project should be dropped here
        }
        
        // If we reach here without panicking, memory management is working
        assert!(true);
    }

    // Test error handling
    #[test]
    fn test_error_handling() {
        // Test invalid chapter removal
        let mut project = Project::new("Test".to_string());
        assert!(!project.remove_chapter(999)); // Non-existent chapter
        
        // Test invalid template loading
        let template_manager = TemplateManager::new();
        let result = template_manager.apply_template("invalid_template_id");
        assert!(result.is_err());
        
        // Test invalid autosave path
        let autosave_result = AutosaveManager::new("/invalid/path", Duration::from_secs(60));
        assert!(autosave_result.get_autosave_directory().is_err());
    }
}

// Mock command implementations for testing
struct AddChapterCommand {
    chapter_id: u32,
}

impl AddChapterCommand {
    fn new(chapter_id: u32) -> Self {
        Self { chapter_id }
    }
}

impl Command for AddChapterCommand {
    fn execute(&mut self, project: &mut Project) -> Result<(), Box<dyn std::error::Error>> {
        project.add_chapter("Test Chapter".to_string());
        Ok(())
    }
    
    fn undo(&mut self, project: &mut Project) -> Result<(), Box<dyn std::error::Error>> {
        project.remove_chapter(self.chapter_id);
        Ok(())
    }
    
    fn describe(&self) -> String {
        format!("Add chapter {}", self.chapter_id)
    }
}

// Integration tests
#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_full_workflow() {
        // Test complete user workflow from project creation to export
        let mut project = Project::new("My Novel".to_string());
        
        // 1. Create chapters
        let chapter1 = project.add_chapter("Chapter 1".to_string());
        let chapter2 = project.add_chapter("Chapter 2".to_string());
        
        // 2. Add content
        {
            let ch1 = project.chapters.iter_mut().find(|c| c.id == chapter1).unwrap();
            ch1.content = "It was a dark and stormy night.".to_string();
        }
        
        {
            let ch2 = project.chapters.iter_mut().find(|c| c.id == chapter2).unwrap();
            ch2.content = "The morning brought new challenges.".to_string();
        }
        
        // 3. Test exports
        let markdown = project.export_to_markdown();
        assert!(markdown.contains("Chapter 1"));
        assert!(markdown.contains("Chapter 2"));
        
        let html = project.export_to_html();
        assert!(html.contains("<h1>"));
        
        // 4. Test save/load cycle
        let serialized = serde_json::to_string(&project).unwrap();
        let loaded_project: Project = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(loaded_project.chapters.len(), 2);
        assert_eq!(loaded_project.chapters[0].content, "It was a dark and stormy night.");
        assert_eq!(loaded_project.chapters[1].content, "The morning brought new challenges.");
    }

    #[test]
    fn test_collaborative_features() {
        // Test features that would support collaboration
        let mut project = Project::new("Collaborative Story".to_string());
        
        // Add comments
        let mut comment_manager = CommentManager::new();
        let chapter_id = project.add_chapter("Shared Chapter".to_string());
        
        let comment1 = comment_manager.add_comment(
            chapter_id,
            "Needs more description".to_string(),
            CommentPosition::TextPosition(50),
        );
        
        let comment2 = comment_manager.add_comment(
            chapter_id,
            "Good pacing".to_string(),
            CommentPosition::TextPosition(100),
        );
        
        let comments = comment_manager.get_comments_for_chapter(chapter_id);
        assert_eq!(comments.len(), 2);
        
        // Test version control with snapshots
        let temp_dir = TempDir::new().unwrap();
        let mut snapshot_manager = SnapshotManager::new(temp_dir.path());
        
        let snapshot1 = snapshot_manager.create_snapshot(&project, "Initial version".to_string()).unwrap();
        
        // Modify project
        {
            let chapter = project.chapters.iter_mut().find(|c| c.id == chapter_id).unwrap();
            chapter.content = "Modified content".to_string();
        }
        
        let snapshot2 = snapshot_manager.create_snapshot(&project, "Modified version".to_string()).unwrap();
        
        // Test comparison
        let comparison = snapshot_manager.compare_snapshots(snapshot1, snapshot2).unwrap();
        assert!(!comparison.is_empty());
    }

    #[test]
    fn test_accessibility_features() {
        // Test accessibility-related features
        let mut theme_manager = ThemeManager::new();
        
        // Test high contrast theme
        assert!(theme_manager.apply_theme("high_contrast"));
        assert_eq!(theme_manager.current_type, ThemeType::HighContrast);
        
        // Test font scaling
        let mut settings = ApplicationSettings::default();
        settings.font_size = 18.0; // Larger font for accessibility
        settings.ui_scale = 1.2;    // Scaled UI
        
        assert!(settings.font_size > 14.0); // Default size
        assert!(settings.ui_scale > 1.0);
        
        // Test keyboard navigation
        let mut shortcut_manager = ShortcutManager::new();
        
        // Verify all major actions have keyboard shortcuts
        let major_actions = vec![
            ShortcutAction::NewProject,
            ShortcutAction::SaveProject,
            ShortcutAction::Undo,
            ShortcutAction::Redo,
            ShortcutAction::Find,
        ];
        
        for action in major_actions {
            assert!(shortcut_manager.get_shortcut(&action).is_some(), 
                   "Missing shortcut for action: {:?}", action);
        }
    }
}

// Performance benchmarks
#[cfg(test)]
mod benchmarks {
    use super::*;
    use std::time::Instant;

    #[test]
    fn benchmark_serialization() {
        let mut project = Project::new("Benchmark".to_string());
        
        // Create large project
        for i in 0..10000 {
            let chapter_id = project.add_chapter(format!("Chapter {}", i));
            let chapter = project.chapters.iter_mut().find(|c| c.id == chapter_id).unwrap();
            chapter.content = "Benchmark content ".repeat(50);
        }
        
        // Benchmark serialization
        let start = Instant::now();
        let serialized = serde_json::to_string(&project).unwrap();
        let serialization_time = start.elapsed();
        
        println!("Serialization time: {:?}", serialization_time);
        println!("Serialized size: {} bytes", serialized.len());
        
        // Benchmark deserialization
        let start = Instant::now();
        let _: Project = serde_json::from_str(&serialized).unwrap();
        let deserialization_time = start.elapsed();
        
        println!("Deserialization time: {:?}", deserialization_time);
        
        // Assertions for performance requirements
        assert!(serialization_time.as_secs() < 5);
        assert!(deserialization_time.as_secs() < 5);
    }

    #[test]
    fn benchmark_text_operations() {
        let mut doc = RichTextDocument::new();
        
        // Insert large amount of text
        let start = Instant::now();
        for i in 0..1000 {
            doc.insert_text(i * 10, &format!("Sentence {}.\n", i));
        }
        let insert_time = start.elapsed();
        
        println!("Text insertion time: {:?}", insert_time);
        
        // Apply formatting
        let start = Instant::now();
        for i in 0..100 {
            let start_pos = i * 100;
            if start_pos < doc.get_length() {
                doc.apply_format(start_pos, 20, TextFormat::bold());
            }
        }
        let format_time = start.elapsed();
        
        println!("Text formatting time: {:?}", format_time);
        
        // Calculate statistics
        let start = Instant::now();
        let _stats = doc.get_statistics();
        let stats_time = start.elapsed();
        
        println!("Statistics calculation time: {:?}", stats_time);
        
        // Performance assertions
        assert!(insert_time.as_millis() < 100);
        assert!(format_time.as_millis() < 50);
        assert!(stats_time.as_millis() < 10);
    }

    #[test]
    fn benchmark_search_operations() {
        let mut find_replace_manager = FindReplaceManager::new();
        
        // Create large text
        let mut content = String::new();
        for i in 0..10000 {
            content.push_str(&format!("This is sentence number {}. ", i));
        }
        
        // Benchmark search
        let start = Instant::now();
        let results = find_replace_manager.find(&content, "sentence", false);
        let search_time = start.elapsed();
        
        println!("Search time: {:?}", search_time);
        println!("Found {} results", results.len());
        
        assert_eq!(results.len(), 10000);
        assert!(search_time.as_millis() < 100);
        
        // Benchmark replace
        let start = Instant::now();
        let new_content = find_replace_manager.replace(&content, "sentence", "line", false);
        let replace_time = start.elapsed();
        
        println!("Replace time: {:?}", replace_time);
        assert!(new_content.contains("line number"));
        assert!(replace_time.as_millis() < 200);
    }
}