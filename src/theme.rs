use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub id: String,
    pub colors: ThemeColors,
    pub typography: ThemeTypography,
    pub spacing: ThemeSpacing,
    pub shapes: ThemeShapes,
    pub animations: ThemeAnimations,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeColors {
    // Primary colors
    pub primary: egui::Color32,
    pub primary_variant: egui::Color32,
    pub secondary: egui::Color32,
    pub secondary_variant: egui::Color32,

    // Background colors
    pub background: egui::Color32,
    pub surface: egui::Color32,
    pub card: egui::Color32,
    pub dialog: egui::Color32,

    // Text colors
    pub on_primary: egui::Color32,
    pub on_secondary: egui::Color32,
    pub on_background: egui::Color32,
    pub on_surface: egui::Color32,

    // Status colors
    pub error: egui::Color32,
    pub warning: egui::Color32,
    pub success: egui::Color32,
    pub info: egui::Color32,

    // Border and outline colors
    pub border: egui::Color32,
    pub outline: egui::Color32,
    pub divider: egui::Color32,

    // Special colors
    pub shadow: egui::Color32,
    pub highlight: egui::Color32,
    pub selection: egui::Color32,
    pub accent: egui::Color32,

    // Writing-specific colors
    pub editor_background: egui::Color32,
    pub editor_text: egui::Color32,
    pub editor_selection: egui::Color32,
    pub editor_cursor: egui::Color32,
    pub editor_line_numbers: egui::Color32,
    pub editor_current_line: egui::Color32,

    // Node colors for plot view
    pub node_plot: egui::Color32,
    pub node_character: egui::Color32,
    pub node_location: egui::Color32,
    pub node_theme: egui::Color32,
    pub node_conflict: egui::Color32,
    pub node_resolution: egui::Color32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeTypography {
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub paragraph_spacing: f32,
    pub heading_sizes: HeadingSizes,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HeadingSizes {
    pub h1: f32,
    pub h2: f32,
    pub h3: f32,
    pub h4: f32,
    pub h5: f32,
    pub h6: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeSpacing {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
    pub button_padding: egui::Vec2,
    pub card_padding: egui::Vec2,
    pub dialog_padding: egui::Vec2,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeShapes {
    pub border_radius: f32,
    pub button_radius: f32,
    pub card_radius: f32,
    pub dialog_radius: f32,
    pub input_radius: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeAnimations {
    pub duration: f32,
    pub easing: EasingType,
    pub enabled: bool,
    pub reduced_motion: bool,
    pub smooth_transitions: bool,
    pub node_hover_duration: f32,
    pub connection_animation_duration: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EasingType {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeType {
    Light,
    Dark,
    HighContrast,
    Sepia,
    Custom,
}

pub struct ThemeManager {
    pub current_theme: Theme,
    pub available_themes: HashMap<String, Theme>,
    pub current_type: ThemeType,
    pub custom_colors: bool,
}

impl Default for ThemeManager {
    fn default() -> Self {
        let mut manager = Self {
            current_theme: Theme::dark(),
            available_themes: HashMap::new(),
            current_type: ThemeType::Dark,
            custom_colors: false,
        };

        manager.load_default_themes();
        manager
    }
}

impl ThemeManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_default_themes(&mut self) {
        // Light theme
        let light = Theme::light();
        self.available_themes
            .insert("light".to_string(), light.clone());

        // Dark theme
        let dark = Theme::dark();
        self.available_themes
            .insert("dark".to_string(), dark.clone());

        // High contrast theme
        let high_contrast = Theme::high_contrast();
        self.available_themes
            .insert("high_contrast".to_string(), high_contrast.clone());

        // Sepia theme
        let sepia = Theme::sepia();
        self.available_themes
            .insert("sepia".to_string(), sepia.clone());

        // Set current theme
        self.current_theme = dark;
    }

    pub fn apply_theme(&mut self, theme_id: &str) -> bool {
        if let Some(theme) = self.available_themes.get(theme_id) {
            self.current_theme = theme.clone();

            // Update current type
            self.current_type = match theme_id {
                "light" => ThemeType::Light,
                "dark" => ThemeType::Dark,
                "high_contrast" => ThemeType::HighContrast,
                "sepia" => ThemeType::Sepia,
                _ => ThemeType::Custom,
            };

            true
        } else {
            false
        }
    }

    pub fn apply_theme_colors(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();

        // Visual settings
        style.visuals.dark_mode =
            matches!(self.current_type, ThemeType::Dark | ThemeType::HighContrast);
        style.visuals.panel_fill = self.current_theme.colors.background;
        style.visuals.faint_bg_color = self.current_theme.colors.surface;
        style.visuals.extreme_bg_color = self.current_theme.colors.card;

        // Window styling
        style.visuals.window_fill = self.current_theme.colors.dialog;
        style.visuals.window_shadow = egui::epaint::Shadow {
            extrusion: 8.0,
            color: self.current_theme.colors.shadow,
        };

        // Text colors
        // style.visuals.text_color = self.current_theme.colors.on_background;
        style.visuals.window_fill = self.current_theme.colors.background;

        // Widgets
        // style.visuals.widgets.independent.fg_stroke.color = self.current_theme.colors.on_surface;
        // style.visuals.widgets.independent.bg_fill = self.current_theme.colors.surface;
        style.visuals.widgets.inactive.weak_bg_fill = self.current_theme.colors.surface;
        style.visuals.widgets.inactive.bg_fill = self.current_theme.colors.surface;
        style.visuals.widgets.hovered.fg_stroke.color = self.current_theme.colors.primary;
        style.visuals.widgets.hovered.bg_fill = self.current_theme.colors.primary_variant;
        style.visuals.widgets.active.fg_stroke.color = self.current_theme.colors.on_primary;
        style.visuals.widgets.active.bg_fill = self.current_theme.colors.primary;

        // Selection and highlighting
        style.visuals.selection.bg_fill = self.current_theme.colors.selection;
        style.visuals.selection.stroke.color = self.current_theme.colors.accent;

        // Buttons
        style.visuals.button_frame = true;
        style.visuals.widgets.noninteractive.fg_stroke.color = self.current_theme.colors.on_surface;
        style.visuals.widgets.noninteractive.bg_fill = self.current_theme.colors.surface;

        // Checkboxes and radio buttons
        // style.visuals.checkbox.bg_fill = self.current_theme.colors.surface;
        // style.visuals.checkbox.bg_stroke.color = self.current_theme.colors.border;
        // style.visuals.checkbox.check_mark_color = self.current_theme.colors.primary;

        // Sliders
        // style.visuals.slider_bg_fill = self.current_theme.colors.surface;
        // style.visuals.slider_bg_stroke.color = self.current_theme.colors.border;

        // Text selection
        style.visuals.text_cursor.color = self.current_theme.colors.editor_cursor;
        style.visuals.text_cursor.width = 2.0;

        // Hyperlinks
        style.visuals.hyperlink_color = self.current_theme.colors.primary;

        // Scrollbars
        // style.visuals.scroll_bar.bg_fill = self.current_theme.colors.surface;
        // style.visuals.scroll_bar.corner_radius = self.current_theme.shapes.border_radius;
        // style.visuals.scroll_bar.track_width = 8.0;
        // style.visuals.scroll_bar.handle_width = 12.0;

        // Separator
        // style.visuals.separator.color = self.current_theme.colors.divider;

        ctx.set_style(style);
    }

    pub fn get_color_for_node_type(&self, node_type: &crate::chapter::NodeType) -> egui::Color32 {
        use crate::chapter::NodeType;

        match node_type {
            NodeType::Chapter => self.current_theme.colors.node_plot,
            NodeType::Character => self.current_theme.colors.node_character,
            NodeType::Location => self.current_theme.colors.node_location,
            NodeType::Idea => self.current_theme.colors.node_theme,
            NodeType::Section => self.current_theme.colors.node_conflict,
            NodeType::Part => self.current_theme.colors.node_resolution,
        }
    }

    pub fn add_custom_theme(&mut self, theme: Theme) {
        self.available_themes.insert(theme.id.clone(), theme);
    }

    pub fn remove_theme(&mut self, theme_id: &str) -> bool {
        // Don't remove built-in themes
        if ["light", "dark", "high_contrast", "sepia"].contains(&theme_id) {
            return false;
        }

        self.available_themes.remove(theme_id).is_some()
    }

    pub fn get_available_themes(&self) -> Vec<&str> {
        self.available_themes.keys().map(|s| s.as_str()).collect()
    }

    pub fn export_current_theme(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.current_theme)
    }

    pub fn import_theme(&mut self, theme_json: &str) -> Result<(), serde_json::Error> {
        let theme: Theme = serde_json::from_str(theme_json)?;
        self.add_custom_theme(theme);
        Ok(())
    }
}

impl Theme {
    pub fn light() -> Self {
        Self {
            name: "Light".to_string(),
            id: "light".to_string(),
            colors: ThemeColors {
                primary: egui::Color32::from_rgb(33, 150, 243),
                primary_variant: egui::Color32::from_rgb(25, 118, 210),
                secondary: egui::Color32::from_rgb(156, 39, 176),
                secondary_variant: egui::Color32::from_rgb(123, 31, 162),
                background: egui::Color32::from_rgb(250, 250, 250),
                surface: egui::Color32::from_rgb(255, 255, 255),
                card: egui::Color32::from_rgb(255, 255, 255),
                dialog: egui::Color32::from_rgb(255, 255, 255),
                on_primary: egui::Color32::from_rgb(255, 255, 255),
                on_secondary: egui::Color32::from_rgb(255, 255, 255),
                on_background: egui::Color32::from_rgb(33, 33, 33),
                on_surface: egui::Color32::from_rgb(33, 33, 33),
                error: egui::Color32::from_rgb(244, 67, 54),
                warning: egui::Color32::from_rgb(255, 152, 0),
                success: egui::Color32::from_rgb(76, 175, 80),
                info: egui::Color32::from_rgb(33, 150, 243),
                border: egui::Color32::from_rgb(189, 189, 189),
                outline: egui::Color32::from_rgb(158, 158, 158),
                divider: egui::Color32::from_rgb(224, 224, 224),
                shadow: egui::Color32::from_rgba_premultiplied(0, 0, 0, 12),
                highlight: egui::Color32::from_rgb(255, 235, 59),
                selection: egui::Color32::from_rgba_premultiplied(33, 150, 243, 40),
                accent: egui::Color32::from_rgb(255, 193, 7),
                editor_background: egui::Color32::from_rgb(255, 255, 255),
                editor_text: egui::Color32::from_rgb(33, 33, 33),
                editor_selection: egui::Color32::from_rgba_premultiplied(33, 150, 243, 60),
                editor_cursor: egui::Color32::from_rgb(33, 150, 243),
                editor_line_numbers: egui::Color32::from_rgb(117, 117, 117),
                editor_current_line: egui::Color32::from_rgba_premultiplied(33, 150, 243, 10),
                node_plot: egui::Color32::from_rgb(33, 150, 243),
                node_character: egui::Color32::from_rgb(76, 175, 80),
                node_location: egui::Color32::from_rgb(255, 152, 0),
                node_theme: egui::Color32::from_rgb(156, 39, 176),
                node_conflict: egui::Color32::from_rgb(244, 67, 54),
                node_resolution: egui::Color32::from_rgb(255, 193, 7),
            },
            typography: ThemeTypography {
                font_family: "Inter".to_string(),
                font_size: 14.0,
                line_height: 1.5,
                letter_spacing: 0.0,
                paragraph_spacing: 16.0,
                heading_sizes: HeadingSizes {
                    h1: 32.0,
                    h2: 28.0,
                    h3: 24.0,
                    h4: 20.0,
                    h5: 18.0,
                    h6: 16.0,
                },
            },
            spacing: ThemeSpacing {
                xs: 4.0,
                sm: 8.0,
                md: 16.0,
                lg: 24.0,
                xl: 32.0,
                xxl: 48.0,
                button_padding: egui::Vec2::new(16.0, 8.0),
                card_padding: egui::Vec2::new(24.0, 16.0),
                dialog_padding: egui::Vec2::new(32.0, 24.0),
            },
            shapes: ThemeShapes {
                border_radius: 8.0,
                button_radius: 6.0,
                card_radius: 12.0,
                dialog_radius: 16.0,
                input_radius: 4.0,
            },
            animations: ThemeAnimations {
                duration: 0.3,
                easing: EasingType::EaseInOut,
                enabled: true,
                reduced_motion: false,
                smooth_transitions: true,
                node_hover_duration: 0.2,
                connection_animation_duration: 1.0,
            },
        }
    }

    pub fn dark() -> Self {
        Self {
            name: "Dark".to_string(),
            id: "dark".to_string(),
            colors: ThemeColors {
                primary: egui::Color32::from_rgb(66, 165, 245),
                primary_variant: egui::Color32::from_rgb(33, 150, 243),
                secondary: egui::Color32::from_rgb(186, 104, 200),
                secondary_variant: egui::Color32::from_rgb(156, 39, 176),
                background: egui::Color32::from_rgb(18, 18, 18),
                surface: egui::Color32::from_rgb(33, 33, 33),
                card: egui::Color32::from_rgb(41, 41, 41),
                dialog: egui::Color32::from_rgb(33, 33, 33),
                on_primary: egui::Color32::from_rgb(33, 33, 33),
                on_secondary: egui::Color32::from_rgb(255, 255, 255),
                on_background: egui::Color32::from_rgb(255, 255, 255),
                on_surface: egui::Color32::from_rgb(255, 255, 255),
                error: egui::Color32::from_rgb(239, 83, 80),
                warning: egui::Color32::from_rgb(255, 167, 38),
                success: egui::Color32::from_rgb(102, 187, 106),
                info: egui::Color32::from_rgb(66, 165, 245),
                border: egui::Color32::from_rgb(66, 66, 66),
                outline: egui::Color32::from_rgb(97, 97, 97),
                divider: egui::Color32::from_rgb(48, 48, 48),
                shadow: egui::Color32::from_rgba_premultiplied(0, 0, 0, 24),
                highlight: egui::Color32::from_rgb(255, 235, 59),
                selection: egui::Color32::from_rgba_premultiplied(66, 165, 245, 40),
                accent: egui::Color32::from_rgb(255, 193, 7),
                editor_background: egui::Color32::from_rgb(30, 30, 30),
                editor_text: egui::Color32::from_rgb(255, 255, 255),
                editor_selection: egui::Color32::from_rgba_premultiplied(66, 165, 245, 60),
                editor_cursor: egui::Color32::from_rgb(66, 165, 245),
                editor_line_numbers: egui::Color32::from_rgb(117, 117, 117),
                editor_current_line: egui::Color32::from_rgba_premultiplied(66, 165, 245, 10),
                node_plot: egui::Color32::from_rgb(66, 165, 245),
                node_character: egui::Color32::from_rgb(102, 187, 106),
                node_location: egui::Color32::from_rgb(255, 167, 38),
                node_theme: egui::Color32::from_rgb(186, 104, 200),
                node_conflict: egui::Color32::from_rgb(239, 83, 80),
                node_resolution: egui::Color32::from_rgb(255, 193, 7),
            },
            typography: ThemeTypography {
                font_family: "Inter".to_string(),
                font_size: 14.0,
                line_height: 1.5,
                letter_spacing: 0.0,
                paragraph_spacing: 16.0,
                heading_sizes: HeadingSizes {
                    h1: 32.0,
                    h2: 28.0,
                    h3: 24.0,
                    h4: 20.0,
                    h5: 18.0,
                    h6: 16.0,
                },
            },
            spacing: ThemeSpacing {
                xs: 4.0,
                sm: 8.0,
                md: 16.0,
                lg: 24.0,
                xl: 32.0,
                xxl: 48.0,
                button_padding: egui::Vec2::new(16.0, 8.0),
                card_padding: egui::Vec2::new(24.0, 16.0),
                dialog_padding: egui::Vec2::new(32.0, 24.0),
            },
            shapes: ThemeShapes {
                border_radius: 8.0,
                button_radius: 6.0,
                card_radius: 12.0,
                dialog_radius: 16.0,
                input_radius: 4.0,
            },
            animations: ThemeAnimations {
                duration: 0.3,
                easing: EasingType::EaseInOut,
                enabled: true,
                reduced_motion: false,
                smooth_transitions: true,
                node_hover_duration: 0.2,
                connection_animation_duration: 1.0,
            },
        }
    }

    pub fn high_contrast() -> Self {
        let mut theme = Self::dark();
        theme.name = "High Contrast".to_string();
        theme.id = "high_contrast".to_string();

        // High contrast colors
        theme.colors.background = egui::Color32::BLACK;
        theme.colors.surface = egui::Color32::from_rgb(20, 20, 20);
        theme.colors.on_background = egui::Color32::WHITE;
        theme.colors.on_surface = egui::Color32::WHITE;
        theme.colors.primary = egui::Color32::WHITE;
        theme.colors.border = egui::Color32::WHITE;
        theme.colors.divider = egui::Color32::from_rgb(128, 128, 128);

        theme
    }

    pub fn sepia() -> Self {
        Self {
            name: "Sepia".to_string(),
            id: "sepia".to_string(),
            colors: ThemeColors {
                primary: egui::Color32::from_rgb(141, 110, 99),
                primary_variant: egui::Color32::from_rgb(141, 110, 99),
                secondary: egui::Color32::from_rgb(188, 170, 164),
                secondary_variant: egui::Color32::from_rgb(188, 170, 164),
                background: egui::Color32::from_rgb(251, 243, 219),
                surface: egui::Color32::from_rgb(245, 235, 208),
                card: egui::Color32::from_rgb(255, 255, 255),
                dialog: egui::Color32::from_rgb(255, 255, 255),
                on_primary: egui::Color32::WHITE,
                on_secondary: egui::Color32::from_rgb(62, 39, 35),
                on_background: egui::Color32::from_rgb(62, 39, 35),
                on_surface: egui::Color32::from_rgb(62, 39, 35),
                error: egui::Color32::from_rgb(211, 47, 47),
                warning: egui::Color32::from_rgb(230, 81, 0),
                success: egui::Color32::from_rgb(56, 142, 60),
                info: egui::Color32::from_rgb(141, 110, 99),
                border: egui::Color32::from_rgb(188, 170, 164),
                outline: egui::Color32::from_rgb(162, 136, 127),
                divider: egui::Color32::from_rgb(207, 186, 171),
                shadow: egui::Color32::from_rgba_premultiplied(62, 39, 35, 12),
                highlight: egui::Color32::from_rgb(255, 235, 59),
                selection: egui::Color32::from_rgba_premultiplied(141, 110, 99, 40),
                accent: egui::Color32::from_rgb(245, 124, 0),
                editor_background: egui::Color32::from_rgb(251, 243, 219),
                editor_text: egui::Color32::from_rgb(62, 39, 35),
                editor_selection: egui::Color32::from_rgba_premultiplied(141, 110, 99, 60),
                editor_cursor: egui::Color32::from_rgb(141, 110, 99),
                editor_line_numbers: egui::Color32::from_rgb(188, 170, 164),
                editor_current_line: egui::Color32::from_rgba_premultiplied(141, 110, 99, 10),
                node_plot: egui::Color32::from_rgb(141, 110, 99),
                node_character: egui::Color32::from_rgb(56, 142, 60),
                node_location: egui::Color32::from_rgb(230, 81, 0),
                node_theme: egui::Color32::from_rgb(188, 170, 164),
                node_conflict: egui::Color32::from_rgb(211, 47, 47),
                node_resolution: egui::Color32::from_rgb(245, 124, 0),
            },
            typography: ThemeTypography {
                font_family: "Georgia".to_string(),
                font_size: 15.0,
                line_height: 1.6,
                letter_spacing: 0.1,
                paragraph_spacing: 18.0,
                heading_sizes: HeadingSizes {
                    h1: 34.0,
                    h2: 30.0,
                    h3: 26.0,
                    h4: 22.0,
                    h5: 19.0,
                    h6: 17.0,
                },
            },
            spacing: ThemeSpacing {
                xs: 4.0,
                sm: 8.0,
                md: 16.0,
                lg: 24.0,
                xl: 32.0,
                xxl: 48.0,
                button_padding: egui::Vec2::new(16.0, 8.0),
                card_padding: egui::Vec2::new(24.0, 16.0),
                dialog_padding: egui::Vec2::new(32.0, 24.0),
            },
            shapes: ThemeShapes {
                border_radius: 12.0,
                button_radius: 8.0,
                card_radius: 16.0,
                dialog_radius: 20.0,
                input_radius: 6.0,
            },
            animations: ThemeAnimations {
                duration: 0.4,
                easing: EasingType::EaseInOut,
                enabled: true,
                reduced_motion: false,
                smooth_transitions: true,
                node_hover_duration: 0.2,
                connection_animation_duration: 1.0,
            },
        }
    }
}

pub struct ThemeCustomizer {
    pub visible: bool,
    pub current_theme: Theme,
    pub temp_theme: Theme,
    pub active_section: CustomizerSection,
    pub has_unsaved_changes: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CustomizerSection {
    Colors,
    Typography,
    Spacing,
    Shapes,
    Animations,
    Preview,
}

impl Default for ThemeCustomizer {
    fn default() -> Self {
        Self {
            visible: false,
            current_theme: Theme::dark(),
            temp_theme: Theme::dark(),
            active_section: CustomizerSection::Colors,
            has_unsaved_changes: false,
        }
    }
}

impl ThemeCustomizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ctx: &egui::Context, theme_manager: &mut ThemeManager) -> bool {
        if !self.visible {
            return false;
        }

        let mut theme_changed = false;
        let mut open = true;

        egui::Window::new("Theme Customizer")
            .default_width(900.0)
            .default_height(700.0)
            .resizable(true)
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.heading("Theme Customizer");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.has_unsaved_changes {
                            ui.label("⚠️ Unsaved changes");
                        }
                        if ui.add(egui::Button::new("Reset").small()).clicked() {
                            self.temp_theme = self.current_theme.clone();
                            self.has_unsaved_changes = false;
                        }
                    });
                });

                ui.separator();

                // Section tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Colors,
                        "Colors",
                    );
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Typography,
                        "Typography",
                    );
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Spacing,
                        "Spacing",
                    );
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Shapes,
                        "Shapes",
                    );
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Animations,
                        "Animations",
                    );
                    ui.selectable_value(
                        &mut self.active_section,
                        CustomizerSection::Preview,
                        "Preview",
                    );
                });

                ui.separator();

                // Content area with two columns using SidePanel
                egui::SidePanel::left("customizer_left")
                    .default_width(300.0)
                    .show_inside(ui, |ui_left| {
                        // Left panel - Controls
                        egui::ScrollArea::vertical().show(ui_left, |ui| {
                            match self.active_section {
                                CustomizerSection::Colors => self.show_color_customizer(ui),
                                CustomizerSection::Typography => {
                                    self.show_typography_customizer(ui)
                                }
                                CustomizerSection::Spacing => self.show_spacing_customizer(ui),
                                CustomizerSection::Shapes => self.show_shapes_customizer(ui),
                                CustomizerSection::Animations => {
                                    self.show_animations_customizer(ui)
                                }
                                CustomizerSection::Preview => self.show_preview_info(ui),
                            }
                        });
                    });

                // Right panel - Preview
                egui::CentralPanel::default().show_inside(ui, |ui_right| {
                    egui::ScrollArea::vertical().show(ui_right, |ui| {
                        self.show_theme_preview(ui);
                    });
                });

                ui.separator();

                // Bottom buttons
                ui.horizontal(|ui| {
                    ui.label("Theme Name:");
                    ui.text_edit_singleline(&mut self.temp_theme.name);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("Cancel")).clicked() {
                            self.temp_theme = self.current_theme.clone();
                            self.has_unsaved_changes = false;
                            open = false;
                        }

                        if ui.add(egui::Button::new("Apply")).clicked() {
                            self.current_theme = self.temp_theme.clone();
                            self.has_unsaved_changes = false;
                            theme_changed = true;
                        }

                        if ui.add(egui::Button::new("Save As")).clicked() {
                            self.current_theme = self.temp_theme.clone();
                            theme_manager.add_custom_theme(self.current_theme.clone());
                            self.has_unsaved_changes = false;
                            theme_changed = true;
                            open = false;
                        }
                    });
                });
            });

        self.visible = open;
        theme_changed
    }

    fn show_color_customizer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Colors");

        // Extract colors to local variables to avoid multiple mutable borrows
        let mut colors = self.temp_theme.colors.clone();
        let mut local_changed = false;

        egui::Grid::new("color_grid").num_columns(2).show(ui, |ui| {
            if Self::color_picker_row(ui, "Primary", &mut colors.primary) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Primary Variant", &mut colors.primary_variant) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Secondary", &mut colors.secondary) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Secondary Variant", &mut colors.secondary_variant) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Background", &mut colors.background) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Surface", &mut colors.surface) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Card", &mut colors.card) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Dialog", &mut colors.dialog) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "On Primary", &mut colors.on_primary) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "On Secondary", &mut colors.on_secondary) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "On Background", &mut colors.on_background) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "On Surface", &mut colors.on_surface) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Error", &mut colors.error) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Warning", &mut colors.warning) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Success", &mut colors.success) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Info", &mut colors.info) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Border", &mut colors.border) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Outline", &mut colors.outline) {
                local_changed = true;
            }
            if Self::color_picker_row(ui, "Divider", &mut colors.divider) {
                local_changed = true;
            }
        });

        if local_changed {
            self.temp_theme.colors = colors;
            self.has_unsaved_changes = true;
        }
    }

    fn color_picker_row(ui: &mut egui::Ui, label: &str, color: &mut egui::Color32) -> bool {
        ui.label(label);
        let response = ui.color_edit_button_srgba(color);
        let changed = response.changed();
        ui.end_row();
        changed
    }

    fn show_typography_customizer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Typography");

        ui.horizontal(|ui| {
            ui.label("Font Family:");
            ui.text_edit_singleline(&mut self.temp_theme.typography.font_family);
        });

        ui.horizontal(|ui| {
            ui.label("Font Size:");
            if ui
                .add(egui::DragValue::new(&mut self.temp_theme.typography.font_size).speed(0.1))
                .changed()
            {
                self.has_unsaved_changes = true;
            }
        });

        ui.horizontal(|ui| {
            ui.label("Line Height:");
            if ui
                .add(egui::DragValue::new(&mut self.temp_theme.typography.line_height).speed(0.01))
                .changed()
            {
                self.has_unsaved_changes = true;
            }
        });

        ui.separator();
        ui.heading("Heading Sizes");

        // Extract heading sizes to local variables to avoid multiple mutable borrows
        let mut heading_sizes = self.temp_theme.typography.heading_sizes.clone();
        let mut local_changed = false;

        egui::Grid::new("heading_grid")
            .num_columns(2)
            .show(ui, |ui| {
                if Self::heading_size_row(ui, "H1", &mut heading_sizes.h1) {
                    local_changed = true;
                }
                if Self::heading_size_row(ui, "H2", &mut heading_sizes.h2) {
                    local_changed = true;
                }
                if Self::heading_size_row(ui, "H3", &mut heading_sizes.h3) {
                    local_changed = true;
                }
                if Self::heading_size_row(ui, "H4", &mut heading_sizes.h4) {
                    local_changed = true;
                }
                if Self::heading_size_row(ui, "H5", &mut heading_sizes.h5) {
                    local_changed = true;
                }
                if Self::heading_size_row(ui, "H6", &mut heading_sizes.h6) {
                    local_changed = true;
                }
            });

        if local_changed {
            self.temp_theme.typography.heading_sizes = heading_sizes;
            self.has_unsaved_changes = true;
        }
    }

    fn heading_size_row(ui: &mut egui::Ui, label: &str, size: &mut f32) -> bool {
        ui.label(label);
        let changed = ui.add(egui::DragValue::new(size).speed(0.1)).changed();
        ui.end_row();
        changed
    }

    fn show_spacing_customizer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Spacing");

        // Extract spacing and shapes to local variables to avoid multiple mutable borrows
        let mut spacing = self.temp_theme.spacing.clone();
        let mut shapes = self.temp_theme.shapes.clone();
        let mut local_changed = false;

        egui::Grid::new("spacing_grid")
            .num_columns(2)
            .show(ui, |ui| {
                if Self::spacing_row(ui, "XS", &mut spacing.xs) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "SM", &mut spacing.sm) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "MD", &mut spacing.md) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "LG", &mut spacing.lg) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "XL", &mut spacing.xl) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "XXL", &mut spacing.xxl) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "Border Radius", &mut shapes.border_radius) {
                    local_changed = true;
                }
                if Self::spacing_row(ui, "Button Radius", &mut shapes.button_radius) {
                    local_changed = true;
                }
            });

        if local_changed {
            self.temp_theme.spacing = spacing;
            self.temp_theme.shapes = shapes;
            self.has_unsaved_changes = true;
        }
    }

    fn spacing_row(ui: &mut egui::Ui, label: &str, value: &mut f32) -> bool {
        ui.label(label);
        let changed = ui.add(egui::DragValue::new(value).speed(0.5)).changed();
        ui.end_row();
        changed
    }

    fn show_shapes_customizer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Shapes");

        egui::Grid::new("shapes_grid")
            .num_columns(2)
            .show(ui, |ui| {
                // self.spacing_picker(ui, "Border Radius", &mut self.temp_theme.shapes.border_radius);
                // self.spacing_picker(ui, "Button Radius", &mut self.temp_theme.shapes.button_radius);
                // self.spacing_picker(ui, "Card Radius", &mut self.temp_theme.shapes.card_radius);
                // self.spacing_picker(ui, "Dialog Radius", &mut self.temp_theme.shapes.dialog_radius);
                // self.spacing_picker(ui, "Input Radius", &mut self.temp_theme.shapes.input_radius);
            });
    }

    fn show_animations_customizer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Animations");

        ui.checkbox(&mut self.temp_theme.animations.enabled, "Enable Animations");
        ui.checkbox(
            &mut self.temp_theme.animations.reduced_motion,
            "Reduced Motion",
        );

        ui.horizontal(|ui| {
            ui.label("Duration:");
            if ui
                .add(egui::DragValue::new(&mut self.temp_theme.animations.duration).speed(0.01))
                .changed()
            {
                self.has_unsaved_changes = true;
            }
        });

        ui.horizontal(|ui| {
            ui.label("Easing:");
            egui::ComboBox::from_id_source("easing")
                .selected_text(format!("{:?}", self.temp_theme.animations.easing))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::Linear,
                        "Linear",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseIn,
                        "Ease In",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseOut,
                        "Ease Out",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseInOut,
                        "Ease In Out",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseInQuad,
                        "Ease In Quad",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseOutQuad,
                        "Ease Out Quad",
                    );
                    ui.selectable_value(
                        &mut self.temp_theme.animations.easing,
                        EasingType::EaseInOutQuad,
                        "Ease In Out Quad",
                    );
                });
        });
    }

    fn show_preview_info(&mut self, ui: &mut egui::Ui) {
        ui.heading("Preview Information");
        ui.label("This panel shows how your theme will look when applied to the application.");
        ui.separator();
        ui.label("Tips:");
        ui.label(egui::RichText::new(
            "• Ensure good contrast between text and background colors",
        ));
        ui.label(egui::RichText::new(
            "• Test the theme in both light and dark environments",
        ));
        ui.label(egui::RichText::new(
            "• Consider accessibility when choosing colors",
        ));
        ui.label(egui::RichText::new(
            "• Use consistent spacing throughout the theme",
        ));
    }

    fn show_theme_preview(&mut self, ui: &mut egui::Ui) {
        ui.heading("Theme Preview");

        // Apply temporary theme for preview
        let mut style = (*ui.ctx().style()).clone();
        style.visuals.panel_fill = self.temp_theme.colors.background;
        // style.visuals.text_color = self.temp_theme.colors.on_background;
        ui.ctx().set_style(style);

        // Sample UI elements
        ui.horizontal(|ui| {
            ui.heading("Sample Text");
            ui.label("This is sample text");
        });

        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("Primary Button").clicked() {}
            if ui.button("Secondary Button").clicked() {}
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.checkbox(&mut false, "Checkbox");
            ui.radio_value(&mut false, true, "Radio Button");
        });

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Input Field:");
            ui.text_edit_singleline(&mut String::new());
        });

        ui.separator();

        // Sample cards
        ui.horizontal(|ui| {
            ui.group(|ui| {
                ui.heading("Card 1");
                ui.label("This is a sample card with some content.");
            });

            ui.group(|ui| {
                ui.heading("Card 2");
                ui.label("Another sample card to test spacing and colors.");
            });
        });

        ui.separator();

        // Status colors
        ui.horizontal(|ui| {
            ui.colored_label(self.temp_theme.colors.success, "✓ Success");
            ui.colored_label(self.temp_theme.colors.warning, "⚠ Warning");
            ui.colored_label(self.temp_theme.colors.error, "✗ Error");
            ui.colored_label(self.temp_theme.colors.info, "ℹ Info");
        });

        ui.separator();

        // Progress bar
        ui.label("Progress:");
        ui.add(egui::ProgressBar::new(0.75).text("75%"));
    }
}
