/*
 * StoryForge Pro - Main Application Module
 * Core application logic and UI structure
 */

use eframe::{egui, epi, App, Frame};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;
use chrono::{DateTime, Utc, Local};
use tracing::{info, warn, error};

use crate::{
    chapter::{Chapter, ChapterNode},
    connection::Connection,
    comments::CommentManager,
    research::ResearchItem,
    spellchecker::SpellChecker,
    snapshot::SnapshotManager,
    export::ExportManager,
    layouts::{LayoutAlgorithm, TreeLayout, CircularLayout, GridLayout, SpiralLayout, ForceDirectedLayout},
    undo_redo::UndoRedoManager,
    geometry::Vec2,
    utils::{load_project, save_project, get_word_count},
    VERSION,
};

// Helper function to parse hex colors
fn parse_hex_color(hex: &str) -> Option<egui::Color32> {
    let hex = hex.trim_start_matches('#');
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(egui::Color32::from_rgb(r, g, b))
        }
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            Some(egui::Color32::from_rgb(r, g, b))
        }
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub title: String,
    pub author: String,
    pub genre: String,
    pub description: String,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
    pub chapters: HashMap<String, Chapter>,
    pub connections: HashMap<String, Connection>,
    pub research_items: HashMap<String, ResearchItem>,
    pub comments: CommentManager,
    pub settings: ProjectSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub dark_mode: bool,
    pub spell_check_enabled: bool,
    pub auto_save: bool,
    pub auto_save_interval: u32, // in minutes
    pub daily_word_goal: u32,
    pub zoom_level: f32,
    pub grid_snap: bool,
    pub show_rulers: bool,
    pub presentation_mode: bool,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            dark_mode: true,
            spell_check_enabled: true,
            auto_save: true,
            auto_save_interval: 5,
            daily_word_goal: 1000,
            zoom_level: 1.0,
            grid_snap: false,
            show_rulers: false,
            presentation_mode: false,
        }
    }
}

#[derive(Debug, Clone)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewState {
    Plot,
    Writing,
    Research,
    Settings,
}

pub enum AppState {
    Welcome,
    Editing,
    Presentation,
}

pub struct StoryForgeApp {
    // Project data
    project: Project,
    current_file: Option<PathBuf>,
    is_dirty: bool,
    
    // UI state
    state: AppState,
    current_view: ViewState,
    selected_chapter_id: Option<String>,
    zoom: f32,
    pan_offset: Vec2,
    
    // Components
    spell_checker: SpellChecker,
    snapshot_manager: SnapshotManager,
    export_manager: ExportManager,
    theme: Theme,
    undo_redo_manager: UndoRedoManager,
    template_manager: TemplateManager,
    
    // UI panels state
    show_chapters_panel: bool,
    show_research_panel: bool,
    show_statistics_panel: bool,
    show_properties_panel: bool,
    
    // Canvas state
    canvas_size: egui::Vec2,
    is_dragging: bool,
    drag_start: egui::Pos2,
    
    // Statistics
    daily_stats: HashMap<String, DailyStats>,
    current_session: SessionStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStats {
    pub words_written: u32,
    pub time_spent: u32, // in minutes
    pub chapters_added: u32,
    pub sessions: u32,
}

#[derive(Debug, Clone)]
pub struct SessionStats {
    pub start_time: DateTime<Local>,
    pub words_written: u32,
    pub time_spent: u32, // in minutes
}

impl Default for StoryForgeApp {
    fn default() -> Self {
        Self::new()
    }
}

impl StoryForgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        info!("Initializing StoryForge Pro");
        
        let mut app = Self {
            // Initialize with empty project
            project: Project {
                title: "Untitled Project".to_string(),
                author: String::new(),
                genre: String::new(),
                description: String::new(),
                created: Utc::now(),
                modified: Utc::now(),
                chapters: HashMap::new(),
                connections: HashMap::new(),
                research_items: HashMap::new(),
                comments: CommentManager::new(),
                settings: ProjectSettings::default(),
            },
            current_file: None,
            is_dirty: false,
            state: AppState::Welcome,
            current_view: ViewState::Plot,
            selected_chapter_id: None,
            zoom: 1.0,
            pan_offset: Vec2::new(0.0, 0.0),
            
            // Initialize components
            spell_checker: SpellChecker::new(),
            snapshot_manager: SnapshotManager::new(),
            export_manager: ExportManager::new(),
            theme: Theme::dark(),
            undo_redo_manager: UndoRedoManager::new(),
            template_manager: TemplateManager::new(),
            
            // UI panels
            show_chapters_panel: true,
            show_research_panel: true,
            show_statistics_panel: false,
            show_properties_panel: false,
            
            // Canvas state
            canvas_size: egui::Vec2::new(1000.0, 800.0),
            is_dragging: false,
            drag_start: egui::Pos2::ZERO,
            
            // Statistics
            daily_stats: HashMap::new(),
            current_session: SessionStats {
                start_time: Local::now(),
                words_written: 0,
                time_spent: 0,
            },
        };
        
        // Load state from storage if available
        if let Some(storage) = cc.storage {
            if let Some(state) = eframe::get_value::<Self>(storage, eframe::APP_KEY) {
                return state;
            }
        }
        
        app
    }
    
    // Project operations
    pub fn new_project(&mut self) {
        self.project = Project {
            title: "Untitled Project".to_string(),
            author: String::new(),
            genre: String::new(),
            description: String::new(),
            created: Utc::now(),
            modified: Utc::now(),
            chapters: HashMap::new(),
            connections: HashMap::new(),
            research_items: HashMap::new(),
            comments: CommentManager::new(),
            settings: ProjectSettings::default(),
        };
        self.current_file = None;
        self.is_dirty = false;
        self.selected_chapter_id = None;
        self.state = AppState::Editing;
        
        info!("Created new project");
    }
    
    pub fn open_project(&mut self, path: PathBuf) -> Result<(), String> {
        match load_project(&path) {
            Ok(project) => {
                self.project = project;
                self.current_file = Some(path);
                self.is_dirty = false;
                self.state = AppState::Editing;
                info!("Opened project: {:?}", path);
                Ok(())
            }
            Err(e) => {
                error!("Failed to open project: {:?}", e);
                Err(e.to_string())
            }
        }
    }
    
    pub fn save_project(&mut self) -> Result<(), String> {
        if let Some(ref path) = self.current_file {
            self.project.modified = Utc::now();
            match save_project(&self.project, path) {
                Ok(()) => {
                    self.is_dirty = false;
                    info!("Saved project: {:?}", path);
                    Ok(())
                }
                Err(e) => {
                    error!("Failed to save project: {:?}", e);
                    Err(e.to_string())
                }
            }
        } else {
            self.save_project_as()
        }
    }
    
    pub fn save_project_as(&mut self) -> Result<(), String> {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("StoryForge Project", &["sforge"])
            .set_title("Save Project As")
            .save_file()
        {
            self.project.modified = Utc::now();
            match save_project(&self.project, &path) {
                Ok(()) => {
                    self.current_file = Some(path);
                    self.is_dirty = false;
                    info!("Saved project as: {:?}", path);
                    Ok(())
                }
                Err(e) => {
                    error!("Failed to save project as: {:?}", e);
                    Err(e.to_string())
                }
            }
        } else {
            Err("Save dialog cancelled".to_string())
        }
    }
    
    // Chapter operations
    pub fn create_chapter(&mut self, position: Vec2) -> String {
        let id = Uuid::new_v4().to_string();
        let chapter = Chapter {
            id: id.clone(),
            title: format!("Chapter {}", self.project.chapters.len() + 1),
            content: String::new(),
            position,
            color: self.theme.get_next_color(),
            status: crate::chapter::ChapterStatus::Draft,
            priority: crate::chapter::Priority::Medium,
            progress: 0,
            word_count: 0,
            created: Utc::now(),
            modified: Utc::now(),
        };
        
        self.project.chapters.insert(id.clone(), chapter);
        self.mark_dirty();
        
        info!("Created chapter: {}", id);
        id
    }
    
    pub fn delete_chapter(&mut self, id: &str) {
        if self.project.chapters.remove(id).is_some() {
            // Remove associated connections
            self.project.connections.retain(|_, conn| {
                conn.source_id.to_string() != id && conn.target_id.to_string() != id
            });
            
            if self.selected_chapter_id.as_ref() == Some(&id.to_string()) {
                self.selected_chapter_id = None;
            }
            
            self.mark_dirty();
            info!("Deleted chapter: {}", id);
        }
    }
    
    pub fn update_chapter(&mut self, id: &str, content: String) {
        if let Some(chapter) = self.project.chapters.get_mut(id) {
            chapter.content = content.clone();
            chapter.word_count = get_word_count(&content);
            chapter.modified = Utc::now();
            self.mark_dirty();
        }
    }
    
    // Connection operations
    pub fn create_connection(&mut self, from_id: String, to_id: String) {
        let id = Uuid::new_v4().to_string();
        let connection = Connection {
            id: Uuid::new_v4(),
            from_id: Uuid::parse_str(&from_id).unwrap_or(Uuid::nil()),
            to_id: Uuid::parse_str(&to_id).unwrap_or(Uuid::nil()),
            style: "Curved".to_string(),
            color: "#808080".to_string(),
            width: 2.0,
            hovered: false,
            selected: false,
        };
        
        self.project.connections.insert(id, connection);
        self.mark_dirty();
    }
    
    pub fn delete_connection(&mut self, id: &str) {
        self.project.connections.remove(id);
        self.mark_dirty();
    }
    
    // Comment operations
    pub fn apply_layout(&mut self, mut layout: impl LayoutAlgorithm) {
        let mut chapters: Vec<_> = self.project.chapters.values().cloned().collect();
        
        if let Ok(()) = layout.apply(&mut chapters) {
            // Update the chapters in the project
            for chapter in chapters {
                if let Some(existing) = self.project.chapters.get_mut(&chapter.id.to_string()) {
                    existing.position = chapter.position;
                }
            }
            self.mark_dirty();
        }
    }
    
    // Research operations
    pub fn add_research_item(&mut self, item: ResearchItem) {
        let id = Uuid::new_v4().to_string();
        self.project.research_items.insert(id, item);
        self.mark_dirty();
    }
    
    pub fn delete_research_item(&mut self, id: &str) {
        self.project.research_items.remove(id);
        self.mark_dirty();
    }
    
    // Utility functions
    fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }
    
    pub fn get_total_word_count(&self) -> u32 {
        self.project.chapters.values().map(|c| c.word_count).sum()
    }
    
    pub fn get_chapter_by_id(&self, id: &str) -> Option<&Chapter> {
        self.project.chapters.get(id)
    }
    
    pub fn get_chapter_mut(&mut self, id: &str) -> Option<&mut Chapter> {
        self.project.chapters.get_mut(id)
    }
    
    pub fn set_selected_chapter(&mut self, id: Option<String>) {
        self.selected_chapter_id = id;
    }
    
    pub fn get_selected_chapter(&self) -> Option<&Chapter> {
        self.selected_chapter_id.as_ref()
            .and_then(|id| self.project.chapters.get(id))
    }
    
    pub fn get_selected_chapter_mut(&mut self) -> Option<&mut Chapter> {
        self.selected_chapter_id.as_ref()
            .and_then(|id| self.project.chapters.get_mut(id))
    }
    
    // UI helpers
    pub fn toggle_chapters_panel(&mut self) {
        self.show_chapters_panel = !self.show_chapters_panel;
    }
    
    pub fn toggle_research_panel(&mut self) {
        self.show_research_panel = !self.show_research_panel;
    }
    
    pub fn toggle_statistics_panel(&mut self) {
        self.show_statistics_panel = !self.show_statistics_panel;
    }
    
    pub fn toggle_properties_panel(&mut self) {
        self.show_properties_panel = !self.show_properties_panel;
    }
    
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.1, 5.0);
    }
    
    pub fn zoom_in(&mut self) {
        self.set_zoom(self.zoom * 1.2);
    }
    
    pub fn zoom_out(&mut self) {
        self.set_zoom(self.zoom / 1.2);
    }
    
    pub fn reset_zoom(&mut self) {
        self.set_zoom(1.0);
        self.pan_offset = Vec2::new(0.0, 0.0);
    }
    
    pub fn fit_to_view(&mut self) {
        if self.project.chapters.is_empty() {
            return;
        }
        
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        
        for chapter in self.project.chapters.values() {
            min_x = min_x.min(chapter.position.x);
            min_y = min_y.min(chapter.position.y);
            max_x = max_x.max(chapter.position.x);
            max_y = max_y.max(chapter.position.y);
        }
        
        let width = max_x - min_x + 200.0;
        let height = max_y - min_y + 200.0;
        
        let zoom_x = self.canvas_size.x / width;
        let zoom_y = self.canvas_size.y / height;
        
        self.zoom = zoom_x.min(zoom_y).min(2.0);
        self.pan_offset = Vec2::new(
            -(min_x + max_x) / 2.0,
            -(min_y + max_y) / 2.0,
        );
    }
    
    // Statistics
    pub fn update_daily_stats(&mut self) {
        let today = Local::now().date_naive().to_string();
        
        let stats = self.daily_stats.entry(today).or_insert(DailyStats {
            words_written: 0,
            time_spent: 0,
            chapters_added: 0,
            sessions: 0,
        });
        
        stats.words_written = self.get_total_word_count();
        stats.time_spent += 1; // Increment by 1 minute
    }
    
    pub fn get_writing_streak(&self) -> u32 {
        let mut streak = 0;
        let mut current_date = Local::now().date_naive();
        
        while let Some(stats) = self.daily_stats.get(&current_date.to_string()) {
            if stats.words_written > 0 {
                streak += 1;
                current_date = current_date.pred_opt().unwrap();
            } else {
                break;
            }
        }
        
        streak
    }
}

impl App for StoryForgeApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
    
    fn update(&mut self, ctx: &egui::Context, frame: &mut Frame) {
        // Update daily stats periodically
        if ctx.input(|i| i.key_pressed(egui::Key::S) && i.modifiers.ctrl) {
            let _ = self.save_project();
        }
        
        // Set window title
        frame.set_window_title(format!(
            "StoryForge Pro v{} - {}{}",
            VERSION,
            self.project.title,
            if self.is_dirty { " *" } else { "" }
        ));
        
        match self.state {
            AppState::Welcome => self.show_welcome_screen(ctx),
            AppState::Editing => self.show_main_interface(ctx),
            AppState::Presentation => self.show_presentation_mode(ctx),
        }
    }
}

impl StoryForgeApp {
    fn show_welcome_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                
                ui.heading("Welcome to StoryForge Pro");
                ui.label("Professional yet inspiring story writing application");
                
                ui.add_space(50.0);
                
                if ui.button("📝 New Project").clicked() {
                    self.new_project();
                }
                
                if ui.button("📁 Open Project").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("StoryForge Project", &["sforge"])
                        .pick_file()
                    {
                        if let Err(e) = self.open_project(path) {
                            egui::Window::new("Error").show(ctx, |ui| {
                                ui.label(format!("Failed to open project: {}", e));
                            });
                        }
                    }
                }
                
                ui.add_space(30.0);
                
                ui.horizontal(|ui| {
                    ui.label("Recent Projects:");
                    ui.add_space(20.0);
                    // TODO: Show recent projects
                    ui.label("(Coming soon)");
                });
                
                ui.add_space(50.0);
                
                ui.horizontal(|ui| {
                    ui.label("Version: ");
                    ui.label(VERSION);
                    ui.add_space(20.0);
                    if ui.link("Website").clicked() {
                        open::that("https://storyforge.pro").ok();
                    }
                    if ui.link("Documentation").clicked() {
                        open::that("https://docs.storyforge.pro").ok();
                    }
                });
            });
        });
    }
    
    fn show_main_interface(&mut self, ctx: &egui::Context) {
        // Top menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New").clicked() {
                        self.new_project();
                        ui.close_menu();
                    }
                    if ui.button("Open").clicked() {
                        ui.close_menu();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("StoryForge Project", &["sforge"])
                            .pick_file()
                        {
                            if let Err(e) = self.open_project(path) {
                                // Show error dialog
                            }
                        }
                    }
                    ui.separator();
                    if ui.button("Save").clicked() {
                        ui.close_menu();
                        let _ = self.save_project();
                    }
                    if ui.button("Save As...").clicked() {
                        ui.close_menu();
                        let _ = self.save_project_as();
                    }
                    ui.separator();
                    if ui.button("Export").clicked() {
                        // Show export dialog
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        frame.close();
                    }
                });
                
                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() {
                        if let Ok(Some(_command)) = self.undo_redo_manager.undo() {
                            // TODO: Apply the undo operation to the project
                            self.mark_dirty();
                        }
                        ui.close_menu();
                    }
                    if ui.button("Redo").clicked() {
                        if let Ok(Some(_command)) = self.undo_redo_manager.redo() {
                            // TODO: Apply the redo operation to the project
                            self.mark_dirty();
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Cut").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("Copy").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("Paste").clicked() {
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("Comments", |ui| {
                    if ui.button("➕ Add Comment Box").clicked() {
                        self.create_comment_box(
                            "New Comment".to_string(),
                            "Enter your comment here...".to_string(),
                            (400.0, 300.0)
                        );
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("Templates", |ui| {
                    for template in self.template_manager.get_available_templates() {
                        if ui.button(&template.name).clicked() {
                            self.apply_template(&template.id);
                            ui.close_menu();
                        }
                    }
                });
                
                ui.menu_button("Layouts", |ui| {
                    if ui.button("Tree Layout").clicked() {
                        self.apply_layout(TreeLayout::new());
                        ui.close_menu();
                    }
                    if ui.button("Circular Layout").clicked() {
                        self.apply_layout(CircularLayout::new());
                        ui.close_menu();
                    }
                    if ui.button("Grid Layout").clicked() {
                        self.apply_layout(GridLayout::new());
                        ui.close_menu();
                    }
                    if ui.button("Spiral Layout").clicked() {
                        self.apply_layout(SpiralLayout::new());
                        ui.close_menu();
                    }
                    if ui.button("Force Directed").clicked() {
                        self.apply_layout(ForceDirectedLayout::new());
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("View", |ui| {
                    ui.radio_value(&mut self.current_view, ViewState::Plot, "Plot Map");
                    ui.radio_value(&mut self.current_view, ViewState::Writing, "Writing Editor");
                    ui.radio_value(&mut self.current_view, ViewState::Research, "Research");
                    ui.radio_value(&mut self.current_view, ViewState::Settings, "Settings");
                    ui.separator();
                    if ui.checkbox(&mut self.show_chapters_panel, "Chapters Panel").clicked() {
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut self.show_research_panel, "Research Panel").clicked() {
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut self.show_statistics_panel, "Statistics Panel").clicked() {
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut self.show_properties_panel, "Properties Panel").clicked() {
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Fit to View").clicked() {
                        self.fit_to_view();
                        ui.close_menu();
                    }
                    if ui.button("Reset Zoom").clicked() {
                        self.reset_zoom();
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("Tools", |ui| {
                    ui.checkbox(&mut self.project.settings.spell_check_enabled, "Spell Check");
                    ui.separator();
                    if ui.button("Take Snapshot").clicked() {
                        // TODO: Implement snapshot
                        ui.close_menu();
                    }
                    if ui.button("View Snapshots").clicked() {
                        // TODO: Implement snapshot viewer
                        ui.close_menu();
                    }
                });
                
                ui.menu_button("Help", |ui| {
                    if ui.button("Keyboard Shortcuts").clicked() {
                        // Show shortcuts dialog
                        ui.close_menu();
                    }
                    if ui.button("Documentation").clicked() {
                        open::that("https://docs.storyforge.pro").ok();
                        ui.close_menu();
                    }
                    if ui.button("About").clicked() {
                        // Show about dialog
                        ui.close_menu();
                    }
                });
            });
        });
        
        // Main content area
        self.show_main_content(ctx);
        
        // Status bar
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Words: {}", self.get_total_word_count()));
                ui.separator();
                ui.label(format!("Chapters: {}", self.project.chapters.len()));
                ui.separator();
                ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0));
                ui.separator();
                if self.is_dirty {
                    ui.label("Unsaved changes");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("Writing streak: {} days", self.get_writing_streak()));
                });
            });
        });
    }
    
    fn show_main_content(&mut self, ctx: &egui::Context) {
        match self.current_view {
            ViewState::Plot => self.show_plot_view(ctx),
            ViewState::Writing => self.show_writing_view(ctx),
            ViewState::Research => self.show_research_view(ctx),
            ViewState::Settings => self.show_settings_view(ctx),
        }
    }
    
    fn show_plot_view(&mut self, ctx: &egui::Context) {
        // Main horizontal layout
        egui::SidePanel::left("chapters_panel")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_chapters_panel_ui(ui);
            });
        
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_canvas(ui);
        });
        
        if self.show_research_panel {
            egui::SidePanel::right("research_panel")
                .default_width(250.0)
                .show(ctx, |ui| {
                    self.show_research_panel_ui(ui);
                });
        }
        
        if self.show_statistics_panel {
            egui::Window::new("Statistics")
                .open(&mut self.show_statistics_panel)
                .show(ctx, |ui| {
                    self.show_statistics_ui(ui);
                });
        }
        
        if self.show_properties_panel {
            if let Some(chapter_id) = &self.selected_chapter_id {
                egui::Window::new("Chapter Properties")
                    .open(&mut self.show_properties_panel)
                    .show(ctx, |ui| {
                        self.show_chapter_properties_ui(ui, chapter_id);
                    });
            }
        }
    }
    
    fn show_writing_view(&mut self, ctx: &egui::Context) {
        // Left panel for chapter selection
        egui::SidePanel::left("writing_chapters_panel")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_writing_chapters_panel_ui(ui);
            });
        
        // Main writing area
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_writing_editor_ui(ui);
        });
        
        // Right panel for formatting tools
        egui::SidePanel::right("writing_tools_panel")
            .default_width(200.0)
            .show(ctx, |ui| {
                self.show_writing_tools_ui(ui);
            });
    }
    
    fn show_chapters_panel_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Chapters");
        ui.separator();
        
        if ui.button("➕ New Chapter").clicked() {
            let id = self.create_chapter(Vec2::new(0.0, 0.0));
            self.set_selected_chapter(Some(id));
        }
        
        ui.add_space(10.0);
        
        // Chapter list
        let mut to_select: Option<String> = None;
        
        for (id, chapter) in &self.project.chapters {
            let is_selected = self.selected_chapter_id.as_ref() == Some(id);
            
            let response = ui.horizontal(|ui| {
                if ui.selectable_label(is_selected, &chapter.title).clicked() {
                    to_select = Some(id.clone());
                }
                
                if ui.button("🗑️").clicked() {
                    self.delete_chapter(id);
                }
            }).response;
            
            if response.hovered() {
                ui.label(format!("{} words", chapter.word_count));
            }
        }
        
    fn show_writing_chapters_panel_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Chapters");
        ui.separator();
        
        if ui.button("➕ New Chapter").clicked() {
            let id = self.create_chapter(Vec2::new(0.0, 0.0));
            self.set_selected_chapter(Some(id));
        }
        
        ui.add_space(10.0);
        
        // Chapter list with word counts
        let mut to_select: Option<String> = None;
        
        for (id, chapter) in &self.project.chapters {
            let is_selected = self.selected_chapter_id.as_ref() == Some(id);
            
            ui.horizontal(|ui| {
                if ui.selectable_label(is_selected, &chapter.title).clicked() {
                    to_select = Some(id.clone());
                }
            });
            
            ui.label(format!("{} words", chapter.word_count));
            ui.separator();
        }
        
        if let Some(id) = to_select {
            self.set_selected_chapter(Some(id));
        }
    }
    
    fn show_writing_editor_ui(&mut self, ui: &mut egui::Ui) {
        if let Some(chapter_id) = &self.selected_chapter_id {
            if let Some(chapter) = self.project.chapters.get_mut(chapter_id) {
                ui.heading(&chapter.title);
                ui.separator();
                
                // Word count display
                ui.horizontal(|ui| {
                    ui.label(format!("Words: {}", chapter.word_count));
                    ui.separator();
                    ui.label(format!("Status: {:?}", chapter.status));
                });
                
                ui.add_space(10.0);
                
                // Rich text editor
                let response = ui.add(
                    egui::TextEdit::multiline(&mut chapter.content)
                        .font(egui::FontId::proportional(16.0))
                        .desired_width(f32::INFINITY)
                );
                
                // Update word count when content changes
                if response.changed() {
                    chapter.word_count = chapter.content.split_whitespace().count() as u32;
                    chapter.modified_at = chrono::Utc::now();
                    self.mark_dirty();
                }
                
                // Auto-save indicator
                if self.is_dirty {
                    ui.separator();
                    ui.colored_label(egui::Color32::YELLOW, "● Unsaved changes");
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("No chapter selected");
                    ui.label("Select a chapter from the panel to start writing");
                });
            }
        } else {
            ui.centered_and_justified(|ui| {
                ui.label("No chapter selected");
                ui.label("Select a chapter from the panel to start writing");
            });
        }
    }
    
    fn show_writing_tools_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Writing Tools");
        ui.separator();
        
        // Formatting tools
        ui.collapsing("Format", |ui| {
            ui.horizontal(|ui| {
                if ui.button("B").clicked() {
                    // TODO: Bold text
                }
                if ui.button("I").clicked() {
                    // TODO: Italic text
                }
                if ui.button("U").clicked() {
                    // TODO: Underline text
                }
            });
        });
        
        ui.collapsing("Writing Modes", |ui| {
            if ui.button("📝 Normal").clicked() {
                // TODO: Set normal writing mode
            }
            if ui.button("⌨️ Typewriter").clicked() {
                // TODO: Set typewriter mode
            }
            if ui.button("🎯 Focus").clicked() {
                // TODO: Set distraction-free mode
            }
        });
        
        ui.collapsing("Statistics", |ui| {
            if let Some(chapter_id) = &self.selected_chapter_id {
                if let Some(chapter) = self.project.chapters.get(chapter_id) {
                    ui.label(format!("Words: {}", chapter.word_count));
                    ui.label(format!("Characters: {}", chapter.content.chars().count()));
                    ui.label(format!("Status: {:?}", chapter.status));
                    
                    let reading_time = chapter.word_count / 200; // Rough estimate
                    ui.label(format!("Reading time: ~{} min", reading_time));
                }
            } else {
                ui.label("No chapter selected");
            }
        });
        
        ui.collapsing("Goals", |ui| {
            ui.label(format!("Daily goal: {} words", self.project.settings.daily_word_goal));
            ui.label(format!("Session words: {}", self.get_session_word_count()));
            
            let progress = (self.get_session_word_count() as f32 / self.project.settings.daily_word_goal as f32) * 100.0;
            ui.add(egui::ProgressBar::new(progress / 100.0).show_percentage());
        });
    }
    
    fn show_settings_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Settings");
            ui.separator();
            
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.show_settings_ui(ui);
            });
        });
    }
    
    fn show_research_view(&mut self, ctx: &egui::Context) {
        // Left panel for research categories
        egui::SidePanel::left("research_categories_panel")
            .default_width(200.0)
            .show(ctx, |ui| {
                self.show_research_categories_ui(ui);
            });
        
        // Main research content area
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_research_content_ui(ui);
        });
        
        // Right panel for research tools
        egui::SidePanel::right("research_tools_panel")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_research_tools_ui(ui);
            });
    }
    
    fn show_canvas(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        self.canvas_size = rect.size();
        
        // Canvas with zoom and pan
        let (response, painter) = ui.allocate_painter(rect.size(), egui::Sense::click_and_drag());
        
        // Handle zoom and pan
        if response.hovered() {
            let scroll_delta = ui.input(|i| i.scroll_delta);
            if scroll_delta.y != 0.0 {
                let zoom_factor = if scroll_delta.y > 0.0 { 1.1 } else { 0.9 };
                self.set_zoom(self.zoom * zoom_factor);
            }
        }
        
        if response.dragged() {
            self.pan_offset += response.drag_delta();
        }
        
        // Set up transform
        painter.save();
        let transform = egui::emath::TSTransform::from_translation(egui::Vec2::new(
            rect.center().x + self.pan_offset.x * self.zoom,
            rect.center().y + self.pan_offset.y * self.zoom,
        )) * egui::emath::TSTransform::from_scale([self.zoom, self.zoom]);
        
        // Draw grid
        if self.project.settings.show_rulers {
            self.draw_grid(&painter, &rect);
        }
        
        // Draw hierarchy tree lines first (behind everything)
        self.draw_hierarchy_tree_lines(&painter, &transform);
        
        // Draw connections using new render method
        for connection in self.project.connections.values() {
            if let (Some(from_chapter), Some(to_chapter)) = (
                self.project.chapters.values().find(|c| c.id == connection.source_id.to_string()),
                self.project.chapters.values().find(|c| c.id == connection.target_id.to_string()),
            ) {
                let from_pos = transform.transform_pos(egui::Pos2::new(from_chapter.position.x, from_chapter.position.y));
                let to_pos = transform.transform_pos(egui::Pos2::new(to_chapter.position.x, to_chapter.position.y));
                
                // Use the new Connection.render() method with hover/selected states
                connection.render(&painter, from_pos, to_pos, self.zoom);
            }
        }
        
        // Draw comment boxes
        self.draw_comment_boxes(ui, &painter, &transform);
        
        // Draw chapters using new paint method with visual effects
        let time = ui.input(|i| i.time);
        for (id, chapter) in &self.project.chapters {
            let is_selected = self.selected_chapter_id.as_ref() == Some(id);
            let pos = transform.transform_pos(egui::Pos2::new(chapter.position.x, chapter.position.y));
            let radius = 60.0 * self.zoom;
            
            // Create a mutable reference for paint method
            let mut chapter_mut = chapter.clone();
            chapter_mut.selected = is_selected;
            chapter_mut.hover = false; // Could be set based on mouse position
            
            // Use the new Chapter.paint() method with visual effects
            chapter_mut.paint(&painter, pos, radius, time);
            
            // Create response for interaction
            let rect = egui::Rect::from_center_size(pos, egui::Vec2::splat(radius * 2.0));
            if let Some(resp) = ui.allocate_rect(rect, egui::Sense::click_and_drag()).clicked() {
                self.set_selected_chapter(Some(id.clone()));
            }
        }
        
        painter.restore();
    }
    
    fn show_research_panel_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Research");
        ui.separator();
        
        if ui.button("➕ Add Item").clicked() {
            // TODO: Add research item dialog
        }
        
        ui.add_space(10.0);
        
        // Research items list
        for (id, item) in &self.project.research_items {
            ui.horizontal(|ui| {
                ui.label(&item.name);
                ui.label(format!("({})", item.item_type));
                
                if ui.button("🗑️").clicked() {
                    self.delete_research_item(id);
                }
            });
        }
    }
    
    fn show_statistics_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Project Statistics");
        ui.separator();
        
        ui.label(format!("Total Words: {}", self.get_total_word_count()));
        ui.label(format!("Total Chapters: {}", self.project.chapters.len()));
        ui.label(format!("Writing Streak: {} days", self.get_writing_streak()));
        ui.label(format!("Daily Goal: {} words", self.project.settings.daily_word_goal));
        
        ui.add_space(10.0);
        
        ui.heading("Daily Progress");
        let progress = (self.get_total_word_count() as f32 / self.project.settings.daily_word_goal as f32) * 100.0;
        ui.add(egui::ProgressBar::new(progress / 100.0).show_percentage());
    }
    
    fn show_chapter_properties_ui(&mut self, ui: &mut egui::Ui, chapter_id: &str) {
        if let Some(chapter) = self.project.chapters.get_mut(chapter_id) {
            ui.heading("Chapter Properties");
            ui.separator();
            
            ui.horizontal(|ui| {
                ui.label("Title:");
                ui.text_edit_singleline(&mut chapter.title);
            });
            
            ui.label("Status:");
            ui.horizontal(|ui| {
                if ui.selectable_label(chapter.status == crate::chapter::ChapterStatus::Draft, "Draft").clicked() {
                    chapter.status = crate::chapter::ChapterStatus::Draft;
                }
                if ui.selectable_label(chapter.status == crate::chapter::ChapterStatus::InProgress, "In Progress").clicked() {
                    chapter.status = crate::chapter::ChapterStatus::InProgress;
                }
                if ui.selectable_label(chapter.status == crate::chapter::ChapterStatus::Complete, "Complete").clicked() {
                    chapter.status = crate::chapter::ChapterStatus::Complete;
                }
            });
            
            ui.label("Priority:");
            ui.horizontal(|ui| {
                if ui.selectable_label(chapter.priority == crate::chapter::Priority::Low, "Low").clicked() {
                    chapter.priority = crate::chapter::Priority::Low;
                }
                if ui.selectable_label(chapter.priority == crate::chapter::Priority::Medium, "Medium").clicked() {
                    chapter.priority = crate::chapter::Priority::Medium;
                }
                if ui.selectable_label(chapter.priority == crate::chapter::Priority::High, "High").clicked() {
                    chapter.priority = crate::chapter::Priority::High;
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Progress:");
                ui.add(egui::Slider::new(&mut chapter.progress, 0..=100).show_percentage());
            });
            
            ui.label(format!("Word Count: {}", chapter.word_count));
            
            if ui.button("Delete Chapter").clicked() {
                self.delete_chapter(chapter_id);
                self.show_properties_panel = false;
            }
        }
    }
    
    fn show_presentation_mode(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Presentation Mode");
                ui.label("Use arrow keys to navigate between chapters");
                ui.label("Press ESC to exit presentation mode");
                
                ui.add_space(50.0);
                
                if let Some(chapter) = self.get_selected_chapter() {
                    ui.heading(&chapter.title);
                    ui.add_space(20.0);
                    
                    // Display chapter content
                    let content = &chapter.content;
                    if content.len() < 500 {
                        ui.label(content);
                    } else {
                        // Split content for better display
                        let lines: Vec<&str> = content.lines().take(20).collect();
                        for line in lines {
                            ui.label(line);
                        }
                        if content.lines().count() > 20 {
                            ui.label("...");
                        }
                    }
                } else {
                    ui.label("No chapter selected");
                }
            });
        });
        
        // Handle keyboard navigation
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.state = AppState::Editing;
        }
    }
    
    // Drawing helpers
    fn draw_grid(&self, painter: &egui::Painter, rect: &egui::Rect) {
        let grid_size = 50.0 * self.zoom;
        let color = egui::Color32::from_gray(40);
        
        // Vertical lines
        let start_x = (rect.min.x / grid_size).floor() * grid_size;
        let mut x = start_x;
        while x <= rect.max.x {
            painter.line_segment(
                [egui::Pos2::new(x, rect.min.y), egui::Pos2::new(x, rect.max.y)],
                egui::Stroke::new(1.0, color),
            );
            x += grid_size;
        }
        
        // Horizontal lines
        let start_y = (rect.min.y / grid_size).floor() * grid_size;
        let mut y = start_y;
        while y <= rect.max.y {
            painter.line_segment(
                [egui::Pos2::new(rect.min.x, y), egui::Pos2::new(rect.max.x, y)],
                egui::Stroke::new(1.0, color),
            );
            y += grid_size;
        }
    }
    
    fn draw_hierarchy_tree_lines(&self, painter: &egui::Painter, transform: &egui::emath::TSTransform) {
        // Draw tree lines connecting parent-child chapters
        for chapter in self.project.chapters.values() {
            if let Some(ref parent_id) = chapter.parent_id {
                if let Some(parent) = self.project.chapters.get(parent_id) {
                    let parent_pos = transform.transform_pos(egui::Pos2::new(parent.position.x, parent.position.y));
                    let child_pos = transform.transform_pos(egui::Pos2::new(chapter.position.x, chapter.position.y));
                    
                    // Draw vertical tree line
                    let mid_x = (parent_pos.x + child_pos.x) / 2.0;
                    let color = egui::Color32::from_gray(60);
                    let stroke = egui::Stroke::new(1.5, color);
                    
                    // Vertical line from parent
                    painter.line_segment(
                        [parent_pos, egui::Pos2::new(parent_pos.x, child_pos.y)],
                        stroke,
                    );
                    // Horizontal line to child
                    painter.line_segment(
                        [egui::Pos2::new(parent_pos.x, child_pos.y), child_pos],
                        stroke,
                    );
                }
            }
        }
    }
    
    fn draw_connection(&self, painter: &egui::Painter, connection: &crate::connection::Connection, transform: &egui::emath::TSTransform) {
        if let (Some(from_chapter), Some(to_chapter)) = (
            self.project.chapters.values().find(|c| c.id == connection.source_id.to_string()),
            self.project.chapters.values().find(|c| c.id == connection.target_id.to_string()),
        ) {
            let from_pos = transform.transform_pos(egui::Pos2::new(from_chapter.position.x, from_chapter.position.y));
            let to_pos = transform.transform_pos(egui::Pos2::new(to_chapter.position.x, to_chapter.position.y));
            
            let color = parse_hex_color(&connection.color).unwrap_or(egui::Color32::GRAY);
            
            match connection.style.as_str() {
                "Straight" => {
                    painter.line_segment([from_pos, to_pos], egui::Stroke::new(connection.width, color));
                }
                "Curved" => {
                    // Draw curved connection
                    let control = (from_pos + to_pos) / 2.0 + egui::Vec2::new(0.0, -50.0);
                    let points = [
                        from_pos,
                        control,
                        to_pos,
                    ];
                    painter.add(egui::PathShape::line(points.to_vec(), egui::Stroke::new(connection.width, color)));
                }
                "Dashed" => {
                    painter.add(egui::PathShape::dashed_line(
                        vec![from_pos, to_pos],
                        egui::Stroke::new(connection.width, color),
                        10.0,
                        5.0,
                    ));
                }
                "Dotted" => {
                    painter.add(egui::PathShape::dashed_line(
                        vec![from_pos, to_pos],
                        egui::Stroke::new(connection.width, color),
                        3.0,
                        3.0,
                    ));
                }
                "Animated" => {
                    // Animated dashed line with moving pattern
                    let time = ui.input(|i| i.time) as f32;
                    let offset = (time * 50.0) % 20.0;
                    painter.add(egui::PathShape::dashed_line(
                        vec![from_pos, to_pos],
                        egui::Stroke::new(connection.width, color),
                        8.0,
                        4.0,
                    ));
                }
            }
        }
    }
    
    fn draw_comment_boxes(&self, ui: &mut egui::Ui, painter: &egui::Painter, transform: &egui::emath::TSTransform) {
        for comment_box in self.project.comments.get_visible_comment_boxes() {
            let pos = transform.transform_pos(egui::Pos2::new(comment_box.position.0, comment_box.position.1));
            let size = egui::Vec2::new(comment_box.size.0 * self.zoom, comment_box.size.1 * self.zoom);
            let rect = egui::Rect::from_min_size(pos, size);
            
            // Draw comment box background
            let color = parse_hex_color(&comment_box.color).unwrap_or(egui::Color32::from_rgb(255, 215, 0));
            painter.rect_filled(rect, 5.0, color);
            
            // Draw border
            painter.rect_stroke(rect, 5.0, egui::Stroke::new(2.0, egui::Color32::BLACK));
            
            // Draw title bar
            let title_height = 25.0 * self.zoom;
            let title_rect = egui::Rect::from_min_size(pos, egui::Vec2::new(size.x, title_height));
            painter.rect_filled(title_rect, 5.0, egui::Color32::from_gray(200));
            
            // Draw title text
            let title_pos = pos + egui::Vec2::new(5.0, 2.0);
            painter.text(
                title_pos,
                egui::Align2::LEFT_TOP,
                &comment_box.title,
                egui::FontId::proportional(14.0 * self.zoom),
                egui::Color32::BLACK,
            );
            
            // Draw content if expanded
            if comment_box.expanded {
                let content_rect = egui::Rect::from_min_max(
                    pos + egui::Vec2::new(5.0, title_height + 5.0),
                    pos + size - egui::Vec2::new(5.0, 5.0),
                );
                painter.text(
                    content_rect.min,
                    egui::Align2::LEFT_TOP,
                    &comment_box.content,
                    egui::FontId::proportional(12.0 * self.zoom),
                    egui::Color32::BLACK,
                );
            }
            
            // Handle interaction
            if ui.allocate_rect(rect, egui::Sense::click()).clicked() {
                // Could implement comment box selection/editing here
            }
        }
    }
    
    fn draw_chapter_node(&self, ui: &mut egui::Ui, painter: &egui::Painter, chapter: &crate::chapter::Chapter, is_selected: bool, transform: &egui::emath::TSTransform) -> Option<egui::Response> {
        let pos = transform.transform_pos(egui::Pos2::new(chapter.position.x, chapter.position.y));
        let radius = 60.0 * self.zoom;
        
        // Draw node circle
        let color = if is_selected {
            egui::Color32::from_rgb(255, 235, 59) // Yellow when selected
        } else {
            chapter.color
        };
        
        painter.circle_filled(pos, radius, color);
        painter.circle_stroke(pos, radius, egui::Stroke::new(3.0, egui::Color32::WHITE));
        
        // Draw progress ring
        if chapter.progress > 0 && chapter.progress < 100 {
            let progress_angle = (chapter.progress as f32 / 100.0) * 2.0 * std::f32::consts::PI;
            painter.arc_stroke(
                pos,
                radius - 5.0,
                std::f32::consts::PI / 2.0,
                std::f32::consts::PI / 2.0 - progress_angle,
                egui::Stroke::new(3.0, egui::Color32::GREEN),
            );
        }
        
        // Draw text
        let title_pos = pos - egui::Vec2::new(0.0, 10.0);
        painter.text(
            title_pos,
            egui::Align2::CENTER_CENTER,
            &chapter.title,
            egui::FontId::default(),
            egui::Color32::WHITE,
        );
        
        let subtitle = format!("{} words", chapter.word_count);
        let subtitle_pos = pos + egui::Vec2::new(0.0, 15.0);
        painter.text(
            subtitle_pos,
            egui::Align2::CENTER_CENTER,
            subtitle,
            egui::FontId::monospace(10.0),
            egui::Color32::LIGHT_GRAY,
        );
        
        // Create response for interaction
        let rect = egui::Rect::from_center_size(pos, egui::Vec2::splat(radius * 2.0));
        Some(ui.allocate_rect(rect, egui::Sense::click()))
    }
    
    fn show_settings_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Settings");
            ui.separator();
            
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.show_settings_ui(ui);
            });
        });
    }
    
    fn show_settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("🎨 Appearance", |ui| {
            ui.label("Theme:");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.settings.theme, crate::settings::Theme::Light, "Light");
                ui.radio_value(&mut self.settings.theme, crate::settings::Theme::Dark, "Dark");
                ui.radio_value(&mut self.settings.theme, crate::settings::Theme::System, "System");
            });
            
            ui.label("Font Size:");
            ui.add(egui::Slider::new(&mut self.settings.font_size, 8.0..=24.0));
            
            ui.checkbox(&mut self.settings.show_grid, "Show Grid");
            ui.checkbox(&mut self.settings.snap_to_grid, "Snap to Grid");
        });
        
        ui.collapsing("✏️ Writing", |ui| {
            ui.label("Autosave Interval (minutes):");
            ui.add(egui::Slider::new(&mut self.settings.autosave_interval, 1..=60));
            
            ui.checkbox(&mut self.settings.spell_check_enabled, "Enable Spell Check");
            ui.checkbox(&mut self.settings.word_count_goal_enabled, "Enable Word Count Goals");
            
            if self.settings.word_count_goal_enabled {
                ui.label("Daily Word Goal:");
                ui.add(egui::DragValue::new(&mut self.settings.daily_word_goal).range(100..=10000));
            }
        });
        
        ui.collapsing("🔗 Connections", |ui| {
            ui.label("Default Connection Style:");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.settings.default_connection_style, crate::connections::ConnectionStyle::Straight, "Straight");
                ui.radio_value(&mut self.settings.default_connection_style, crate::connections::ConnectionStyle::Curved, "Curved");
                ui.radio_value(&mut self.settings.default_connection_style, crate::connections::ConnectionStyle::Dashed, "Dashed");
            });
            
            ui.checkbox(&mut self.settings.show_connection_labels, "Show Connection Labels");
        });
        
        ui.collapsing("💾 Data Management", |ui| {
            if ui.button("💾 Save Project").clicked() {
                self.save_project();
            }
            
            if ui.button("📂 Load Project").clicked() {
                self.load_project();
            }
            
            ui.separator();
            
            if ui.button("📤 Export Project").clicked() {
                // TODO: Implement export functionality
            }
            
            if ui.button("📥 Import Project").clicked() {
                // TODO: Implement import functionality
            }
        });
        
        ui.collapsing("ℹ️ About", |ui| {
            ui.label("StoryForge v0.1.0");
            ui.label("A visual story planning and writing tool");
            ui.label("Built with Rust and egui");
            
            ui.separator();
            
            if ui.button("📖 View Documentation").clicked() {
                // TODO: Open documentation
            }
            
            if ui.button("🐛 Report Bug").clicked() {
                // TODO: Open bug report
            }
        });
    }
    
    fn show_research_view(&mut self, ctx: &egui::Context) {
        // Left panel for research categories
        egui::SidePanel::left("research_categories_panel")
            .default_width(200.0)
            .show(ctx, |ui| {
                self.show_research_categories_ui(ui);
            });
        
        // Main research content area
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_research_content_ui(ui);
        });
        
        // Right panel for research tools
        egui::SidePanel::right("research_tools_panel")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_research_tools_ui(ui);
            });
    }
    
    fn show_research_categories_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Research Categories");
        ui.separator();
        
        ui.collapsing("📚 World Building", |ui| {
            ui.label("Geography");
            ui.label("Culture & Society");
            ui.label("History & Lore");
            ui.label("Magic Systems");
            ui.label("Technology");
        });
        
        ui.collapsing("👥 Characters", |ui| {
            ui.label("Character Profiles");
            ui.label("Relationships");
            ui.label("Motivations");
            ui.label("Backstories");
            ui.label("Development Arcs");
        });
        
        ui.collapsing("📖 Plot Elements", |ui| {
            ui.label("Plot Points");
            ui.label("Conflicts");
            ui.label("Themes");
            ui.label("Subplots");
            ui.label("Twists & Turns");
        });
        
        ui.collapsing("🔍 Reference Materials", |ui| {
            ui.label("Articles");
            ui.label("Images");
            ui.label("Videos");
            ui.label("Books");
            ui.label("Websites");
        });
        
        ui.collapsing("💡 Ideas & Inspiration", |ui| {
            ui.label("Story Ideas");
            ui.label("Character Concepts");
            ui.label("Setting Ideas");
            ui.label("Dialogue Snippets");
            ui.label("Scene Concepts");
        });
    }
    
    fn show_research_content_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Research Content");
        ui.separator();
        
        ui.horizontal(|ui| {
            if ui.button("📝 New Note").clicked() {
                // TODO: Create new research note
            }
            
            if ui.button("📎 Attach File").clicked() {
                // TODO: Attach file to research
            }
            
            if ui.button("🔗 Add Link").clicked() {
                // TODO: Add web link
            }
        });
        
        ui.separator();
        
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label("No research content selected.");
            ui.label("Select a category from the left panel to view research notes.");
        });
    }
    
    fn show_research_tools_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Research Tools");
        ui.separator();
        
        ui.collapsing("🔍 Search", |ui| {
            ui.label("Search all research:");
            ui.text_edit_singleline(&mut String::new()); // TODO: Add search functionality
            
            if ui.button("Search").clicked() {
                // TODO: Implement search
            }
        });
        
        ui.collapsing("🏷️ Tags", |ui| {
            ui.label("Filter by tags:");
            // TODO: Add tag filtering
        });
        
        ui.collapsing("📊 Statistics", |ui| {
            ui.label("Research Notes: 0");
            ui.label("Attached Files: 0");
            ui.label("Web Links: 0");
            ui.label("Total Size: 0 MB");
        });
    }
}