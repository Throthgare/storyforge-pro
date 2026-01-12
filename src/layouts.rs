use crate::chapter::Chapter;
use std::collections::HashMap;
use uuid::Uuid;

pub trait LayoutAlgorithm {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String>;
}

#[derive(Clone)]
pub struct TreeLayout {
    pub spacing_x: f32,
    pub spacing_y: f32,
    pub level_height: f32,
}

impl TreeLayout {
    pub fn new() -> Self {
        Self {
            spacing_x: 200.0,
            spacing_y: 150.0,
            level_height: 150.0,
        }
    }

    fn position_children(
        &self,
        chapters: &mut [Chapter],
        tree: &HashMap<Uuid, Vec<Uuid>>,
        parent_ids: &[Uuid],
        y: f32,
    ) {
        let mut all_children: Vec<Uuid> = Vec::new();
        for parent_id in parent_ids {
            if let Some(children) = tree.get(parent_id) {
                for child_id in children {
                    all_children.push(*child_id);
                }
            }
        }

        if all_children.is_empty() {
            return;
        }

        // Calculate total width and position children
        let mut child_widths: Vec<(Uuid, f32)> = Vec::new();
        for child_id in &all_children {
            let width = self.calculate_subtree_width(*child_id, chapters, tree);
            child_widths.push((*child_id, width));
        }

        let total_width: f32 = child_widths.iter().map(|(_, w)| *w).sum();
        let mut current_x = -total_width / 2.0;

        for (child_id, width) in &child_widths {
            if let Some(chapter) = chapters.iter_mut().find(|c| c.id == *child_id) {
                chapter.set_x(400.0 + current_x + width / 2.0);
                chapter.set_y(y + self.level_height);
            }
            current_x += width + self.spacing_x;
        }

        // Recursively position grandchildren
        self.position_children(chapters, tree, &all_children, y + self.level_height);
    }

    fn calculate_subtree_width(
        &self,
        chapter_id: Uuid,
        chapters: &[Chapter],
        tree: &HashMap<Uuid, Vec<Uuid>>,
    ) -> f32 {
        let children = tree.get(&chapter_id).map(|v| v.as_slice()).unwrap_or(&[]);

        if children.is_empty() {
            return 180.0; // Base node width
        }

        let mut total_width = 0.0;
        for child_id in children {
            total_width += self.calculate_subtree_width(*child_id, chapters, tree);
        }

        total_width + (children.len() as f32 - 1.0) * self.spacing_x
    }
}

impl Default for TreeLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for TreeLayout {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        // Build tree structure and get root IDs first
        let mut tree: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        let mut root_ids: Vec<Uuid> = Vec::new();

        for chapter in chapters.iter() {
            if let Some(parent_id) = chapter.parent() {
                tree.entry(parent_id)
                    .or_insert_with(Vec::new)
                    .push(chapter.id);
            } else {
                root_ids.push(chapter.id);
            }
        }

        // If no roots found, make first node root
        if root_ids.is_empty() && !chapters.is_empty() {
            root_ids.push(chapters[0].id);
        }

        // Position roots
        let start_x = -((root_ids.len() as f32 - 1.0) * self.spacing_x) / 2.0;
        for (i, root_id) in root_ids.iter().enumerate() {
            if let Some(chapter) = chapters.iter_mut().find(|c| c.id == *root_id) {
                chapter.set_x(400.0 + start_x + i as f32 * self.spacing_x);
                chapter.set_y(100.0);
            }
        }

        // Position children recursively
        self.position_children(chapters, &tree, &root_ids, 100.0);

        Ok(())
    }
}

#[derive(Clone)]
pub struct CircularLayout {
    pub center_x: f32,
    pub center_y: f32,
    pub radius: f32,
}

impl CircularLayout {
    pub fn new() -> Self {
        Self {
            center_x: 400.0,
            center_y: 400.0,
            radius: 300.0,
        }
    }

    pub fn with_radius(radius: f32) -> Self {
        Self {
            center_x: 400.0,
            center_y: 400.0,
            radius,
        }
    }
}

impl Default for CircularLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for CircularLayout {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let count = chapters.len();
        let angle_step = 2.0 * std::f32::consts::PI / count as f32;

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let angle = i as f32 * angle_step;
            chapter.set_x(self.center_x + self.radius * angle.cos());
            chapter.set_y(self.center_y + self.radius * angle.sin());
        }

        Ok(())
    }
}

#[derive(Clone)]
pub struct GridLayout {
    pub columns: usize,
    pub spacing_x: f32,
    pub spacing_y: f32,
    pub margin_x: f32,
    pub margin_y: f32,
}

impl GridLayout {
    pub fn new() -> Self {
        Self {
            columns: 3,
            spacing_x: 200.0,
            spacing_y: 150.0,
            margin_x: 100.0,
            margin_y: 100.0,
        }
    }

    pub fn with_columns(columns: usize) -> Self {
        Self {
            columns,
            spacing_x: 200.0,
            spacing_y: 150.0,
            margin_x: 100.0,
            margin_y: 100.0,
        }
    }
}

impl Default for GridLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for GridLayout {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let row = i / self.columns;
            let col = i % self.columns;

            chapter.set_x(self.margin_x + col as f32 * self.spacing_x);
            chapter.set_y(self.margin_y + row as f32 * self.spacing_y);
        }

        Ok(())
    }
}

#[derive(Clone)]
pub struct SpiralLayout {
    pub center_x: f32,
    pub center_y: f32,
    pub spacing: f32,
}

impl SpiralLayout {
    pub fn new() -> Self {
        Self {
            center_x: 400.0,
            center_y: 400.0,
            spacing: 50.0,
        }
    }
}

impl Default for SpiralLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for SpiralLayout {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let golden_angle = std::f32::consts::PI * (3.0 - (5.0_f32).sqrt());

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let angle = i as f32 * golden_angle;
            let radius = self.spacing * (i as f32).sqrt();

            chapter.set_x(self.center_x + radius * angle.cos());
            chapter.set_y(self.center_y + radius * angle.sin());
        }

        Ok(())
    }
}

#[derive(Clone)]
pub struct ForceDirectedLayout {
    pub iterations: usize,
    pub repulsion: f32,
    pub attraction: f32,
    pub damping: f32,
}

impl ForceDirectedLayout {
    pub fn new() -> Self {
        Self {
            iterations: 100,
            repulsion: 5000.0,
            attraction: 0.01,
            damping: 0.9,
        }
    }
}

impl Default for ForceDirectedLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for ForceDirectedLayout {
    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let n = chapters.len();
        if n == 1 {
            chapters[0].set_x(400.0);
            chapters[0].set_y(400.0);
            return Ok(());
        }

        // Get positions as mutable values
        let mut positions: Vec<(f32, f32)> = chapters.iter().map(|c| (c.x(), c.y())).collect();

        // Initialize velocities
        let mut velocities: Vec<(f32, f32)> = vec![(0.0, 0.0); n];

        for _ in 0..self.iterations {
            // Calculate forces
            let mut forces: Vec<(f32, f32)> = vec![(0.0, 0.0); n];

            // Repulsion between all nodes
            for i in 0..n {
                for j in (i + 1)..n {
                    let dx = positions[j].0 - positions[i].0;
                    let dy = positions[j].1 - positions[i].1;
                    let dist_sq = dx * dx + dy * dy;
                    let dist = dist_sq.sqrt().max(1.0);

                    let force = self.repulsion / dist_sq;
                    let fx = force * dx / dist;
                    let fy = force * dy / dist;

                    forces[i].0 -= fx;
                    forces[i].1 -= fy;
                    forces[j].0 += fx;
                    forces[j].1 += fy;
                }
            }

            // Update positions and velocities
            for i in 0..n {
                velocities[i].0 = (velocities[i].0 + forces[i].0) * self.damping;
                velocities[i].1 = (velocities[i].1 + forces[i].1) * self.damping;

                positions[i].0 += velocities[i].0;
                positions[i].1 += velocities[i].1;

                // Keep within bounds
                positions[i].0 = positions[i].0.max(50.0).min(750.0);
                positions[i].1 = positions[i].1.max(50.0).min(750.0);
            }
        }

        // Apply positions back to chapters
        for (i, chapter) in chapters.iter_mut().enumerate() {
            chapter.set_x(positions[i].0);
            chapter.set_y(positions[i].1);
        }

        Ok(())
    }
}

pub struct LayoutManager {
    algorithms: HashMap<String, Box<dyn LayoutAlgorithm>>,
}

impl LayoutManager {
    pub fn new() -> Self {
        let mut algorithms: HashMap<String, Box<dyn LayoutAlgorithm>> = HashMap::new();

        algorithms.insert("tree".to_string(), Box::new(TreeLayout::new()));
        algorithms.insert("circular".to_string(), Box::new(CircularLayout::new()));
        algorithms.insert("grid".to_string(), Box::new(GridLayout::new()));
        algorithms.insert("spiral".to_string(), Box::new(SpiralLayout::new()));
        algorithms.insert("force".to_string(), Box::new(ForceDirectedLayout::new()));

        Self { algorithms }
    }

    pub fn apply_layout(&self, name: &str, chapters: &mut [Chapter]) -> Result<(), String> {
        let algorithm = self
            .algorithms
            .get(name)
            .ok_or_else(|| format!("Layout algorithm '{}' not found", name))?;

        algorithm.apply(chapters)
    }

    pub fn get_available_layouts(&self) -> Vec<String> {
        self.algorithms.keys().cloned().collect()
    }
}

impl Default for LayoutManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chapter::Chapter;
    use crate::chapter::NodeType;

    fn create_test_chapters() -> Vec<Chapter> {
        vec![
            Chapter::new(NodeType::Chapter, "Chapter 1".to_string()),
            Chapter::new(NodeType::Chapter, "Chapter 2".to_string()),
            Chapter::new(NodeType::Chapter, "Chapter 3".to_string()),
        ]
    }

    #[test]
    fn test_tree_layout() {
        let layout = TreeLayout::new();
        let mut chapters = create_test_chapters();

        layout.apply(&mut chapters).unwrap();

        // All chapters should be positioned
        assert!(chapters.iter().all(|c| c.x() > 0.0 && c.y() > 0.0));
    }

    #[test]
    fn test_circular_layout() {
        let layout = CircularLayout::new();
        let mut chapters = create_test_chapters();

        layout.apply(&mut chapters).unwrap();

        // Check that nodes are positioned in a circle
        for chapter in &chapters {
            let dx = chapter.x() - 400.0;
            let dy = chapter.y() - 400.0;
            let dist = (dx * dx + dy * dy).sqrt();
            assert!((dist - 300.0).abs() < 1.0);
        }
    }

    #[test]
    fn test_grid_layout() {
        let layout = GridLayout::new();
        let mut chapters = create_test_chapters();

        layout.apply(&mut chapters).unwrap();

        // Check grid positioning
        assert_eq!(chapters[0].x(), 100.0);
        assert_eq!(chapters[0].y(), 100.0);
    }

    #[test]
    fn test_spiral_layout() {
        let layout = SpiralLayout::new();
        let mut chapters = create_test_chapters();

        layout.apply(&mut chapters).unwrap();

        // Check that nodes are positioned in spiral
        assert!(chapters.iter().any(|c| c.x() > 0.0 && c.y() > 0.0));
    }

    #[test]
    fn test_layout_manager() {
        let manager = LayoutManager::new();
        let mut chapters = create_test_chapters();

        let layouts = manager.get_available_layouts();
        assert!(layouts.contains(&"tree".to_string()));
        assert!(layouts.contains(&"circular".to_string()));

        manager.apply_layout("tree", &mut chapters).unwrap();
        assert!(chapters.iter().all(|c| c.x() > 0.0 && c.y() > 0.0));
    }
}
