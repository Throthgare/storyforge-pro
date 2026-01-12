use crate::chapter::{Chapter, NodeType};
use crate::project::Project;
use eframe::egui;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct Sidebar {
    pub visible: bool,
    pub width: f32,
    pub current_view: SidebarView,
    pub selected_chapter_id: Option<Uuid>,
    pub expanded_nodes: std::collections::HashSet<Uuid>,
    pub filter_text: String,
    pub show_word_counts: bool,
    pub show_progress: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarView {
    Chapters,
    Outline,
    Bookmarks,
    Search,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            visible: true,
            width: 300.0,
            current_view: SidebarView::Chapters,
            selected_chapter_id: None,
            expanded_nodes: std::collections::HashSet::new(),
            filter_text: String::new(),
            show_word_counts: true,
            show_progress: true,
        }
    }
}

#[derive(Clone)]
pub struct SidebarAction {
    pub action_type: SidebarActionType,
    pub chapter_id: Option<Uuid>,
}

#[derive(Clone, Debug)]
pub enum SidebarActionType {
    SelectChapter(Uuid),
    AddChapter,
    DeleteChapter(Uuid),
    RenameChapter(Uuid),
    MoveChapterUp(Uuid),
    MoveChapterDown(Uuid),
    ToggleChapterExpansion(Uuid),
    SetChapterType(Uuid, NodeType),
    AddBookmark(Uuid),
    SearchInChapter(Uuid),
}

impl Sidebar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) -> Vec<SidebarAction> {
        let mut actions = Vec::new();

        // Sidebar header
        ui.horizontal(|ui| {
            ui.heading("Navigator");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("⟨").small()).clicked() {
                    self.visible = false;
                }
            });
        });

        ui.separator();

        // View tabs
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.current_view == SidebarView::Chapters, "Chapters")
                .clicked()
            {
                self.current_view = SidebarView::Chapters;
            }
            if ui
                .selectable_label(self.current_view == SidebarView::Outline, "Outline")
                .clicked()
            {
                self.current_view = SidebarView::Outline;
            }
            if ui
                .selectable_label(self.current_view == SidebarView::Bookmarks, "Bookmarks")
                .clicked()
            {
                self.current_view = SidebarView::Bookmarks;
            }
            if ui
                .selectable_label(self.current_view == SidebarView::Search, "Search")
                .clicked()
            {
                self.current_view = SidebarView::Search;
            }
        });

        ui.separator();

        // Filter input
        ui.horizontal(|ui| {
            ui.label("🔍");
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.filter_text)
                    .hint_text("Filter chapters...")
                    .desired_width(f32::INFINITY),
            );

            if response.changed() {
                // Filter applied
            }
        });

        ui.separator();

        // Content based on current view
        match self.current_view {
            SidebarView::Chapters => {
                actions.extend(self.show_chapters_view(ui, project));
            }
            SidebarView::Outline => {
                actions.extend(self.show_outline_view(ui, project));
            }
            SidebarView::Bookmarks => {
                actions.extend(self.show_bookmarks_view(ui, project));
            }
            SidebarView::Search => {
                actions.extend(self.show_search_view(ui, project));
            }
        }

        // Sidebar footer with stats
        ui.separator();
        self.show_sidebar_footer(ui, project);

        actions
    }

    fn show_chapters_view(
        &mut self,
        ui: &mut egui::Ui,
        project: &Arc<Mutex<Project>>,
    ) -> Vec<SidebarAction> {
        let mut actions = Vec::new();

        let project_guard = project.lock().unwrap();
        let filtered_chapters: Vec<_> = project_guard
            .chapters
            .iter()
            .filter(|chapter| {
                self.filter_text.is_empty()
                    || chapter
                        .title
                        .to_lowercase()
                        .contains(&self.filter_text.to_lowercase())
            })
            .collect();

        // Add chapter button
        if ui.add(egui::Button::new("+ Add Chapter").small()).clicked() {
            actions.push(SidebarAction {
                action_type: SidebarActionType::AddChapter,
                chapter_id: None,
            });
        }

        ui.separator();

        // Chapter tree
        egui::ScrollArea::vertical().show(ui, |ui| {
            for chapter in &filtered_chapters {
                let is_selected = self.selected_chapter_id == Some(chapter.id);
                let is_expanded = self.expanded_nodes.contains(&chapter.id);

                let mut chapter_ui = |ui: &mut egui::Ui| {
                    // Chapter icon based on type
                    let icon = match chapter.node_type {
                        NodeType::Chapter => "📝",
                        NodeType::Character => "👤",
                        NodeType::Location => "📍",
                        NodeType::Idea => "💡",
                        NodeType::Section => "📄",
                        NodeType::Part => "📚",
                    };

                    ui.horizontal(|ui| {
                        // Expand/collapse button
                        if ui
                            .add(egui::Button::new(if is_expanded { "▼" } else { "▶" }).small())
                            .clicked()
                        {
                            actions.push(SidebarAction {
                                action_type: SidebarActionType::ToggleChapterExpansion(chapter.id),
                                chapter_id: Some(chapter.id),
                            });
                        }

                        // Chapter selection
                        let response =
                            ui.selectable_label(is_selected, format!("{} {}", icon, chapter.title));

                        if response.clicked() {
                            self.selected_chapter_id = Some(chapter.id);
                            actions.push(SidebarAction {
                                action_type: SidebarActionType::SelectChapter(chapter.id),
                                chapter_id: Some(chapter.id),
                            });
                        }

                        // Chapter controls
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("⋯").small()).clicked() {
                                // Context menu would be shown here
                            }
                        });
                    });

                    // Chapter details (if expanded)
                    if is_expanded {
                        ui.indent("chapter_details", |ui| {
                            if self.show_word_counts {
                                let word_count = chapter.content.split_whitespace().count();
                                ui.label(format!("📊 {} words", word_count));
                            }

                            if self.show_progress {
                                let progress = if chapter.content.is_empty() {
                                    0.0
                                } else {
                                    100.0
                                };
                                ui.add(egui::ProgressBar::new(progress / 100.0).show_percentage());
                            }

                            // Quick actions
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Edit").small()).clicked() {
                                    // Edit chapter
                                }
                                if ui.add(egui::Button::new("📌").small()).clicked() {
                                    actions.push(SidebarAction {
                                        action_type: SidebarActionType::AddBookmark(chapter.id),
                                        chapter_id: Some(chapter.id),
                                    });
                                }
                                if ui.add(egui::Button::new("🔍").small()).clicked() {
                                    actions.push(SidebarAction {
                                        action_type: SidebarActionType::SearchInChapter(chapter.id),
                                        chapter_id: Some(chapter.id),
                                    });
                                }
                            });
                        });
                    }
                };

                // Draw chapter row with background
                let response = egui::Frame::none()
                    .fill(if is_selected {
                        ui.visuals().selection.bg_fill
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .show(ui, chapter_ui);

                // Handle double-click for rename
                if response.response.double_clicked() {
                    actions.push(SidebarAction {
                        action_type: SidebarActionType::RenameChapter(chapter.id),
                        chapter_id: Some(chapter.id),
                    });
                }
            }
        });

        actions
    }

    fn show_outline_view(
        &mut self,
        ui: &mut egui::Ui,
        project: &Arc<Mutex<Project>>,
    ) -> Vec<SidebarAction> {
        let mut actions = Vec::new();

        let project_guard = project.lock().unwrap();

        ui.heading("Story Outline");

        egui::ScrollArea::vertical().show(ui, |ui| {
            // Group chapters by type
            let mut by_type = std::collections::HashMap::new();
            for chapter in &project_guard.chapters {
                by_type
                    .entry(chapter.node_type)
                    .or_insert_with(Vec::new)
                    .push(chapter);
            }

            for (node_type, chapters) in by_type {
                ui.collapsing(format!("{:?} ({})", node_type, chapters.len()), |ui| {
                    for chapter in chapters {
                        ui.horizontal(|ui| {
                            let is_selected = self.selected_chapter_id == Some(chapter.id);

                            if ui.selectable_label(is_selected, &chapter.title).clicked() {
                                self.selected_chapter_id = Some(chapter.id);
                                actions.push(SidebarAction {
                                    action_type: SidebarActionType::SelectChapter(chapter.id),
                                    chapter_id: Some(chapter.id),
                                });
                            }
                        });
                    }
                });
            }
        });

        actions
    }

    fn show_bookmarks_view(
        &mut self,
        ui: &mut egui::Ui,
        project: &Arc<Mutex<Project>>,
    ) -> Vec<SidebarAction> {
        let mut actions = Vec::new();

        ui.heading("Bookmarks");

        ui.horizontal(|ui| {
            if ui.add(egui::Button::new("Clear All").small()).clicked() {
                // Clear all bookmarks
            }
        });

        ui.separator();

        // TODO: Implement bookmarks system
        ui.label("No bookmarks yet. Click 📌 in chapters to add bookmarks.");

        actions
    }

    fn show_search_view(
        &mut self,
        ui: &mut egui::Ui,
        project: &Arc<Mutex<Project>>,
    ) -> Vec<SidebarAction> {
        let mut actions = Vec::new();

        ui.heading("Search");

        // Search input
        let mut search_query = String::new();
        ui.horizontal(|ui| {
            ui.label("🔍");
            let response = ui.add(
                egui::TextEdit::singleline(&mut search_query)
                    .hint_text("Search in project...")
                    .desired_width(f32::INFINITY),
            );

            if ui.add(egui::Button::new("Search").small()).clicked() {
                // Perform search
            }
        });

        ui.separator();

        // Search results would go here
        ui.label("Enter search query to find content across all chapters.");

        actions
    }

    fn show_sidebar_footer(&self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) {
        ui.horizontal(|ui| {
            if ui
                .checkbox(&mut self.show_word_counts.clone(), "Words")
                .changed()
            {
                // Toggle word counts
            }

            if ui
                .checkbox(&mut self.show_progress.clone(), "Progress")
                .changed()
            {
                // Toggle progress bars
            }
        });

        ui.separator();

        // Project statistics
        let project_guard = project.lock().unwrap();
        let total_words: usize = project_guard
            .chapters
            .iter()
            .map(|c| c.content.split_whitespace().count())
            .sum();

        let completed_chapters = project_guard
            .chapters
            .iter()
            .filter(|c| !c.content.is_empty())
            .count();

        ui.vertical(|ui| {
            ui.label(format!("📚 {} chapters", project_guard.chapters.len()));
            ui.label(format!("📊 {} total words", total_words));
            ui.label(format!("✅ {} completed", completed_chapters));
        });
    }

    pub fn handle_action(&mut self, action: &SidebarAction) {
        match &action.action_type {
            SidebarActionType::SelectChapter(chapter_id) => {
                self.selected_chapter_id = Some(*chapter_id);
            }
            SidebarActionType::ToggleChapterExpansion(chapter_id) => {
                if self.expanded_nodes.contains(chapter_id) {
                    self.expanded_nodes.remove(chapter_id);
                } else {
                    self.expanded_nodes.insert(*chapter_id);
                }
            }
            _ => {}
        }
    }
}

pub struct ChapterTreeView {
    pub root_chapters: Vec<Uuid>,
    pub chapter_children: std::collections::HashMap<Uuid, Vec<Uuid>>,
}

impl ChapterTreeView {
    pub fn new() -> Self {
        Self {
            root_chapters: Vec::new(),
            chapter_children: std::collections::HashMap::new(),
        }
    }

    pub fn build_tree(&mut self, chapters: &[Chapter]) {
        self.root_chapters.clear();
        self.chapter_children.clear();

        // For now, treat all chapters as root (no hierarchy)
        for chapter in chapters {
            self.root_chapters.push(chapter.id);
            self.chapter_children.insert(chapter.id, Vec::new());
        }

        // TODO: Implement proper hierarchy based on connections/relationships
    }

    pub fn get_children(&self, chapter_id: Uuid) -> &[Uuid] {
        self.chapter_children
            .get(&chapter_id)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn is_root(&self, chapter_id: Uuid) -> bool {
        self.root_chapters.contains(&chapter_id)
    }
}
