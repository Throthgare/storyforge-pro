use crate::project::Project;
use crate::writing_modes::WritingModeManager;
use crate::ViewState;
use eframe::egui;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Toolbar {
    // Actions state
    pub can_undo: bool,
    pub can_redo: bool,
    pub can_save: bool,
    pub can_export: bool,

    // Quick actions
    pub quick_new: bool,
    pub quick_save: bool,
    pub quick_export: bool,

    // Tool buttons state
    pub show_templates: bool,
    pub show_find_replace: bool,
    pub show_spellcheck: bool,

    // Writing mode quick access
    pub writing_mode: WritingModeManager,
}

impl Default for Toolbar {
    fn default() -> Self {
        Self {
            can_undo: false,
            can_redo: false,
            can_save: true,
            can_export: true,
            quick_new: false,
            quick_save: false,
            quick_export: false,
            show_templates: false,
            show_find_replace: false,
            show_spellcheck: false,
            writing_mode: WritingModeManager::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ToolbarAction {
    NewProject,
    OpenProject,
    SaveProject,
    ExportProject,
    Undo,
    Redo,
    FindReplace,
    SpellCheck,
    Templates,
    Settings,
    About,
    ToggleView(ViewState),
    WritingMode(String),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    FullScreen,
}

impl Toolbar {
    pub fn new() -> Self {
        Self::default()
    }

    /// Show view-specific toolbar for the sidebar
    pub fn show_view_toolbar(&mut self, ui: &mut egui::Ui, view_state: ViewState) {
        ui.horizontal(|ui| {
            ui.heading(match view_state {
                ViewState::Plot => "📝 Plot",
                ViewState::Writing => "✏️ Writing",
                ViewState::Timeline => "⏰ Timeline",
                ViewState::Research => "📚 Research",
                ViewState::Settings => "⚙️ Settings",
                ViewState::Statistics => "📊 Statistics",
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("+").small()).clicked() {
                    // Add new item based on view
                }
            });
        });
    }

    /// Show main toolbar for the central panel
    pub fn show_main_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // View toggles
            if ui.selectable_label(false, "📝 Plot").clicked() {}
            if ui.selectable_label(false, "✏️ Write").clicked() {}
            if ui.selectable_label(false, "📚 Research").clicked() {}
            if ui.selectable_label(false, "⚙️ Settings").clicked() {}

            ui.separator();

            // Quick actions
            if ui.add(egui::Button::new("🔄 Layout").small()).clicked() {}

            ui.separator();

            // Zoom indicator
            ui.label("Zoom: 100%");
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) -> Vec<ToolbarAction> {
        let mut actions = Vec::new();

        ui.horizontal(|ui| {
            // File operations group
            ui.separator();
            if ui.add(egui::Button::new("📄 New").small()).clicked() {
                actions.push(ToolbarAction::NewProject);
            }

            if ui.add(egui::Button::new("📁 Open").small()).clicked() {
                actions.push(ToolbarAction::OpenProject);
            }

            let save_button = egui::Button::new("💾 Save").small();
            if ui.add_enabled(self.can_save, save_button).clicked() {
                actions.push(ToolbarAction::SaveProject);
            }

            ui.separator();

            // Edit operations group
            let undo_button = egui::Button::new("↶ Undo").small();
            if ui.add_enabled(self.can_undo, undo_button).clicked() {
                actions.push(ToolbarAction::Undo);
            }

            let redo_button = egui::Button::new("↷ Redo").small();
            if ui.add_enabled(self.can_redo, redo_button).clicked() {
                actions.push(ToolbarAction::Redo);
            }

            if ui.add(egui::Button::new("🔍 Find").small()).clicked() {
                actions.push(ToolbarAction::FindReplace);
            }

            ui.separator();

            // View operations group
            if ui.add(egui::Button::new("🎨 Templates").small()).clicked() {
                actions.push(ToolbarAction::Templates);
            }

            if ui.add(egui::Button::new("✓ Spell").small()).clicked() {
                actions.push(ToolbarAction::SpellCheck);
            }

            if ui.add(egui::Button::new("⚙️ Settings").small()).clicked() {
                actions.push(ToolbarAction::Settings);
            }

            ui.separator();

            // Export operations group
            let export_button = egui::Button::new("📤 Export").small();
            if ui.add_enabled(self.can_export, export_button).clicked() {
                actions.push(ToolbarAction::ExportProject);
            }

            ui.separator();

            // Writing mode quick access
            ui.label("Mode:");
            let current_mode = self.writing_mode.get_current_mode();
            let mode_text = match current_mode {
                "normal" => "Normal",
                "typewriter" => "Typewriter",
                "distraction_free" => "Focus",
                "hemingway" => "Hemingway",
                _ => "Normal",
            };

            egui::ComboBox::from_id_source("toolbar_writing_mode")
                .selected_text(mode_text)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(current_mode == "normal", "Normal")
                        .clicked()
                    {
                        actions.push(ToolbarAction::WritingMode("normal".to_string()));
                    }
                    if ui
                        .selectable_label(current_mode == "typewriter", "Typewriter")
                        .clicked()
                    {
                        actions.push(ToolbarAction::WritingMode("typewriter".to_string()));
                    }
                    if ui
                        .selectable_label(current_mode == "distraction_free", "Focus")
                        .clicked()
                    {
                        actions.push(ToolbarAction::WritingMode("distraction_free".to_string()));
                    }
                    if ui
                        .selectable_label(current_mode == "hemingway", "Hemingway")
                        .clicked()
                    {
                        actions.push(ToolbarAction::WritingMode("hemingway".to_string()));
                    }
                });

            ui.separator();

            // Zoom controls
            if ui.add(egui::Button::new("🔍+").small()).clicked() {
                actions.push(ToolbarAction::ZoomIn);
            }

            if ui.add(egui::Button::new("🔍-").small()).clicked() {
                actions.push(ToolbarAction::ZoomOut);
            }

            if ui.add(egui::Button::new("🔍100%").small()).clicked() {
                actions.push(ToolbarAction::ZoomReset);
            }

            ui.separator();

            // Quick stats
            let project_guard = project.lock().unwrap();
            let word_count: usize = project_guard
                .chapters
                .iter()
                .map(|c| c.content.split_whitespace().count())
                .sum();

            ui.label(format!(
                "📊 {} words, {} chapters",
                word_count,
                project_guard.chapters.len()
            ));

            // Full screen toggle
            if ui.add(egui::Button::new("⛶").small()).clicked() {
                actions.push(ToolbarAction::FullScreen);
            }
        });

        actions
    }

    pub fn update_state(
        &mut self,
        can_undo: bool,
        can_redo: bool,
        can_save: bool,
        can_export: bool,
    ) {
        self.can_undo = can_undo;
        self.can_redo = can_redo;
        self.can_save = can_save;
        self.can_export = can_export;
    }

    pub fn show_context_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        context: ToolbarContext,
    ) -> Vec<ToolbarAction> {
        let mut actions = Vec::new();

        match context {
            ToolbarContext::PlotView => {
                ui.horizontal(|ui| {
                    ui.separator();

                    if ui.add(egui::Button::new("➕ Add Node").small()).clicked() {
                        // Action to add new node
                    }

                    if ui.add(egui::Button::new("🔗 Connect").small()).clicked() {
                        // Action to connect nodes
                    }

                    if ui.add(egui::Button::new("📐 Layout").small()).clicked() {
                        // Action to open layout options
                    }

                    ui.separator();

                    // Node type selection
                    egui::ComboBox::from_id_source("node_type")
                        .selected_text("Node Type")
                        .show_ui(ui, |ui| {
                            ui.selectable_label(false, "Plot Point");
                            ui.selectable_label(false, "Character");
                            ui.selectable_label(false, "Location");
                            ui.selectable_label(false, "Theme");
                            ui.selectable_label(false, "Conflict");
                            ui.selectable_label(false, "Resolution");
                        });
                });
            }

            ToolbarContext::WritingView => {
                ui.horizontal(|ui| {
                    ui.separator();

                    if ui
                        .add(egui::Button::new("📝 New Chapter").small())
                        .clicked()
                    {
                        // Action to add new chapter
                    }

                    if ui
                        .add(egui::Button::new("📋 Chapter List").small())
                        .clicked()
                    {
                        // Action to show chapter list
                    }

                    ui.separator();

                    // Text formatting
                    if ui.add(egui::Button::new("**B**").small()).clicked() {
                        // Action to bold text
                    }

                    if ui.add(egui::Button::new("*I*").small()).clicked() {
                        // Action to italicize text
                    }

                    if ui.add(egui::Button::new("_U_").small()).clicked() {
                        // Action to underline text
                    }
                });
            }

            ToolbarContext::ResearchView => {
                ui.horizontal(|ui| {
                    ui.separator();

                    if ui
                        .add(egui::Button::new("👤 Add Character").small())
                        .clicked()
                    {
                        // Action to add character
                    }

                    if ui
                        .add(egui::Button::new("📍 Add Location").small())
                        .clicked()
                    {
                        // Action to add location
                    }

                    if ui.add(egui::Button::new("📝 Add Note").small()).clicked() {
                        // Action to add note
                    }

                    ui.separator();

                    if ui.add(egui::Button::new("🔗 Link Items").small()).clicked() {
                        // Action to link research items
                    }
                });
            }
        }

        actions
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ToolbarContext {
    PlotView,
    WritingView,
    ResearchView,
}

pub struct QuickAccessToolbar {
    pub visible: bool,
    pub position: egui::Pos2,
    pub pinned: bool,
}

impl Default for QuickAccessToolbar {
    fn default() -> Self {
        Self {
            visible: true,
            position: egui::Pos2::new(100.0, 100.0),
            pinned: false,
        }
    }
}

impl QuickAccessToolbar {
    pub fn show(&mut self, ctx: &egui::Context) -> Vec<ToolbarAction> {
        let mut actions = Vec::new();

        if !self.visible {
            return actions;
        }

        egui::Window::new("Quick Access")
            .open(&mut self.visible)
            .collapsible(false)
            .resizable(false)
            .default_pos(self.position)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    if ui
                        .add(egui::Button::new("📄 New Project").small())
                        .clicked()
                    {
                        actions.push(ToolbarAction::NewProject);
                    }

                    if ui.add(egui::Button::new("💾 Save").small()).clicked() {
                        actions.push(ToolbarAction::SaveProject);
                    }

                    ui.separator();

                    if ui.add(egui::Button::new("📝 Writing").small()).clicked() {
                        actions.push(ToolbarAction::ToggleView(ViewState::Writing));
                    }

                    if ui.add(egui::Button::new("🎨 Plot").small()).clicked() {
                        actions.push(ToolbarAction::ToggleView(ViewState::Plot));
                    }

                    if ui.add(egui::Button::new("📚 Research").small()).clicked() {
                        actions.push(ToolbarAction::ToggleView(ViewState::Research));
                    }

                    ui.separator();

                    if ui.add(egui::Button::new("🔍 Find").small()).clicked() {
                        actions.push(ToolbarAction::FindReplace);
                    }

                    if ui.add(egui::Button::new("✓ Spell").small()).clicked() {
                        actions.push(ToolbarAction::SpellCheck);
                    }
                });

                if ui.add(egui::Button::new("📌 Pin").small()).clicked() {
                    self.pinned = !self.pinned;
                }
            });

        actions
    }
}
