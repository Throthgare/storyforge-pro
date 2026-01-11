use crate::chapter::{Chapter, NodeType};
use std::collections::HashMap;

pub trait LayoutAlgorithm {
    fn apply(&self, chapters: &mut Vec<Chapter>, connections: &[crate::chapter::Connection]) -> Result<(), String>;
}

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

    fn build_tree(&self, chapters: &[Chapter]) -> HashMap<u32, Vec<u32>> {
        let mut tree: HashMap<u32, Vec<u32>> = HashMap::new();
        
        for chapter in chapters {
            if let Some(parent_id) = chapter.parent {
                tree.entry(parent_id).or_insert_with(Vec::new).push(chapter.id);
            }
        }
        
        tree
    }

    fn calculate_subtree_width(&self, chapter: &Chapter, tree: &HashMap<u32, Vec<u32>>, chapters: &[Chapter], cache: &mut HashMap<u32, f32>) -> f32 {
        if let Some(&width) = cache.get(&chapter.id) {
            return width;
        }

        let children = tree.get(&chapter.id).map(|v| v.as_slice()).unwrap_or(&[]);
        
        if children.is_empty() {
            let width = 180.0; // Base node width
            cache.insert(chapter.id, width);
            return width;
        }

        let mut total_width = 0.0;
        for child_id in children {
            if let Some(child) = chapters.iter().find(|c| c.id == *child_id) {
                total_width += self.calculate_subtree_width(child, tree, chapters, cache);
            }
        }

        let width = total_width + (children.len() as f32 - 1.0) * self.spacing_x;
        cache.insert(chapter.id, width);
        width
    }

    fn position_subtree(&self, chapter: &mut Chapter, x: f32, y: f32, tree: &HashMap<u32, Vec<u32>>, chapters: &mut [Chapter], cache: &mut HashMap<u32, f32>) {
        chapter.x = x;
        chapter.y = y;

        let children = tree.get(&chapter.id).map(|v| v.clone()).unwrap_or_default();
        
        if children.is_empty() {
            return;
        }

        let subtree_width = self.calculate_subtree_width(chapter, tree, chapters, cache);
        let mut current_x = x - subtree_width / 2.0;

        for child_id in children {
            if let Some(child) = chapters.iter_mut().find(|c| c.id == child_id) {
                let child_width = self.calculate_subtree_width(child, tree, chapters, cache);
                let child_x = current_x + child_width / 2.0;
                self.position_subtree(child, child_x, y + self.level_height, tree, chapters, cache);
                current_x += child_width + self.spacing_x;
            }
        }
    }
}

impl Default for TreeLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutAlgorithm for TreeLayout {
    fn apply(&self, chapters: &mut Vec<Chapter>, _connections: &[crate::chapter::Connection]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let tree = self.build_tree(chapters);
        
        // Find root nodes (nodes without parents)
        let roots: Vec<_> = chapters.iter().filter(|c| c.parent.is_none()).collect();
        
        if roots.is_empty() {
            // If no roots, use first node as root
            if let Some(first) = chapters.first_mut() {
                first.parent = None;
                let mut tree = self.build_tree(chapters);
                let mut cache = HashMap::new();
                self.position_subtree(first, 400.0, 100.0, &tree, chapters, &mut cache);
            }
        } else {
            let mut cache = HashMap::new();
            let mut start_x = -((roots.len() as f32 - 1.0) * self.spacing_x) / 2.0;
            
            for root in roots {
                let root_id = root.id;
                if let Some(root_chapter) = chapters.iter_mut().find(|c| c.id == root_id) {
                    self.position_subtree(root_chapter, 400.0 + start_x, 100.0, &tree, chapters, &mut cache);
                    let subtree_width = self.calculate_subtree_width(root_chapter, &tree, chapters, &mut cache);
                    start_x += subtree_width + self.spacing_x;
                }
            }
        }

        Ok(())
    }
}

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
    fn apply(&self, chapters: &mut Vec<Chapter>, _connections: &[crate::chapter::Connection]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let count = chapters.len();
        let angle_step = 2.0 * std::f32::consts::PI / count as f32;

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let angle = i as f32 * angle_step;
            chapter.x = self.center_x + self.radius * angle.cos();
            chapter.y = self.center_y + self.radius * angle.sin();
        }

        Ok(())
    }
}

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
    fn apply(&self, chapters: &mut Vec<Chapter], _connections: &[crate::chapter::Connection]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let row = i / self.columns;
            let col = i % self.columns;
            
            chapter.x = self.margin_x + col as f32 * self.spacing_x;
            chapter.y = self.margin_y + row as f32 * self.spacing_y;
        }

        Ok(())
    }
}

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
    fn apply(&self, chapters: &mut Vec<Chapter], _connections: &[crate::chapter::Connection]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let golden_angle = std::f32::consts::PI * (3.0 - (5.0_f32).sqrt());

        for (i, chapter) in chapters.iter_mut().enumerate() {
            let angle = i as f32 * golden_angle;
            let radius = self.spacing * (i as f32).sqrt();
            
            chapter.x = self.center_x + radius * angle.cos();
            chapter.y = self.center_y + radius * angle.sin();
        }

        Ok(())
    }
}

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
    fn apply(&self, chapters: &mut Vec<Chapter], connections: &[crate::chapter::Connection]) -> Result<(), String> {
        if chapters.is_empty() {
            return Ok(());
        }

        let n = chapters.len();
        if n == 1 {
            chapters[0].x = 400.0;
            chapters[0].y = 400.0;
            return Ok(());
        }

        // Create adjacency map
        let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, _) in chapters.iter().enumerate() {
            adjacency.insert(i, Vec::new());
        }

        for conn in connections {
            if let (Some(from_idx), Some(to_idx)) = (
                chapters.iter().position(|c| c.id == conn.source_id),
                chapters.iter().position(|c| c.id == conn.target_id)
            ) {
                adjacency.entry(from_idx).or_insert_with(Vec::new).push(to_idx);
                adjacency.entry(to_idx).or_insert_with(Vec::new).push(from_idx);
            }
        }

        // Initialize velocities
        let mut velocities: Vec<(f32, f32)> = vec![(0.0, 0.0); n];

        for _ in 0..self.iterations {
            // Calculate forces
            let mut forces: Vec<(f32, f32)> = vec![(0.0, 0.0); n];

            // Repulsion between all nodes
            for i in 0..n {
                for j in (i + 1)..n {
                    let dx = chapters[j].x - chapters[i].x;
                    let dy = chapters[j].y - chapters[i].y;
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

            // Attraction along connections
            for i in 0..n {
                if let Some(neighbors) = adjacency.get(&i) {
                    for &j in neighbors {
                        let dx = chapters[j].x - chapters[i].x;
                        let dy = chapters[j].y - chapters[i].y;
                        
                        let fx = self.attraction * dx;
                        let fy = self.attraction * dy;

                        forces[i].0 += fx;
                        forces[i].1 += fy;
                    }
                }
            }

            // Update positions and velocities
            for i in 0..n {
                velocities[i].0 = (velocities[i].0 + forces[i].0) * self.damping;
                velocities[i].1 = (velocities[i].1 + forces[i].1) * self.damping;
                
                chapters[i].x += velocities[i].0;
                chapters[i].y += velocities[i].1;

                // Keep within bounds
                chapters[i].x = chapters[i].x.max(50.0).min(750.0);
                chapters[i].y = chapters[i].y.max(50.0).min(750.0);
            }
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

    pub fn apply_layout(&self, name: &str, chapters: &mut Vec<Chapter>, connections: &[crate::chapter::Connection]) -> Result<(), String> {
        let algorithm = self.algorithms.get(name)
            .ok_or_else(|| format!("Layout algorithm '{}' not found", name))?;
        
        algorithm.apply(chapters, connections)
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
    use crate::chapter::{Chapter, NodeType, Connection};

    fn create_test_chapters() -> Vec<Chapter> {
        vec![
            {
                let mut c = Chapter::new("Chapter 1".to_string(), NodeType::Chapter);
                c.x = 100.0;
                c.y = 100.0;
                c
            },
            {
                let mut c = Chapter::new("Chapter 2".to_string(), NodeType::Chapter);
                c.x = 200.0;
                c.y = 200.0;
                c.parent = Some(0);
                c
            },
            {
                let mut c = Chapter::new("Chapter 3".to_string(), NodeType::Chapter);
                c.x = 300.0;
                c.y = 300.0;
                c.parent = Some(0);
                c
            },
        ]
    }

    #[test]
    fn test_tree_layout() {
        let layout = TreeLayout::new();
        let mut chapters = create_test_chapters();
        
        layout.apply(&mut chapters, &[]).unwrap();
        
        // Root should be centered
        assert_eq!(chapters[0].x, 400.0);
        assert_eq!(chapters[0].y, 100.0);
    }

    #[test]
    fn test_circular_layout() {
        let layout = CircularLayout::new();
        let mut chapters = create_test_chapters();
        
        layout.apply(&mut chapters, &[]).unwrap();
        
        // Check that nodes are positioned in a circle
        for chapter in &chapters {
            let dx = chapter.x - 400.0;
            let dy = chapter.y - 400.0;
            let dist = (dx * dx + dy * dy).sqrt();
            assert!((dist - 300.0).abs() < 1.0);
        }
    }

    #[test]
    fn test_grid_layout() {
        let layout = GridLayout::new();
        let mut chapters = create_test_chapters();
        
        layout.apply(&mut chapters, &[]).unwrap();
        
        // Check grid positioning
        assert_eq!(chapters[0].x, 100.0);
        assert_eq!(chapters[0].y, 100.0);
    }

    #[test]
    fn test_spiral_layout() {
        let layout = SpiralLayout::new();
        let mut chapters = create_test_chapters();
        
        layout.apply(&mut chapters, &[]).unwrap();
        
        // Check that nodes are positioned in spiral
        assert!(chapters.iter().any(|c| c.x > 0.0 && c.y > 0.0));
    }

    #[test]
    fn test_layout_manager() {
        let manager = LayoutManager::new();
        let mut chapters = create_test_chapters();
        
        let layouts = manager.get_available_layouts();
        assert!(layouts.contains(&"tree".to_string()));
        assert!(layouts.contains(&"circular".to_string()));
        
        manager.apply_layout("tree", &mut chapters, &[]).unwrap();
        assert!(chapters.iter().all(|c| c.x > 0.0 && c.y > 0.0));
    }
}