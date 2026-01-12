use crate::project::Project;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApplicationSettings {
    // General settings
    pub auto_save: bool,
    pub auto_save_interval_minutes: u32,
    pub create_backups: bool,
    pub max_backups: usize,

    // Editor settings
    pub font_size: f32,
    pub font_family: String,
    pub line_spacing: f32,
    pub paragraph_spacing: f32,
    pub tab_size: u32,
    pub word_wrap: bool,
    pub show_line_numbers: bool,
    pub highlight_current_line: bool,

    // Writing modes
    pub enable_typewriter_scrolling: bool,
    pub typewriter_center_offset: f32,
    pub enable_distraction_free: bool,
    pub enable_hemingway_mode: bool,
    pub complex_sentence_threshold: usize,

    // Spell checking
    pub enable_spell_check: bool,
    pub spell_check_language: String,
    pub check_as_you_type: bool,
    pub underline_errors: bool,
    pub auto_correct: bool,

    // Appearance
    pub theme: ThemeType,
    pub custom_colors: CustomColors,
    ui_scale: f32,
    pub show_rulers: bool,
    pub show_status_bar: bool,
    pub show_toolbar: bool,
    pub show_sidebar: bool,

    // Export settings
    pub default_export_format: ExportFormat,
    pub include_toc_in_exports: bool,
    pub include_metadata_in_exports: bool,
    pub export_page_numbers: bool,
    pub pdf_margins: PdfMargins,

    // Research settings
    pub auto_link_characters: bool,
    pub auto_link_locations: bool,
    pub character_template: CharacterTemplate,
    pub location_template: LocationTemplate,

    // Performance
    pub max_chapters_loaded: usize,
    pub enable_lazy_loading: bool,
    pub cache_search_results: bool,
    pub animation_enabled: bool,

    // Privacy & Security
    pub crash_reports: bool,
    pub usage_analytics: bool,
    pub encrypt_local_data: bool,
    pub auto_save_cloud: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThemeType {
    Light,
    Dark,
    System,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomColors {
    pub background: egui::Color32,
    pub foreground: egui::Color32,
    pub accent: egui::Color32,
    pub secondary: egui::Color32,
    pub error: egui::Color32,
    pub warning: egui::Color32,
    pub success: egui::Color32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExportFormat {
    Markdown,
    HTML,
    PDF,
    Docx,
    Text,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PdfMargins {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterTemplate {
    pub include_basic_info: bool,
    pub include_background: bool,
    pub include_personality: bool,
    pub include_appearance: bool,
    pub include_relationships: bool,
    pub custom_fields: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationTemplate {
    pub include_basic_info: bool,
    pub include_geography: bool,
    pub include_history: bool,
    pub include_culture: bool,
    pub include_significance: bool,
    pub custom_fields: Vec<String>,
}

impl Default for ApplicationSettings {
    fn default() -> Self {
        Self {
            auto_save: true,
            auto_save_interval_minutes: 5,
            create_backups: true,
            max_backups: 10,

            font_size: 14.0,
            font_family: "Inter".to_string(),
            line_spacing: 1.5,
            paragraph_spacing: 0.0,
            tab_size: 4,
            word_wrap: true,
            show_line_numbers: false,
            highlight_current_line: true,

            enable_typewriter_scrolling: true,
            typewriter_center_offset: 0.3,
            enable_distraction_free: true,
            enable_hemingway_mode: true,
            complex_sentence_threshold: 25,

            enable_spell_check: true,
            spell_check_language: "en-US".to_string(),
            check_as_you_type: true,
            underline_errors: true,
            auto_correct: false,

            theme: ThemeType::Dark,
            custom_colors: CustomColors::default(),
            ui_scale: 1.0,
            show_rulers: false,
            show_status_bar: true,
            show_toolbar: true,
            show_sidebar: true,

            default_export_format: ExportFormat::Markdown,
            include_toc_in_exports: true,
            include_metadata_in_exports: true,
            export_page_numbers: true,
            pdf_margins: PdfMargins::default(),

            auto_link_characters: true,
            auto_link_locations: true,
            character_template: CharacterTemplate::default(),
            location_template: LocationTemplate::default(),

            max_chapters_loaded: 50,
            enable_lazy_loading: true,
            cache_search_results: true,
            animation_enabled: true,

            crash_reports: false,
            usage_analytics: false,
            encrypt_local_data: false,
            auto_save_cloud: false,
        }
    }
}

impl Default for CustomColors {
    fn default() -> Self {
        Self {
            background: egui::Color32::from_rgb(43, 43, 43),
            foreground: egui::Color32::from_rgb(224, 224, 224),
            accent: egui::Color32::from_rgb(74, 144, 226),
            secondary: egui::Color32::from_rgb(128, 128, 128),
            error: egui::Color32::from_rgb(244, 67, 54),
            warning: egui::Color32::from_rgb(255, 152, 0),
            success: egui::Color32::from_rgb(76, 175, 80),
        }
    }
}

impl Default for PdfMargins {
    fn default() -> Self {
        Self {
            top: 2.0,
            bottom: 2.0,
            left: 2.0,
            right: 2.0,
        }
    }
}

impl Default for CharacterTemplate {
    fn default() -> Self {
        Self {
            include_basic_info: true,
            include_background: true,
            include_personality: true,
            include_appearance: true,
            include_relationships: true,
            custom_fields: Vec::new(),
        }
    }
}

impl Default for LocationTemplate {
    fn default() -> Self {
        Self {
            include_basic_info: true,
            include_geography: true,
            include_history: true,
            include_culture: true,
            include_significance: true,
            custom_fields: Vec::new(),
        }
    }
}

pub struct SettingsDialog {
    pub visible: bool,
    pub settings: ApplicationSettings,
    pub current_tab: SettingsTab,
    pub temp_settings: ApplicationSettings,
    pub has_unsaved_changes: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Editor,
    Writing,
    SpellCheck,
    Appearance,
    Export,
    Research,
    Performance,
    Privacy,
}

impl Default for SettingsDialog {
    fn default() -> Self {
        Self {
            visible: false,
            settings: ApplicationSettings::default(),
            current_tab: SettingsTab::General,
            temp_settings: ApplicationSettings::default(),
            has_unsaved_changes: false,
        }
    }
}

impl SettingsDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ctx: &egui::Context, project: &Arc<Mutex<Project>>) -> bool {
        if !self.visible {
            return false;
        }

        let mut settings_changed = false;
        let mut open = true;

        egui::Window::new("Settings")
            .default_width(800.0)
            .default_height(600.0)
            .resizable(true)
            .show(ctx, |ui| {
                // Tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.current_tab, SettingsTab::General, "General");
                    ui.selectable_value(&mut self.current_tab, SettingsTab::Editor, "Editor");
                    ui.selectable_value(&mut self.current_tab, SettingsTab::Writing, "Writing");
                    ui.selectable_value(
                        &mut self.current_tab,
                        SettingsTab::SpellCheck,
                        "Spell Check",
                    );
                    ui.selectable_value(
                        &mut self.current_tab,
                        SettingsTab::Appearance,
                        "Appearance",
                    );
                    ui.selectable_value(&mut self.current_tab, SettingsTab::Export, "Export");
                    ui.selectable_value(&mut self.current_tab, SettingsTab::Research, "Research");
                    ui.selectable_value(
                        &mut self.current_tab,
                        SettingsTab::Performance,
                        "Performance",
                    );
                    ui.selectable_value(&mut self.current_tab, SettingsTab::Privacy, "Privacy");
                });

                ui.separator();

                // Content based on current tab
                egui::ScrollArea::vertical().show(ui, |ui| match self.current_tab {
                    SettingsTab::General => self.show_general_tab(ui),
                    SettingsTab::Editor => self.show_editor_tab(ui),
                    SettingsTab::Writing => self.show_writing_tab(ui),
                    SettingsTab::SpellCheck => self.show_spellcheck_tab(ui),
                    SettingsTab::Appearance => self.show_appearance_tab(ui),
                    SettingsTab::Export => self.show_export_tab(ui),
                    SettingsTab::Research => self.show_research_tab(ui),
                    SettingsTab::Performance => self.show_performance_tab(ui),
                    SettingsTab::Privacy => self.show_privacy_tab(ui),
                });

                ui.separator();

                // Buttons
                ui.horizontal(|ui| {
                    if self.has_unsaved_changes {
                        ui.label("⚠️ You have unsaved changes");
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cancel").clicked() {
                            self.temp_settings = self.settings.clone();
                            self.has_unsaved_changes = false;
                            open = false;
                        }

                        if ui.button("Apply").clicked() {
                            self.settings = self.temp_settings.clone();
                            self.has_unsaved_changes = false;
                            settings_changed = true;
                        }

                        if ui.add(egui::Button::new("OK")).clicked() {
                            self.settings = self.temp_settings.clone();
                            self.has_unsaved_changes = false;
                            settings_changed = true;
                            open = false;
                        }

                        if ui
                            .add_enabled(
                                self.temp_settings != self.settings,
                                egui::Button::new("Reset"),
                            )
                            .clicked()
                        {
                            self.temp_settings = self.settings.clone();
                            self.has_unsaved_changes = false;
                        }
                    });
                });
            });

        self.visible = open;
        settings_changed
    }

    fn show_general_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("General Settings");
        ui.separator();

        ui.checkbox(&mut self.temp_settings.auto_save, "Enable auto-save");

        ui.horizontal(|ui| {
            ui.label("Auto-save interval:");
            ui.add(
                egui::Slider::new(&mut self.temp_settings.auto_save_interval_minutes, 1..=60)
                    .text("minutes"),
            );
        });

        ui.checkbox(
            &mut self.temp_settings.create_backups,
            "Create backup files",
        );

        ui.horizontal(|ui| {
            ui.label("Maximum backups:");
            ui.add(egui::Slider::new(
                &mut self.temp_settings.max_backups,
                1..=50,
            ));
        });
    }

    fn show_editor_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Editor Settings");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Font size:");
            ui.add(
                egui::DragValue::new(&mut self.temp_settings.font_size)
                    .speed(0.1)
                    .clamp_range(8.0..=72.0),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Font family:");
            egui::ComboBox::from_id_source("font_family")
                .selected_text(&self.temp_settings.font_family)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.temp_settings.font_family,
                        "Inter".to_string(),
                        "Inter",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.font_family,
                        "Arial".to_string(),
                        "Arial",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.font_family,
                        "Times New Roman".to_string(),
                        "Times New Roman",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.font_family,
                        "Courier New".to_string(),
                        "Courier New",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Line spacing:");
            ui.add(
                egui::DragValue::new(&mut self.temp_settings.line_spacing)
                    .speed(0.1)
                    .clamp_range(1.0..=3.0),
            );
        });

        ui.checkbox(&mut self.temp_settings.word_wrap, "Word wrap");
        ui.checkbox(
            &mut self.temp_settings.show_line_numbers,
            "Show line numbers",
        );
        ui.checkbox(
            &mut self.temp_settings.highlight_current_line,
            "Highlight current line",
        );
    }

    fn show_writing_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Writing Modes");
        ui.separator();

        ui.checkbox(
            &mut self.temp_settings.enable_typewriter_scrolling,
            "Enable typewriter scrolling",
        );

        ui.horizontal(|ui| {
            ui.label("Typewriter center offset:");
            ui.add(
                egui::Slider::new(&mut self.temp_settings.typewriter_center_offset, 0.0..=0.8)
                    .text("screen height"),
            );
        });

        ui.checkbox(
            &mut self.temp_settings.enable_distraction_free,
            "Enable distraction-free mode",
        );
        ui.checkbox(
            &mut self.temp_settings.enable_hemingway_mode,
            "Enable Hemingway mode",
        );

        ui.horizontal(|ui| {
            ui.label("Complex sentence threshold:");
            ui.add(
                egui::Slider::new(&mut self.temp_settings.complex_sentence_threshold, 10..=50)
                    .text("words"),
            );
        });
    }

    fn show_spellcheck_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Spell Check");
        ui.separator();

        ui.checkbox(
            &mut self.temp_settings.enable_spell_check,
            "Enable spell checking",
        );
        ui.checkbox(
            &mut self.temp_settings.check_as_you_type,
            "Check as you type",
        );
        ui.checkbox(
            &mut self.temp_settings.underline_errors,
            "Underline spelling errors",
        );
        ui.checkbox(
            &mut self.temp_settings.auto_correct,
            "Auto-correct common errors",
        );

        ui.horizontal(|ui| {
            ui.label("Dictionary language:");
            egui::ComboBox::from_id_source("spell_check_language")
                .selected_text(&self.temp_settings.spell_check_language)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.temp_settings.spell_check_language,
                        "en-US".to_string(),
                        "English (US)",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.spell_check_language,
                        "en-GB".to_string(),
                        "English (UK)",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.spell_check_language,
                        "es-ES".to_string(),
                        "Spanish",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.spell_check_language,
                        "fr-FR".to_string(),
                        "French",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.spell_check_language,
                        "de-DE".to_string(),
                        "German",
                    );
                });
        });
    }

    fn show_appearance_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Appearance");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Theme:");
            ui.radio_value(&mut self.temp_settings.theme, ThemeType::Light, "Light");
            ui.radio_value(&mut self.temp_settings.theme, ThemeType::Dark, "Dark");
            ui.radio_value(&mut self.temp_settings.theme, ThemeType::System, "System");
            ui.radio_value(&mut self.temp_settings.theme, ThemeType::Custom, "Custom");
        });

        if self.temp_settings.theme == ThemeType::Custom {
            ui.separator();
            ui.label("Custom Colors:");

            ui.horizontal(|ui| {
                ui.label("Background:");
                ui.color_edit_button_srgba(&mut self.temp_settings.custom_colors.background);
            });

            ui.horizontal(|ui| {
                ui.label("Foreground:");
                ui.color_edit_button_srgba(&mut self.temp_settings.custom_colors.foreground);
            });

            ui.horizontal(|ui| {
                ui.label("Accent:");
                ui.color_edit_button_srgba(&mut self.temp_settings.custom_colors.accent);
            });
        }

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("UI Scale:");
            ui.add(egui::Slider::new(&mut self.temp_settings.ui_scale, 0.5..=2.0).text("scale"));
        });

        ui.checkbox(&mut self.temp_settings.show_rulers, "Show rulers");
        ui.checkbox(&mut self.temp_settings.show_status_bar, "Show status bar");
        ui.checkbox(&mut self.temp_settings.show_toolbar, "Show toolbar");
        ui.checkbox(&mut self.temp_settings.show_sidebar, "Show sidebar");
    }

    fn show_export_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Export Settings");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Default export format:");
            egui::ComboBox::from_id_source("default_export_format")
                .selected_text(format!("{:?}", self.temp_settings.default_export_format))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.temp_settings.default_export_format,
                        ExportFormat::Markdown,
                        "Markdown",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.default_export_format,
                        ExportFormat::HTML,
                        "HTML",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.default_export_format,
                        ExportFormat::PDF,
                        "PDF",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.default_export_format,
                        ExportFormat::Docx,
                        "Word Document",
                    );
                    ui.selectable_value(
                        &mut self.temp_settings.default_export_format,
                        ExportFormat::Text,
                        "Plain Text",
                    );
                });
        });

        ui.checkbox(
            &mut self.temp_settings.include_toc_in_exports,
            "Include table of contents",
        );
        ui.checkbox(
            &mut self.temp_settings.include_metadata_in_exports,
            "Include project metadata",
        );
        ui.checkbox(
            &mut self.temp_settings.export_page_numbers,
            "Include page numbers",
        );

        ui.separator();
        ui.label("PDF Margins (cm):");

        ui.horizontal(|ui| {
            ui.label("Top:");
            ui.add(egui::DragValue::new(&mut self.temp_settings.pdf_margins.top).speed(0.1));
            ui.label("Bottom:");
            ui.add(egui::DragValue::new(&mut self.temp_settings.pdf_margins.bottom).speed(0.1));
        });

        ui.horizontal(|ui| {
            ui.label("Left:");
            ui.add(egui::DragValue::new(&mut self.temp_settings.pdf_margins.left).speed(0.1));
            ui.label("Right:");
            ui.add(egui::DragValue::new(&mut self.temp_settings.pdf_margins.right).speed(0.1));
        });
    }

    fn show_research_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Research Settings");
        ui.separator();

        ui.checkbox(
            &mut self.temp_settings.auto_link_characters,
            "Auto-link character names",
        );
        ui.checkbox(
            &mut self.temp_settings.auto_link_locations,
            "Auto-link location names",
        );

        ui.separator();
        ui.heading("Character Template");

        ui.checkbox(
            &mut self.temp_settings.character_template.include_basic_info,
            "Include basic information",
        );
        ui.checkbox(
            &mut self.temp_settings.character_template.include_background,
            "Include background",
        );
        ui.checkbox(
            &mut self.temp_settings.character_template.include_personality,
            "Include personality traits",
        );
        ui.checkbox(
            &mut self.temp_settings.character_template.include_appearance,
            "Include appearance",
        );
        ui.checkbox(
            &mut self.temp_settings.character_template.include_relationships,
            "Include relationships",
        );

        ui.separator();
        ui.heading("Location Template");

        ui.checkbox(
            &mut self.temp_settings.location_template.include_basic_info,
            "Include basic information",
        );
        ui.checkbox(
            &mut self.temp_settings.location_template.include_geography,
            "Include geography",
        );
        ui.checkbox(
            &mut self.temp_settings.location_template.include_history,
            "Include history",
        );
        ui.checkbox(
            &mut self.temp_settings.location_template.include_culture,
            "Include culture",
        );
        ui.checkbox(
            &mut self.temp_settings.location_template.include_significance,
            "Include story significance",
        );
    }

    fn show_performance_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Performance");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Maximum chapters loaded:");
            ui.add(egui::Slider::new(
                &mut self.temp_settings.max_chapters_loaded,
                10..=200,
            ));
        });

        ui.checkbox(
            &mut self.temp_settings.enable_lazy_loading,
            "Enable lazy loading",
        );
        ui.checkbox(
            &mut self.temp_settings.cache_search_results,
            "Cache search results",
        );
        ui.checkbox(
            &mut self.temp_settings.animation_enabled,
            "Enable animations",
        );
    }

    fn show_privacy_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Privacy & Security");
        ui.separator();

        ui.checkbox(&mut self.temp_settings.crash_reports, "Send crash reports");
        ui.checkbox(
            &mut self.temp_settings.usage_analytics,
            "Send usage analytics",
        );
        ui.checkbox(
            &mut self.temp_settings.encrypt_local_data,
            "Encrypt local data",
        );
        ui.checkbox(
            &mut self.temp_settings.auto_save_cloud,
            "Auto-save to cloud (if available)",
        );
    }

    pub fn apply_settings(&self, project: &Arc<Mutex<Project>>) {
        let mut project_guard = project.lock().unwrap();
        project_guard.settings.autosave_enabled = self.settings.auto_save;
        project_guard.settings.autosave_interval_minutes = self.settings.auto_save_interval_minutes;
        project_guard.settings.spell_check_enabled = self.settings.enable_spell_check;
    }

    pub fn load_from_project(&mut self, project: &Arc<Mutex<Project>>) {
        let project_guard = project.lock().unwrap();
        self.settings.auto_save = project_guard.settings.autosave_enabled;
        self.settings.auto_save_interval_minutes = project_guard.settings.autosave_interval_minutes;
        self.settings.enable_spell_check = project_guard.settings.spell_check_enabled;
        self.temp_settings = self.settings.clone();
    }
}

pub fn load_settings() -> ApplicationSettings {
    // TODO: Load settings from file
    ApplicationSettings::default()
}

pub fn save_settings(settings: &ApplicationSettings) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Save settings to file
    Ok(())
}
