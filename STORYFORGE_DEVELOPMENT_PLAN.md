# StoryForge Node & Connection System - Development Plan

## Executive Summary
Transform StoryForge into a professional-grade visual story planning tool with advanced node-based interaction, bidirectional synchronization, and intuitive controls inspired by modern node editors like Unreal Engine Blueprints.

## Current Status
✅ Panel layout stability achieved
✅ Basic node rendering functional
✅ Scroll state preservation working
✅ Canvas visual separation added
🔄 Node positioning needs refinement

---

## PHASE 1: Node Positioning & Basic Interactions (Week 1-2)

### 1.1 Fix Node Positioning
- [ ] Adjust node spawn position to account for ScrollArea offset
- [ ] Implement dynamic positioning based on visible canvas area
- [ ] Add node placement validation (avoid overlap, stay in bounds)

### 1.2 Core Click System
- [ ] Implement proper single-click detection (select/deselect)
- [ ] Add double-click detection for node creation/opening
- [ ] Create click state management system

### 1.3 Basic Selection System
- [ ] Single node selection with visual feedback
- [ ] Multi-select with drag rectangle
- [ ] Selection persistence across operations

---

## PHASE 2: Advanced Node Interactions (Week 3-4)

### 2.1 Node Detail Views
- [ ] Create chapter detail view (outline, research, timeline)
- [ ] Implement view switching system
- [ ] Add back navigation

### 2.2 Node Creation System
- [ ] Double-click empty space → node creation menu
- [ ] Node type selection (Chapter, Character, Location, etc.)
- [ ] Node naming and initial setup

### 2.3 Dynamic Add/Commit Box
- [ ] Blueprint-style floating UI for node operations
- [ ] Context-sensitive options based on selection
- [ ] Quick actions for common operations

---

## PHASE 3: Connection System Overhaul (Week 5-6)

### 3.1 Connection Rendering
- [ ] Replace straight lines with curved connections
- [ ] Implement Bézier curve rendering
- [ ] Add connection styling (colors, thickness)

### 3.2 Anchor Point System
- [ ] Add input/output anchor points on nodes
- [ ] Implement anchor point positioning logic
- [ ] Create anchor point selection and dragging

### 3.3 Connection Management
- [ ] Right-click drag from node to create connections
- [ ] Connection validation (prevent invalid connections)
- [ ] Connection deletion and modification

---

## PHASE 4: Context Menus & Advanced Interactions (Week 7-8)

### 4.1 Right-Click System
- [ ] Node right-click → settings panel
- [ ] Connection right-click → connection options
- [ ] Empty space right-click → creation options

### 4.2 Drag-Based Creation
- [ ] Right-click drag to empty space → new node creation
- [ ] Drag connection creation with preview
- [ ] Visual feedback during drag operations

### 4.3 Settings Panels
- [ ] Node properties panel
- [ ] Connection properties panel
- [ ] Global canvas settings

---

## PHASE 5: Bidirectional Synchronization (Week 9-10)

### 5.1 Plot ↔ Writing Sync
- [ ] Changes in plot view update writing view
- [ ] Writing progress updates plot node status
- [ ] Real-time synchronization

### 5.2 Data Consistency
- [ ] Implement change tracking system
- [ ] Conflict resolution for simultaneous edits
- [ ] Undo/redo across views

### 5.3 Performance Optimization
- [ ] Efficient update propagation
- [ ] Lazy loading for large projects
- [ ] Background synchronization

---

## PHASE 6: Advanced Features (Week 11-12)

### 6.1 Multi-Select Operations
- [ ] Group operations on selected nodes
- [ ] Bulk property changes
- [ ] Group movement and alignment

### 6.2 Visual Enhancements
- [ ] Node grouping/clustering
- [ ] Zoom-dependent detail levels
- [ ] Custom node themes

### 6.3 Export/Import
- [ ] Project export with visual layout
- [ ] Template system for common structures
- [ ] Collaboration features

---

## Technical Architecture

### Core Systems to Implement

#### Interaction Manager
```rust
pub struct InteractionManager {
    click_state: ClickState,
    selection: SelectionManager,
    drag_state: Option<DragOperation>,
    context_menu: Option<ContextMenu>,
}
```

#### Node System
```rust
pub struct Node {
    id: Uuid,
    node_type: NodeType,
    position: Vec2,
    size: Vec2,
    anchors: Vec<AnchorPoint>,
    properties: NodeProperties,
}

pub struct AnchorPoint {
    id: Uuid,
    position: Vec2,
    anchor_type: AnchorType, // Input/Output
    connected_to: Option<Uuid>,
}
```

#### Connection System
```rust
pub struct Connection {
    id: Uuid,
    from_node: Uuid,
    to_node: Uuid,
    from_anchor: Uuid,
    to_anchor: Uuid,
    control_points: Vec<Vec2>, // For curved connections
}
```

### Key Challenges & Solutions

#### 1. Coordinate System Complexity
- **Problem**: Multiple coordinate spaces (screen, canvas, scroll)
- **Solution**: Dedicated coordinate transformation system

#### 2. Performance with Large Projects
- **Problem**: 100+ nodes with complex connections
- **Solution**: Spatial partitioning, lazy rendering, efficient updates

#### 3. State Synchronization
- **Problem**: Keeping plot and writing views in sync
- **Solution**: Event-driven architecture with change tracking

#### 4. User Experience Consistency
- **Problem**: Intuitive interactions across different contexts
- **Solution**: Consistent interaction patterns, visual feedback

---

## Success Metrics

### Functional Completeness
- [ ] All planned interaction modes implemented
- [ ] Bidirectional synchronization working
- [ ] Performance acceptable for 100+ nodes

### User Experience
- [ ] Intuitive node creation and editing
- [ ] Smooth connection creation
- [ ] Responsive UI interactions

### Code Quality
- [ ] Comprehensive test coverage
- [ ] Clean architecture
- [ ] Performance benchmarks met

---

## Risk Mitigation

### Technical Risks
1. **Performance Degradation**: Regular profiling, optimization passes
2. **Complex State Management**: Event sourcing pattern, comprehensive testing
3. **UI Complexity**: Modular component design, user testing

### Timeline Risks
1. **Scope Creep**: Strict feature gating, MVP-focused development
2. **Technical Debt**: Regular refactoring, code reviews
3. **Integration Issues**: Incremental development, continuous integration

---

## Next Steps

1. **Immediate**: Fix node positioning for proper visibility
2. **This Week**: Implement core click/double-click system
3. **Next Week**: Begin connection system overhaul
4. **Monthly**: Review progress, adjust plan as needed

This plan provides a structured path to transform StoryForge into a professional visual story planning tool with industry-standard interaction patterns.</content>
<parameter name="filePath">/home/master/Desktop/temp/storyforge_rust/STORYFORGE_DEVELOPMENT_PLAN.md