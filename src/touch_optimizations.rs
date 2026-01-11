use eframe::egui;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct TouchGesture {
    pub gesture_type: GestureType,
    pub start_pos: egui::Pos2,
    pub current_pos: egui::Pos2,
    pub start_time: Instant,
    pub touches: Vec<TouchPoint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GestureType {
    Tap,
    DoubleTap,
    LongPress,
    Pan,
    Pinch,
    Rotate,
    Swipe,
    TwoFingerTap,
    ThreeFingerTap,
}

#[derive(Clone, Debug)]
pub struct TouchPoint {
    pub id: u64,
    pub pos: egui::Pos2,
    pub pressure: Option<f32>,
    pub timestamp: Instant,
}

#[derive(Clone, Debug)]
pub struct TouchAction {
    pub action_type: TouchActionType,
    pub position: egui::Pos2,
    pub velocity: Option<egui::Vec2>,
    pub scale: Option<f32>,
    pub rotation: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TouchActionType {
    Tap(egui::Pos2),
    DoubleTap(egui::Pos2),
    LongPress(egui::Pos2),
    PanStart(egui::Pos2),
    PanUpdate(egui::Vec2),
    PanEnd(egui::Vec2),
    PinchStart(f32),
    PinchUpdate(f32),
    PinchEnd(f32),
    RotateStart(f32),
    RotateUpdate(f32),
    RotateEnd(f32),
    Swipe(egui::Vec2, SwipeDirection),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SwipeDirection {
    Left,
    Right,
    Up,
    Down,
}

pub struct TouchOptimizer {
    // Touch detection
    pub is_touch_device: bool,
    pub touch_scale: f32,
    pub spacing_scale: f32,
    
    // Gesture recognition
    pub gesture_recognizer: GestureRecognizer,
    
    // UI adaptations
    pub button_size: f32,
    pub min_touch_target: f32,
    pub spacing: f32,
    pub haptic_feedback: bool,
    
    // Touch-specific UI
    pub floating_toolbar: bool,
    pub gesture_hints: bool,
    pub touch_keyboard: bool,
    
    // Performance optimizations
    pub touch_coalescing: bool,
    pub reduced_animations: bool,
    pub simplified_graphics: bool,
}

impl Default for TouchOptimizer {
    fn default() -> Self {
        Self {
            is_touch_device: false,
            touch_scale: 1.5,
            spacing_scale: 1.3,
            gesture_recognizer: GestureRecognizer::new(),
            button_size: 48.0,
            min_touch_target: 44.0,
            spacing: 8.0,
            haptic_feedback: true,
            floating_toolbar: true,
            gesture_hints: true,
            touch_keyboard: false,
            touch_coalescing: true,
            reduced_animations: false,
            simplified_graphics: false,
        }
    }
}

impl TouchOptimizer {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn detect_touch_device(&mut self) {
        // In a real implementation, this would check system capabilities
        // For now, we'll assume it's touch-enabled
        self.is_touch_device = true;
    }
    
    pub fn configure_for_touch(&mut self) {
        if !self.is_touch_device {
            return;
        }
        
        self.button_size = 48.0 * self.touch_scale;
        self.min_touch_target = 44.0 * self.touch_scale;
        self.spacing = 8.0 * self.spacing_scale;
        self.floating_toolbar = true;
        self.gesture_hints = true;
        self.touch_coalescing = true;
    }
    
    pub fn configure_for_desktop(&mut self) {
        self.button_size = 32.0;
        self.min_touch_target = 32.0;
        self.spacing = 6.0;
        self.floating_toolbar = false;
        self.gesture_hints = false;
        self.touch_coalescing = false;
    }
    
    pub fn handle_touch_input(&mut self, ctx: &egui::Context) -> Vec<TouchAction> {
        if !self.is_touch_device {
            return Vec::new();
        }
        
        let mut actions = Vec::new();
        
        // Process touch events from egui
        // This is a simplified version - in reality, you'd need to hook into the input system
        for touch in &ctx.input(|i| i.touches.clone()) {
            let touch_point = TouchPoint {
                id: touch.id,
                pos: touch.pos,
                pressure: None,
                timestamp: Instant::now(),
            };
            
            actions.extend(self.gesture_recognizer.process_touch(touch_point));
        }
        
        actions
    }
    
    pub fn show_touch_ui(&mut self, ui: &mut egui::Ui) {
        if !self.is_touch_device {
            return;
        }
        
        // Touch-optimized button sizing
        ui.spacing_mut().button_padding = egui::Vec2::new(self.spacing, self.spacing);
        ui.spacing_mut().item_spacing = egui::Vec2::new(self.spacing, self.spacing);
        
        // Larger scroll bars for touch
        ui.visuals_mut().scroll_bar_width = 16.0;
        ui.visuals_mut().scroll_bar_inner_margin = 2.0;
        ui.visuals_mut().scroll_bar_outer_margin = 2.0;
    }
    
    pub fn create_touch_button(&self, text: &str, icon: Option<&str>) -> egui::Button {
        let button_text = match icon {
            Some(i) => format!("{} {}", i, text),
            None => text.to_string(),
        };
        
        let mut button = egui::Button::new(button_text)
            .min_size(egui::Vec2::new(self.min_touch_target, self.button_size));
        
        if self.is_touch_device {
            button = button.fill(Some(ui.visuals().widgets.inactive.bg_fill));
        }
        
        button
    }
    
    pub fn create_touch_toolbar(&self) -> TouchToolbar {
        TouchToolbar::new(self)
    }
}

pub struct GestureRecognizer {
    active_gestures: HashMap<u64, TouchGesture>,
    gesture_history: Vec<TouchGesture>,
    tap_threshold: Duration,
    long_press_threshold: Duration,
    pan_threshold: f32,
    pinch_threshold: f32,
}

impl Default for GestureRecognizer {
    fn default() -> Self {
        Self {
            active_gestures: HashMap::new(),
            gesture_history: Vec::new(),
            tap_threshold: Duration::from_millis(200),
            long_press_threshold: Duration::from_millis(500),
            pan_threshold: 10.0,
            pinch_threshold: 20.0,
        }
    }
}

impl GestureRecognizer {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn process_touch(&mut self, touch: TouchPoint) -> Vec<TouchAction> {
        let mut actions = Vec::new();
        
        match self.active_gestures.get_mut(&touch.id) {
            Some(gesture) => {
                // Update existing gesture
                gesture.current_pos = touch.pos;
                gesture.touches.push(touch.clone());
                
                actions.extend(self.update_gesture(gesture));
            }
            None => {
                // Start new gesture
                let gesture = TouchGesture {
                    gesture_type: GestureType::Tap,
                    start_pos: touch.pos,
                    current_pos: touch.pos,
                    start_time: touch.timestamp,
                    touches: vec![touch],
                };
                
                self.active_gestures.insert(touch.id, gesture);
            }
        }
        
        actions
    }
    
    fn update_gesture(&mut self, gesture: &mut TouchGesture) -> Vec<TouchAction> {
        let mut actions = Vec::new();
        let now = Instant::now();
        let elapsed = now.duration_since(gesture.start_time);
        let distance = gesture.current_pos.distance(gesture.start_pos);
        
        match gesture.gesture_type {
            GestureType::Tap => {
                if elapsed > self.long_press_threshold && distance < self.pan_threshold {
                    gesture.gesture_type = GestureType::LongPress;
                    actions.push(TouchAction {
                        action_type: TouchActionType::LongPress(gesture.current_pos),
                        position: gesture.current_pos,
                        velocity: None,
                        scale: None,
                        rotation: None,
                    });
                } else if distance > self.pan_threshold {
                    gesture.gesture_type = GestureType::Pan;
                    actions.push(TouchAction {
                        action_type: TouchActionType::PanStart(gesture.start_pos),
                        position: gesture.start_pos,
                        velocity: None,
                        scale: None,
                        rotation: None,
                    });
                }
            }
            GestureType::Pan => {
                let delta = gesture.current_pos - gesture.touches[gesture.touches.len() - 2].pos;
                actions.push(TouchAction {
                    action_type: TouchActionType::PanUpdate(delta),
                    position: gesture.current_pos,
                    velocity: Some(delta),
                    scale: None,
                    rotation: None,
                });
            }
            _ => {}
        }
        
        actions
    }
    
    pub fn end_gesture(&mut self, touch_id: u64) -> Vec<TouchAction> {
        let mut actions = Vec::new();
        
        if let Some(mut gesture) = self.active_gestures.remove(&touch_id) {
            let elapsed = Instant::now().duration_since(gesture.start_time);
            let distance = gesture.current_pos.distance(gesture.start_pos);
            
            match gesture.gesture_type {
                GestureType::Tap if elapsed < self.tap_threshold && distance < self.pan_threshold => {
                    actions.push(TouchAction {
                        action_type: TouchActionType::Tap(gesture.current_pos),
                        position: gesture.current_pos,
                        velocity: None,
                        scale: None,
                        rotation: None,
                    });
                }
                GestureType::Pan => {
                    if let Some(last_touch) = gesture.touches.last() {
                        let velocity = gesture.current_pos - last_touch.pos;
                        actions.push(TouchAction {
                            action_type: TouchActionType::PanEnd(velocity),
                            position: gesture.current_pos,
                            velocity: Some(velocity),
                            scale: None,
                            rotation: None,
                        });
                    }
                }
                _ => {}
            }
            
            self.gesture_history.push(gesture);
        }
        
        actions
    }
}

pub struct TouchToolbar {
    visible: bool,
    position: egui::Pos2,
    buttons: Vec<ToolbarButton>,
    selected_tool: Option<String>,
    optimizer: TouchOptimizer,
}

#[derive(Clone, Debug)]
pub struct ToolbarButton {
    pub id: String,
    pub icon: String,
    pub label: String,
    pub action: TouchToolbarAction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TouchToolbarAction {
    NewProject,
    OpenProject,
    SaveProject,
    Undo,
    Redo,
    Find,
    Bold,
    Italic,
    Underline,
    AddChapter,
    AddCharacter,
    AddLocation,
    ZoomIn,
    ZoomOut,
    ToggleView(String),
}

impl TouchToolbar {
    pub fn new(optimizer: &TouchOptimizer) -> Self {
        let buttons = vec![
            ToolbarButton {
                id: "new".to_string(),
                icon: "📄".to_string(),
                label: "New".to_string(),
                action: TouchToolbarAction::NewProject,
            },
            ToolbarButton {
                id: "open".to_string(),
                icon: "📁".to_string(),
                label: "Open".to_string(),
                action: TouchToolbarAction::OpenProject,
            },
            ToolbarButton {
                id: "save".to_string(),
                icon: "💾".to_string(),
                label: "Save".to_string(),
                action: TouchToolbarAction::SaveProject,
            },
            ToolbarButton {
                id: "undo".to_string(),
                icon: "↶".to_string(),
                label: "Undo".to_string(),
                action: TouchToolbarAction::Undo,
            },
            ToolbarButton {
                id: "redo".to_string(),
                icon: "↷".to_string(),
                label: "Redo".to_string(),
                action: TouchToolbarAction::Redo,
            },
            ToolbarButton {
                id: "find".to_string(),
                icon: "🔍".to_string(),
                label: "Find".to_string(),
                action: TouchToolbarAction::Find,
            },
            ToolbarButton {
                id: "bold".to_string(),
                icon: "**B**".to_string(),
                label: "Bold".to_string(),
                action: TouchToolbarAction::Bold,
            },
            ToolbarButton {
                id: "italic".to_string(),
                icon: "*I*".to_string(),
                label: "Italic".to_string(),
                action: TouchToolbarAction::Italic,
            },
            ToolbarButton {
                id: "underline".to_string(),
                icon: "_U_".to_string(),
                label: "Underline".to_string(),
                action: TouchToolbarAction::Underline,
            },
            ToolbarButton {
                id: "add_chapter".to_string(),
                icon: "📝".to_string(),
                label: "Chapter".to_string(),
                action: TouchToolbarAction::AddChapter,
            },
            ToolbarButton {
                id: "add_character".to_string(),
                icon: "👤".to_string(),
                label: "Character".to_string(),
                action: TouchToolbarAction::AddCharacter,
            },
            ToolbarButton {
                id: "add_location".to_string(),
                icon: "📍".to_string(),
                label: "Location".to_string(),
                action: TouchToolbarAction::AddLocation,
            },
            ToolbarButton {
                id: "zoom_in".to_string(),
                icon: "🔍+".to_string(),
                label: "Zoom In".to_string(),
                action: TouchToolbarAction::ZoomIn,
            },
            ToolbarButton {
                id: "zoom_out".to_string(),
                icon: "🔍-".to_string(),
                label: "Zoom Out".to_string(),
                action: TouchToolbarAction::ZoomOut,
            },
        ];
        
        Self {
            visible: true,
            position: egui::Pos2::new(100.0, 100.0),
            buttons,
            selected_tool: None,
            optimizer: optimizer.clone(),
        }
    }
    
    pub fn show(&mut self, ctx: &egui::Context) -> Vec<TouchToolbarAction> {
        let mut actions = Vec::new();
        
        if !self.visible {
            return actions;
        }
        
        egui::Window::new("Touch Toolbar")
            .open(&mut self.visible)
            .collapsible(false)
            .resizable(false)
            .default_pos(self.position)
            .default_width(400.0)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for button in &self.buttons {
                        let is_selected = self.selected_tool.as_ref() == Some(&button.id);
                        
                        let button_text = if button.label.is_empty() {
                            button.icon.clone()
                        } else {
                            format!("{}\n{}", button.icon, button.label)
                        };
                        
                        let mut btn = egui::Button::new(button_text)
                            .min_size(egui::Vec2::new(
                                self.optimizer.min_touch_target,
                                self.optimizer.button_size
                            ));
                        
                        if is_selected {
                            btn = btn.fill(Some(ui.visuals().widgets.active.bg_fill));
                        }
                        
                        if ui.add(btn).clicked() {
                            self.selected_tool = Some(button.id.clone());
                            actions.push(button.action.clone());
                        }
                    }
                });
                
                ui.separator();
                
                // View switcher
                ui.horizontal(|ui| {
                    if ui.add(self.optimizer.create_touch_button("🎨", Some("Plot"))).clicked() {
                        actions.push(TouchToolbarAction::ToggleView("plot".to_string()));
                    }
                    
                    if ui.add(self.optimizer.create_touch_button("📝", Some("Write"))).clicked() {
                        actions.push(TouchToolbarAction::ToggleView("writing".to_string()));
                    }
                    
                    if ui.add(self.optimizer.create_touch_button("📚", Some("Research"))).clicked() {
                        actions.push(TouchToolbarAction::ToggleView("research".to_string()));
                    }
                });
            });
        
        actions
    }
    
    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }
}

pub struct TouchKeyboard {
    visible: bool,
    layout: KeyboardLayout,
    auto_capitalize: bool,
    auto_correct: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyboardLayout {
    Standard,
    Compact,
    Numbers,
    Symbols,
}

impl Default for TouchKeyboard {
    fn default() -> Self {
        Self {
            visible: false,
            layout: KeyboardLayout::Standard,
            auto_capitalize: true,
            auto_correct: true,
        }
    }
}

impl TouchKeyboard {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String> {
        if !self.visible {
            return None;
        }
        
        let mut input = None;
        
        ui.separator();
        ui.horizontal(|ui| {
            // Basic keyboard layout
            let keys = match self.layout {
                KeyboardLayout::Standard => vec![
                    "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P",
                    "A", "S", "D", "F", "G", "H", "J", "K", "L",
                    "Z", "X", "C", "V", "B", "N", "M",
                ],
                KeyboardLayout::Numbers => vec![
                    "1", "2", "3", "4", "5", "6", "7", "8", "9", "0",
                ],
                _ => vec![],
            };
            
            for key in keys {
                if ui.button(key).clicked() {
                    input = Some(key.to_string());
                }
            }
            
            if ui.button("Space").clicked() {
                input = Some(" ".to_string());
            }
            
            if ui.button("⌫").clicked() {
                input = Some("backspace".to_string());
            }
            
            if ui.button("123").clicked() {
                self.layout = KeyboardLayout::Numbers;
            }
            
            if self.layout != KeyboardLayout::Standard {
                if ui.button("ABC").clicked() {
                    self.layout = KeyboardLayout::Standard;
                }
            }
        });
        
        input
    }
    
    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }
}

pub struct HapticFeedback {
    enabled: bool,
    intensity: f32,
}

impl Default for HapticFeedback {
    fn default() -> Self {
        Self {
            enabled: true,
            intensity: 0.5,
        }
    }
}

impl HapticFeedback {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn tap(&self) {
        if self.enabled {
            // Platform-specific haptic feedback implementation
            // This would integrate with system haptic APIs
        }
    }
    
    pub fn long_press(&self) {
        if self.enabled {
            // Longer haptic feedback for long press
        }
    }
    
    pub fn error(&self) {
        if self.enabled {
            // Error haptic pattern
        }
    }
}