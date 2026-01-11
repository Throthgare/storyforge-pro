use eframe::egui;
use std::sync::{Arc, Mutex};
use crate::project::Project;
use crate::ViewState;

#[derive(Clone, Debug)]
pub struct MenuAction {
    pub action_type: MenuActionType,
    pub data: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuActionType {
    // File menu
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    ExportMarkdown,
    ExportHTML,
    ExportPDF,
    ExportCSV,
    ExportDocx,
    ImportProject,
    CloseProject,
    Exit,
    
    // Edit menu
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    FindAndReplace,
    FindNext,
    FindPrevious,
    GoToLine,
    GoToChapter,
    
    // View menu
    PlotView,
    WritingView,
    ResearchView,
    SettingsView,
    ToggleSidebar,
    ToggleToolbar,
    ToggleStatusBar,
    ToggleFullscreen,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    FocusMode,
    
    // Insert menu
    NewChapter,
    NewSection,
    InsertBreak,
    InsertPageBreak,
    InsertImage,
    InsertLink,
    InsertTable,
    InsertFootnote,
    
    // Format menu
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Superscript,
    Subscript,
    TextColor,
    HighlightColor,
    AlignLeft,
    AlignCenter,
    AlignRight,
    AlignJustify,
    IncreaseIndent,
    DecreaseIndent,
    
    // Tools menu
    SpellCheck,
    WordCount,
    ReadabilityStats,
    Thesaurus,
    Dictionary,
    Templates,
    Snapshots,
    Autosave,
    Preferences,
    
    // Research menu
    AddCharacter,
    AddLocation,
    AddItem,
    AddConcept,
    AddNote,
    LinkItems,
    SearchResearch,
    
    // Window menu
    NewWindow,
    CloseWindow,
    Minimize,
    Maximize,
    BringAllToFront,
    
    // Help menu
    UserGuide,
    KeyboardShortcuts,
    ReleaseNotes,
    CheckForUpdates,
    ReportBug,
    RequestFeature,
    About,
    Welcome,
}

pub struct MainMenu {
    pub recent_projects: Vec<String>,
    pub show_shortcuts_dialog: bool,
    pub show_about_dialog: bool,
    pub show_user_guide: bool,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self {
            recent_projects: Vec::new(),
            show_shortcuts_dialog: false,
            show_about_dialog: false,
            show_user_guide: false,
        }
    }
}

impl MainMenu {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui, current_view: ViewState) -> Vec<MenuAction> {
        let mut actions = Vec::new();
        
        egui::menu::bar(ui, |ui| {
            // File menu
            ui.menu_button("File", |ui| {
                if ui.button("New Project").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::NewProject,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Open Project...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::OpenProject,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                // Recent projects
                if !self.recent_projects.is_empty() {
                    ui.menu_button("Open Recent", |ui| {
                        for project in &self.recent_projects {
                            if ui.button(project).clicked() {
                                actions.push(MenuAction {
                                    action_type: MenuActionType::OpenProject,
                                    data: Some(project.clone()),
                                });
                                ui.close_menu();
                            }
                        }
                        
                        if !self.recent_projects.is_empty() {
                            ui.separator();
                            if ui.button("Clear Recent").clicked() {
                                self.recent_projects.clear();
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                }
                
                if ui.button("Save Project").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::SaveProject,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Save Project As...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::SaveProjectAs,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                ui.menu_button("Export", |ui| {
                    if ui.button("Markdown (.md)").clicked() {
                        actions.push(MenuAction {
                            action_type: MenuActionType::ExportMarkdown,
                            data: None,
                        });
                        ui.close_menu();
                    }
                    
                    if ui.button("HTML (.html)").clicked() {
                        actions.push(MenuAction {
                            action_type: MenuActionType::ExportHTML,
                            data: None,
                        });
                        ui.close_menu();
                    }
                    
                    if ui.button("PDF (.pdf)").clicked() {
                        actions.push(MenuAction {
                            action_type: MenuActionType::ExportPDF,
                            data: None,
                        });
                        ui.close_menu();
                    }
                    
                    if ui.button("CSV (.csv)").clicked() {
                        actions.push(MenuAction {
                            action_type: MenuActionType::ExportCSV,
                            data: None,
                        });
                        ui.close_menu();
                    }
                    
                    if ui.button("Word Document (.docx)").clicked() {
                        actions.push(MenuAction {
                            action_type: MenuActionType::ExportDocx,
                            data: None,
                        });
                        ui.close_menu();
                    }
                });
                
                ui.separator();
                
                if ui.button("Import Project...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ImportProject,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Close Project").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::CloseProject,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.add(egui::Button::new("Exit")).clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Exit,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Edit menu
            ui.menu_button("Edit", |ui| {
                if ui.button("Undo").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Undo,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Redo").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Redo,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Cut").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Cut,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Copy").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Copy,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Paste").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Paste,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Select All").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::SelectAll,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Find...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Find,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Find and Replace...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::FindAndReplace,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Go to Line...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::GoToLine,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Go to Chapter...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::GoToChapter,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // View menu
            ui.menu_button("View", |ui| {
                let plot_selected = current_view == ViewState::Plot;
                let writing_selected = current_view == ViewState::Writing;
                let research_selected = current_view == ViewState::Research;
                
                if ui.selectable_label(plot_selected, "Plot View").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::PlotView,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.selectable_label(writing_selected, "Writing View").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::WritingView,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.selectable_label(research_selected, "Research View").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ResearchView,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Toggle Sidebar").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ToggleSidebar,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Toggle Toolbar").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ToggleToolbar,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Toggle Status Bar").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ToggleStatusBar,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Toggle Fullscreen").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ToggleFullscreen,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Focus Mode").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::FocusMode,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Zoom In").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ZoomIn,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Zoom Out").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ZoomOut,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Zoom Reset").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ZoomReset,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Insert menu
            ui.menu_button("Insert", |ui| {
                if ui.button("New Chapter").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::NewChapter,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("New Section").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::NewSection,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Image...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::InsertImage,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Link...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::InsertLink,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Table...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::InsertTable,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Footnote").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::InsertFootnote,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Format menu
            ui.menu_button("Format", |ui| {
                if ui.button("Bold").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Bold,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Italic").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Italic,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Underline").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Underline,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Strikethrough").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Strikethrough,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Align Left").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AlignLeft,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Align Center").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AlignCenter,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Align Right").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AlignRight,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Align Justify").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AlignJustify,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Tools menu
            ui.menu_button("Tools", |ui| {
                if ui.button("Spell Check...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::SpellCheck,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Word Count...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::WordCount,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Readability Statistics...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ReadabilityStats,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Templates...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Templates,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Snapshots...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Snapshots,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Preferences...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Preferences,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Research menu
            ui.menu_button("Research", |ui| {
                if ui.button("Add Character...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AddCharacter,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Add Location...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AddLocation,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Add Item...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AddItem,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Add Concept...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AddConcept,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Add Note...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::AddNote,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Link Items...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::LinkItems,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Search Research...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::SearchResearch,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Window menu
            ui.menu_button("Window", |ui| {
                if ui.button("New Window").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::NewWindow,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Minimize").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Minimize,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Maximize").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::Maximize,
                        data: None,
                    });
                    ui.close_menu();
                }
            });
            
            // Help menu
            ui.menu_button("Help", |ui| {
                if ui.button("User Guide").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::UserGuide,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Keyboard Shortcuts").clicked() {
                    self.show_shortcuts_dialog = true;
                    ui.close_menu();
                }
                
                if ui.button("Release Notes").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ReleaseNotes,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("Check for Updates...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::CheckForUpdates,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Report Bug...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::ReportBug,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                if ui.button("Request Feature...").clicked() {
                    actions.push(MenuAction {
                        action_type: MenuActionType::RequestFeature,
                        data: None,
                    });
                    ui.close_menu();
                }
                
                ui.separator();
                
                if ui.button("About StoryForge").clicked() {
                    self.show_about_dialog = true;
                    ui.close_menu();
                }
            });
        });
        
        actions
    }
    
    pub fn add_recent_project(&mut self, project_path: String) {
        // Remove if it already exists
        self.recent_projects.retain(|p| p != &project_path);
        
        // Add to front
        self.recent_projects.insert(0, project_path);
        
        // Keep only the most recent 10
        self.recent_projects.truncate(10);
    }
    
    pub fn clear_recent_projects(&mut self) {
        self.recent_projects.clear();
    }
    
    pub fn get_recent_projects(&self) -> &[String] {
        &self.recent_projects
    }
}

// Context menu for different areas
pub struct ContextMenu {
    pub visible: bool,
    pub position: egui::Pos2,
    pub menu_type: ContextMenuType,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuType {
    Editor,
    Chapter,
    Node,
    ResearchItem,
    Sidebar,
}

impl Default for ContextMenu {
    fn default() -> Self {
        Self {
            visible: false,
            position: egui::Pos2::new(0.0, 0.0),
            menu_type: ContextMenuType::Editor,
        }
    }
}

impl ContextMenu {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn show(&mut self, ctx: &egui::Context) -> Vec<MenuAction> {
        let mut actions = Vec::new();
        
        if !self.visible {
            return actions;
        }
        
        egui::Area::new(egui::Id::new("context_menu"))
            .fixed_pos(self.position)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(ui.visuals().window_fill())
                    .stroke(ui.visuals().window_stroke())
                    .show(ui, |ui| {
                        match self.menu_type {
                            ContextMenuType::Editor => self.show_editor_context_menu(ui, &mut actions),
                            ContextMenuType::Chapter => self.show_chapter_context_menu(ui, &mut actions),
                            ContextMenuType::Node => self.show_node_context_menu(ui, &mut actions),
                            ContextMenuType::ResearchItem => self.show_research_context_menu(ui, &mut actions),
                            ContextMenuType::Sidebar => self.show_sidebar_context_menu(ui, &mut actions),
                        }
                    });
            });
        
        // Close context menu when clicking outside
        if ui.input(|i| i.pointer.any_clicked()) {
            self.visible = false;
        }
        
        actions
    }
    
    fn show_editor_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
        if ui.button("Cut").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::Cut,
                data: None,
            });
        }
        
        if ui.button("Copy").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::Copy,
                data: None,
            });
        }
        
        if ui.button("Paste").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::Paste,
                data: None,
            });
        }
        
        ui.separator();
        
        if ui.button("Select All").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::SelectAll,
                data: None,
            });
        }
        
        ui.separator();
        
        if ui.button("Find...").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::Find,
                data: None,
            });
        }
        
        if ui.button("Spell Check").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::SpellCheck,
                data: None,
            });
        }
    }
    
    fn show_chapter_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
        if ui.button("Rename").clicked() {
            // Add rename action
        }
        
        if ui.button("Delete").clicked() {
            // Add delete action
        }
        
        ui.separator();
        
        if ui.button("Move Up").clicked() {
            // Add move up action
        }
        
        if ui.button("Move Down").clicked() {
            // Add move down action
        }
    }
    
    fn show_node_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
        if ui.button("Edit").clicked() {
            // Add edit action
        }
        
        if ui.button("Delete").clicked() {
            // Add delete action
        }
        
        ui.separator();
        
        if ui.button("Change Type").clicked() {
            // Add change type action
        }
        
        if ui.button("Connect To...").clicked() {
            // Add connect action
        }
    }
    
    fn show_research_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
        if ui.button("Edit").clicked() {
            // Add edit action
        }
        
        if ui.button("Delete").clicked() {
            // Add delete action
        }
        
        ui.separator();
        
        if ui.button("Link To...").clicked() {
            actions.push(MenuAction {
                action_type: MenuActionType::LinkItems,
                data: None,
            });
        }
    }
    
    fn show_sidebar_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
        if ui.button("Collapse All").clicked() {
            // Add collapse all action
        }
        
        if ui.button("Expand All").clicked() {
            // Add expand all action
        }
    }
    
    pub fn show_at(&mut self, position: egui::Pos2, menu_type: ContextMenuType) {
        self.position = position;
        self.menu_type = menu_type;
        self.visible = true;
    }
    
    pub fn hide(&mut self) {
        self.visible = false;
    }
}