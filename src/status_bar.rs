use crate::project::Project;
use crate::ViewState;
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct StatusBar {
    pub visible: bool,
    pub height: f32,
    pub show_word_count: bool,
    pub show_character_count: bool,
    pub show_cursor_position: bool,
    pub show_selection_info: bool,
    pub show_zoom_level: bool,
    pub show_view_info: bool,
    pub show_auto_save_status: bool,
    pub show_language: bool,

    // Status information
    pub word_count: usize,
    pub character_count: usize,
    pub cursor_line: usize,
    pub cursor_column: usize,
    pub selected_text_length: usize,
    pub zoom_level: f32,
    pub current_view: ViewState,
    pub auto_save_status: AutoSaveStatus,
    pub current_language: String,

    // Timing
    pub last_update: Instant,
    pub update_interval: Duration,

    // Messages
    pub status_message: String,
    pub message_type: StatusMessageType,
    pub message_timeout: Option<Instant>,
}

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub enum AutoSaveStatus {
    Idle,
    Saving,
    Saved,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusMessageType {
    Info,
    Success,
    Warning,
    Error,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self {
            visible: true,
            height: 24.0,
            show_word_count: true,
            show_character_count: true,
            show_cursor_position: true,
            show_selection_info: false,
            show_zoom_level: true,
            show_view_info: true,
            show_auto_save_status: true,
            show_language: false,

            word_count: 0,
            character_count: 0,
            cursor_line: 1,
            cursor_column: 1,
            selected_text_length: 0,
            zoom_level: 100.0,
            current_view: ViewState::Plot,
            auto_save_status: AutoSaveStatus::Idle,
            current_language: "en-US".to_string(),

            last_update: Instant::now(),
            update_interval: Duration::from_millis(500),

            status_message: "Ready".to_string(),
            message_type: StatusMessageType::Info,
            message_timeout: None,
        }
    }
}

impl StatusBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) {
        if !self.visible {
            return;
        }

        // Update status information if needed
        if self.last_update.elapsed() > self.update_interval {
            self.update_status(project);
            self.last_update = Instant::now();
        }

        // Clear expired messages
        if let Some(timeout) = self.message_timeout {
            if Instant::now() > timeout {
                self.status_message = "Ready".to_string();
                self.message_type = StatusMessageType::Info;
                self.message_timeout = None;
            }
        }

        ui.horizontal(|ui| {
            // Left side - Document statistics
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if self.show_word_count {
                    ui.label(format!("Words: {}", self.word_count));
                    ui.separator();
                }

                if self.show_character_count {
                    ui.label(format!("Chars: {}", self.character_count));
                    ui.separator();
                }

                if self.show_cursor_position {
                    ui.label(format!(
                        "Ln: {}, Col: {}",
                        self.cursor_line, self.cursor_column
                    ));
                    ui.separator();
                }

                if self.show_selection_info && self.selected_text_length > 0 {
                    ui.label(format!("Selected: {} chars", self.selected_text_length));
                    ui.separator();
                }

                if self.show_zoom_level {
                    ui.label(format!("Zoom: {:.0}%", self.zoom_level));
                    ui.separator();
                }

                if self.show_view_info {
                    let view_text = match self.current_view {
                        ViewState::Plot => "Plot",
                        ViewState::Writing => "Writing",
                        ViewState::Timeline => "Timeline",
                        ViewState::Research => "Research",
                        ViewState::Settings => "Settings",
                        ViewState::Statistics => "Statistics",
                    };
                    ui.label(format!("View: {}", view_text));
                    ui.separator();
                }

                if self.show_auto_save_status {
                    let (icon, text, color) = match self.auto_save_status {
                        AutoSaveStatus::Idle => ("", "", egui::Color32::GRAY),
                        AutoSaveStatus::Saving => ("⏳", "Saving...", egui::Color32::YELLOW),
                        AutoSaveStatus::Saved => ("✓", "Saved", egui::Color32::GREEN),
                        AutoSaveStatus::Error => ("✗", "Error", egui::Color32::RED),
                    };

                    if !icon.is_empty() {
                        ui.colored_label(color, format!("{} {}", icon, text));
                        ui.separator();
                    }
                }

                if self.show_language {
                    ui.label(format!("🌐 {}", self.current_language));
                    ui.separator();
                }
            });

            // Center - Status message
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    let color = match self.message_type {
                        StatusMessageType::Info => ui.visuals().text_color(),
                        StatusMessageType::Success => egui::Color32::GREEN,
                        StatusMessageType::Warning => egui::Color32::YELLOW,
                        StatusMessageType::Error => egui::Color32::RED,
                    };
                    ui.colored_label(color, &self.status_message);
                },
            );

            // Right side - Additional info
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Time
                let now = chrono::Local::now();
                ui.label(now.format("%H:%M:%S").to_string());
                ui.separator();

                // Memory usage (simplified)
                if let Ok(memory_usage) = self.get_memory_usage() {
                    ui.label(format!("Memory: {:.1}MB", memory_usage));
                    ui.separator();
                }
            });
        });
    }

    fn update_status(&mut self, project: &Arc<Mutex<Project>>) {
        let project_guard = project.lock().unwrap();

        // Update word and character counts
        self.word_count = project_guard
            .chapters
            .iter()
            .map(|c| c.content.split_whitespace().count())
            .sum();

        self.character_count = project_guard
            .chapters
            .iter()
            .map(|c| c.content.chars().count())
            .sum();

        // Update auto-save status (simplified)
        self.auto_save_status = AutoSaveStatus::Idle;
    }

    fn get_memory_usage(&self) -> Result<f32, Box<dyn std::error::Error>> {
        // This would integrate with a memory monitoring system
        // For now, return a placeholder
        Ok(45.2)
    }

    pub fn set_message(
        &mut self,
        message: String,
        message_type: StatusMessageType,
        timeout: Option<Duration>,
    ) {
        self.status_message = message;
        self.message_type = message_type;
        self.message_timeout = timeout.map(|t| Instant::now() + t);
    }

    pub fn set_info_message(&mut self, message: String) {
        self.set_message(
            message,
            StatusMessageType::Info,
            Some(Duration::from_secs(5)),
        );
    }

    pub fn set_success_message(&mut self, message: String) {
        self.set_message(
            message,
            StatusMessageType::Success,
            Some(Duration::from_secs(3)),
        );
    }

    pub fn set_warning_message(&mut self, message: String) {
        self.set_message(
            message,
            StatusMessageType::Warning,
            Some(Duration::from_secs(5)),
        );
    }

    pub fn set_error_message(&mut self, message: String) {
        self.set_message(
            message,
            StatusMessageType::Error,
            Some(Duration::from_secs(10)),
        );
    }

    pub fn set_auto_save_status(&mut self, status: AutoSaveStatus) {
        self.auto_save_status = status;
        match status {
            AutoSaveStatus::Saving => {
                self.set_info_message("Auto-saving...".to_string());
            }
            AutoSaveStatus::Saved => {
                self.set_success_message("Project saved".to_string());
            }
            AutoSaveStatus::Error => {
                self.set_error_message("Failed to save project".to_string());
            }
            AutoSaveStatus::Idle => {}
        }
    }

    pub fn update_cursor_position(&mut self, line: usize, column: usize) {
        self.cursor_line = line;
        self.cursor_column = column;
    }

    pub fn update_selection(&mut self, selected_length: usize) {
        self.selected_text_length = selected_length;
    }

    pub fn set_zoom_level(&mut self, zoom: f32) {
        self.zoom_level = zoom;
    }

    pub fn set_current_view(&mut self, view: ViewState) {
        self.current_view = view;
    }

    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }

    pub fn configure(&mut self, config: StatusBarConfig) {
        self.show_word_count = config.show_word_count;
        self.show_character_count = config.show_character_count;
        self.show_cursor_position = config.show_cursor_position;
        self.show_selection_info = config.show_selection_info;
        self.show_zoom_level = config.show_zoom_level;
        self.show_view_info = config.show_view_info;
        self.show_auto_save_status = config.show_auto_save_status;
        self.show_language = config.show_language;
        self.update_interval = std::time::Duration::from_secs_f32(config.update_interval);
    }
}

#[derive(Clone)]
pub struct StatusBarConfig {
    pub show_word_count: bool,
    pub show_character_count: bool,
    pub show_cursor_position: bool,
    pub show_selection_info: bool,
    pub show_zoom_level: bool,
    pub show_view_info: bool,
    pub show_auto_save_status: bool,
    pub show_language: bool,
    pub update_interval: f32,
}

impl Default for StatusBarConfig {
    fn default() -> Self {
        Self {
            show_word_count: true,
            show_character_count: true,
            show_cursor_position: true,
            show_selection_info: false,
            show_zoom_level: true,
            show_view_info: true,
            show_auto_save_status: true,
            show_language: false,
            update_interval: 0.5,
        }
    }
}

pub struct StatusBarMenu {
    pub visible: bool,
    pub config: StatusBarConfig,
    pub temp_config: StatusBarConfig,
}

impl Default for StatusBarMenu {
    fn default() -> Self {
        Self {
            visible: false,
            config: StatusBarConfig::default(),
            temp_config: StatusBarConfig::default(),
        }
    }
}

impl StatusBarMenu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut config_changed = false;

        if !self.visible {
            return config_changed;
        }

        let mut open = true;
        egui::Window::new("Status Bar Configuration")
            .default_width(400.0)
            .default_height(300.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("Status Bar Settings");
                ui.separator();

                ui.checkbox(&mut self.temp_config.show_word_count, "Show word count");
                ui.checkbox(
                    &mut self.temp_config.show_character_count,
                    "Show character count",
                );
                ui.checkbox(
                    &mut self.temp_config.show_cursor_position,
                    "Show cursor position",
                );
                ui.checkbox(
                    &mut self.temp_config.show_selection_info,
                    "Show selection info",
                );
                ui.checkbox(&mut self.temp_config.show_zoom_level, "Show zoom level");
                ui.checkbox(&mut self.temp_config.show_view_info, "Show current view");
                ui.checkbox(
                    &mut self.temp_config.show_auto_save_status,
                    "Show auto-save status",
                );
                ui.checkbox(&mut self.temp_config.show_language, "Show language");

                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Update interval:");
                    ui.add(
                        egui::DragValue::new(&mut self.temp_config.update_interval)
                            .speed(0.1)
                            .clamp_range(0.1..=5.0)
                            .suffix("s"),
                    );
                });

                ui.separator();

                ui.horizontal(|ui| {
                    if ui.button("Reset").clicked() {
                        self.temp_config = StatusBarConfig::default();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cancel").clicked() {
                            self.temp_config = self.config.clone();
                            open = false;
                        }

                        if ui.button("Apply").clicked() {
                            self.config = self.temp_config.clone();
                            config_changed = true;
                            open = false;
                        }
                    });
                });
            });

        self.visible = open;
        config_changed
    }

    pub fn open(&mut self, current_config: StatusBarConfig) {
        self.temp_config = current_config;
        self.visible = true;
    }
}
