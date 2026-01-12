use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Shortcut {
    pub key: Key,
    pub modifiers: Modifiers,
    pub action: ShortcutAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    Character(char),
    Tab,
    Enter,
    Space,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Escape,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub cmd: bool, // Command key on Mac, Windows key on Windows
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    // File operations
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    ExportProject,
    CloseProject,

    // Edit operations
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    FindNext,
    FindPrevious,
    Replace,

    // View operations
    ToggleSidebar,
    ToggleToolbar,
    ToggleStatusBar,
    ToggleFullscreen,
    ZoomIn,
    ZoomOut,
    ZoomReset,

    // Writing operations
    NewChapter,
    DeleteChapter,
    NextChapter,
    PreviousChapter,
    ToggleTypewriterMode,
    ToggleDistractionFreeMode,
    ToggleHemingwayMode,

    // Text formatting
    Bold,
    Italic,
    Underline,
    Strikethrough,
    InsertLink,
    InsertImage,

    // Navigation
    GoToChapter,
    GoToLine,
    GoToWord,

    // Research
    AddCharacter,
    AddLocation,
    AddNote,

    // Tools
    SpellCheck,
    WordCount,
    Thesaurus,

    // Help
    About,
    Help,
    KeyboardShortcuts,
}

impl Modifiers {
    pub fn none() -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            cmd: false,
        }
    }

    pub fn ctrl() -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: false,
            cmd: false,
        }
    }

    pub fn alt() -> Self {
        Self {
            ctrl: false,
            alt: true,
            shift: false,
            cmd: false,
        }
    }

    pub fn shift() -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: true,
            cmd: false,
        }
    }

    pub fn ctrl_shift() -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: true,
            cmd: false,
        }
    }

    pub fn ctrl_alt() -> Self {
        Self {
            ctrl: true,
            alt: true,
            shift: false,
            cmd: false,
        }
    }
}

impl Shortcut {
    pub fn new(key: Key, modifiers: Modifiers, action: ShortcutAction) -> Self {
        Self {
            key,
            modifiers,
            action,
        }
    }

    pub fn from_string(shortcut_str: &str, action: ShortcutAction) -> Result<Self, String> {
        let parts: Vec<&str> = shortcut_str.split('+').map(|s| s.trim()).collect();

        let mut modifiers = Modifiers::none();
        let mut key_char = None;

        for part in parts {
            match part.to_uppercase().as_str() {
                "CTRL" | "CONTROL" => modifiers.ctrl = true,
                "ALT" => modifiers.alt = true,
                "SHIFT" => modifiers.shift = true,
                "CMD" | "COMMAND" | "WIN" | "META" => modifiers.cmd = true,
                _ => {
                    if key_char.is_some() {
                        return Err("Multiple keys specified".to_string());
                    }
                    key_char = Some(part);
                }
            }
        }

        let key = match key_char {
            Some("TAB") => Key::Tab,
            Some("ENTER") | Some("RETURN") => Key::Enter,
            Some("SPACE") => Key::Space,
            Some("BACKSPACE") => Key::Backspace,
            Some("DELETE") | Some("DEL") => Key::Delete,
            Some("INSERT") => Key::Insert,
            Some("HOME") => Key::Home,
            Some("END") => Key::End,
            Some("PAGEUP") => Key::PageUp,
            Some("PAGEDOWN") => Key::PageDown,
            Some("ESCAPE") | Some("ESC") => Key::Escape,
            Some("UP") | Some("ARROWUP") => Key::ArrowUp,
            Some("DOWN") | Some("ARROWDOWN") => Key::ArrowDown,
            Some("LEFT") | Some("ARROWLEFT") => Key::ArrowLeft,
            Some("RIGHT") | Some("ARROWRIGHT") => Key::ArrowRight,
            Some("F1") => Key::F1,
            Some("F2") => Key::F2,
            Some("F3") => Key::F3,
            Some("F4") => Key::F4,
            Some("F5") => Key::F5,
            Some("F6") => Key::F6,
            Some("F7") => Key::F7,
            Some("F8") => Key::F8,
            Some("F9") => Key::F9,
            Some("F10") => Key::F10,
            Some("F11") => Key::F11,
            Some("F12") => Key::F12,
            Some(single_char) if single_char.len() == 1 => {
                Key::Character(single_char.chars().next().unwrap().to_ascii_uppercase())
            }
            _ => return Err(format!("Invalid key: {:?}", key_char)),
        };

        Ok(Self::new(key, modifiers, action))
    }

    pub fn to_string(&self) -> String {
        let mut parts = Vec::new();

        if self.modifiers.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.modifiers.alt {
            parts.push("Alt".to_string());
        }
        if self.modifiers.shift {
            parts.push("Shift".to_string());
        }
        if self.modifiers.cmd {
            parts.push("Cmd".to_string());
        }

        let key_str = match &self.key {
            Key::Character(c) => c.to_string(),
            Key::Tab => "Tab".to_string(),
            Key::Enter => "Enter".to_string(),
            Key::Space => "Space".to_string(),
            Key::Backspace => "Backspace".to_string(),
            Key::Delete => "Delete".to_string(),
            Key::Insert => "Insert".to_string(),
            Key::Home => "Home".to_string(),
            Key::End => "End".to_string(),
            Key::PageUp => "PageUp".to_string(),
            Key::PageDown => "PageDown".to_string(),
            Key::Escape => "Esc".to_string(),
            Key::ArrowUp => "Up".to_string(),
            Key::ArrowDown => "Down".to_string(),
            Key::ArrowLeft => "Left".to_string(),
            Key::ArrowRight => "Right".to_string(),
            Key::F1 => "F1".to_string(),
            Key::F2 => "F2".to_string(),
            Key::F3 => "F3".to_string(),
            Key::F4 => "F4".to_string(),
            Key::F5 => "F5".to_string(),
            Key::F6 => "F6".to_string(),
            Key::F7 => "F7".to_string(),
            Key::F8 => "F8".to_string(),
            Key::F9 => "F9".to_string(),
            Key::F10 => "F10".to_string(),
            Key::F11 => "F11".to_string(),
            Key::F12 => "F12".to_string(),
        };

        parts.push(key_str);
        parts.join(" + ")
    }

    pub fn matches(&self, key: &egui::Key, modifiers: &egui::Modifiers) -> bool {
        let key_matches = match &self.key {
            Key::Character(c) => match key {
                egui::Key::A => *c == 'A',
                egui::Key::B => *c == 'B',
                egui::Key::C => *c == 'C',
                egui::Key::D => *c == 'D',
                egui::Key::E => *c == 'E',
                egui::Key::F => *c == 'F',
                egui::Key::G => *c == 'G',
                egui::Key::H => *c == 'H',
                egui::Key::I => *c == 'I',
                egui::Key::J => *c == 'J',
                egui::Key::K => *c == 'K',
                egui::Key::L => *c == 'L',
                egui::Key::M => *c == 'M',
                egui::Key::N => *c == 'N',
                egui::Key::O => *c == 'O',
                egui::Key::P => *c == 'P',
                egui::Key::Q => *c == 'Q',
                egui::Key::R => *c == 'R',
                egui::Key::S => *c == 'S',
                egui::Key::T => *c == 'T',
                egui::Key::U => *c == 'U',
                egui::Key::V => *c == 'V',
                egui::Key::W => *c == 'W',
                egui::Key::X => *c == 'X',
                egui::Key::Y => *c == 'Y',
                egui::Key::Z => *c == 'Z',
                egui::Key::Num0 => *c == '0',
                egui::Key::Num1 => *c == '1',
                egui::Key::Num2 => *c == '2',
                egui::Key::Num3 => *c == '3',
                egui::Key::Num4 => *c == '4',
                egui::Key::Num5 => *c == '5',
                egui::Key::Num6 => *c == '6',
                egui::Key::Num7 => *c == '7',
                egui::Key::Num8 => *c == '8',
                egui::Key::Num9 => *c == '9',
                _ => false,
            },
            Key::Tab => matches!(key, egui::Key::Tab),
            Key::Enter => matches!(key, egui::Key::Enter),
            Key::Space => matches!(key, egui::Key::Space),
            Key::Backspace => matches!(key, egui::Key::Backspace),
            Key::Delete => matches!(key, egui::Key::Delete),
            Key::Insert => matches!(key, egui::Key::Insert),
            Key::Home => matches!(key, egui::Key::Home),
            Key::End => matches!(key, egui::Key::End),
            Key::PageUp => matches!(key, egui::Key::PageUp),
            Key::PageDown => matches!(key, egui::Key::PageDown),
            Key::Escape => matches!(key, egui::Key::Escape),
            Key::ArrowUp => matches!(key, egui::Key::ArrowUp),
            Key::ArrowDown => matches!(key, egui::Key::ArrowDown),
            Key::ArrowLeft => matches!(key, egui::Key::ArrowLeft),
            Key::ArrowRight => matches!(key, egui::Key::ArrowRight),
            Key::F1 => matches!(key, egui::Key::F1),
            Key::F2 => matches!(key, egui::Key::F2),
            Key::F3 => matches!(key, egui::Key::F3),
            Key::F4 => matches!(key, egui::Key::F4),
            Key::F5 => matches!(key, egui::Key::F5),
            Key::F6 => matches!(key, egui::Key::F6),
            Key::F7 => matches!(key, egui::Key::F7),
            Key::F8 => matches!(key, egui::Key::F8),
            Key::F9 => matches!(key, egui::Key::F9),
            Key::F10 => matches!(key, egui::Key::F10),
            Key::F11 => matches!(key, egui::Key::F11),
            Key::F12 => matches!(key, egui::Key::F12),
        };

        let modifiers_match = self.modifiers.ctrl == modifiers.ctrl
            && self.modifiers.alt == modifiers.alt
            && self.modifiers.shift == modifiers.shift
            && (self.modifiers.cmd == modifiers.command || self.modifiers.cmd == modifiers.ctrl);

        key_matches && modifiers_match
    }
}

pub struct ShortcutManager {
    shortcuts: HashMap<ShortcutAction, Shortcut>,
    action_by_key: HashMap<(Key, Modifiers), ShortcutAction>,
}

impl Default for ShortcutManager {
    fn default() -> Self {
        let mut manager = Self::new();
        manager.load_defaults();
        manager
    }
}

impl ShortcutManager {
    pub fn new() -> Self {
        Self {
            shortcuts: HashMap::new(),
            action_by_key: HashMap::new(),
        }
    }

    pub fn load_defaults(&mut self) {
        // File operations
        self.register_shortcut(
            Shortcut::from_string("Ctrl+N", ShortcutAction::NewProject).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+O", ShortcutAction::OpenProject).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+S", ShortcutAction::SaveProject).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+Shift+S", ShortcutAction::SaveProjectAs).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+E", ShortcutAction::ExportProject).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+W", ShortcutAction::CloseProject).unwrap(),
        );

        // Edit operations
        self.register_shortcut(Shortcut::from_string("Ctrl+Z", ShortcutAction::Undo).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+Y", ShortcutAction::Redo).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+X", ShortcutAction::Cut).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+C", ShortcutAction::Copy).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+V", ShortcutAction::Paste).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+A", ShortcutAction::SelectAll).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+F", ShortcutAction::Find).unwrap());
        self.register_shortcut(Shortcut::from_string("F3", ShortcutAction::FindNext).unwrap());
        self.register_shortcut(
            Shortcut::from_string("Shift+F3", ShortcutAction::FindPrevious).unwrap(),
        );
        self.register_shortcut(Shortcut::from_string("Ctrl+H", ShortcutAction::Replace).unwrap());

        // View operations
        self.register_shortcut(
            Shortcut::from_string("Ctrl+B", ShortcutAction::ToggleSidebar).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+T", ShortcutAction::ToggleToolbar).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("F11", ShortcutAction::ToggleFullscreen).unwrap(),
        );
        self.register_shortcut(Shortcut::from_string("Ctrl+Plus", ShortcutAction::ZoomIn).unwrap());
        self.register_shortcut(
            Shortcut::from_string("Ctrl+Minus", ShortcutAction::ZoomOut).unwrap(),
        );
        self.register_shortcut(Shortcut::from_string("Ctrl+0", ShortcutAction::ZoomReset).unwrap());

        // Writing operations
        self.register_shortcut(
            Shortcut::from_string("Ctrl+N", ShortcutAction::NewChapter).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+D", ShortcutAction::DeleteChapter).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+PageDown", ShortcutAction::NextChapter).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("Ctrl+PageUp", ShortcutAction::PreviousChapter).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("F8", ShortcutAction::ToggleTypewriterMode).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("F9", ShortcutAction::ToggleDistractionFreeMode).unwrap(),
        );
        self.register_shortcut(
            Shortcut::from_string("F10", ShortcutAction::ToggleHemingwayMode).unwrap(),
        );

        // Text formatting
        self.register_shortcut(Shortcut::from_string("Ctrl+B", ShortcutAction::Bold).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+I", ShortcutAction::Italic).unwrap());
        self.register_shortcut(Shortcut::from_string("Ctrl+U", ShortcutAction::Underline).unwrap());

        // Navigation
        self.register_shortcut(
            Shortcut::from_string("Ctrl+G", ShortcutAction::GoToChapter).unwrap(),
        );
        self.register_shortcut(Shortcut::from_string("Ctrl+L", ShortcutAction::GoToLine).unwrap());

        // Tools
        self.register_shortcut(Shortcut::from_string("F7", ShortcutAction::SpellCheck).unwrap());
        self.register_shortcut(
            Shortcut::from_string("Ctrl+Shift+C", ShortcutAction::WordCount).unwrap(),
        );

        // Help
        self.register_shortcut(Shortcut::from_string("F1", ShortcutAction::Help).unwrap());
        self.register_shortcut(
            Shortcut::from_string("Ctrl+F1", ShortcutAction::KeyboardShortcuts).unwrap(),
        );
    }

    pub fn register_shortcut(&mut self, shortcut: Shortcut) {
        // Remove any existing shortcut for this action
        if let Some(old_shortcut) = self.shortcuts.remove(&shortcut.action) {
            self.action_by_key
                .remove(&(old_shortcut.key, old_shortcut.modifiers));
        }

        // Remove any existing action for this key combination
        if let Some(old_action) = self
            .action_by_key
            .remove(&(shortcut.key.clone(), shortcut.modifiers.clone()))
        {
            self.shortcuts.remove(&old_action);
        }

        // Add the new shortcut
        let action = shortcut.action.clone();
        self.action_by_key.insert(
            (shortcut.key.clone(), shortcut.modifiers.clone()),
            action.clone(),
        );
        self.shortcuts.insert(action, shortcut.clone());
    }

    pub fn get_shortcut(&self, action: &ShortcutAction) -> Option<&Shortcut> {
        self.shortcuts.get(action)
    }

    pub fn get_action(
        &self,
        key: &egui::Key,
        modifiers: &egui::Modifiers,
    ) -> Option<&ShortcutAction> {
        // Convert egui::Key to our Key type
        let our_key = match key {
            egui::Key::A => Key::Character('A'),
            egui::Key::B => Key::Character('B'),
            egui::Key::C => Key::Character('C'),
            egui::Key::D => Key::Character('D'),
            egui::Key::E => Key::Character('E'),
            egui::Key::F => Key::Character('F'),
            egui::Key::G => Key::Character('G'),
            egui::Key::H => Key::Character('H'),
            egui::Key::I => Key::Character('I'),
            egui::Key::J => Key::Character('J'),
            egui::Key::K => Key::Character('K'),
            egui::Key::L => Key::Character('L'),
            egui::Key::M => Key::Character('M'),
            egui::Key::N => Key::Character('N'),
            egui::Key::O => Key::Character('O'),
            egui::Key::P => Key::Character('P'),
            egui::Key::Q => Key::Character('Q'),
            egui::Key::R => Key::Character('R'),
            egui::Key::S => Key::Character('S'),
            egui::Key::T => Key::Character('T'),
            egui::Key::U => Key::Character('U'),
            egui::Key::V => Key::Character('V'),
            egui::Key::W => Key::Character('W'),
            egui::Key::X => Key::Character('X'),
            egui::Key::Y => Key::Character('Y'),
            egui::Key::Z => Key::Character('Z'),
            egui::Key::Num0 => Key::Character('0'),
            egui::Key::Num1 => Key::Character('1'),
            egui::Key::Num2 => Key::Character('2'),
            egui::Key::Num3 => Key::Character('3'),
            egui::Key::Num4 => Key::Character('4'),
            egui::Key::Num5 => Key::Character('5'),
            egui::Key::Num6 => Key::Character('6'),
            egui::Key::Num7 => Key::Character('7'),
            egui::Key::Num8 => Key::Character('8'),
            egui::Key::Num9 => Key::Character('9'),
            egui::Key::Tab => Key::Tab,
            egui::Key::Enter => Key::Enter,
            egui::Key::Space => Key::Space,
            egui::Key::Backspace => Key::Backspace,
            egui::Key::Delete => Key::Delete,
            egui::Key::Insert => Key::Insert,
            egui::Key::Home => Key::Home,
            egui::Key::End => Key::End,
            egui::Key::PageUp => Key::PageUp,
            egui::Key::PageDown => Key::PageDown,
            egui::Key::Escape => Key::Escape,
            egui::Key::ArrowUp => Key::ArrowUp,
            egui::Key::ArrowDown => Key::ArrowDown,
            egui::Key::ArrowLeft => Key::ArrowLeft,
            egui::Key::ArrowRight => Key::ArrowRight,
            egui::Key::F1 => Key::F1,
            egui::Key::F2 => Key::F2,
            egui::Key::F3 => Key::F3,
            egui::Key::F4 => Key::F4,
            egui::Key::F5 => Key::F5,
            egui::Key::F6 => Key::F6,
            egui::Key::F7 => Key::F7,
            egui::Key::F8 => Key::F8,
            egui::Key::F9 => Key::F9,
            egui::Key::F10 => Key::F10,
            egui::Key::F11 => Key::F11,
            egui::Key::F12 => Key::F12,
            _ => return None,
        };

        let our_modifiers = Modifiers {
            ctrl: modifiers.ctrl,
            alt: modifiers.alt,
            shift: modifiers.shift,
            cmd: modifiers.command,
        };

        self.action_by_key.get(&(our_key, our_modifiers))
    }

    pub fn get_all_shortcuts(&self) -> Vec<&Shortcut> {
        self.shortcuts.values().collect()
    }

    pub fn remove_shortcut(&mut self, action: &ShortcutAction) {
        if let Some(shortcut) = self.shortcuts.remove(action) {
            self.action_by_key
                .remove(&(shortcut.key, shortcut.modifiers));
        }
    }

    pub fn clear_all(&mut self) {
        self.shortcuts.clear();
        self.action_by_key.clear();
    }
}

pub struct KeyboardShortcutDialog {
    pub visible: bool,
    pub manager: ShortcutManager,
    pub selected_action: Option<ShortcutAction>,
    pub editing_shortcut: bool,
    pub temp_shortcut: Option<Shortcut>,
    pub conflict_message: Option<String>,
}

impl Default for KeyboardShortcutDialog {
    fn default() -> Self {
        Self {
            visible: false,
            manager: ShortcutManager::new(),
            selected_action: None,
            editing_shortcut: false,
            temp_shortcut: None,
            conflict_message: None,
        }
    }
}

impl KeyboardShortcutDialog {
    pub fn new() -> Self {
        let mut dialog = Self::default();
        dialog.manager.load_defaults();
        dialog
    }

    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        if !self.visible {
            return false;
        }

        let mut manager_changed = false;
        let mut open = true;
        let mut local_selected_action = self.selected_action.clone();
        let mut local_editing_shortcut = self.editing_shortcut;
        let mut local_conflict_message = self.conflict_message.clone();

        egui::Window::new("Keyboard Shortcuts")
            .default_width(700.0)
            .default_height(500.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Keyboard Shortcuts");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new("Reset to Defaults").small())
                            .clicked()
                        {
                            self.manager.clear_all();
                            self.manager.load_defaults();
                            manager_changed = true;
                        }
                    });
                });

                ui.separator();

                // Shortcuts table
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.show_shortcuts_table(
                        ui,
                        &mut local_selected_action,
                        &mut local_editing_shortcut,
                        &mut local_conflict_message,
                    );
                });

                ui.separator();

                // Edit section
                if local_selected_action.is_some() {
                    let action = local_selected_action.as_ref().unwrap().clone();
                    ui.group(|ui| {
                        ui.heading(format!("Editing: {:?}", action));

                        if let Some(shortcut) = self.manager.get_shortcut(&action) {
                            ui.label(format!("Current: {}", shortcut.to_string()));
                        }

                        if local_editing_shortcut {
                            ui.label("Press new shortcut combination...");

                            // This would need to be handled in the main event loop
                            if ui.button("Cancel").clicked() {
                                local_editing_shortcut = false;
                                self.temp_shortcut = None;
                                local_conflict_message = None;
                            }
                        } else {
                            if ui.button("Change Shortcut").clicked() {
                                local_editing_shortcut = true;
                            }

                            if ui.button("Remove").clicked() {
                                self.manager.remove_shortcut(&action);
                                manager_changed = true;
                                local_selected_action = None;
                            }
                        }

                        if let Some(message) = &local_conflict_message {
                            ui.label(egui::RichText::new(message).color(egui::Color32::RED));
                        }
                    });
                }

                ui.separator();

                // Buttons
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            open = false;
                        }
                    });
                });
            });

        self.visible = open;
        self.selected_action = local_selected_action;
        self.editing_shortcut = local_editing_shortcut;
        self.conflict_message = local_conflict_message;
        manager_changed
    }

    fn show_shortcuts_table(
        &mut self,
        ui: &mut egui::Ui,
        selected_action: &mut Option<ShortcutAction>,
        editing_shortcut: &mut bool,
        conflict_message: &mut Option<String>,
    ) {
        use std::collections::BTreeMap;

        // Group actions by category
        let mut categories: BTreeMap<&str, Vec<&ShortcutAction>> = BTreeMap::new();

        for action in self.shortcuts().keys() {
            let category = match action {
                ShortcutAction::NewProject
                | ShortcutAction::OpenProject
                | ShortcutAction::SaveProject
                | ShortcutAction::SaveProjectAs
                | ShortcutAction::ExportProject
                | ShortcutAction::CloseProject => "File",

                ShortcutAction::Undo
                | ShortcutAction::Redo
                | ShortcutAction::Cut
                | ShortcutAction::Copy
                | ShortcutAction::Paste
                | ShortcutAction::SelectAll
                | ShortcutAction::Find
                | ShortcutAction::FindNext
                | ShortcutAction::FindPrevious
                | ShortcutAction::Replace => "Edit",

                ShortcutAction::ToggleSidebar
                | ShortcutAction::ToggleToolbar
                | ShortcutAction::ToggleStatusBar
                | ShortcutAction::ToggleFullscreen
                | ShortcutAction::ZoomIn
                | ShortcutAction::ZoomOut
                | ShortcutAction::ZoomReset => "View",

                ShortcutAction::NewChapter
                | ShortcutAction::DeleteChapter
                | ShortcutAction::NextChapter
                | ShortcutAction::PreviousChapter
                | ShortcutAction::ToggleTypewriterMode
                | ShortcutAction::ToggleDistractionFreeMode
                | ShortcutAction::ToggleHemingwayMode => "Writing",

                ShortcutAction::Bold
                | ShortcutAction::Italic
                | ShortcutAction::Underline
                | ShortcutAction::Strikethrough
                | ShortcutAction::InsertLink
                | ShortcutAction::InsertImage => "Format",

                ShortcutAction::GoToChapter
                | ShortcutAction::GoToLine
                | ShortcutAction::GoToWord => "Navigation",

                ShortcutAction::AddCharacter
                | ShortcutAction::AddLocation
                | ShortcutAction::AddNote => "Research",

                ShortcutAction::SpellCheck
                | ShortcutAction::WordCount
                | ShortcutAction::Thesaurus => "Tools",

                ShortcutAction::About
                | ShortcutAction::Help
                | ShortcutAction::KeyboardShortcuts => "Help",
            };

            categories
                .entry(category)
                .or_insert_with(Vec::new)
                .push(action);
        }

        for (category, actions) in categories {
            ui.collapsing(category, |ui| {
                egui::Grid::new(format!("shortcuts_{}", category))
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.heading("Action");
                        ui.heading("Shortcut");
                        ui.end_row();

                        for action in actions {
                            let is_selected = *selected_action == Some(action.clone());

                            if ui
                                .selectable_label(is_selected, format!("{:?}", action))
                                .clicked()
                            {
                                *selected_action = Some(action.clone());
                                *editing_shortcut = false;
                                *conflict_message = None;
                            }

                            if let Some(shortcut) = self.manager.get_shortcut(action) {
                                ui.label(shortcut.to_string());
                            } else {
                                ui.label("None");
                            }
                            ui.end_row();
                        }
                    });
            });
        }
    }

    pub fn handle_key_input(&mut self, key: &egui::Key, modifiers: &egui::Modifiers) {
        if !self.editing_shortcut || self.selected_action.is_none() {
            return;
        }

        // Convert to our shortcut format
        if let Some(action) = self.manager.get_action(key, modifiers) {
            self.conflict_message = Some(format!("This shortcut is already used by: {:?}", action));
            return;
        }

        // Create new shortcut
        if let Some(selected_action) = &self.selected_action {
            let shortcut = match self.egui_to_shortcut(key, modifiers, selected_action.clone()) {
                Ok(s) => s,
                Err(e) => {
                    self.conflict_message = Some(e);
                    return;
                }
            };

            self.manager.register_shortcut(shortcut);
            self.editing_shortcut = false;
            self.conflict_message = None;
        }
    }

    fn egui_to_shortcut(
        &self,
        key: &egui::Key,
        modifiers: &egui::Modifiers,
        action: ShortcutAction,
    ) -> Result<Shortcut, String> {
        let key_str = match key {
            egui::Key::A => "A",
            egui::Key::B => "B",
            egui::Key::C => "C",
            egui::Key::D => "D",
            egui::Key::E => "E",
            egui::Key::F => "F",
            egui::Key::G => "G",
            egui::Key::H => "H",
            egui::Key::I => "I",
            egui::Key::J => "J",
            egui::Key::K => "K",
            egui::Key::L => "L",
            egui::Key::M => "M",
            egui::Key::N => "N",
            egui::Key::O => "O",
            egui::Key::P => "P",
            egui::Key::Q => "Q",
            egui::Key::R => "R",
            egui::Key::S => "S",
            egui::Key::T => "T",
            egui::Key::U => "U",
            egui::Key::V => "V",
            egui::Key::W => "W",
            egui::Key::X => "X",
            egui::Key::Y => "Y",
            egui::Key::Z => "Z",
            egui::Key::Num0 => "0",
            egui::Key::Num1 => "1",
            egui::Key::Num2 => "2",
            egui::Key::Num3 => "3",
            egui::Key::Num4 => "4",
            egui::Key::Num5 => "5",
            egui::Key::Num6 => "6",
            egui::Key::Num7 => "7",
            egui::Key::Num8 => "8",
            egui::Key::Num9 => "9",
            egui::Key::Tab => "Tab",
            egui::Key::Enter => "Enter",
            egui::Key::Space => "Space",
            egui::Key::Backspace => "Backspace",
            egui::Key::Delete => "Delete",
            egui::Key::Insert => "Insert",
            egui::Key::Home => "Home",
            egui::Key::End => "End",
            egui::Key::PageUp => "PageUp",
            egui::Key::PageDown => "PageDown",
            egui::Key::Escape => "Esc",
            egui::Key::ArrowUp => "Up",
            egui::Key::ArrowDown => "Down",
            egui::Key::ArrowLeft => "Left",
            egui::Key::ArrowRight => "Right",
            egui::Key::F1 => "F1",
            egui::Key::F2 => "F2",
            egui::Key::F3 => "F3",
            egui::Key::F4 => "F4",
            egui::Key::F5 => "F5",
            egui::Key::F6 => "F6",
            egui::Key::F7 => "F7",
            egui::Key::F8 => "F8",
            egui::Key::F9 => "F9",
            egui::Key::F10 => "F10",
            egui::Key::F11 => "F11",
            egui::Key::F12 => "F12",
            _ => return Err("Unsupported key".to_string()),
        };

        let mut parts = Vec::new();
        if modifiers.ctrl {
            parts.push("Ctrl");
        }
        if modifiers.alt {
            parts.push("Alt");
        }
        if modifiers.shift {
            parts.push("Shift");
        }
        if modifiers.command {
            parts.push("Cmd");
        }
        parts.push(key_str);

        Shortcut::from_string(&parts.join(" + "), action)
    }

    fn shortcuts(&self) -> &HashMap<ShortcutAction, Shortcut> {
        &self.manager.shortcuts
    }
}
