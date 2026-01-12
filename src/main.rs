mod about_dialog;
mod autosave;
mod chapter;
mod comments;
mod connections;
mod daily_stats;
mod find_replace;
mod interaction;
mod keyboard_shortcuts;
mod layouts;
mod main_menu;
mod presentation;
mod preview_line;
mod project;
mod visual_effects;
mod research;
mod rich_text;
mod settings;
mod sidebar;
mod snapshot;
mod spellcheck;
mod status_bar;
mod templates;
mod theme;
mod toolbar;
mod touch_optimizations;
mod undo_redo;
mod writing_modes;

#[cfg(test)]
mod tests;

use eframe::egui;
use std::sync::{Arc, Mutex};
use std::fs;
use serde::{Deserialize, Serialize};
use chrono::{Datelike, Timelike};

// Re-export key types
pub use autosave::AutosaveManager;
pub use chapter::{Chapter, NodePriority, NodeStatus, NodeType};
pub use comments::{Comment, CommentBox, CommentManager};
pub use connections::Connection;
pub use connections::{ConnectionManager, ConnectionStyle};
pub use daily_stats::{DailyStats, DailyStats as Stats, DayRecord};
pub use find_replace::{FindReplaceManager, SearchResult};
pub use layouts::{LayoutAlgorithm, LayoutManager};
pub use presentation::{PresentationMode, PresentationSettings};
pub use project::{Project, ProjectMetadata, ProjectSettings};
pub use research::{Character, Location, Note, ResearchDatabase};
pub use rich_text::{RichTextDocument, TextFormat, TextStatistics, TextStyle};
pub use sidebar::{Sidebar, SidebarAction};
pub use snapshot::{Snapshot, SnapshotManager};
pub use spellcheck::{SpellChecker, SpellingError};
pub use templates::{StoryTemplate, TemplateManager};
pub use theme::Theme;
pub use toolbar::{Toolbar, ToolbarAction};
pub use undo_redo::{Command, ProjectCommandExecutor, UndoRedoManager, AddChapterCommand, RemoveChapterCommand, UpdateChapterCommand, AddConnectionCommand, RemoveConnectionCommand, MoveNodeCommand, ChangeNodePropertyCommand, ChangeNodePositionCommand, BatchCommand};
pub use writing_modes::{WritingMode, WritingModeManager};

const APP_NAME: &str = "StoryForge Pro";
const APP_VERSION: &str = "3.0.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewState {
    Plot,
    Writing,
    Timeline,
    Research,
    Settings,
    Statistics,
}

#[derive(Debug, Clone)]
struct ContextMenuState {
    position: egui::Pos2,
    menu_type: interaction::ContextMenuType,
}

struct StoryForgeApp {
    // Core project data
    project: Arc<Mutex<Project>>,

    // View state
    current_view: ViewState,

    // UI Components
    sidebar: Sidebar,
    toolbar: Toolbar,

    // Managers
    template_manager: TemplateManager,
    layout_manager: LayoutManager,
    connection_manager: ConnectionManager,
    spell_checker: SpellChecker,
    comment_manager: CommentManager,
    writing_mode_manager: WritingModeManager,
    find_replace_manager: FindReplaceManager,
    undo_redo_manager: UndoRedoManager,

    // Interaction handler
    interaction_handler: interaction::InteractionHandler,

    // Autosave
    autosave_manager: Option<AutosaveManager>,

    // UI State
    selected_chapter_id: Option<uuid::Uuid>,
    show_settings: bool,
    show_about: bool,
    show_templates: bool,
    show_export_dialog: bool,
    context_menu: Option<ContextMenuState>,
    search_query: String,

    // Editor state
    editor_content: String,
    editor_word_count: usize,

    // Theme
    theme: Theme,
    dark_mode: bool,

    // Advanced search
    advanced_search: AdvancedSearchFilter,
    show_advanced_search: bool,

    // Writing goals and analytics
    writing_goal: WritingGoal,
}

#[derive(Debug, Clone)]
pub struct AdvancedSearchFilter {
    pub query: String,
    pub use_regex: bool,
    pub case_sensitive: bool,
    pub search_titles: bool,
    pub search_content: bool,
    pub search_tags: bool,
    pub filter_status: Option<NodeStatus>,
    pub filter_priority: Option<NodePriority>,
    pub filter_type: Option<NodeType>,
    pub date_from: Option<chrono::DateTime<chrono::Utc>>,
    pub date_to: Option<chrono::DateTime<chrono::Utc>>,
    pub min_word_count: Option<u32>,
    pub max_word_count: Option<u32>,
}

impl Default for AdvancedSearchFilter {
    fn default() -> Self {
        Self {
            query: String::new(),
            use_regex: false,
            case_sensitive: false,
            search_titles: true,
            search_content: true,
            search_tags: false,
            filter_status: None,
            filter_priority: None,
            filter_type: None,
            date_from: None,
            date_to: None,
            min_word_count: None,
            max_word_count: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingGoal {
    pub daily_word_target: u32,
    pub weekly_word_target: u32,
    pub monthly_word_target: u32,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub last_writing_date: Option<chrono::DateTime<chrono::Utc>>,
}

impl Default for WritingGoal {
    fn default() -> Self {
        Self {
            daily_word_target: 1000,
            weekly_word_target: 5000,
            monthly_word_target: 20000,
            current_streak: 0,
            longest_streak: 0,
            last_writing_date: None,
        }
    }
}

impl Default for StoryForgeApp {
    fn default() -> Self {
        let project = Arc::new(Mutex::new(Project::new("Untitled Project".to_string())));

        // Initialize spell checker with default dictionary
        let mut spell_checker = SpellChecker::new();
        let _ = spell_checker.load_default_dictionary();

        Self {
            project,
            current_view: ViewState::Plot,
            sidebar: Sidebar::new(),
            toolbar: Toolbar::new(),
            template_manager: TemplateManager::new(),
            layout_manager: LayoutManager::new(),
            connection_manager: ConnectionManager::new(),
            spell_checker,
            comment_manager: CommentManager::new(),
            writing_mode_manager: WritingModeManager::new(),
            find_replace_manager: FindReplaceManager::new(),
            undo_redo_manager: UndoRedoManager::new(),
            interaction_handler: interaction::InteractionHandler::new(),
            autosave_manager: None,
            selected_chapter_id: None,
            show_settings: false,
            show_about: false,
            show_templates: false,
            show_export_dialog: false,
            context_menu: None,
            search_query: String::new(),
            editor_content: String::new(),
            editor_word_count: 0,
            theme: Theme::light(),
            dark_mode: true,
            advanced_search: AdvancedSearchFilter::default(),
            show_advanced_search: false,
            writing_goal: WritingGoal::default(),
        }
    }
}

impl eframe::App for StoryForgeApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Update theme
        self.update_theme(ctx);

        // Handle keyboard shortcuts
        self.handle_keyboard_shortcuts(ctx);

        // Check autosave
        if let Some(ref mut autosave) = self.autosave_manager {
            if autosave.should_autosave() {
                let project = self.project.lock().unwrap();
                let _ = autosave.create_autosave(&project, "Auto-saved".to_string());
            }
        }

        // Top menu bar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Project").clicked() {
                        self.new_project();
                        ui.close_menu();
                    }
                    if ui.button("Open Project").clicked() {
                        self.open_project();
                        ui.close_menu();
                    }
                    if ui.button("Save Project").clicked() {
                        self.save_project();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export Markdown").clicked() {
                        self.export_markdown();
                        ui.close_menu();
                    }
                    if ui.button("Export HTML").clicked() {
                        self.export_html();
                        ui.close_menu();
                    }
                    if ui.button("Export CSV").clicked() {
                        self.export_csv();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        // frame.close(); // TODO: implement exit
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() {
                        let _ = self.undo_redo_manager.undo();
                        ui.close_menu();
                    }
                    if ui.button("Redo").clicked() {
                        let _ = self.undo_redo_manager.redo();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Find & Replace").clicked() {
                        self.show_export_dialog = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Plot View").clicked() {
                        self.current_view = ViewState::Plot;
                        ui.close_menu();
                    }
                    if ui.button("Timeline View").clicked() {
                        self.current_view = ViewState::Timeline;
                        ui.close_menu();
                    }
                    if ui.button("Writing View").clicked() {
                        self.current_view = ViewState::Writing;
                        ui.close_menu();
                    }
                    if ui.button("Research View").clicked() {
                        self.current_view = ViewState::Research;
                        ui.close_menu();
                    }
                    if ui.button("Statistics View").clicked() {
                        self.current_view = ViewState::Statistics;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Toggle Dark Mode").clicked() {
                        self.dark_mode = !self.dark_mode;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Templates").clicked() {
                        self.show_templates = true;
                        ui.close_menu();
                    }
                    if ui.button("Spell Check").clicked() {
                        // Show spell check dialog
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("About").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} v{}", APP_NAME, APP_VERSION));
                });
            });
        });

        // Main content area
        match self.current_view {
            ViewState::Plot => self.show_plot_view(ctx),
            ViewState::Writing => self.show_writing_view(ctx),
            ViewState::Timeline => self.show_timeline_view(ctx),
            ViewState::Research => self.show_research_view(ctx),
            ViewState::Settings => self.show_settings_view(ctx),
            ViewState::Statistics => self.show_statistics_view(ctx),
        };

        // Dialog windows - use mutable copies to avoid borrow issues
        let mut show_settings = self.show_settings;
        if show_settings {
            show_settings = self.show_settings_dialog(ctx);
        }
        self.show_settings = show_settings;

        let mut show_about = self.show_about;
        if show_about {
            show_about = self.show_about_dialog(ctx);
        }
        self.show_about = show_about;

        let mut show_templates = self.show_templates;
        if show_templates {
            show_templates = self.show_templates_dialog(ctx);
        }
        self.show_templates = show_templates;

        // Status bar - FIXED
        egui::TopBottomPanel::bottom("status_bar")
            .resizable(false)  // ADD THIS — prevents dragging/expanding upward
            .default_height(28.0)
            .min_height(24.0)
            .max_height(40.0)  // Optional: limit even if resizable
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let project = self.project.lock().unwrap();
                    let total_words = project.chapters.iter().map(|c| c.word_count as usize).sum::<usize>();
                    let completed_chapters = project.chapters.iter().filter(|c| matches!(c.status, crate::chapter::NodeStatus::Complete)).count();
                    let total_chapters = project.chapters.len();

                    ui.label(format!("📊 {} chapters, {} words", total_chapters, total_words));

                    if total_chapters > 0 {
                        let completion_rate = (completed_chapters as f32 / total_chapters as f32) * 100.0;
                        ui.label(format!("✅ {:.1}% complete", completion_rate));
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("View: {:?}", self.current_view));
                    ui.separator();
                    ui.label(format!(
                        "Chapters: {}",
                        self.project.lock().unwrap().chapters.len()
                    ));
                });
            });

        // Show context menu if active
        if let Some(ref context_menu) = self.context_menu.clone() {
            self.show_context_menu(ctx, context_menu);
        }
    }
}

impl StoryForgeApp {
    fn show_context_menu(&mut self, ctx: &egui::Context, context_menu: &ContextMenuState) {
        let mut open = true;
        egui::Window::new("Context Menu")
            .fixed_pos(context_menu.position)
            .fixed_size([200.0, 150.0])
            .open(&mut open)
            .show(ctx, |ui| {
                match context_menu.menu_type {
                    interaction::ContextMenuType::Node(node_id) => {
                        ui.heading("Node Options");
                        ui.separator();

                        if ui.button("✏️ Edit").clicked() {
                            self.current_view = ViewState::Writing;
                            self.selected_chapter_id = Some(node_id);
                            self.context_menu = None;
                        }

                        if ui.button("📋 Duplicate").clicked() {
                            // TODO: Implement duplicate
                            self.context_menu = None;
                        }

                        ui.separator();

                        if ui.button("🗑️ Delete").clicked() {
                            let mut project = self.project.lock().unwrap();
                            project.chapters.retain(|c| c.id != node_id);
                            if self.selected_chapter_id == Some(node_id) {
                                self.selected_chapter_id = None;
                            }
                            self.context_menu = None;
                        }
                    }
                    interaction::ContextMenuType::Connection(conn_id) => {
                        ui.heading("Connection Options");
                        ui.separator();

                        if ui.button("🗑️ Delete Connection").clicked() {
                            // TODO: Implement connection deletion
                            self.context_menu = None;
                        }
                    }
                    interaction::ContextMenuType::Canvas => {
                        ui.heading("Canvas Options");
                        ui.separator();

                        if ui.button("➕ New Chapter").clicked() {
                            let mut project = self.project.lock().unwrap();
                            let new_chapter = Chapter {
                                id: uuid::Uuid::new_v4(),
                                title: "New Chapter".to_string(),
                                content: String::new(),
                                node_type: NodeType::Chapter,
                                status: NodeStatus::Draft,
                                priority: NodePriority::Medium,
                                progress: 0,
                                position: context_menu.position.to_vec2(),
                                size: egui::Vec2::new(200.0, 100.0),
                                parent_id: None,
                                children_ids: Vec::new(),
                                collapsed: false,
                                research_links: Vec::new(),
                                created: chrono::Utc::now(),
                                modified: chrono::Utc::now(),
                                word_count: 0,
                                selected: false,
                                hover: false,
                                connections: Vec::new(),
                            };
                            project.chapters.push(new_chapter);
                            self.context_menu = None;
                        }

                        if ui.button("🔄 Auto Layout").clicked() {
                            // TODO: Implement auto layout
                            self.context_menu = None;
                        }
                    }
                }
            });

        if !open {
            self.context_menu = None;
        }
    }

    fn update_theme(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();

        if self.dark_mode {
            style.visuals.dark_mode = true;
            style.visuals.panel_fill = self.theme.colors.background;
            style.visuals.override_text_color = Some(self.theme.colors.on_background);
            style.visuals.widgets.active.bg_fill = self.theme.colors.primary;
        } else {
            style.visuals.dark_mode = false;
            style.visuals.panel_fill = self.theme.colors.surface;
            style.visuals.override_text_color = Some(self.theme.colors.on_surface);
            style.visuals.widgets.active.bg_fill = self.theme.colors.primary;
        }

        ctx.set_style(style);
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        // Check for keyboard shortcuts
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
            self.new_project();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::O)) {
            self.open_project();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.save_project();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
            self.current_view = ViewState::Timeline;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::P)) {
            self.current_view = ViewState::Plot;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::W)) {
            self.current_view = ViewState::Writing;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::R)) {
            self.current_view = ViewState::Research;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F)) {
            // Focus search field (would need to implement focus management)
        }
    }

    fn new_project(&mut self) {
        *self.project.lock().unwrap() = Project::new("Untitled Project".to_string());
        self.selected_chapter_id = None;
        self.editor_content.clear();
    }

    fn save_project(&mut self) {
        // TODO: Implement file dialog
        eprintln!("Save project functionality would be implemented here");
    }

    fn export_markdown(&mut self) {
        let project = self.project.lock().unwrap();
        let markdown = project.export_to_markdown();
        eprintln!("Markdown export:\n{}", markdown);
    }

    fn export_html(&mut self) {
        let project = self.project.lock().unwrap();
        let html = project.export_to_html();
        eprintln!("HTML export:\n{}", html);
    }

    fn export_csv(&mut self) {
        let project = self.project.lock().unwrap();
        let csv = project.export_to_csv();
        eprintln!("CSV export:\n{}", csv);
    }



    fn handle_sidebar_actions(&mut self, actions: Vec<SidebarAction>) {
        for action in actions {
            self.sidebar.handle_action(&action);
            match &action.action_type {
                sidebar::SidebarActionType::SelectChapter(chapter_id) => {
                    self.selected_chapter_id = Some(*chapter_id);
                }
                sidebar::SidebarActionType::AddChapter => {
                    // Create new chapter
                    let id = uuid::Uuid::new_v4();
                    let chapter = Chapter {
                        id,
                        title: format!("Chapter {}", self.project.lock().unwrap().chapters.len() + 1),
                        content: String::new(),
                        position: egui::Vec2::new(
                            100.0 + (self.project.lock().unwrap().chapters.len() as f32 * 50.0),
                            100.0 + (self.project.lock().unwrap().chapters.len() as f32 * 50.0),
                        ),
                        node_type: crate::chapter::NodeType::Chapter,
                        status: crate::chapter::NodeStatus::Draft,
                        priority: crate::chapter::NodePriority::Medium,
                        ..Default::default()
                    };
                    self.project.lock().unwrap().chapters.push(chapter);
                    self.selected_chapter_id = Some(id);
                }
                sidebar::SidebarActionType::DeleteChapter(chapter_id) => {
                    let mut project = self.project.lock().unwrap();
                    if let Some(pos) = project.chapters.iter().position(|c| c.id == *chapter_id) {
                        project.chapters.remove(pos);
                    }
                    if self.selected_chapter_id == Some(*chapter_id) {
                        self.selected_chapter_id = None;
                    }
                }
                _ => {}
            }
        }
    }

    fn show_settings_dialog(&mut self, ctx: &egui::Context) -> bool {
        let mut should_close = false;

        egui::Window::new("Settings").show(ctx, |ui| {
            ui.heading("Application Settings");
            ui.separator();

            ui.checkbox(&mut self.dark_mode, "Dark Mode");
            ui.checkbox(
                &mut self.project.lock().unwrap().settings.spell_check_enabled,
                "Enable Spell Check",
            );

            ui.separator();

            ui.label("Autosave Settings");
            ui.checkbox(
                &mut self.project.lock().unwrap().settings.autosave_enabled,
                "Enable Autosave",
            );
            let interval = &mut self
                .project
                .lock()
                .unwrap()
                .settings
                .autosave_interval_minutes;
            ui.add(egui::Slider::new(interval, 1..=60).text("Interval (minutes)"));

            ui.separator();

            if ui.button("Close").clicked() {
                should_close = true;
            }
        });

        if should_close {
            false
        } else {
            true
        }
    }

    fn show_about_dialog(&mut self, ctx: &egui::Context) -> bool {
        let mut should_close = false;

        egui::Window::new("About StoryForge Pro")
            .show(ctx, |ui| {
                ui.heading(APP_NAME);
                ui.label(format!("Version {}", APP_VERSION));
                ui.separator();
                ui.label("A comprehensive story writing application with visual planning and powerful writing tools.");
                ui.separator();
                ui.label("© 2024 StoryForge Team");
                ui.separator();
                if ui.button("Close").clicked() {
                    should_close = true;
                }
            });

        if should_close {
            false
        } else {
            true
        }
    }

    fn show_templates_dialog(&mut self, ctx: &egui::Context) -> bool {
        let mut should_close = false;

        egui::Window::new("Story Templates").show(ctx, |ui| {
            ui.heading("Choose a Story Template");
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for template in self.template_manager.get_all_templates() {
                    ui.group(|ui| {
                        ui.heading(&template.name);
                        ui.label(&template.description);
                        ui.label(format!("Difficulty: {:?}", template.metadata.difficulty));
                        ui.label(format!(
                            "Estimated words: {}",
                            template.metadata.estimated_words
                        ));

                        if ui.button("Use Template").clicked() {
                            let _ = self.template_manager.apply_template(&template.id);
                            should_close = true;
                        }
                    });
                }
            });

            ui.separator();
            if ui.button("Close").clicked() {
                should_close = true;
            }
        });

        if should_close {
            false
        } else {
            true
        }
    }

    fn open_project(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("StoryForge Project", &["json"])
            .set_directory(".")
            .pick_file()
        {
            match fs::read_to_string(&path) {
                Ok(content) => {
                    match serde_json::from_str::<Project>(&content) {
                        Ok(project) => {
                            *self.project.lock().unwrap() = project;
                            self.selected_chapter_id = None;
                            self.editor_content.clear();
                            eprintln!("Project loaded successfully from: {:?}", path);
                        }
                        Err(e) => {
                            eprintln!("Failed to parse project file: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Failed to read project file: {}", e);
                }
            }
        }
    }

    fn show_plot_view(&mut self, ctx: &egui::Context) {
        // Left sidebar for project navigation
        egui::SidePanel::left("plot_sidebar")
            .default_width(250.0)
            .resizable(true)
            .show(ctx, |ui| {
                self.show_plot_sidebar(ui);
            });

        // Main canvas area
        egui::CentralPanel::default().show(ctx, |ui| {
            // Create a scrollable canvas area
            egui::ScrollArea::both()
                .id_source("plot_canvas_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
                    // Allocate a large canvas area - use hover sense to avoid interfering with scroll
                    let canvas_size = egui::Vec2::new(2000.0, 2000.0);
                    let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());

                    // Handle mouse interactions - get position from ui input instead of response
                    let mouse_pos = ui.input(|i| i.pointer.hover_pos());
                    let time = ui.input(|i| i.time) as f32;

                    // Get chapters for rendering (mutable borrow for painting)
                    let mut chapters = self.project.lock().unwrap().chapters.clone();

                    // Handle interactions using the interaction handler
                    let actions = self.interaction_handler.handle_input_with_mouse(ctx, &chapters, mouse_pos);
                    self.handle_interaction_actions(actions, &chapters);

                    // Update hover states based on mouse position for rendering
                    for chapter in &mut chapters {
                        let node_center = chapter.position.to_pos2();
                        let node_radius = chapter.size.x / 2.0;
                        let is_hovered = mouse_pos
                            .map(|pos| (pos.to_vec2() - node_center.to_vec2()).length() <= node_radius)
                            .unwrap_or(false);

                        chapter.hover = is_hovered;
                    }

                    // Background
                    let bg_color = if self.dark_mode {
                        egui::Color32::from_gray(20)
                    } else {
                        egui::Color32::from_gray(250)
                    };
                    painter.rect_filled(egui::Rect::from_min_size(egui::Pos2::ZERO, canvas_size), 0.0, bg_color);

                    // Add Grid + Border (clear visual separation)
                    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, canvas_size);

                    // Thin border around canvas
                    painter.rect_stroke(rect, egui::Rounding::none(), egui::Stroke::new(2.0, egui::Color32::from_gray(60)));

                    // Grid
                    let grid_size = 50.0;
                    let grid_color = egui::Color32::from_gray(40);
                    for x in (rect.left() as i32..=rect.right() as i32).step_by(grid_size as usize) {
                        painter.line_segment([egui::Pos2::new(x as f32, rect.top()), egui::Pos2::new(x as f32, rect.bottom())], egui::Stroke::new(1.0, grid_color));
                    }
                    for y in (rect.top() as i32..=rect.bottom() as i32).step_by(grid_size as usize) {
                        painter.line_segment([egui::Pos2::new(rect.left(), y as f32), egui::Pos2::new(rect.right(), y as f32)], egui::Stroke::new(1.0, grid_color));
                    }

                    // Draw connections first (behind nodes)
                    self.render_connections(&painter, &chapters);

                    // Draw nodes
                    for chapter in &mut chapters {
                        let pos = chapter.position.to_pos2();
                        let radius = chapter.size.x / 2.0;
                        chapter.paint(&painter, pos, radius, time);
                    }

                    // Draw comments if any
                    // TODO: Add comment rendering when comments are implemented

                    // Show instructions if no chapters
                    if chapters.is_empty() {
                        painter.text(
                            egui::Pos2::new(400.0, 300.0),
                            egui::Align2::CENTER_CENTER,
                            "Welcome to StoryForge!\n\nClick the '+' button in the sidebar to add your first chapter.\n\nUse the plot view to visually organize your story structure.",
                            egui::FontId::proportional(16.0),
                            egui::Color32::GRAY,
                        );
                    } else {
                        // Show canvas instructions
                        painter.text(
                            egui::Pos2::new(50.0, 30.0),
                            egui::Align2::LEFT_TOP,
                            "Plot Canvas - Drag nodes to reposition, right-click for context menu",
                            egui::FontId::proportional(12.0),
                            egui::Color32::GRAY,
                        );
                    }
                });
        });

        // Right panel for properties/inspector
        egui::SidePanel::right("plot_inspector")
            .default_width(300.0)
            .resizable(true)
            .show(ctx, |ui| {
                self.show_plot_inspector(ui);
            });
    }

    fn show_writing_view(&mut self, ctx: &egui::Context) {
        // Left panel for chapter selection
        egui::SidePanel::left("writing_chapters")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_writing_chapters_panel(ui);
            });

        // Main writing area
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_writing_editor(ui);
        });

        // Right panel for writing tools
        egui::SidePanel::right("writing_tools")
            .default_width(300.0)
            .show(ctx, |ui| {
                self.show_writing_tools_panel(ui);
            });
    }

    fn show_research_view(&mut self, ctx: &egui::Context) {
        // Left panel for research categories
        egui::SidePanel::left("research_categories")
            .default_width(250.0)
            .show(ctx, |ui| {
                self.show_research_categories_panel(ui);
            });

        // Main research content area
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_research_content(ui);
        });

        // Right panel for research tools
        egui::SidePanel::right("research_tools")
            .default_width(300.0)
            .show(ctx, |ui| {
                self.show_research_tools_panel(ui);
            });
    }

    fn show_settings_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Settings");
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                self.show_settings_content(ui);
            });
        });
    }

    fn show_statistics_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("📊 Writing Statistics");
            ui.separator();

            let project = self.project.lock().unwrap();

            // Overall project statistics
            ui.collapsing("📈 Project Overview", |ui| {
                let total_chapters = project.chapters.len();
                let total_words = project.chapters.iter().map(|c| c.word_count as usize).sum::<usize>();
                let total_characters = project.chapters.iter().map(|c| c.content.chars().count()).sum::<usize>();
                let avg_words_per_chapter = if total_chapters > 0 { total_words / total_chapters } else { 0 };

                ui.label(format!("📚 Total Chapters: {}", total_chapters));
                ui.label(format!("📝 Total Words: {}", total_words));
                ui.label(format!("🔤 Total Characters: {}", total_characters));
                ui.label(format!("📊 Average Words per Chapter: {}", avg_words_per_chapter));

                // Estimated reading time (assuming 200 words per minute)
                let reading_time_minutes = total_words / 200;
                let reading_hours = reading_time_minutes / 60;
                let reading_minutes = reading_time_minutes % 60;
                ui.label(format!("⏱️ Estimated Reading Time: {}h {}m", reading_hours, reading_minutes));
            });

            ui.collapsing("📋 Chapter Status", |ui| {
                let draft_count = project.chapters.iter().filter(|c| matches!(c.status, crate::chapter::NodeStatus::Draft)).count();
                let in_progress_count = project.chapters.iter().filter(|c| matches!(c.status, crate::chapter::NodeStatus::InProgress)).count();
                let complete_count = project.chapters.iter().filter(|c| matches!(c.status, crate::chapter::NodeStatus::Complete)).count();

                ui.label(format!("📝 Draft: {} chapters", draft_count));
                ui.label(format!("🔄 In Progress: {} chapters", in_progress_count));
                ui.label(format!("✅ Complete: {} chapters", complete_count));

                let total_chapters = project.chapters.len();
                if total_chapters > 0 {
                    let completion_rate = (complete_count as f32 / total_chapters as f32) * 100.0;
                    ui.add(egui::ProgressBar::new(completion_rate / 100.0).text(format!("{:.1}% Complete", completion_rate)));
                }
            });

            ui.collapsing("🎯 Chapter Priorities", |ui| {
                let low_count = project.chapters.iter().filter(|c| matches!(c.priority, crate::chapter::NodePriority::Low)).count();
                let medium_count = project.chapters.iter().filter(|c| matches!(c.priority, crate::chapter::NodePriority::Medium)).count();
                let high_count = project.chapters.iter().filter(|c| matches!(c.priority, crate::chapter::NodePriority::High)).count();

                ui.label(format!("🟢 Low: {} chapters", low_count));
                ui.label(format!("🟡 Medium: {} chapters", medium_count));
                ui.label(format!("🟠 High: {} chapters", high_count));
            });

            ui.collapsing("📊 Word Count Distribution", |ui| {
                let word_counts: Vec<usize> = project.chapters.iter().map(|c| c.word_count as usize).collect();
                if !word_counts.is_empty() {
                    let min_words = word_counts.iter().min().unwrap();
                    let max_words = word_counts.iter().max().unwrap();
                    let avg_words = word_counts.iter().sum::<usize>() / word_counts.len();

                    ui.label(format!("📉 Minimum Words: {}", min_words));
                    ui.label(format!("📈 Maximum Words: {}", max_words));
                    ui.label(format!("📊 Average Words: {}", avg_words));

                    // Simple histogram
                    ui.separator();
                    ui.label("Word Count Histogram:");
                    for (i, &count) in word_counts.iter().enumerate() {
                        let chapter_title = &project.chapters[i].title;
                        let bar_width = (count as f32 / *max_words as f32) * 200.0;
                        ui.horizontal(|ui| {
                            ui.label(format!("{:.15}:", chapter_title));
                            ui.add(egui::ProgressBar::new(count as f32 / *max_words as f32).desired_width(bar_width));
                            ui.label(format!("{} words", count));
                        });
                    }
                } else {
                    ui.label("No chapters with word counts yet.");
                }
            });

            ui.collapsing("📅 Recent Activity", |ui| {
                let mut chapters_by_date: Vec<_> = project.chapters.iter().collect();
                chapters_by_date.sort_by(|a, b| b.modified.cmp(&a.modified));

                for chapter in chapters_by_date.into_iter().take(5) {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}:", chapter.title));
                        ui.label(format!("Modified {}", chapter.modified.format("%Y-%m-%d %H:%M")));
                        ui.label(format!("({} words)", chapter.word_count));
                    });
                }

                if project.chapters.is_empty() {
                    ui.label("No recent activity.");
                }
            });

            ui.collapsing("🎯 Writing Goals & Streaks", |ui| {
                ui.label(format!("📅 Daily Goal: {} words", self.writing_goal.daily_word_target));
                ui.label(format!("📊 Weekly Goal: {} words", self.writing_goal.weekly_word_target));
                ui.label(format!("📈 Monthly Goal: {} words", self.writing_goal.monthly_word_target));

                ui.separator();

                // Calculate today's progress
                let today = chrono::Utc::now().date_naive();
                let today_words = project.chapters.iter()
                    .filter(|c| c.modified.date_naive() == today)
                    .map(|c| c.word_count as usize)
                    .sum::<usize>();

                let daily_progress = (today_words as f32 / self.writing_goal.daily_word_target as f32) * 100.0;
                ui.label(format!("Today's Progress: {} / {} words ({:.1}%)",
                    today_words, self.writing_goal.daily_word_target, daily_progress.min(100.0)));
                ui.add(egui::ProgressBar::new((daily_progress / 100.0).min(1.0))
                    .text(format!("{:.1}%", daily_progress.min(100.0))));

                ui.separator();

                ui.label(format!("🔥 Current Streak: {} days", self.writing_goal.current_streak));
                ui.label(format!("🏆 Longest Streak: {} days", self.writing_goal.longest_streak));

                if let Some(last_date) = self.writing_goal.last_writing_date {
                    let days_since = (chrono::Utc::now() - last_date).num_days();
                    if days_since <= 1 {
                        ui.colored_label(egui::Color32::GREEN, "✅ On track!");
                    } else if days_since <= 3 {
                        ui.colored_label(egui::Color32::YELLOW, format!("⚠️ {} days since last writing", days_since));
                    } else {
                        ui.colored_label(egui::Color32::RED, format!("❌ {} days since last writing", days_since));
                    }
                }

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Set Daily Goal:");
                    ui.add(egui::DragValue::new(&mut self.writing_goal.daily_word_target).speed(50));
                    ui.label("words");
                });

                ui.horizontal(|ui| {
                    ui.label("Set Weekly Goal:");
                    ui.add(egui::DragValue::new(&mut self.writing_goal.weekly_word_target).speed(100));
                    ui.label("words");
                });

                ui.horizontal(|ui| {
                    ui.label("Set Monthly Goal:");
                    ui.add(egui::DragValue::new(&mut self.writing_goal.monthly_word_target).speed(500));
                    ui.label("words");
                });
            });

            ui.collapsing("📊 Productivity Insights", |ui| {
                if project.chapters.is_empty() {
                    ui.label("No data available yet. Start writing to see insights!");
                    return;
                }

                // Writing frequency analysis
                let mut writing_days = std::collections::HashSet::new();
                let mut hourly_distribution = vec![0; 24];
                let mut daily_word_counts = std::collections::HashMap::new();

                for chapter in &project.chapters {
                    writing_days.insert(chapter.created.date_naive());

                    let hour = chapter.created.hour() as usize;
                    if hour < 24 {
                        hourly_distribution[hour] += 1;
                    }

                    let date = chapter.created.date_naive();
                    *daily_word_counts.entry(date).or_insert(0) += chapter.word_count as usize;
                }

                ui.label(format!("📅 Total Writing Days: {}", writing_days.len()));

                // Most productive hour
                if let Some((hour, count)) = hourly_distribution.iter().enumerate().max_by_key(|&(_, count)| count) {
                    if *count > 0 {
                        ui.label(format!("🕐 Most Productive Hour: {}:00 ({} sessions)", hour, count));
                    }
                }

                // Average words per day
                let total_days = writing_days.len().max(1);
                let avg_words_per_day = project.chapters.iter().map(|c| c.word_count as usize).sum::<usize>() / total_days;
                ui.label(format!("📝 Average Words per Day: {}", avg_words_per_day));

                // Best writing day
                if let Some((date, words)) = daily_word_counts.iter().max_by_key(|&(_, words)| words) {
                    ui.label(format!("🏆 Best Day: {} ({} words)", date.format("%Y-%m-%d"), words));
                }

                // Writing consistency (days with writing / total days in period)
                if let (Some(first_date), Some(last_date)) = (
                    project.chapters.iter().map(|c| c.created.date_naive()).min(),
                    project.chapters.iter().map(|c| c.created.date_naive()).max(),
                ) {
                    let total_days_in_period = (last_date - first_date).num_days() as usize + 1;
                    let consistency = (writing_days.len() as f32 / total_days_in_period as f32) * 100.0;
                    ui.label(format!("🎯 Writing Consistency: {:.1}%", consistency));
                }

                // Recent productivity trend
                let recent_chapters: Vec<_> = project.chapters.iter()
                    .filter(|c| (chrono::Utc::now() - c.created).num_days() <= 7)
                    .collect();

                if !recent_chapters.is_empty() {
                    let recent_words: usize = recent_chapters.iter().map(|c| c.word_count as usize).sum();
                    let avg_recent = recent_words / 7;
                    ui.label(format!("📈 7-Day Average: {} words/day", avg_recent));

                    if avg_recent >= self.writing_goal.daily_word_target as usize {
                        ui.colored_label(egui::Color32::GREEN, "🎉 Exceeding daily goal!");
                    } else if avg_recent >= (self.writing_goal.daily_word_target as usize * 3) / 4 {
                        ui.colored_label(egui::Color32::YELLOW, "👍 On track for daily goal");
                    } else {
                        ui.colored_label(egui::Color32::RED, "💪 Room for improvement");
                    }
                }
            });

            ui.collapsing("📈 Writing Patterns", |ui| {
                if project.chapters.is_empty() {
                    ui.label("No writing data available yet.");
                    return;
                }

                // Group chapters by date for the last 30 days
                let mut last_30_days = std::collections::HashMap::new();
                let today = chrono::Utc::now().date_naive();

                for i in 0..30 {
                    let date = today - chrono::Duration::days(i);
                    last_30_days.insert(date, 0);
                }

                for chapter in &project.chapters {
                    let chapter_date = chapter.created.date_naive();
                    if let Some(count) = last_30_days.get_mut(&chapter_date) {
                        *count += chapter.word_count as usize;
                    }
                }

                // Display last 30 days activity
                ui.label("📊 Last 30 Days Activity:");
                let mut sorted_dates: Vec<_> = last_30_days.iter().collect();
                sorted_dates.sort_by_key(|&(date, _)| *date);

                for (date, &words) in sorted_dates.iter().rev().take(14) { // Show last 14 days
                    let day_name = date.format("%a %m/%d");
                    let bar_width = (words as f32 / 1000.0).min(1.0) * 150.0; // Scale to max 1000 words

                    ui.horizontal(|ui| {
                        ui.label(format!("{}:", day_name));
                        ui.add(egui::ProgressBar::new(words as f32 / 1000.0).desired_width(bar_width));
                        ui.label(format!("{} words", words));
                    });
                }

                ui.separator();

                // Weekly pattern
                ui.label("📅 Weekly Pattern:");
                let mut weekday_counts = vec![0; 7];
                let mut weekday_sessions = vec![0; 7];

                for chapter in &project.chapters {
                    let weekday = chapter.created.weekday().num_days_from_monday() as usize;
                    weekday_counts[weekday] += chapter.word_count as usize;
                    weekday_sessions[weekday] += 1;
                }

                let weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
                for (i, &count) in weekday_counts.iter().enumerate() {
                    let sessions = weekday_sessions[i];
                    if sessions > 0 {
                        let avg_words = count / sessions;
                        ui.label(format!("{}: {} words ({} sessions)", weekdays[i], count, sessions));
                    }
                }

                ui.separator();

                // Writing velocity (words per hour)
                ui.label("⚡ Writing Velocity:");
                let total_words = project.chapters.iter().map(|c| c.word_count as usize).sum::<usize>();
                let total_hours = project.chapters.len() as f32 * 0.5; // Assume 30 minutes per chapter on average
                if total_hours > 0.0 {
                    let words_per_hour = total_words as f32 / total_hours;
                    ui.label(format!("Average: {:.0} words/hour", words_per_hour));
                }

                // Peak performance
                if let Some(best_chapter) = project.chapters.iter().max_by_key(|c| c.word_count) {
                    ui.label(format!("🏆 Best Session: {} words ({})",
                        best_chapter.word_count, best_chapter.title));
                }
            });

            ui.collapsing("💡 Writing Motivation", |ui| {
                // Calculate current progress metrics
                let today = chrono::Utc::now().date_naive();
                let today_words = project.chapters.iter()
                    .filter(|c| c.modified.date_naive() == today)
                    .map(|c| c.word_count as usize)
                    .sum::<usize>();

                let daily_goal_met = today_words >= self.writing_goal.daily_word_target as usize;
                let has_streak = self.writing_goal.current_streak > 0;
                let total_words = project.chapters.iter().map(|c| c.word_count as usize).sum::<usize>();
                let total_chapters = project.chapters.len();

                // Dynamic motivational messages based on progress
                if daily_goal_met && has_streak {
                    ui.colored_label(egui::Color32::GREEN,
                        "\"The scariest moment is always just before you start. After that, things can only get better.\" - Stephen King");
                    ui.label("🎉 You're on fire! Keep that momentum going!");
                } else if daily_goal_met {
                    ui.colored_label(egui::Color32::GREEN,
                        "\"You can always edit a bad page. You can't edit a blank page.\" - Jodi Picoult");
                    ui.label("✅ Great job meeting your daily goal!");
                } else if has_streak && self.writing_goal.current_streak >= 7 {
                    ui.colored_label(egui::Color32::BLUE,
                        "\"Amateurs sit and wait for inspiration, the rest of us just get up and go to work.\" - Stephen King");
                    ui.label(format!("🔥 {} day streak! You're building a powerful habit!", self.writing_goal.current_streak));
                } else if total_words > 10000 {
                    ui.colored_label(egui::Color32::from_rgb(128, 0, 128),
                        "\"The first draft is just you telling yourself the story.\" - Terry Pratchett");
                    ui.label(format!("📚 {} words written! You're creating something amazing!", total_words));
                } else if total_chapters > 10 {
                    ui.colored_label(egui::Color32::from_rgb(255, 165, 0),
                        "\"Start writing, no matter what. The water doesn't flow until the faucet is turned on.\" - Louis L'Amour");
                    ui.label(format!("📖 {} chapters created! Your story is taking shape!", total_chapters));
                } else if total_words > 1000 {
                    ui.colored_label(egui::Color32::YELLOW,
                        "\"The secret of getting ahead is getting started.\" - Mark Twain");
                    ui.label("🚀 You're off to a great start! Keep writing!");
                } else {
                    ui.colored_label(egui::Color32::LIGHT_BLUE,
                        "\"Every story has already been told. Once you've read Anna Karenina, Madame Bovary, The Red Badge of Courage, The Sun Also Rises, you've read everything.\" - Ernest Hemingway");
                    ui.label("✍️ Every great writer started somewhere. Your first words matter!");
                }

                ui.separator();

                // Writing tips based on current status
                ui.label("💡 Quick Writing Tip:");
                if !daily_goal_met {
                    let remaining = self.writing_goal.daily_word_target as usize - today_words;
                    ui.label(format!("You're {} words away from your daily goal. Try writing for just 15 more minutes!", remaining));
                } else if self.writing_goal.current_streak == 0 {
                    ui.label("Start small today - even 100 words counts toward building your writing habit!");
                } else {
                    ui.label("Remember: consistency beats perfection. Keep showing up for your writing!");
                }

                // Progress milestone celebrations
                let milestones = [100, 1000, 5000, 10000, 25000, 50000, 100000];
                for &milestone in &milestones {
                    if total_words >= milestone && total_words - project.chapters.last().map(|c| c.word_count as usize).unwrap_or(0) < milestone {
                        ui.separator();
                        ui.colored_label(egui::Color32::GOLD, format!("🎊 Congratulations! You've written {} words!", milestone));
                        break;
                    }
                }
            });
        });
    }

    fn show_timeline_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("⏰ Story Timeline");
            ui.separator();

            let project = self.project.lock().unwrap();

            if project.chapters.is_empty() {
                ui.label("No chapters to display in timeline.");
                ui.label("Add chapters in the Plot view to see them here.");
                return;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                // Sort chapters by creation date for timeline
                let mut sorted_chapters: Vec<_> = project.chapters.iter().collect();
                sorted_chapters.sort_by(|a, b| a.created.cmp(&b.created));

                ui.horizontal(|ui| {
                    // Timeline line
                    ui.vertical(|ui| {
                        ui.add_space(20.0);
                        for (i, _) in sorted_chapters.iter().enumerate() {
                            ui.add_space(10.0);
                            ui.label("●");
                            if i < sorted_chapters.len() - 1 {
                                ui.add_space(40.0);
                            }
                        }
                    });

                    // Chapter details
                    ui.vertical(|ui| {
                        ui.add_space(15.0);
                        for chapter in sorted_chapters {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(format!("📖 {}", chapter.title));
                                    ui.label(format!("Status: {:?}", chapter.status));
                                    ui.label(format!("Words: {}", chapter.word_count));
                                    ui.label(format!("Created: {}", chapter.created.format("%Y-%m-%d")));
                                });

                                ui.add_space(20.0);

                                // Action buttons
                                ui.vertical(|ui| {
                                    if ui.button("✏️ Edit").clicked() {
                                        self.current_view = ViewState::Writing;
                                        self.selected_chapter_id = Some(chapter.id);
                                    }
                                    if ui.button("👁️ View").clicked() {
                                        self.selected_chapter_id = Some(chapter.id);
                                    }
                                });
                            });

                            ui.add_space(30.0);
                        }
                    });
                });
            });
        });
    }

    fn show_plot_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.heading("Project");
        ui.separator();

        // Search field
        ui.horizontal(|ui| {
            ui.label("🔍");
            let response = ui.text_edit_singleline(&mut self.search_query);
            if response.changed() {
                // Update advanced search query when basic search changes
                self.advanced_search.query = self.search_query.clone();
            }

            if ui.button("⚙️").on_hover_text("Advanced Search").clicked() {
                self.show_advanced_search = !self.show_advanced_search;
            }
        });

        // Advanced search panel
        if self.show_advanced_search {
            ui.collapsing("Advanced Search Options", |ui| {
                ui.checkbox(&mut self.advanced_search.use_regex, "Use Regular Expressions");
                ui.checkbox(&mut self.advanced_search.case_sensitive, "Case Sensitive");

                ui.separator();
                ui.label("Search In:");
                ui.checkbox(&mut self.advanced_search.search_titles, "Titles");
                ui.checkbox(&mut self.advanced_search.search_content, "Content");
                ui.checkbox(&mut self.advanced_search.search_tags, "Tags");

                ui.separator();
                ui.label("Filters:");

                // Status filter
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    ui.radio_value(&mut self.advanced_search.filter_status, None, "Any");
                    ui.radio_value(&mut self.advanced_search.filter_status, Some(NodeStatus::Draft), "Draft");
                    ui.radio_value(&mut self.advanced_search.filter_status, Some(NodeStatus::InProgress), "In Progress");
                    ui.radio_value(&mut self.advanced_search.filter_status, Some(NodeStatus::Complete), "Complete");
                });

                // Priority filter
                ui.horizontal(|ui| {
                    ui.label("Priority:");
                    ui.radio_value(&mut self.advanced_search.filter_priority, None, "Any");
                    ui.radio_value(&mut self.advanced_search.filter_priority, Some(NodePriority::Low), "Low");
                    ui.radio_value(&mut self.advanced_search.filter_priority, Some(NodePriority::Medium), "Medium");
                    ui.radio_value(&mut self.advanced_search.filter_priority, Some(NodePriority::High), "High");
                });

                // Word count range
                ui.horizontal(|ui| {
                    ui.label("Word Count:");
                    ui.add(egui::DragValue::new(&mut self.advanced_search.min_word_count.unwrap_or(0)).prefix("Min: "));
                    ui.add(egui::DragValue::new(&mut self.advanced_search.max_word_count.unwrap_or(10000)).prefix("Max: "));
                });

                ui.horizontal(|ui| {
                    if ui.button("🔍 Search").clicked() {
                        // Perform advanced search
                        self.perform_advanced_search();
                    }
                    if ui.button("🗑️ Clear").clicked() {
                        self.advanced_search = AdvancedSearchFilter::default();
                        self.search_query.clear();
                    }
                });
            });
        }

        if !self.search_query.is_empty() {
            ui.separator();
            ui.label(format!("Searching for: '{}'", self.search_query));
        }

        ui.separator();

        // Add Chapter button
        if ui.button("➕ Add Chapter").clicked() {
            self.handle_sidebar_actions(vec![SidebarAction {
                action_type: sidebar::SidebarActionType::AddChapter,
                chapter_id: None,
            }]);
        }

        ui.separator();

        ui.collapsing("Chapters", |ui| {
            let chapters = self.project.lock().unwrap().chapters.clone();
            if chapters.is_empty() {
                ui.label("No chapters yet");
                ui.label("Click 'Add Chapter' above to get started!");
            } else {
                let filtered_chapters: Vec<_> = chapters.into_iter()
                    .filter(|chapter| self.matches_advanced_search(chapter))
                    .collect();

                if filtered_chapters.is_empty() && !self.search_query.is_empty() {
                    ui.label(format!("No chapters match the search criteria"));
                } else {
                    for chapter in filtered_chapters {
                        let selected = self.selected_chapter_id == Some(chapter.id);
                        let mut response = ui.selectable_label(selected, &chapter.title);
                        if response.clicked() {
                            self.handle_sidebar_actions(vec![SidebarAction {
                                action_type: sidebar::SidebarActionType::SelectChapter(chapter.id),
                                chapter_id: Some(chapter.id),
                            }]);
                        }

                        // Right-click context menu
                        response.context_menu(|ui| {
                            if ui.button("Delete").clicked() {
                                self.handle_sidebar_actions(vec![SidebarAction {
                                    action_type: sidebar::SidebarActionType::DeleteChapter(chapter.id),
                                    chapter_id: Some(chapter.id),
                                }]);
                                ui.close_menu();
                            }
                            if ui.button("Duplicate").clicked() {
                                // TODO: Implement duplicate functionality
                                ui.close_menu();
                            }
                        });
                    }
                }
            }
        });

        ui.collapsing("Characters", |ui| {
            ui.label("No characters yet");
            if ui.button("➕ Add Character").clicked() {
                // TODO: Implement add character
            }
        });

        ui.collapsing("Locations", |ui| {
            ui.label("No locations yet");
            if ui.button("➕ Add Location").clicked() {
                // TODO: Implement add location
            }
        });
    }

    fn show_plot_canvas(&mut self, ui: &mut egui::Ui) {
        // Create a scrollable canvas area
        egui::ScrollArea::both()
            .id_source("plot_canvas_scroll_secondary")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Allocate a large canvas area - use hover sense to avoid interfering with scroll
                let canvas_size = egui::Vec2::new(2000.0, 2000.0);
                let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());

                // Handle mouse interactions - get position from ui input instead of response
                let mouse_pos = ui.input(|i| i.pointer.hover_pos());
                let time = ui.input(|i| i.time) as f32;

                // Get chapters for rendering (mutable borrow for painting)
                let mut chapters = self.project.lock().unwrap().chapters.clone();

                // Update hover states based on mouse position
                for chapter in &mut chapters {
                    let node_center = chapter.position.to_pos2();
                    let node_radius = chapter.size.x / 2.0;
                    let is_hovered = mouse_pos
                        .map(|pos| (pos - node_center).length() <= node_radius)
                        .unwrap_or(false);

                    chapter.hover = is_hovered;
                }

                // Handle selection clicks
                if response.clicked() {
                    for chapter in &mut chapters {
                        let node_center = chapter.position.to_pos2();
                        let node_radius = chapter.size.x / 2.0;
                        let is_clicked = mouse_pos
                            .map(|pos| (pos.to_vec2() - node_center.to_vec2()).length() <= node_radius)
                            .unwrap_or(false);

                        if is_clicked {
                            chapter.selected = true;
                            self.selected_chapter_id = Some(chapter.id);
                        } else {
                            chapter.selected = false;
                        }
                    }
                }

                // Update the project with the modified chapters
                self.project.lock().unwrap().chapters = chapters.clone();

                // Render all nodes
                for chapter in &mut chapters {
                    let pos = chapter.position.to_pos2();
                    let radius = chapter.size.x / 2.0;
                    chapter.paint(&painter, pos, radius, time);
                }

                // Render connections between nodes
                self.render_connections(&painter, &chapters);

                // Show instructions if no chapters
                if chapters.is_empty() {
                    painter.text(
                        egui::Pos2::new(400.0, 300.0),
                        egui::Align2::CENTER_CENTER,
                        "Welcome to StoryForge!\n\nClick the '+' button in the sidebar to add your first chapter.\n\nUse the plot view to visually organize your story structure.",
                        egui::FontId::proportional(16.0),
                        egui::Color32::GRAY,
                    );
                } else {
                    // Show canvas instructions
                    painter.text(
                        egui::Pos2::new(50.0, 30.0),
                        egui::Align2::LEFT_TOP,
                        "Plot Canvas - Drag nodes to reposition, right-click for context menu",
                        egui::FontId::proportional(12.0),
                        egui::Color32::GRAY,
                    );
                }
            });
    }

    fn render_connections(&self, painter: &egui::Painter, chapters: &[Chapter]) {
        // First, render automatic parent-child connections
        for chapter in chapters {
            if let Some(parent_id) = chapter.parent_id {
                if let Some(parent) = chapters.iter().find(|c| c.id == parent_id) {
                    let start_pos = parent.position.to_pos2();
                    let end_pos = chapter.position.to_pos2();

                    // Draw parent-child connection with special styling
                    let stroke = egui::Stroke::new(
                        2.0,
                        egui::Color32::from_rgb(100, 150, 200), // Blue for hierarchy
                    );

                    // Use curved connection for hierarchy
                    let control_point = ((start_pos.to_vec2() + end_pos.to_vec2()) / 2.0 + egui::vec2(0.0, -30.0)).to_pos2();
                    let points = self.generate_bezier_points(start_pos, control_point, end_pos, 20);
                    painter.add(egui::Shape::line(points, stroke));

                    // Draw arrow
                    self.draw_arrow(painter, start_pos, end_pos, egui::Color32::from_rgb(100, 150, 200));
                }
            }
        }

        // Then render explicit connections
        for chapter in chapters {
            for connection in &chapter.connections {
                // Find the target chapter
                if let Some(target) = chapters.iter().find(|c| c.id == connection.target_id) {
                    let start_pos = chapter.position.to_pos2();
                    let end_pos = target.position.to_pos2();

                    // Draw connection line
                    let stroke = egui::Stroke::new(
                        connection.thickness,
                        connection.color,
                    );

                    match connection.style {
                        crate::connections::ConnectionStyle::Straight => {
                            painter.line_segment([start_pos, end_pos], stroke);
                        }
                        crate::connections::ConnectionStyle::Curved => {
                            // Simple curved connection using quadratic bezier
                            let control_point = ((start_pos.to_vec2() + end_pos.to_vec2()) / 2.0).to_pos2();
                            let points = self.generate_bezier_points(start_pos, control_point, end_pos, 20);
                            painter.add(egui::Shape::line(points, stroke));
                        }
                        crate::connections::ConnectionStyle::Dashed => {
                            let dash_length = 10.0;
                            let gap_length = 5.0;
                            self.draw_dashed_line(painter, start_pos, end_pos, stroke, dash_length, gap_length);
                        }
                    }

                    // Draw arrow if needed
                    if connection.show_arrow {
                        self.draw_arrow(painter, start_pos, end_pos, connection.color);
                    }
                }
            }
        }
    }

    fn generate_bezier_points(&self, start: egui::Pos2, control: egui::Pos2, end: egui::Pos2, segments: usize) -> Vec<egui::Pos2> {
        (0..=segments)
            .map(|i| {
                let t = i as f32 / segments as f32;
                let u = 1.0 - t;
                let x = u * u * start.x + 2.0 * u * t * control.x + t * t * end.x;
                let y = u * u * start.y + 2.0 * u * t * control.y + t * t * end.y;
                egui::Pos2::new(x, y)
            })
            .collect()
    }

    fn draw_dashed_line(&self, painter: &egui::Painter, start: egui::Pos2, end: egui::Pos2, stroke: egui::Stroke, dash_length: f32, gap_length: f32) {
        let total_length = (end - start).length();
        let direction = (end - start).normalized();
        let pattern_length = dash_length + gap_length;

        let mut current_pos = start;
        let mut remaining_length = total_length;

        while remaining_length > 0.0 {
            let segment_length = remaining_length.min(dash_length);
            let segment_end = current_pos + direction * segment_length;

            painter.line_segment([current_pos, segment_end], stroke);

            current_pos += direction * pattern_length;
            remaining_length -= pattern_length;
        }
    }

    fn draw_arrow(&self, painter: &egui::Painter, start: egui::Pos2, end: egui::Pos2, color: egui::Color32) {
        let direction = (end - start).normalized();
        let arrow_length = 15.0;
        let arrow_width = 6.0;

        let arrow_tip = end;
        let arrow_base = end - direction * arrow_length;

        // Calculate arrow wing points
        let perpendicular = egui::Vec2::new(-direction.y, direction.x) * arrow_width;

        let left_wing = arrow_base + perpendicular;
        let right_wing = arrow_base - perpendicular;

        // Draw arrow head as a triangle
        painter.add(egui::Shape::convex_polygon(
            vec![arrow_tip, left_wing, right_wing],
            color,
            egui::Stroke::NONE,
        ));
    }

    fn show_plot_inspector(&mut self, ui: &mut egui::Ui) {
        ui.heading("Inspector");
        ui.separator();

        if let Some(chapter_id) = self.selected_chapter_id {
            if let Some(chapter) = self.project.lock().unwrap().chapters.iter().find(|c| c.id == chapter_id) {
                ui.label(format!("Selected: {}", chapter.title));
                ui.separator();

                ui.label("Properties:");
                ui.label(format!("Position: ({:.0}, {:.0})", chapter.position.x, chapter.position.y));
                ui.label(format!("Type: {:?}", chapter.node_type));
                ui.label(format!("Status: {:?}", chapter.status));
                ui.label(format!("Priority: {:?}", chapter.priority));
                ui.label(format!("Word Count: {}", chapter.word_count));
            }
        } else {
            ui.label("No item selected");
            ui.label("Select a chapter from the sidebar");
        }
    }

    fn show_writing_chapters_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Chapters");
        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("➕ New").clicked() {
                // Add new chapter
                let id = uuid::Uuid::new_v4();
                let chapter = Chapter {
                    id,
                    title: format!("Chapter {}", self.project.lock().unwrap().chapters.len() + 1),
                    content: String::new(),
                    position: egui::Vec2::new(100.0, 100.0),
                    node_type: NodeType::Chapter,
                    status: NodeStatus::Draft,
                    priority: NodePriority::Medium,
                    ..Default::default()
                };
                self.project.lock().unwrap().chapters.push(chapter);
                self.selected_chapter_id = Some(id);
            }
        });

        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            let chapters = self.project.lock().unwrap().chapters.clone();
            for chapter in chapters {
                let selected = self.selected_chapter_id == Some(chapter.id);
                let response = ui.selectable_label(selected, &chapter.title);

                if response.clicked() {
                    self.selected_chapter_id = Some(chapter.id);
                    self.editor_content = chapter.content.clone();
                }
            }
        });
    }

    fn show_writing_editor(&mut self, ui: &mut egui::Ui) {
        ui.heading("Writing Editor");
        ui.separator();

        if let Some(chapter_id) = self.selected_chapter_id {
            if let Some(chapter) = self.project.lock().unwrap().chapters.iter().find(|c| c.id == chapter_id) {
                ui.label(format!("Editing: {}", chapter.title));
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let response = ui.text_edit_multiline(&mut self.editor_content);
                    if response.changed() {
                        // Update chapter content
                        if let Some(ch) = self.project.lock().unwrap().chapters.iter_mut().find(|c| c.id == chapter_id) {
                            ch.content = self.editor_content.clone();
                        }
                    }
                });

                ui.separator();
                ui.label(format!("Word count: {}", self.editor_content.split_whitespace().count()));
            }
        } else {
            ui.label("No chapter selected");
            ui.label("Select a chapter from the left panel to start writing");
        }
    }

    fn show_writing_tools_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Writing Tools");
        ui.separator();

        ui.collapsing("📝 Formatting", |ui| {
            if ui.button("Bold").clicked() {
                // TODO: Implement formatting
            }
            if ui.button("Italic").clicked() {
                // TODO: Implement formatting
            }
            if ui.button("Underline").clicked() {
                // TODO: Implement formatting
            }
        });

        ui.collapsing("📊 Statistics", |ui| {
            ui.label(format!("Words: {}", self.editor_content.split_whitespace().count()));
            ui.label(format!("Characters: {}", self.editor_content.chars().count()));
            ui.label("Reading time: ~5 min");
        });

        ui.collapsing("🎯 Goals", |ui| {
            ui.label("Daily goal: 1000 words");
            ui.label("Progress: 0%");
            ui.add(egui::ProgressBar::new(0.0));
        });
    }

    fn show_research_categories_panel(&mut self, ui: &mut egui::Ui) {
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
    }

    fn show_research_content(&mut self, ui: &mut egui::Ui) {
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

    fn show_research_tools_panel(&mut self, ui: &mut egui::Ui) {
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

    fn show_settings_content(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("🎨 Appearance", |ui| {
            ui.checkbox(&mut self.dark_mode, "Dark Mode");
            ui.label("Theme will be applied automatically");
        });

        ui.collapsing("💾 Autosave", |ui| {
            ui.label("Autosave: Enabled");
            ui.label("Autosave interval: 5 minutes");
        });

        ui.collapsing("✏️ Writing", |ui| {
            ui.label("Autosave interval: 5 minutes");
            ui.label("Spell check: Enabled");
        });

        ui.collapsing("📊 Statistics", |ui| {
            ui.label("Total chapters: 0");
            ui.label("Total words: 0");
            ui.label("Total size: 0 MB");
        });

        ui.collapsing("ℹ️ About", |ui| {
            ui.label(format!("{} v{}", APP_NAME, APP_VERSION));
            ui.label("A visual story planning and writing tool");
            ui.label("Built with Rust and egui");
        });
    }

    fn handle_interaction_actions(&mut self, actions: Vec<interaction::InteractionAction>, chapters: &[Chapter]) {
        for action in actions {
            match action {
                interaction::InteractionAction::SelectNode(node_id) => {
                    self.selected_chapter_id = Some(node_id);
                    // Update chapter selection state
                    let mut project = self.project.lock().unwrap();
                    for chapter in &mut project.chapters {
                        chapter.selected = chapter.id == node_id;
                    }
                }
                interaction::InteractionAction::DeselectAll => {
                    self.selected_chapter_id = None;
                    let mut project = self.project.lock().unwrap();
                    for chapter in &mut project.chapters {
                        chapter.selected = false;
                    }
                }
                interaction::InteractionAction::StartDrag(node_id, _pos) => {
                    self.interaction_handler.dragged_node = Some(node_id);
                }
                interaction::InteractionAction::UpdateDrag(node_id, pos) => {
                    // Update node position during drag
                    let mut project = self.project.lock().unwrap();
                    if let Some(chapter) = project.chapters.iter_mut().find(|c| c.id == node_id) {
                        chapter.position = pos.to_vec2();
                    }
                }
                interaction::InteractionAction::EndDrag(node_id, pos) => {
                    // Finalize drag position
                    let mut project = self.project.lock().unwrap();
                    if let Some(chapter) = project.chapters.iter_mut().find(|c| c.id == node_id) {
                        chapter.position = pos.to_vec2();
                    }
                    self.interaction_handler.dragged_node = None;
                }
                interaction::InteractionAction::DeleteNode(node_id) => {
                    let mut project = self.project.lock().unwrap();
                    project.chapters.retain(|c| c.id != node_id);
                    if self.selected_chapter_id == Some(node_id) {
                        self.selected_chapter_id = None;
                    }
                }
                interaction::InteractionAction::PanCanvas(_offset) => {
                    // Handle canvas panning
                    // TODO: Implement pan offset in rendering
                }
                interaction::InteractionAction::ZoomCanvas(level, _center) => {
                    self.interaction_handler.zoom_level = level;
                    // TODO: Apply zoom to rendering
                }
                interaction::InteractionAction::CreateNode(pos) => {
                    // Create a new chapter node at the specified position
                    let mut project = self.project.lock().unwrap();
                    let new_chapter = Chapter {
                        id: uuid::Uuid::new_v4(),
                        title: "New Chapter".to_string(),
                        content: String::new(),
                        node_type: NodeType::Chapter,
                        status: NodeStatus::Draft,
                        priority: NodePriority::Medium,
                        progress: 0,
                        position: pos.to_vec2(),
                        size: egui::Vec2::new(200.0, 100.0),
                        parent_id: None,
                        children_ids: Vec::new(),
                        collapsed: false,
                        research_links: Vec::new(),
                        created: chrono::Utc::now(),
                        modified: chrono::Utc::now(),
                        word_count: 0,
                        selected: false,
                        hover: false,
                        connections: Vec::new(),
                    };
                    project.chapters.push(new_chapter);
                }
                interaction::InteractionAction::OpenNodeDetail(node_id) => {
                    // Switch to writing view and select the node
                    self.current_view = ViewState::Writing;
                    self.selected_chapter_id = Some(node_id);
                }
                interaction::InteractionAction::ShowContextMenu(pos, menu_type) => {
                    // Show context menu at position
                    self.context_menu = Some(ContextMenuState {
                        position: pos,
                        menu_type,
                    });
                }
                interaction::InteractionAction::StartMultiSelect(_pos) => {
                    // Multi-select is handled by the interaction handler
                }
                interaction::InteractionAction::UpdateMultiSelect(_pos) => {
                    // Multi-select updates are handled by the interaction handler
                }
                interaction::InteractionAction::EndMultiSelect => {
                    // Multi-select ended, could implement selection logic here
                }
                interaction::InteractionAction::SelectNodes(_) => {
                    // Multi-node selection is handled by the interaction handler
                }
                interaction::InteractionAction::CreateConnection(_, _) => {
                    // Connection creation is handled by the interaction handler
                }
            }
        }
    }

    fn matches_advanced_search(&self, chapter: &Chapter) -> bool {
        // If no search query, show all chapters (but apply filters)
        if self.advanced_search.query.is_empty() && self.search_query.is_empty() {
            return self.matches_filters(chapter);
        }

        let query = if !self.advanced_search.query.is_empty() {
            &self.advanced_search.query
        } else {
            &self.search_query
        };

        // Check if query matches any of the selected search fields
        let mut matches_query = false;

        if self.advanced_search.search_titles {
            let title_text = if self.advanced_search.case_sensitive {
                chapter.title.clone()
            } else {
                chapter.title.to_lowercase()
            };

            let search_text = if self.advanced_search.case_sensitive {
                query.clone()
            } else {
                query.to_lowercase()
            };

            if self.advanced_search.use_regex {
                if let Ok(regex) = regex::Regex::new(&search_text) {
                    matches_query |= regex.is_match(&title_text);
                }
            } else {
                matches_query |= title_text.contains(&search_text);
            }
        }

        if self.advanced_search.search_content {
            let content_text = if self.advanced_search.case_sensitive {
                chapter.content.clone()
            } else {
                chapter.content.to_lowercase()
            };

            let search_text = if self.advanced_search.case_sensitive {
                query.clone()
            } else {
                query.to_lowercase()
            };

            if self.advanced_search.use_regex {
                if let Ok(regex) = regex::Regex::new(&search_text) {
                    matches_query |= regex.is_match(&content_text);
                }
            } else {
                matches_query |= content_text.contains(&search_text);
            }
        }

        // For now, skip tags search as we don't have tags implemented yet

        // If query is not empty but doesn't match any fields, return false
        if !query.is_empty() && !matches_query {
            return false;
        }

        // Apply filters
        self.matches_filters(chapter)
    }

    fn matches_filters(&self, chapter: &Chapter) -> bool {
        // Status filter
        if let Some(required_status) = &self.advanced_search.filter_status {
            if chapter.status != *required_status {
                return false;
            }
        }

        // Priority filter
        if let Some(required_priority) = &self.advanced_search.filter_priority {
            if chapter.priority != *required_priority {
                return false;
            }
        }

        // Type filter
        if let Some(required_type) = self.advanced_search.filter_type {
            if chapter.node_type != required_type {
                return false;
            }
        }

        // Word count filters
        if let Some(min_words) = self.advanced_search.min_word_count {
            if chapter.word_count < min_words {
                return false;
            }
        }

        if let Some(max_words) = self.advanced_search.max_word_count {
            if chapter.word_count > max_words {
                return false;
            }
        }

        // Date filters
        if let Some(date_from) = self.advanced_search.date_from {
            if chapter.created < date_from {
                return false;
            }
        }

        if let Some(date_to) = self.advanced_search.date_to {
            if chapter.created > date_to {
                return false;
            }
        }

        true
    }

    fn perform_advanced_search(&mut self) {
        // This method is called when advanced search is triggered
        // The actual filtering happens in matches_advanced_search
        // We could add search history or other logic here if needed
    }
}

fn main() -> eframe::Result<()> {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();

    // Always run headless tests for now
    println!("Running headless interaction tests...");
    run_headless_tests();
    return Ok(());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Box::new(StoryForgeApp::default())),
    )
}

fn run_headless_tests() {
    println!("🧪 Running StoryForge Headless Tests");
    println!("====================================");

    // Test 1: Basic interaction handler creation
    println!("✅ Test 1: Interaction handler creation");
    let mut handler = interaction::InteractionHandler::new();
    assert!(handler.selection.selected_nodes.is_empty());
    assert!(handler.dragged_node.is_none());

    // Test 2: Node selection
    println!("✅ Test 2: Node selection");
    let test_chapters = vec![
        Chapter {
            id: uuid::Uuid::new_v4(),
            title: "Test Chapter".to_string(),
            content: String::new(),
            node_type: NodeType::Chapter,
            status: NodeStatus::Draft,
            priority: NodePriority::Medium,
            progress: 0,
            position: egui::Vec2::new(100.0, 100.0),
            size: egui::Vec2::new(200.0, 100.0),
            parent_id: None,
            children_ids: Vec::new(),
            collapsed: false,
            research_links: Vec::new(),
            created: chrono::Utc::now(),
            modified: chrono::Utc::now(),
            word_count: 0,
            selected: false,
            hover: false,
            connections: Vec::new(),
        }
    ];

    let node_id = test_chapters[0].id;
    let actions = handler.handle_input_with_mouse(&egui::Context::default(), &test_chapters, Some(egui::Pos2::new(150.0, 125.0)));
    assert!(actions.iter().any(|a| matches!(a, interaction::InteractionAction::SelectNode(id) if *id == node_id)));

    // Test 3: Double-click detection
    println!("✅ Test 3: Double-click detection");
    let mut handler2 = interaction::InteractionHandler::new();
    let pos = egui::Pos2::new(150.0, 125.0);
    let now = std::time::Instant::now();

    // First click
    let actions1 = handler2.handle_input_with_mouse(&egui::Context::default(), &test_chapters, Some(pos));
    assert!(actions1.iter().any(|a| matches!(a, interaction::InteractionAction::SelectNode(_))));

    // Second click (double-click)
    std::thread::sleep(std::time::Duration::from_millis(50)); // Wait less than double-click time
    let actions2 = handler2.handle_input_with_mouse(&egui::Context::default(), &test_chapters, Some(pos));
    assert!(actions2.iter().any(|a| matches!(a, interaction::InteractionAction::OpenNodeDetail(id) if *id == node_id)));

    // Test 4: Canvas double-click for node creation
    println!("✅ Test 4: Canvas double-click node creation");
    let mut handler3 = interaction::InteractionHandler::new();
    let canvas_pos = egui::Pos2::new(400.0, 300.0);

    // First click
    let _actions3 = handler3.handle_input_with_mouse(&egui::Context::default(), &[], Some(canvas_pos));

    // Second click (double-click)
    std::thread::sleep(std::time::Duration::from_millis(50));
    let actions4 = handler3.handle_input_with_mouse(&egui::Context::default(), &[], Some(canvas_pos));
    assert!(actions4.iter().any(|a| matches!(a, interaction::InteractionAction::CreateNode(pos) if (pos.to_vec2() - canvas_pos.to_vec2()).length() < 1.0)));

    // Test 5: Right-click context menu
    println!("✅ Test 5: Right-click context menu");
    let mut handler4 = interaction::InteractionHandler::new();
    let right_click_pos = egui::Pos2::new(150.0, 125.0);

    // Create a mock pointer state for right-click
    let mut ctx = egui::Context::default();
    ctx.input_mut(|i| {
        i.events.push(egui::Event::PointerButton {
            pos: right_click_pos,
            button: egui::PointerButton::Secondary,
            pressed: true,
            modifiers: egui::Modifiers::default(),
        });
    });

    let actions5 = handler4.handle_input_with_mouse(&ctx, &test_chapters, Some(right_click_pos));
    assert!(actions5.iter().any(|a| matches!(a, interaction::InteractionAction::ShowContextMenu(pos, interaction::ContextMenuType::Node(_)) if (pos.to_vec2() - right_click_pos.to_vec2()).length() < 1.0)));

    println!("🎉 All headless tests passed!");
    println!("===============================");
    println!("Interaction system is working correctly:");
    println!("- ✅ Node selection works");
    println!("- ✅ Double-click detection works");
    println!("- ✅ Canvas node creation works");
    println!("- ✅ Right-click context menus work");
}
