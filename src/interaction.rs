use egui::{Pos2, Vec2, PointerButton, Key, Modifiers, Rect};
use uuid::Uuid;
use std::time::{Duration, Instant};

/// Actions that can be performed based on user input
#[derive(Debug, Clone)]
pub enum InteractionAction {
    SelectNode(Uuid),
    SelectNodes(Vec<Uuid>),
    DeselectAll,
    StartDrag(Uuid, Pos2),
    UpdateDrag(Uuid, Pos2),
    EndDrag(Uuid, Pos2),
    CreateNode(Pos2),
    OpenNodeDetail(Uuid),
    CreateConnection(Uuid, Uuid),
    DeleteNode(Uuid),
    PanCanvas(Vec2),
    ZoomCanvas(f32, Pos2),
    ShowContextMenu(Pos2, ContextMenuType),
    StartMultiSelect(Pos2),
    UpdateMultiSelect(Pos2),
    EndMultiSelect,
}

/// Context menu types
#[derive(Debug, Clone)]
pub enum ContextMenuType {
    Node(Uuid),
    Connection(Uuid),
    Canvas,
}

/// Selection state
#[derive(Debug, Clone)]
pub struct SelectionState {
    pub selected_nodes: Vec<Uuid>,
    pub primary_selection: Option<Uuid>,
}

/// Click state for detecting single vs double clicks
#[derive(Debug)]
struct ClickState {
    last_click_time: Option<Instant>,
    last_click_pos: Option<Pos2>,
    click_count: u32,
}

/// Multi-select drag state
#[derive(Debug)]
struct MultiSelectState {
    start_pos: Pos2,
    current_pos: Pos2,
    is_active: bool,
}

/// Advanced interaction handler for canvas operations
pub struct InteractionHandler {
    pub selection: SelectionState,
    pub dragged_node: Option<Uuid>,
    pub drag_start_pos: Option<Pos2>,
    pub connection_start: Option<Uuid>,
    pub pan_offset: Vec2,
    pub zoom_level: f32,
    pub last_mouse_pos: Option<Pos2>,

    // New state management
    click_state: ClickState,
    multi_select: MultiSelectState,
    context_menu_active: bool,

    // Drag initiation state
    potential_drag_node: Option<Uuid>,
    potential_drag_start: Option<Pos2>,
    potential_drag_time: Option<Instant>,
}

impl InteractionHandler {
    pub fn new() -> Self {
        Self {
            selection: SelectionState {
                selected_nodes: Vec::new(),
                primary_selection: None,
            },
            dragged_node: None,
            drag_start_pos: None,
            connection_start: None,
            pan_offset: Vec2::ZERO,
            zoom_level: 1.0,
            last_mouse_pos: None,
            click_state: ClickState {
                last_click_time: None,
                last_click_pos: None,
                click_count: 0,
            },
            multi_select: MultiSelectState {
                start_pos: Pos2::ZERO,
                current_pos: Pos2::ZERO,
                is_active: false,
            },
            context_menu_active: false,
            potential_drag_node: None,
            potential_drag_start: None,
            potential_drag_time: None,
        }
    }

    /// Handle input and return a list of actions to perform
    pub fn handle_input(&mut self, ctx: &egui::Context, chapters: &[crate::chapter::Chapter]) -> Vec<InteractionAction> {
        let pointer = ctx.input(|i| i.pointer.clone());
        let current_pos = pointer.hover_pos().unwrap_or(Pos2::ZERO);
        self.handle_input_with_mouse(ctx, chapters, Some(current_pos))
    }

    /// Handle input with a specific mouse position (for scrollable areas)
    pub fn handle_input_with_mouse(&mut self, ctx: &egui::Context, chapters: &[crate::chapter::Chapter], mouse_pos: Option<Pos2>) -> Vec<InteractionAction> {
        let mut actions = Vec::new();
        let current_pos = mouse_pos.unwrap_or(Pos2::ZERO);
        let now = Instant::now();

        // Handle mouse input
        let pointer = ctx.input(|i| i.pointer.clone());

        // Handle mouse wheel for zooming
        let scroll_delta = ctx.input(|i| i.scroll_delta);
        if scroll_delta.y != 0.0 {
            let zoom_factor = if scroll_delta.y > 0.0 { 1.1 } else { 0.9 };
            self.zoom_level *= zoom_factor;
            self.zoom_level = self.zoom_level.clamp(0.1, 5.0);
            actions.push(InteractionAction::ZoomCanvas(self.zoom_level, current_pos));
        }

        // Handle primary mouse button (left click)
        if pointer.primary_pressed() {
            self.handle_primary_pressed(&pointer, current_pos, chapters, &mut actions, now);
        }

        // Handle primary mouse button release
        if pointer.primary_released() {
            self.handle_primary_released(&pointer, current_pos, &mut actions);
        }

        // Check for drag initiation when mouse moves while button is held
        if pointer.primary_down() && self.potential_drag_node.is_some() && self.dragged_node.is_none() {
            let world_pos = self.screen_to_world(current_pos);
            if let (Some(drag_node), Some(drag_start), Some(drag_time)) = (self.potential_drag_node, self.potential_drag_start, self.potential_drag_time) {
                let distance = (world_pos - drag_start).length();
                let time_elapsed = now.duration_since(drag_time).as_millis();

                // Start drag if mouse moved more than 5 pixels or held for more than 200ms
                if distance > 5.0 || time_elapsed > 200 {
                    actions.push(InteractionAction::StartDrag(drag_node, drag_start));
                    self.dragged_node = Some(drag_node);
                    self.drag_start_pos = Some(drag_start);
                    // Clear potential drag state
                    self.potential_drag_node = None;
                    self.potential_drag_start = None;
                    self.potential_drag_time = None;
                }
            }
        }

        // Handle dragging
        if pointer.primary_down() && self.dragged_node.is_some() {
            if let Some(dragged_id) = self.dragged_node {
                actions.push(InteractionAction::UpdateDrag(dragged_id, self.screen_to_world(current_pos)));
            }
        }

        // Handle multi-select drag
        if self.multi_select.is_active {
            self.multi_select.current_pos = current_pos;
            actions.push(InteractionAction::UpdateMultiSelect(current_pos));
        }

        // Handle right-click for context menu
        if pointer.secondary_pressed() {
            self.handle_right_click(current_pos, chapters, &mut actions);
        }

        // Handle middle mouse button for panning
        if pointer.middle_down() {
            if let Some(last_pos) = self.last_mouse_pos {
                let delta = current_pos - last_pos;
                self.pan_offset += delta;
                actions.push(InteractionAction::PanCanvas(self.pan_offset));
            }
        }

        // Handle keyboard input
        self.handle_keyboard_input(ctx, &mut actions);

        self.last_mouse_pos = Some(current_pos);

        actions
    }

    /// Handle primary mouse button press with click timing detection
    fn handle_primary_pressed(&mut self, pointer: &egui::PointerState, current_pos: Pos2, chapters: &[crate::chapter::Chapter], actions: &mut Vec<InteractionAction>, now: Instant) {
        let world_pos = self.screen_to_world(current_pos);

        // Find node under cursor
        let clicked_node = self.get_node_at_position(world_pos, chapters);

        if let Some(node_id) = clicked_node {
            if self.is_double_click(current_pos, now) {
                // Double-click on node: open detail view
                actions.push(InteractionAction::OpenNodeDetail(node_id));
            } else {
                // Single-click on node: select it (don't start drag yet)
                self.select_node(node_id, actions);
                // Store potential drag start info, but don't start drag until mouse moves
                self.potential_drag_node = Some(node_id);
                self.potential_drag_start = Some(world_pos);
                self.potential_drag_time = Some(now);
            }
        } else {
            // Click in empty space
            if self.is_double_click(current_pos, now) {
                // Double-click empty space: create new node
                actions.push(InteractionAction::CreateNode(world_pos));
            } else {
                // Single-click empty space: start multi-select or deselect
                self.start_multi_select(world_pos, actions);
            }
        }
    }

    /// Handle primary mouse button release
    fn handle_primary_released(&mut self, pointer: &egui::PointerState, current_pos: Pos2, actions: &mut Vec<InteractionAction>) {
        let world_pos = self.screen_to_world(current_pos);

        // End drag operation
        if let Some(dragged_id) = self.dragged_node {
            actions.push(InteractionAction::EndDrag(dragged_id, world_pos));
            self.dragged_node = None;
            self.drag_start_pos = None;
        }

        // Clear potential drag state (if no drag was started)
        self.potential_drag_node = None;
        self.potential_drag_start = None;
        self.potential_drag_time = None;

        // End multi-select
        if self.multi_select.is_active {
            self.end_multi_select(actions);
        }
    }

    /// Handle right-click for context menus
    fn handle_right_click(&mut self, current_pos: Pos2, chapters: &[crate::chapter::Chapter], actions: &mut Vec<InteractionAction>) {
        let world_pos = self.screen_to_world(current_pos);
        let clicked_node = self.get_node_at_position(world_pos, chapters);

        if let Some(node_id) = clicked_node {
            actions.push(InteractionAction::ShowContextMenu(current_pos, ContextMenuType::Node(node_id)));
        } else {
            actions.push(InteractionAction::ShowContextMenu(current_pos, ContextMenuType::Canvas));
        }
    }

    /// Handle keyboard input
    fn handle_keyboard_input(&mut self, ctx: &egui::Context, actions: &mut Vec<InteractionAction>) {
        ctx.input(|i| {
            // Delete key
            if i.key_pressed(Key::Delete) {
                for &node_id in &self.selection.selected_nodes.clone() {
                    actions.push(InteractionAction::DeleteNode(node_id));
                }
            }

            // Escape key
            if i.key_pressed(Key::Escape) {
                actions.push(InteractionAction::DeselectAll);
                self.selection.selected_nodes.clear();
                self.selection.primary_selection = None;
            }

            // Ctrl+A: Select all
            if i.key_pressed(Key::A) && i.modifiers.ctrl {
                // This would need access to all chapters - we'll handle this in main.rs
            }
        });
    }

    /// Check if this is a double-click
    fn is_double_click(&mut self, pos: Pos2, now: Instant) -> bool {
        const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(300);
        const DOUBLE_CLICK_DISTANCE: f32 = 10.0;

        if let (Some(last_time), Some(last_pos)) = (self.click_state.last_click_time, self.click_state.last_click_pos) {
            let time_diff = now.duration_since(last_time);
            let distance = (pos - last_pos).length();

            if time_diff <= DOUBLE_CLICK_TIME && distance <= DOUBLE_CLICK_DISTANCE {
                self.click_state.click_count = 0;
                self.click_state.last_click_time = None;
                self.click_state.last_click_pos = None;
                return true;
            }
        }

        // Single click - record for potential double-click
        self.click_state.last_click_time = Some(now);
        self.click_state.last_click_pos = Some(pos);
        false
    }

    /// Select a single node
    fn select_node(&mut self, node_id: Uuid, actions: &mut Vec<InteractionAction>) {
        if !self.selection.selected_nodes.contains(&node_id) {
            self.selection.selected_nodes.clear();
            self.selection.selected_nodes.push(node_id);
            self.selection.primary_selection = Some(node_id);
            actions.push(InteractionAction::SelectNode(node_id));
        }
    }

    /// Start multi-select operation
    fn start_multi_select(&mut self, pos: Pos2, actions: &mut Vec<InteractionAction>) {
        self.multi_select.start_pos = pos;
        self.multi_select.current_pos = pos;
        self.multi_select.is_active = true;
        actions.push(InteractionAction::StartMultiSelect(pos));
        actions.push(InteractionAction::DeselectAll);
        self.selection.selected_nodes.clear();
        self.selection.primary_selection = None;
    }

    /// End multi-select operation
    fn end_multi_select(&mut self, actions: &mut Vec<InteractionAction>) {
        self.multi_select.is_active = false;
        actions.push(InteractionAction::EndMultiSelect);
    }

    /// Check if a point is over a node
    pub fn get_node_at_position(&self, pos: Pos2, chapters: &[crate::chapter::Chapter]) -> Option<Uuid> {
        for chapter in chapters {
            let node_center = chapter.position.to_pos2();
            let node_radius = chapter.size.x / 2.0;
            let distance = (pos - node_center).length();

            if distance <= node_radius {
                return Some(chapter.id);
            }
        }
        None
    }

    /// Get the world position from screen position (accounting for pan/zoom)
    pub fn screen_to_world(&self, screen_pos: Pos2) -> Pos2 {
        (screen_pos - self.pan_offset) / self.zoom_level
    }

    /// Get the screen position from world position (accounting for pan/zoom)
    pub fn world_to_screen(&self, world_pos: Pos2) -> Pos2 {
        world_pos * self.zoom_level + self.pan_offset
    }
}

impl Default for InteractionHandler {
    fn default() -> Self {
        Self::new()
    }
}