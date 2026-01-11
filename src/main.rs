mod chapter;
mod project;
mod rich_text;
mod spellcheck;
mod daily_stats;
mod snapshot;
mod presentation;
mod research;
mod undo_redo;
mod templates;
mod layouts;
mod connections;
mod comments;
mod writing_modes;
mod find_replace;
mod autosave;
mod toolbar;
mod sidebar;
mod settings;
mod keyboard_shortcuts;
mod touch_optimizations;
mod theme;
mod status_bar;
mod main_menu;
mod about_dialog;

#[cfg(test)]
mod tests;

use eframe::egui;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

// Re-export key types
pub use chapter::{Chapter, NodeType, NodeStatus, NodePriority, Connection};
pub use project::{Project, ProjectSettings, ProjectMetadata};
pub use rich_text::{RichTextDocument, TextFormat, TextStyle, TextStatistics};
pub use spellcheck::{SpellChecker, SpellingError};
pub use daily_stats::{DailyStats, DailyStats as Stats, DayRecord};
pub use snapshot::{SnapshotManager, Snapshot};
pub use presentation::{PresentationMode, PresentationSettings};
pub use research::{ResearchDatabase, Character, Location, Note};
pub use undo_redo::{UndoRedoManager, ProjectCommandExecutor, Command};
pub use templates::{TemplateManager, StoryTemplate};
pub use layouts::{LayoutManager, LayoutAlgorithm};
pub use connections::{ConnectionManager, ConnectionStyle};
pub use comments::{CommentManager, Comment, CommentBox};
pub use writing_modes::{WritingModeManager, WritingMode};
pub use find_replace::{FindReplaceManager, SearchResult};
pub use autosave::{AutosaveManager};

const APP_NAME: &str = "StoryForge Pro";
const APP_VERSION: &str = "3.0.0";

#[derive(Clone)]
struct StoryForgeApp {
    // Core project data
    project: Arc<Mutex<Project>>,
    
    // View state
    current_view: ViewState,
    
    // Managers
    template_manager: TemplateManager,
    layout_manager: LayoutManager,
    connection_manager: ConnectionManager,
    spell_checker: SpellChecker,
    comment_manager: CommentManager,
    writing_mode_manager: WritingModeManager,
    find_replace_manager: FindReplaceManager,
    undo_redo_manager: UndoRedoManager,
    
    // Autosave
    autosave_manager: Option<AutosaveManager>,
    
    // UI State
    selected_chapter_id: Option<u32>,
    show_settings: bool,
    show_about: bool,
    show_templates: bool,
    show_export_dialog: bool,
    
    // Editor state
    editor_content: String,
    editor_word_count: usize,
    
    // Theme
    theme: Theme,
    dark_mode: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewState {
    Plot,
    Writing,
    Research,
    Settings,
}

#[derive(Clone)]
struct Theme {
    // Light theme colors
    light_background: egui::Color32,
    light_foreground: egui::Color32,
    light_accent: egui::Color32,
    
    // Dark theme colors
    dark_background: egui::Color32,
    dark_foreground: egui::Color32,
    dark_accent: egui::Color32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            light_background: egui::Color32::WHITE,
            light_foreground: egui::Color32::BLACK,
            light_accent: egui::Color32::from_rgb(74, 144, 226),
            
            dark_background: egui::Color32::from_rgb(43, 43, 43),
            dark_foreground: egui::Color32::from_rgb(224, 224, 224),
            dark_accent: egui::Color32::from_rgb(74, 144, 226),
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
            template_manager: TemplateManager::new(),
            layout_manager: LayoutManager::new(),
            connection_manager: ConnectionManager::new(),
            spell_checker,
            comment_manager: CommentManager::new(),
            writing_mode_manager: WritingModeManager::new(),
            find_replace_manager: FindReplaceManager::new(),
            undo_redo_manager: UndoRedoManager::new(),
            autosave_manager: None,
            selected_chapter_id: None,
            show_settings: false,
            show_about: false,
            show_templates: false,
            show_export_dialog: false,
            editor_content: String::new(),
            editor_word_count: 0,
            theme: Theme::default(),
            dark_mode: true,
        }
    }
}

impl eframe::App for StoryForgeApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Update theme
        self.update_theme(ctx);
        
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
                        frame.close();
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
                    if ui.button("Writing View").clicked() {
                        self.current_view = ViewState::Writing;
                        ui.close_menu();
                    }
                    if ui.button("Research View").clicked() {
                        self.current_view = ViewState::Research;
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
            ViewState::Research => self.show_research_view(ctx),
            ViewState::Settings => self.show_settings_view(ctx),
        }
        
        // Dialog windows
        if self.show_settings {
            self.show_settings_dialog(ctx);
        }
        
        if self.show_about {
            self.show_about_dialog(ctx);
        }
        
        if self.show_templates {
            self.show_templates_dialog(ctx);
        }
        
        // Status bar
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if let Some(ref mut autosave) = self.autosave_manager {
                    if let Some(last) = autosave.get_latest_autosave() {
                        ui.label(format!("Last autosave: {}", last.timestamp));
                    }
                }
            });
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("Chapters: {}", self.project.lock().unwrap().chapters.len()));
            });
        });
    }
}

impl StoryForgeApp {
    fn update_theme(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        
        if self.dark_mode {
            style.visuals.dark_mode = true;
            style.visuals.panel_fill = self.theme.dark_background;
            style.visuals.text_color = self.theme.dark_foreground;
            style.visuals.widgets.active.bg_fill = self.theme.dark_accent;
        } else {
            style.visuals.dark_mode = false;
            style.visuals.panel_fill = self.theme.light_background;
            style.visuals.text_color = self.theme.light_foreground;
            style.visuals.widgets.active.bg_fill = self.theme.light_accent;
        }
        
        ctx.set_style(style);
    }
    
    fn new_project(&mut self) {
        *self.project.lock().unwrap() = Project::new("Untitled Project".to_string());
        self.selected_chapter_id = None;
        self.editor_content.clear();
    }
    
    fn open_project(&mut self) {
        // TODO: Implement file dialog
        eprintln!("Open project functionality would be implemented here");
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
    
    fn show_plot_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Plot View");
            ui.label("Visual node-based planning interface");
            
            // TODO: Implement interactive canvas with nodes
            ui.separator();
            
            egui::ScrollArea::vertical().show(ui, |ui| {
                let project = self.project.lock().unwrap();
                
                for chapter in &project.chapters {
                    ui.group(|ui| {
                        ui.label(&chapter.title);
                        ui.label(format!("Type: {:?}", chapter.node_type));
                        ui.label(format!("Position: ({:.1}, {:.1})", chapter.x, chapter.y));
                    });
                }
            });
        });
    }
    
    fn show_writing_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Writing View");
            ui.label("Rich text editor with writing modes");
            
            ui.separator();
            
            // Writing mode buttons
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.writing_mode_manager, 
                    WritingModeManager::default(), 
                    "Normal");
                ui.selectable_value(&mut self.writing_mode_manager,
                    WritingModeManager::default(),
                    "Typewriter");
                ui.selectable_value(&mut self.writing_mode_manager,
                    WritingModeManager::default(),
                    "Distraction Free");
                ui.selectable_value(&mut self.writing_mode_manager,
                    WritingModeManager::default(),
                    "Hemingway");
            });
            
            ui.separator();
            
            // Text editor
            egui::ScrollArea::vertical().show(ui, |ui| {
                let response = egui::TextEdit::multiline(&mut self.editor_content)
                    .desired_width(f32::INFINITY)
                    .frame(true)
                    .show(ui);
                
                // Update word count
                if response.response.changed() {
                    self.editor_word_count = self.editor_content.split_whitespace().count();
                }
            });
            
            ui.label(format!("Word count: {}", self.editor_word_count));
        });
    }
    
    fn show_research_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Research View");
            ui.label("Character profiles, locations, and research notes");
            
            ui.separator();
            
            let project = self.project.lock().unwrap();
            let research = &project.research;
            
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.collapsing("Characters", |ui| {
                    for (id, character) in &research.characters {
                        ui.group(|ui| {
                            ui.label(&character.name);
                            ui.label(&character.description);
                        });
                    }
                });
                
                ui.collapsing("Locations", |ui| {
                    for (id, location) in &research.locations {
                        ui.group(|ui| {
                            ui.label(&location.name);
                            ui.label(&location.description);
                        });
                    }
                });
                
                ui.collapsing("Notes", |ui| {
                    for (id, note) in &research.notes {
                        ui.group(|ui| {
                            ui.label(&note.title);
                            ui.label(&note.content);
                        });
                    }
                });
            });
        });
    }
    
    fn show_settings_view(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Settings");
            ui.label("Application preferences and configuration");
            
            ui.separator();
            
            ui.checkbox(&mut self.dark_mode, "Dark Mode");
            ui.checkbox(&mut self.project.lock().unwrap().settings.autosave_enabled, "Enable Autosave");
            
            let interval = &mut self.project.lock().unwrap().settings.autosave_interval_minutes;
            ui.add(egui::Slider::new(interval, 1..=60).text("Autosave Interval (minutes)"));
            
            ui.separator();
            
            if ui.button("Back to Plot View").clicked() {
                self.current_view = ViewState::Plot;
            }
        });
    }
    
    fn show_settings_dialog(&mut self, ctx: &egui::Context) {
        egui::Window::new("Settings")
            .open(&mut self.show_settings)
            .show(ctx, |ui| {
                ui.heading("Application Settings");
                ui.separator();
                
                ui.checkbox(&mut self.dark_mode, "Dark Mode");
                ui.checkbox(&mut self.project.lock().unwrap().settings.spell_check_enabled, "Enable Spell Check");
                
                ui.separator();
                
                ui.label("Autosave Settings");
                ui.checkbox(&mut self.project.lock().unwrap().settings.autosave_enabled, "Enable Autosave");
                let interval = &mut self.project.lock().unwrap().settings.autosave_interval_minutes;
                ui.add(egui::Slider::new(interval, 1..=60).text("Interval (minutes)"));
                
                ui.separator();
                
                if ui.button("Close").clicked() {
                    self.show_settings = false;
                }
            });
    }
    
    fn show_about_dialog(&mut self, ctx: &egui::Context) {
        egui::Window::new("About StoryForge Pro")
            .open(&mut self.show_about)
            .show(ctx, |ui| {
                ui.heading(APP_NAME);
                ui.label(format!("Version {}", APP_VERSION));
                ui.separator();
                ui.label("A comprehensive story writing application with visual planning and powerful writing tools.");
                ui.separator();
                ui.label("© 2024 StoryForge Team");
                ui.separator();
                if ui.button("Close").clicked() {
                    self.show_about = false;
                }
            });
    }
    
    fn show_templates_dialog(&mut self, ctx: &egui::Context) {
        egui::Window::new("Story Templates")
            .open(&mut self.show_templates)
            .show(ctx, |ui| {
                ui.heading("Choose a Story Template");
                ui.separator();
                
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for template in self.template_manager.get_all_templates() {
                        ui.group(|ui| {
                            ui.heading(&template.name);
                            ui.label(&template.description);
                            ui.label(format!("Difficulty: {:?}", template.metadata.difficulty));
                            ui.label(format!("Estimated words: {}", template.metadata.estimated_words));
                            
                            if ui.button("Use Template").clicked() {
                                let _ = self.template_manager.apply_template(&template.id);
                                self.show_templates = false;
                            }
                        });
                    }
                });
                
                ui.separator();
                if ui.button("Close").clicked() {
                    self.show_templates = false;
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    env_logger::init();
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..])
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| {
            // Setup custom fonts
            let mut fonts = egui::FontDefinitions::default();
            
            // Add default fonts
            fonts.font_data.insert(
                "my_font".to_owned(),
                egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
            );
            
            fonts.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert("my_font".to_owned());
            
            cc.egui_ctx.set_fonts(fonts);
            
            Box::new(StoryForgeApp::default())
        }),
    )
}