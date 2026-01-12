use crate::connections::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Command {
    AddChapter(AddChapterCommand),
    RemoveChapter(RemoveChapterCommand),
    UpdateChapter(UpdateChapterCommand),
    AddConnection(AddConnectionCommand),
    RemoveConnection(RemoveConnectionCommand),
    MoveNode(MoveNodeCommand),
    ChangeNodeProperty(ChangeNodePropertyCommand),
    ChangeNodePosition(ChangeNodePositionCommand),
    BatchCommand(BatchCommand),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddChapterCommand {
    pub chapter: crate::chapter::Chapter,
    pub index: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveChapterCommand {
    pub chapter_id: Uuid,
    pub chapter: crate::chapter::Chapter,
    pub index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateChapterCommand {
    pub chapter_id: Uuid,
    pub old_chapter: crate::chapter::Chapter,
    pub new_chapter: crate::chapter::Chapter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddConnectionCommand {
    pub connection: Connection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveConnectionCommand {
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub connection: Connection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveNodeCommand {
    pub chapter_id: Uuid,
    pub old_position: (f32, f32),
    pub new_position: (f32, f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeNodePropertyCommand {
    pub chapter_id: Uuid,
    pub property_name: String,
    pub old_value: String,
    pub new_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeNodePositionCommand {
    pub chapter_id: Uuid,
    pub old_x: f32,
    pub old_y: f32,
    pub new_x: f32,
    pub new_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCommand {
    pub commands: Vec<Command>,
}

pub trait CommandExecutor {
    fn execute(&mut self, command: Command) -> Result<(), String>;
    fn undo(&mut self) -> Result<(), String>;
    fn redo(&mut self) -> Result<(), String>;
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;
    fn clear(&mut self);
    fn get_undo_stack_size(&self) -> usize;
    fn get_redo_stack_size(&self) -> usize;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoRedoManager {
    undo_stack: Vec<Command>,
    redo_stack: Vec<Command>,
    max_undo_steps: usize,
    batch_mode: bool,
    batch_commands: Vec<Command>,
}

impl UndoRedoManager {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_undo_steps: 100,
            batch_mode: false,
            batch_commands: Vec::new(),
        }
    }

    pub fn execute(&mut self, command: Command) -> Result<(), String> {
        if self.batch_mode {
            self.batch_commands.push(command);
            return Ok(());
        }

        self.undo_stack.push(command);
        self.redo_stack.clear();

        // Limit stack size
        if self.undo_stack.len() > self.max_undo_steps {
            self.undo_stack.remove(0);
        }

        Ok(())
    }

    pub fn begin_batch(&mut self) {
        self.batch_mode = true;
        self.batch_commands.clear();
    }

    pub fn end_batch(&mut self) -> Result<(), String> {
        self.batch_mode = false;

        let batch_commands = std::mem::take(&mut self.batch_commands);

        if batch_commands.is_empty() {
            return Ok(());
        }

        if batch_commands.len() == 1 {
            self.execute(batch_commands.into_iter().next().unwrap())?;
        } else {
            let batch_command = BatchCommand {
                commands: batch_commands,
            };
            self.execute(Command::BatchCommand(batch_command))?;
        }

        // self.batch_commands is already cleared by take
        Ok(())
    }

    pub fn undo(&mut self) -> Result<Option<Command>, String> {
        if self.undo_stack.is_empty() {
            return Ok(None);
        }

        let command = self.undo_stack.pop().unwrap();
        self.redo_stack.push(command.clone());
        Ok(Some(command))
    }

    pub fn redo(&mut self) -> Result<Option<Command>, String> {
        if self.redo_stack.is_empty() {
            return Ok(None);
        }

        let command = self.redo_stack.pop().unwrap();
        self.undo_stack.push(command.clone());
        Ok(Some(command))
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.batch_commands.clear();
        self.batch_mode = false;
    }

    pub fn get_undo_stack_size(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn get_redo_stack_size(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn set_max_undo_steps(&mut self, max: usize) {
        self.max_undo_steps = max;
        while self.undo_stack.len() > max {
            self.undo_stack.remove(0);
        }
    }

    pub fn peek_undo(&self) -> Option<&Command> {
        self.undo_stack.last()
    }

    pub fn peek_redo(&self) -> Option<&Command> {
        self.redo_stack.last()
    }
}

impl Default for UndoRedoManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCommandExecutor {
    pub project: crate::project::Project,
    pub undo_manager: UndoRedoManager,
}

impl ProjectCommandExecutor {
    pub fn new(project: crate::project::Project) -> Self {
        Self {
            project,
            undo_manager: UndoRedoManager::new(),
        }
    }

    pub fn execute_command(&mut self, command: Command) -> Result<(), String> {
        // Execute the command on the project
        match command.clone() {
            Command::AddChapter(cmd) => {
                let index = cmd.index.unwrap_or(self.project.chapters.len());
                self.project.chapters.insert(index, cmd.chapter);
            }
            Command::RemoveChapter(cmd) => {
                self.project.chapters.remove(cmd.index);
            }
            Command::UpdateChapter(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    *chapter = cmd.new_chapter;
                }
            }
            Command::AddConnection(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.connection.source_id) {
                    chapter.connections.push(cmd.connection);
                }
            }
            Command::RemoveConnection(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.source_id) {
                    chapter.connections.retain(|c| c.target_id != cmd.target_id);
                }
            }
            Command::MoveNode(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    chapter.set_x(cmd.new_position.0);
                    chapter.set_y(cmd.new_position.1);
                }
            }
            Command::ChangeNodeProperty(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    match cmd.property_name.as_str() {
                        "title" => chapter.title = cmd.new_value.clone(),
                        "status" => {
                            chapter.status =
                                serde_json::from_str(&format!("&quot;{}&quot;", cmd.new_value))
                                    .unwrap_or(crate::chapter::NodeStatus::Draft);
                        }
                        "priority" => {
                            chapter.priority =
                                serde_json::from_str(&format!("&quot;{}&quot;", cmd.new_value))
                                    .unwrap_or(crate::chapter::NodePriority::Medium);
                        }
                        _ => {}
                    }
                }
            }
            Command::ChangeNodePosition(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    chapter.set_x(cmd.new_x);
                    chapter.set_y(cmd.new_y);
                }
            }
            Command::BatchCommand(cmd) => {
                for subcommand in cmd.commands {
                    self.execute_command(subcommand)?;
                }
                return Ok(());
            }
        }

        // Add to undo stack
        self.undo_manager.execute(command)?;
        Ok(())
    }

    pub fn undo(&mut self) -> Result<(), String> {
        if let Some(command) = self.undo_manager.undo()? {
            self.undo_command(command)?;
        }
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), String> {
        if let Some(command) = self.undo_manager.redo()? {
            self.execute_command(command)?;
        }
        Ok(())
    }

    fn undo_command(&mut self, command: Command) -> Result<(), String> {
        match command {
            Command::AddChapter(cmd) => {
                self.project.remove_chapter(cmd.chapter.id);
            }
            Command::RemoveChapter(cmd) => {
                self.project.chapters.insert(cmd.index, cmd.chapter);
            }
            Command::UpdateChapter(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    *chapter = cmd.old_chapter;
                }
            }
            Command::AddConnection(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.connection.source_id) {
                    chapter
                        .connections
                        .retain(|c| c.target_id != cmd.connection.target_id);
                }
            }
            Command::RemoveConnection(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.source_id) {
                    chapter.connections.push(cmd.connection);
                }
            }
            Command::MoveNode(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    chapter.set_x(cmd.old_position.0);
                    chapter.set_y(cmd.old_position.1);
                }
            }
            Command::ChangeNodeProperty(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    match cmd.property_name.as_str() {
                        "title" => chapter.title = cmd.old_value,
                        "status" => {
                            chapter.status =
                                serde_json::from_str(&format!("&quot;{}&quot;", cmd.old_value))
                                    .unwrap_or(crate::chapter::NodeStatus::Draft);
                        }
                        "priority" => {
                            chapter.priority =
                                serde_json::from_str(&format!("&quot;{}&quot;", cmd.old_value))
                                    .unwrap_or(crate::chapter::NodePriority::Medium);
                        }
                        _ => {}
                    }
                }
            }
            Command::ChangeNodePosition(cmd) => {
                if let Some(chapter) = self.project.get_chapter_mut(cmd.chapter_id) {
                    chapter.set_x(cmd.old_x);
                    chapter.set_y(cmd.old_y);
                }
            }
            Command::BatchCommand(cmd) => {
                // Reverse order for undo
                for subcommand in cmd.commands.into_iter().rev() {
                    self.undo_command(subcommand)?;
                }
            }
        }
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        self.undo_manager.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.undo_manager.can_redo()
    }

    pub fn clear_history(&mut self) {
        self.undo_manager.clear();
    }

    pub fn get_undo_stack_size(&self) -> usize {
        self.undo_manager.get_undo_stack_size()
    }

    pub fn get_redo_stack_size(&self) -> usize {
        self.undo_manager.get_redo_stack_size()
    }

    pub fn begin_batch(&mut self) {
        self.undo_manager.begin_batch();
    }

    pub fn end_batch(&mut self) -> Result<(), String> {
        self.undo_manager.end_batch()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::{Chapter, NodeStatus, NodeType};
    use crate::connections::Connection;

    #[test]
    fn test_undo_redo_manager() {
        let mut manager = UndoRedoManager::new();
        assert!(!manager.can_undo());
        assert!(!manager.can_redo());

        let command = Command::MoveNode(MoveNodeCommand {
            chapter_id: Uuid::new_v4(),
            old_position: (0.0, 0.0),
            new_position: (100.0, 100.0),
        });

        manager.execute(command).unwrap();
        assert!(manager.can_undo());
        assert_eq!(manager.get_undo_stack_size(), 1);

        manager.undo().unwrap();
        assert!(!manager.can_undo());
        assert!(manager.can_redo());
    }

    #[test]
    fn test_batch_commands() {
        let mut manager = UndoRedoManager::new();
        manager.begin_batch();

        manager
            .execute(Command::MoveNode(MoveNodeCommand {
                chapter_id: Uuid::new_v4(),
                old_position: (0.0, 0.0),
                new_position: (100.0, 100.0),
            }))
            .unwrap();

        manager
            .execute(Command::MoveNode(MoveNodeCommand {
                chapter_id: Uuid::new_v4(),
                old_position: (0.0, 0.0),
                new_position: (200.0, 200.0),
            }))
            .unwrap();

        manager.end_batch().unwrap();
        assert_eq!(manager.get_undo_stack_size(), 1);
    }

    #[test]
    fn test_project_executor() {
        let project = crate::project::Project::new("Test".to_string());
        let mut executor = ProjectCommandExecutor::new(project);

        let chapter = Chapter::new(NodeType::Chapter, "Test Chapter".to_string());
        let command = Command::AddChapter(AddChapterCommand {
            chapter: chapter.clone(),
            index: None,
        });

        executor.execute_command(command).unwrap();
        assert_eq!(executor.project.chapters.len(), 1);

        executor.undo().unwrap();
        assert_eq!(executor.project.chapters.len(), 0);

        executor.redo().unwrap();
        assert_eq!(executor.project.chapters.len(), 1);
    }

    #[test]
    fn test_max_undo_steps() {
        let mut manager = UndoRedoManager::new();
        manager.set_max_undo_steps(3);

        for _i in 0..5 {
            manager
                .execute(Command::MoveNode(MoveNodeCommand {
                    chapter_id: Uuid::new_v4(),
                    old_position: (0.0, 0.0),
                    new_position: (100.0, 100.0),
                }))
                .unwrap();
        }

        assert_eq!(manager.get_undo_stack_size(), 3);
    }
}
