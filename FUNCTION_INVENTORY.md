# StoryForge Pro - Function Inventory

## Core Application (main.rs)
150:    fn default() -> Self {
180:    fn default() -> Self {
193:    fn default() -> Self {
234:    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
420:    fn show_context_menu(&mut self, ctx: &egui::Context, context_menu: &ContextMenuState) {
507:    fn update_theme(&self, ctx: &egui::Context) {
525:    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
553:    fn new_project(&mut self) {
559:    fn save_project(&mut self) {
564:    fn export_markdown(&mut self) {
570:    fn export_html(&mut self) {
576:    fn export_csv(&mut self) {
584:    fn handle_sidebar_actions(&mut self, actions: Vec<SidebarAction>) {
624:    fn show_settings_dialog(&mut self, ctx: &egui::Context) -> bool {
666:    fn show_about_dialog(&mut self, ctx: &egui::Context) -> bool {
690:    fn show_templates_dialog(&mut self, ctx: &egui::Context) -> bool {
729:    fn open_project(&mut self) {
756:    fn show_plot_view(&mut self, ctx: &egui::Context) {
867:    fn show_writing_view(&mut self, ctx: &egui::Context) {
888:    fn show_research_view(&mut self, ctx: &egui::Context) {

## Project Management (project.rs)
42:    fn default() -> Self {
67:    fn default() -> Self {
79:    pub fn new(name: String) -> Self {
121:    pub fn add_chapter(&mut self, mut chapter: Chapter) -> Uuid {
128:    pub fn get_chapter(&self, id: Uuid) -> Option<&Chapter> {
132:    pub fn get_chapter_mut(&mut self, id: Uuid) -> Option<&mut Chapter> {
136:    pub fn remove_chapter(&mut self, id: Uuid) -> bool {
146:    pub fn update_chapter(&mut self, id: Uuid, chapter: Chapter) -> bool {
156:    pub fn get_chapters_by_type(&self, node_type: NodeType) -> Vec<&Chapter> {
163:    pub fn get_root_chapters(&self) -> Vec<&Chapter> {
170:    pub fn get_total_word_count(&self) -> u32 {
174:    pub fn get_total_character_count(&self) -> u32 {
181:    pub fn create_snapshot(&mut self, description: String) -> Result<Uuid, String> {
205:    pub fn restore_snapshot(&mut self, snapshot_id: Uuid) -> Result<(), String> {
223:    pub fn update_daily_stats(&mut self, words_written: u32) {
229:    pub fn save_to_file(&self, path: &PathBuf) -> io::Result<()> {
235:    pub fn load_from_file(path: &PathBuf) -> io::Result<Self> {
242:    pub fn export_to_markdown(&self) -> String {
265:    pub fn export_to_html(&self) -> String {
323:    pub fn export_to_csv(&self) -> String {
342:    pub fn export_to_text(&self) -> String {
368:    pub fn validate(&self) -> Result<(), Vec<String>> {
412:    fn test_project_creation() {
420:    fn test_add_chapter() {
429:    fn test_word_count() {

## Rich Text Editor (rich_text.rs)
39:    fn default() -> Self {
59:    pub fn new() -> Self {
63:    pub fn set_style(&mut self, style: TextStyle, enabled: bool) {
67:    pub fn is_style_enabled(&self, style: TextStyle) -> bool {
71:    pub fn toggle_style(&mut self, style: TextStyle) {
76:    pub fn clear_styles(&mut self) {
83:    pub fn to_html(&self) -> String {
105:    pub fn to_html_close(&self) -> String {
127:    pub fn to_markdown(&self) -> String {
146:    pub fn to_markdown_close(&self) -> String {
173:    pub fn new(text: String) -> Self {
180:    pub fn with_format(text: String, format: TextFormat) -> Self {
192:    fn default() -> Self {
201:    pub fn new() -> Self {
205:    pub fn from_plain_text(text: String) -> Self {
213:    pub fn get_plain_text(&self) -> String {
217:    pub fn set_plain_text(&mut self, text: String) {
221:    pub fn append_text(&mut self, text: String) {
229:    pub fn insert_text(&mut self, position: usize, text: String) {
263:    pub fn delete_range(&mut self, start: usize, end: usize) {
298:    pub fn apply_format_to_range(&mut self, start: usize, end: usize, style: TextStyle) {
313:    pub fn get_word_count(&self) -> usize {
317:    pub fn get_character_count(&self) -> usize {
321:    pub fn get_paragraph_count(&self) -> usize {
328:    pub fn get_sentence_count(&self) -> usize {
335:    pub fn to_html(&self) -> String {
347:    pub fn to_markdown(&self) -> String {
359:    pub fn find(&self, query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
388:    pub fn replace(&mut self, query: &str, replacement: &str, case_sensitive: bool) -> usize {
423:    pub fn get_statistics(&self) -> TextStatistics {
446:    fn test_plain_text_creation() {
453:    fn test_text_insertion() {
460:    fn test_text_deletion() {
467:    fn test_format_application() {
474:    fn test_find() {
481:    fn test_replace() {
489:    fn test_html_conversion() {
497:    fn test_markdown_conversion() {

## Chapter Management (chapter.rs)
24:    pub fn color(&self) -> Color32 {
35:    pub fn title(&self) -> &'static str {
95:    fn default() -> Self {
122:    pub fn new(node_type: NodeType, title: String) -> Self {
132:    pub fn with_position(mut self, position: Vec2) -> Self {
137:    pub fn set_title(&mut self, title: String) {
142:    pub fn set_content(&mut self, content: String) {
148:    pub fn add_child(&mut self, child_id: Uuid) {
154:    pub fn remove_child(&mut self, child_id: Uuid) {
158:    pub fn set_parent(&mut self, parent_id: Option<Uuid>) {
162:    pub fn toggle_collapse(&mut self) {
166:    pub fn add_research_link(&mut self, research_id: Uuid) {
172:    pub fn remove_research_link(&mut self, research_id: Uuid) {
176:    pub fn get_bounds(&self) -> Rect {
180:    pub fn contains_point(&self, point: Pos2) -> bool {
184:    pub fn get_color(&self) -> Color32 {
203:    pub fn should_show_collapse_indicator(&self) -> bool {
207:    pub fn get_collapse_text(&self) -> &'static str {
215:    pub fn should_show_research_badge(&self) -> bool {
219:    pub fn get_research_count(&self) -> usize {
223:    pub fn paint(&mut self, painter: &egui::Painter, pos: Pos2, radius: f32, time: f32) {
322:    fn create_hexagon_points(pos: Pos2, radius: f32) -> Vec<Pos2> {
333:    fn create_star_points(pos: Pos2, radius: f32) -> Vec<Pos2> {
347:    fn create_diamond_points(pos: Pos2, radius: f32) -> Vec<Pos2> {
357:    pub fn x(&self) -> f32 {
361:    pub fn y(&self) -> f32 {
365:    pub fn set_x(&mut self, x: f32) {
369:    pub fn set_y(&mut self, y: f32) {
373:    pub fn parent(&self) -> Option<Uuid> {
377:    pub fn word_count(&self) -> u32 {
383:pub fn draw_node_shape(chapter: &Chapter, ui: &mut egui::Ui) -> Vec<Shape> {
425:fn create_hexagon_points(center: Pos2, radius: f32) -> Vec<Pos2> {
436:fn create_star_points(center: Pos2, radius: f32) -> Vec<Pos2> {
448:fn create_diamond_points(center: Pos2, radius: f32) -> Vec<Pos2> {

## Story Connections (connections.rs)
28:    fn default() -> Self {
44:    pub fn new(source_id: Uuid, target_id: Uuid) -> Self {
58:    pub fn render(&self, painter: &egui::Painter, start: Pos2, end: Pos2, zoom: f32) {
132:    pub fn new() -> Self {
138:    pub fn add_connection(&mut self, connection: Connection) {
142:    pub fn remove_connection(&mut self, connection_id: Uuid) {
146:    pub fn get_connections_for_node(&self, node_id: Uuid) -> Vec<&Connection> {
155:    fn default() -> Self {
165:    fn test_connection_creation() {
177:    fn test_connection_manager() {

## Comments System (comments.rs)
64:    pub fn new(chapter_id: Uuid, author: String, text: String) -> Self {
86:    pub fn add_reply(&mut self, author: String, text: String) -> String {
104:    pub fn remove_reply(&mut self, reply_id: &str) -> bool {
113:    pub fn resolve(&mut self) {
118:    pub fn unresolve(&mut self) {
123:    pub fn add_tag(&mut self, tag: String) {
130:    pub fn remove_tag(&mut self, tag: &str) {
135:    pub fn set_position(&mut self, x: f32, y: f32) {
140:    pub fn set_priority(&mut self, priority: CommentPriority) {
145:    pub fn get_reply_count(&self) -> usize {
149:    fn update_modified(&mut self) {
155:    pub fn new(chapter_id: Option<Uuid>, title: String, content: String, author: String) -> Self {
178:    pub fn set_position(&mut self, x: f32, y: f32) {
183:    pub fn set_size(&mut self, width: f32, height: f32) {
188:    pub fn set_color(&mut self, color: String) {
193:    pub fn toggle_expand(&mut self) {
198:    pub fn set_visible(&mut self, visible: bool) {
203:    pub fn contains_point(&self, x: f32, y: f32) -> bool {
210:    pub fn update_content(&mut self, content: String) {
215:    pub fn update_title(&mut self, title: String) {
220:    fn update_modified(&mut self) {
226:    pub fn new(chapter_id: Uuid, text_range: (usize, usize), text: String, author: String) -> Self {
244:    pub fn set_color(&mut self, color: String) {
248:    pub fn overlaps_with(&self, start: usize, end: usize) -> bool {
262:    pub fn new() -> Self {
271:    pub fn add_comment(&mut self, comment: Comment) -> String {
277:    pub fn get_comment(&self, id: &str) -> Option<&Comment> {
281:    pub fn get_comment_mut(&mut self, id: &str) -> Option<&mut Comment> {
285:    pub fn remove_comment(&mut self, id: &str) -> bool {
289:    pub fn get_comments_for_chapter(&self, chapter_id: Uuid) -> Vec<&Comment> {
296:    pub fn get_unresolved_comments(&self) -> Vec<&Comment> {
300:    pub fn get_comments_by_priority(&self, priority: CommentPriority) -> Vec<&Comment> {
307:    pub fn get_comments_by_tag(&self, tag: &str) -> Vec<&Comment> {
314:    pub fn search_comments(&self, query: &str) -> Vec<&Comment> {
329:    pub fn add_comment_box(&mut self, comment_box: CommentBox) -> String {
335:    pub fn get_comment_box(&self, id: &str) -> Option<&CommentBox> {
339:    pub fn get_comment_box_mut(&mut self, id: &str) -> Option<&mut CommentBox> {
343:    pub fn remove_comment_box(&mut self, id: &str) -> bool {
347:    pub fn get_comment_boxes_for_chapter(&self, chapter_id: Uuid) -> Vec<&CommentBox> {
354:    pub fn get_visible_comment_boxes(&self) -> Vec<&CommentBox> {
358:    pub fn get_comment_box_at_position(&self, x: f32, y: f32) -> Option<&CommentBox> {
365:    pub fn add_annotation(&mut self, annotation: Annotation) -> String {
371:    pub fn get_annotation(&self, id: &str) -> Option<&Annotation> {
375:    pub fn get_annotation_mut(&mut self, id: &str) -> Option<&mut Annotation> {
379:    pub fn remove_annotation(&mut self, id: &str) -> bool {
383:    pub fn get_annotations_for_chapter(&self, chapter_id: Uuid) -> Vec<&Annotation> {
390:    pub fn get_annotations_at_position(
401:    pub fn search_annotations(&self, query: &str) -> Vec<&Annotation> {
413:    pub fn get_statistics(&self) -> CommentStatistics {
424:    pub fn export_to_json(&self) -> Result<String, serde_json::Error> {
428:    pub fn import_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
450:    fn default() -> Self {
460:    fn test_comment_creation() {
469:    fn test_comment_replies() {
480:    fn test_comment_resolution() {
489:    fn test_comment_box_creation() {
502:    fn test_comment_box_contains_point() {
517:    fn test_annotation_creation() {
524:    fn test_annotation_overlap() {
532:    fn test_comment_manager() {
542:    fn test_comment_statistics() {

## Research Database (research.rs)
105:    pub fn new(name: String) -> Self {
128:    pub fn add_alias(&mut self, alias: String) {
135:    pub fn add_relationship(&mut self, character_id: String, description: String) {
140:    pub fn link_chapter(&mut self, chapter_id: Uuid) {
147:    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
152:    pub fn add_tag(&mut self, tag: String) {
159:    fn update_modified(&mut self) {
165:    pub fn new(name: String) -> Self {
187:    pub fn add_alias(&mut self, alias: String) {
194:    pub fn link_location(&mut self, location_id: String) {
201:    pub fn link_chapter(&mut self, chapter_id: Uuid) {
208:    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
213:    pub fn add_tag(&mut self, tag: String) {
220:    fn update_modified(&mut self) {
226:    pub fn new(name: String) -> Self {
247:    pub fn link_chapter(&mut self, chapter_id: Uuid) {
254:    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
259:    pub fn add_tag(&mut self, tag: String) {
266:    fn update_modified(&mut self) {
272:    pub fn new(name: String) -> Self {
293:    pub fn add_example(&mut self, example: String) {
300:    pub fn link_concept(&mut self, concept_id: String) {
307:    pub fn link_chapter(&mut self, chapter_id: Uuid) {
314:    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
319:    pub fn add_tag(&mut self, tag: String) {
326:    fn update_modified(&mut self) {
332:    pub fn new(title: String) -> Self {
350:    pub fn link_chapter(&mut self, chapter_id: Uuid) {
357:    pub fn unlink_chapter(&mut self, chapter_id: Uuid) {
362:    pub fn link_research(&mut self, research_id: String) {
369:    pub fn add_tag(&mut self, tag: String) {
376:    fn update_modified(&mut self) {
382:    pub fn new() -> Self {
392:    pub fn add_character(&mut self, character: Character) -> String {
398:    pub fn get_character(&self, id: &str) -> Option<&Character> {
402:    pub fn get_character_mut(&mut self, id: &str) -> Option<&mut Character> {
406:    pub fn remove_character(&mut self, id: &str) -> bool {
410:    pub fn add_location(&mut self, location: Location) -> String {
416:    pub fn get_location(&self, id: &str) -> Option<&Location> {
420:    pub fn get_location_mut(&mut self, id: &str) -> Option<&mut Location> {
424:    pub fn remove_location(&mut self, id: &str) -> bool {
428:    pub fn add_item(&mut self, item: Item) -> String {
434:    pub fn get_item(&self, id: &str) -> Option<&Item> {
438:    pub fn get_item_mut(&mut self, id: &str) -> Option<&mut Item> {
442:    pub fn remove_item(&mut self, id: &str) -> bool {
446:    pub fn add_concept(&mut self, concept: Concept) -> String {
452:    pub fn get_concept(&self, id: &str) -> Option<&Concept> {
456:    pub fn get_concept_mut(&mut self, id: &str) -> Option<&mut Concept> {
460:    pub fn remove_concept(&mut self, id: &str) -> bool {
464:    pub fn add_note(&mut self, note: Note) -> String {
470:    pub fn get_note(&self, id: &str) -> Option<&Note> {
474:    pub fn get_note_mut(&mut self, id: &str) -> Option<&mut Note> {
478:    pub fn remove_note(&mut self, id: &str) -> bool {
482:    pub fn search(&self, query: &str) -> Vec<ResearchResult> {
580:    pub fn get_research_for_chapter(&self, chapter_id: Uuid) -> Vec<ResearchResult> {
646:    pub fn get_all_tags(&self) -> Vec<String> {
694:    pub fn get_statistics(&self) -> ResearchStatistics {
734:    fn default() -> Self {
744:    fn test_character_creation() {
751:    fn test_database_creation() {
758:    fn test_add_character() {
767:    fn test_link_chapter() {
778:    fn test_search() {
790:    fn test_get_research_for_chapter() {

## Templates System (templates.rs)
65:    pub fn new() -> Self {
73:    fn load_builtin_templates(&mut self) {
579:    pub fn get_template(&self, id: &str) -> Option<&StoryTemplate> {
583:    pub fn get_all_templates(&self) -> Vec<&StoryTemplate> {
587:    pub fn get_templates_by_category(&self, category: TemplateCategory) -> Vec<&StoryTemplate> {
594:    pub fn add_template(&mut self, template: StoryTemplate) -> Result<(), String> {
602:    pub fn remove_template(&mut self, id: &str) -> bool {
606:    pub fn apply_template(
653:    pub fn search_templates(&self, query: &str) -> Vec<&StoryTemplate> {
674:    fn default() -> Self {
684:    fn test_template_manager_creation() {
690:    fn test_get_template() {
698:    fn test_apply_template() {
706:    fn test_search_templates() {
713:    fn test_add_custom_template() {

## Layout Algorithms (layouts.rs)
6:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String>;
17:    pub fn new() -> Self {
25:    fn position_children(
67:    fn calculate_subtree_width(
89:    fn default() -> Self {
95:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
143:    pub fn new() -> Self {
151:    pub fn with_radius(radius: f32) -> Self {
161:    fn default() -> Self {
167:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
195:    pub fn new() -> Self {
205:    pub fn with_columns(columns: usize) -> Self {
217:    fn default() -> Self {
223:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
248:    pub fn new() -> Self {
258:    fn default() -> Self {
264:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
292:    pub fn new() -> Self {
303:    fn default() -> Self {
309:    fn apply(&self, chapters: &mut [Chapter]) -> Result<(), String> {
379:    pub fn new() -> Self {
391:    pub fn apply_layout(&self, name: &str, chapters: &mut [Chapter]) -> Result<(), String> {
400:    pub fn get_available_layouts(&self) -> Vec<String> {
406:    fn default() -> Self {
417:    fn create_test_chapters() -> Vec<Chapter> {
426:    fn test_tree_layout() {
437:    fn test_circular_layout() {
453:    fn test_grid_layout() {
465:    fn test_spiral_layout() {
476:    fn test_layout_manager() {

## Theme System (theme.rs)
151:    fn default() -> Self {
165:    pub fn new() -> Self {
169:    pub fn load_default_themes(&mut self) {
194:    pub fn apply_theme(&mut self, theme_id: &str) -> bool {
213:    pub fn apply_theme_colors(&self, ctx: &egui::Context) {
281:    pub fn get_color_for_node_type(&self, node_type: &crate::chapter::NodeType) -> egui::Color32 {
294:    pub fn add_custom_theme(&mut self, theme: Theme) {
298:    pub fn remove_theme(&mut self, theme_id: &str) -> bool {
307:    pub fn get_available_themes(&self) -> Vec<&str> {
311:    pub fn export_current_theme(&self) -> Result<String, serde_json::Error> {
315:    pub fn import_theme(&mut self, theme_json: &str) -> Result<(), serde_json::Error> {
323:    pub fn light() -> Self {
409:    pub fn dark() -> Self {
495:    pub fn high_contrast() -> Self {
512:    pub fn sepia() -> Self {
618:    fn default() -> Self {
630:    pub fn new() -> Self {
634:    pub fn show(&mut self, ctx: &egui::Context, theme_manager: &mut ThemeManager) -> bool {
762:    fn show_color_customizer(&mut self, ui: &mut egui::Ui) {
835:    fn color_picker_row(ui: &mut egui::Ui, label: &str, color: &mut egui::Color32) -> bool {
843:    fn show_typography_customizer(&mut self, ui: &mut egui::Ui) {
907:    fn heading_size_row(ui: &mut egui::Ui, label: &str, size: &mut f32) -> bool {
914:    fn show_spacing_customizer(&mut self, ui: &mut egui::Ui) {
958:    fn spacing_row(ui: &mut egui::Ui, label: &str, value: &mut f32) -> bool {
965:    fn show_shapes_customizer(&mut self, ui: &mut egui::Ui) {
979:    fn show_animations_customizer(&mut self, ui: &mut egui::Ui) {
1042:    fn show_preview_info(&mut self, ui: &mut egui::Ui) {
1061:    fn show_theme_preview(&mut self, ui: &mut egui::Ui) {

## Spell Check (spellcheck.rs)
21:    pub fn new() -> Self {
27:    pub fn add_word(&mut self, word: String) {
31:    pub fn remove_word(&mut self, word: String) {
35:    pub fn contains(&self, word: &str) -> bool {
39:    pub fn clear(&mut self) {
43:    pub fn word_count(&self) -> usize {
49:    fn default() -> Self {
65:    pub fn new() -> Self {
76:    pub fn load_default_dictionary(&mut self) -> Result<(), String> {
676:    pub fn add_to_dictionary(&mut self, word: String) {
680:    pub fn add_to_user_dictionary(&mut self, word: String) {
684:    pub fn check_text(&self, text: &str) -> Vec<SpellingError> {
718:    fn clean_word(&self, word: &str) -> String {
724:    fn should_check_word(&self, word: &str) -> bool {
757:    fn is_valid_word(&self, word: &str) -> bool {
762:    fn get_suggestions(&self, word: &str) -> Vec<String> {
782:    fn similarity(&self, word1: &str, word2: &str) -> f64 {
794:    fn levenshtein_distance(&self, s1: &str, s2: &str) -> usize {
834:    pub fn set_ignore_urls(&mut self, ignore: bool) {
838:    pub fn set_ignore_emails(&mut self, ignore: bool) {
842:    pub fn set_ignore_numbers(&mut self, ignore: bool) {
846:    pub fn set_min_word_length(&mut self, length: usize) {
850:    pub fn get_dictionary_size(&self) -> usize {
854:    pub fn get_user_dictionary_size(&self) -> usize {
858:    pub fn export_user_dictionary(&self, path: &PathBuf) -> std::io::Result<()> {
869:    pub fn import_user_dictionary(&mut self, path: &PathBuf) -> std::io::Result<()> {
879:    fn default() -> Self {
889:    fn test_spellchecker_creation() {
895:    fn test_load_dictionary() {
902:    fn test_word_validation() {
910:    fn test_text_checking() {
920:    fn test_user_dictionary() {
927:    fn test_suggestions() {
936:    fn test_levenshtein_distance() {

## Undo/Redo System (undo_redo.rs)
80:    fn execute(&mut self, command: Command) -> Result<(), String>;
81:    fn undo(&mut self) -> Result<(), String>;
82:    fn redo(&mut self) -> Result<(), String>;
83:    fn can_undo(&self) -> bool;
84:    fn can_redo(&self) -> bool;
85:    fn clear(&mut self);
86:    fn get_undo_stack_size(&self) -> usize;
87:    fn get_redo_stack_size(&self) -> usize;
100:    pub fn new() -> Self {
110:    pub fn execute(&mut self, command: Command) -> Result<(), String> {
127:    pub fn begin_batch(&mut self) {
132:    pub fn end_batch(&mut self) -> Result<(), String> {
154:    pub fn undo(&mut self) -> Result<Option<Command>, String> {
164:    pub fn redo(&mut self) -> Result<Option<Command>, String> {
174:    pub fn can_undo(&self) -> bool {
178:    pub fn can_redo(&self) -> bool {
182:    pub fn clear(&mut self) {
189:    pub fn get_undo_stack_size(&self) -> usize {
193:    pub fn get_redo_stack_size(&self) -> usize {
197:    pub fn set_max_undo_steps(&mut self, max: usize) {
204:    pub fn peek_undo(&self) -> Option<&Command> {
208:    pub fn peek_redo(&self) -> Option<&Command> {
214:    fn default() -> Self {
226:    pub fn new(project: crate::project::Project) -> Self {
233:    pub fn execute_command(&mut self, command: Command) -> Result<(), String> {
301:    pub fn undo(&mut self) -> Result<(), String> {
308:    pub fn redo(&mut self) -> Result<(), String> {
315:    fn undo_command(&mut self, command: Command) -> Result<(), String> {
380:    pub fn can_undo(&self) -> bool {
384:    pub fn can_redo(&self) -> bool {
388:    pub fn clear_history(&mut self) {
392:    pub fn get_undo_stack_size(&self) -> usize {
396:    pub fn get_redo_stack_size(&self) -> usize {
400:    pub fn begin_batch(&mut self) {
404:    pub fn end_batch(&mut self) -> Result<(), String> {
416:    fn test_undo_redo_manager() {
437:    fn test_batch_commands() {
462:    fn test_project_executor() {
483:    fn test_max_undo_steps() {

## Autosave Manager (autosave.rs)
28:    pub fn new(autosave_directory: PathBuf, project_name: String) -> Self {
40:    pub fn set_interval(&mut self, seconds: u64) {
44:    pub fn set_enabled(&mut self, enabled: bool) {
48:    pub fn set_max_autosaves(&mut self, max: usize) {
53:    pub fn should_autosave(&self) -> bool {
65:    pub fn create_autosave(
111:    pub fn load_autosave(&self, id: &str) -> Result<crate::project::Project, String> {
122:    pub fn delete_autosave(&mut self, id: &str) -> Result<(), String> {
141:    pub fn get_latest_autosave(&self) -> Option<&AutosaveEntry> {
145:    pub fn get_autosave(&self, id: &str) -> Option<&AutosaveEntry> {
149:    pub fn get_all_autosaves(&self) -> Vec<&AutosaveEntry> {
153:    pub fn get_autosave_count(&self) -> usize {
157:    pub fn get_total_autosave_size(&self) -> u64 {
161:    pub fn cleanup_old_autosaves(&mut self) {
176:    fn cleanup_orphaned_files(&mut self) {
190:    pub fn clear_all_autosaves(&mut self) -> Result<(), String> {
203:    pub fn export_autosave(&self, id: &str, destination: &PathBuf) -> Result<(), String> {
214:    pub fn import_autosave(
248:    pub fn get_autosave_statistics(&self) -> AutosaveStatistics {
279:    fn test_autosave_manager_creation() {
289:    fn test_should_autosave() {
301:    fn test_create_autosave() {
316:    fn test_load_autosave() {
332:    fn test_delete_autosave() {
347:    fn test_max_autosaves() {
364:    fn test_autosave_statistics() {
383:    fn test_clear_all_autosaves() {

## Snapshot System (snapshot.rs)
26:    pub fn new() -> Self {
36:    pub fn create_snapshot(
63:    pub fn create_auto_snapshot(&mut self, project: &Project) -> Result<Option<Uuid>, String> {
90:    pub fn restore_snapshot(
108:    pub fn delete_snapshot(&mut self, snapshot_id: Uuid) -> Result<(), String> {
119:    pub fn get_snapshot(&self, snapshot_id: Uuid) -> Option<&Snapshot> {
123:    pub fn get_all_snapshots(&self) -> Vec<&Snapshot> {
127:    pub fn get_auto_snapshots(&self) -> Vec<&Snapshot> {
131:    pub fn get_manual_snapshots(&self) -> Vec<&Snapshot> {
135:    pub fn get_snapshot_count(&self) -> usize {
139:    pub fn get_total_size(&self) -> u64 {
143:    pub fn cleanup_old_snapshots(&mut self) {
158:    pub fn clear_all_snapshots(&mut self) {
163:    pub fn clear_auto_snapshots(&mut self) {
167:    pub fn export_snapshot(&self, snapshot_id: Uuid) -> Result<String, String> {
175:    pub fn import_snapshot(
198:    pub fn compare_snapshots(
231:    pub fn set_max_snapshots(&mut self, max: usize) {
236:    pub fn enable_auto_snapshot(&mut self, enabled: bool) {
240:    pub fn set_auto_snapshot_interval(&mut self, hours: u32) {
244:    pub fn check_and_create_auto_snapshot(
263:    fn default() -> Self {
276:    fn test_snapshot_creation() {
288:    fn test_snapshot_restoration() {
308:    fn test_auto_snapshot() {
319:    fn test_snapshot_deletion() {
332:    fn test_snapshot_cleanup() {
348:    fn test_snapshot_comparison() {

## Daily Statistics (daily_stats.rs)
31:    pub fn new() -> Self {
41:    pub fn record_words(&mut self, date: NaiveDate, words: u32) {
61:    pub fn start_session(&mut self, date: NaiveDate) -> String {
82:    pub fn end_session(&mut self, date: NaiveDate, session_id: &str, words: u32) {
100:    pub fn get_words_for_date(&self, date: NaiveDate) -> u32 {
107:    pub fn get_time_spent_for_date(&self, date: NaiveDate) -> u32 {
114:    pub fn get_sessions_for_date(&self, date: NaiveDate) -> Vec<&WritingSession> {
121:    pub fn get_average_words_per_day(&self, days: u32) -> u32 {
143:    pub fn get_average_words_per_session(&self, days: u32) -> u32 {
163:    pub fn get_total_time_spent(&self) -> u32 {
170:    pub fn get_average_session_length(&self) -> u32 {
184:    pub fn set_goal_reached(&mut self, date: NaiveDate, reached: bool) {
190:    pub fn is_goal_reached(&self, date: NaiveDate, goal: u32) -> bool {
194:    pub fn get_goal_progress(&self, date: NaiveDate, goal: u32) -> f64 {
203:    pub fn get_days_this_week(&self) -> u32 {
219:    pub fn get_words_this_week(&self) -> u32 {
233:    pub fn get_words_this_month(&self) -> u32 {
249:    pub fn get_best_day(&self) -> Option<NaiveDate> {
256:    pub fn get_best_word_count(&self) -> u32 {
264:    pub fn update_streaks(&mut self) {
284:    pub fn get_weekly_summary(&self) -> WeeklySummary {
293:    pub fn get_monthly_summary(&self) -> MonthlySummary {
303:    pub fn export_to_csv(&self) -> String {
326:    pub fn clear_old_data(&mut self, days: u32) {
351:    fn default() -> Self {
362:    fn test_stats_creation() {
369:    fn test_record_words() {
378:    fn test_session_tracking() {
389:    fn test_streak_calculation() {
402:    fn test_average_calculation() {
414:    fn test_goal_progress() {
424:    fn test_csv_export() {

## Find & Replace (find_replace.rs)
54:    pub fn new() -> Self {
63:    pub fn find(
108:    fn find_with_text(
193:    fn find_with_regex(
243:    pub fn find_all(
285:    pub fn replace(
377:    pub fn replace_all(
404:    pub fn navigate_to_next_match<'a>(
416:    pub fn navigate_to_previous_match<'a>(
432:    pub fn get_current_match<'a>(&self, results: &'a [SearchResult]) -> Option<&'a SearchResult> {
439:    pub fn get_match_count(&self) -> usize {
446:    fn count_matches_in_last_query(&self, query: &SearchQuery) -> usize {
452:    fn add_search_history(
478:    fn add_replace_history(
504:    pub fn get_search_history(&self) -> Vec<&SearchQuery> {
508:    pub fn get_replace_history(&self) -> Vec<&ReplaceOperation> {
512:    pub fn clear_search_history(&mut self) {
517:    pub fn clear_replace_history(&mut self) {
523:    fn default() -> Self {
533:    fn test_find_text() {
542:    fn test_find_case_sensitive() {
551:    fn test_find_whole_word() {
560:    fn test_replace_text() {
570:    fn test_replace_case_sensitive() {
580:    fn test_search_history() {
591:    fn test_navigation() {
607:    fn test_find_all() {
619:    fn test_context() {

## Keyboard Shortcuts (keyboard_shortcuts.rs)
122:    pub fn none() -> Self {
131:    pub fn ctrl() -> Self {
140:    pub fn alt() -> Self {
149:    pub fn shift() -> Self {
158:    pub fn ctrl_shift() -> Self {
167:    pub fn ctrl_alt() -> Self {
178:    pub fn new(key: Key, modifiers: Modifiers, action: ShortcutAction) -> Self {
186:    pub fn from_string(shortcut_str: &str, action: ShortcutAction) -> Result<Self, String> {
244:    pub fn to_string(&self) -> String {
295:    pub fn matches(&self, key: &egui::Key, modifiers: &egui::Modifiers) -> bool {
380:    fn default() -> Self {
388:    pub fn new() -> Self {
395:    pub fn load_defaults(&mut self) {
493:    pub fn register_shortcut(&mut self, shortcut: Shortcut) {
517:    pub fn get_shortcut(&self, action: &ShortcutAction) -> Option<&Shortcut> {
521:    pub fn get_action(
604:    pub fn get_all_shortcuts(&self) -> Vec<&Shortcut> {
608:    pub fn remove_shortcut(&mut self, action: &ShortcutAction) {
615:    pub fn clear_all(&mut self) {
631:    fn default() -> Self {
644:    pub fn new() -> Self {
650:    pub fn show(&mut self, ctx: &egui::Context) -> bool {
750:    fn show_shortcuts_table(
861:    pub fn handle_key_input(&mut self, key: &egui::Key, modifiers: &egui::Modifiers) {
888:    fn egui_to_shortcut(
979:    fn shortcuts(&self) -> &HashMap<ShortcutAction, Shortcut> {

## Presentation Mode (presentation.rs)
45:    pub fn new() -> Self {
56:    pub fn start(&mut self, chapters: &[Chapter]) {
64:    pub fn stop(&mut self) {
70:    pub fn prepare_chapters(&self, chapters: &[Chapter]) -> Vec<PresentationChapter> {
107:    pub fn next(&mut self) -> bool {
119:    pub fn previous(&mut self) -> bool {
131:    pub fn go_to_index(&mut self, index: usize) -> bool {
143:    pub fn go_to_id(&mut self, chapter_id: Uuid) -> bool {
156:    pub fn go_to_first(&mut self) -> bool {
160:    pub fn go_to_last(&mut self) -> bool {
167:    pub fn navigate_history_back(&mut self) -> bool {
177:    pub fn navigate_history_forward(&mut self) -> bool {
187:    pub fn get_current_chapter(&self) -> Option<&PresentationChapter> {
195:    pub fn get_next_chapter(&self) -> Option<&PresentationChapter> {
203:    pub fn get_previous_chapter(&self) -> Option<&PresentationChapter> {
211:    pub fn get_child_chapters(&self) -> Vec<&PresentationChapter> {
223:    pub fn get_outline(&self) -> Vec<(usize, String, NodeType)> {
231:    pub fn get_progress(&self) -> f64 {
238:    pub fn get_current_position(&self) -> (usize, usize) {
242:    pub fn get_navigation_info(&self) -> NavigationInfo {
253:    pub fn search(&self, query: &str) -> Vec<usize> {
266:    pub fn jump_to_next_child(&mut self) -> bool {
276:    pub fn jump_to_parent(&mut self, parent_map: &HashMap<Uuid, Option<Uuid>>) -> bool {
288:    pub fn jump_to_sibling(&mut self, direction: Direction) -> bool {
312:    fn get_chapter_level(&self, chapter_id: Uuid) -> u32 {
330:    fn find_parent_id(&self, chapter_id: Uuid) -> Option<Uuid> {
343:    pub fn get_statistics(&self) -> PresentationStatistics {
396:    fn default() -> Self {
402:    fn default() -> Self {
421:    fn test_presentation_creation() {
428:    fn test_start_presentation() {
441:    fn test_navigation() {
457:    fn test_progress() {
470:    fn test_search() {
486:    fn test_navigation_info() {

## Preview Line (preview_line.rs)
11:    pub fn new(start: Pos2, end: Pos2, color: Color32, dashed: bool) -> Self {
15:    pub fn render(&self, painter: &Painter) {
24:    fn render_dashed_line(&self, painter: &Painter) {

## Sidebar (sidebar.rs)
28:    fn default() -> Self {
63:    pub fn new() -> Self {
67:    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) -> Vec<SidebarAction> {
151:    fn show_chapters_view(
291:    fn show_outline_view(
334:    fn show_bookmarks_view(
357:    fn show_search_view(
389:    fn show_sidebar_footer(&self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) {
429:    pub fn handle_action(&mut self, action: &SidebarAction) {
452:    pub fn new() -> Self {
459:    pub fn build_tree(&mut self, chapters: &[Chapter]) {
472:    pub fn get_children(&self, chapter_id: Uuid) -> &[Uuid] {
479:    pub fn is_root(&self, chapter_id: Uuid) -> bool {

## Toolbar (toolbar.rs)
30:    fn default() -> Self {
69:    pub fn new() -> Self {
74:    pub fn show_view_toolbar(&mut self, ui: &mut egui::Ui, view_state: ViewState) {
94:    pub fn show_main_toolbar(&mut self, ui: &mut egui::Ui) {
114:    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) -> Vec<ToolbarAction> {
255:    pub fn update_state(
268:    pub fn show_context_toolbar(
392:    fn default() -> Self {
402:    pub fn show(&mut self, ctx: &egui::Context) -> Vec<ToolbarAction> {

## Status Bar (status_bar.rs)
58:    fn default() -> Self {
92:    pub fn new() -> Self {
96:    pub fn show(&mut self, ui: &mut egui::Ui, project: &Arc<Mutex<Project>>) {
210:    fn update_status(&mut self, project: &Arc<Mutex<Project>>) {
230:    fn get_memory_usage(&self) -> Result<f32, Box<dyn std::error::Error>> {
236:    pub fn set_message(
247:    pub fn set_info_message(&mut self, message: String) {
255:    pub fn set_success_message(&mut self, message: String) {
263:    pub fn set_warning_message(&mut self, message: String) {
271:    pub fn set_error_message(&mut self, message: String) {
279:    pub fn set_auto_save_status(&mut self, status: AutoSaveStatus) {
295:    pub fn update_cursor_position(&mut self, line: usize, column: usize) {
300:    pub fn update_selection(&mut self, selected_length: usize) {
304:    pub fn set_zoom_level(&mut self, zoom: f32) {
308:    pub fn set_current_view(&mut self, view: ViewState) {
312:    pub fn toggle_visibility(&mut self) {
316:    pub fn configure(&mut self, config: StatusBarConfig) {
343:    fn default() -> Self {
365:    fn default() -> Self {
375:    pub fn new() -> Self {
379:    pub fn show(&mut self, ctx: &egui::Context) -> bool {
454:    pub fn open(&mut self, current_config: StatusBarConfig) {

## Main Menu (main_menu.rs)
127:    fn default() -> Self {
138:    pub fn new() -> Self {
142:    pub fn show(&mut self, ui: &mut egui::Ui, current_view: ViewState) -> Vec<MenuAction> {
805:    pub fn add_recent_project(&mut self, project_path: String) {
816:    pub fn clear_recent_projects(&mut self) {
820:    pub fn get_recent_projects(&self) -> &[String] {
842:    fn default() -> Self {
852:    pub fn new() -> Self {
856:    pub fn show(&mut self, ctx: &egui::Context) -> Vec<MenuAction> {
892:    fn show_editor_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
940:    fn show_chapter_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
960:    fn show_node_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
980:    fn show_research_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
999:    fn show_sidebar_context_menu(&mut self, ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
1009:    pub fn show_at(&mut self, position: egui::Pos2, menu_type: ContextMenuType) {
1015:    pub fn hide(&mut self) {

## User Interaction (interaction.rs)
79:    pub fn new() -> Self {
109:    pub fn handle_input(&mut self, ctx: &egui::Context, chapters: &[crate::chapter::Chapter]) -> Vec<InteractionAction> {
116:    pub fn handle_input_with_mouse(&mut self, ctx: &egui::Context, chapters: &[crate::chapter::Chapter], mouse_pos: Option<Pos2>) -> Vec<InteractionAction> {
199:    fn handle_primary_pressed(&mut self, pointer: &egui::PointerState, current_pos: Pos2, chapters: &[crate::chapter::Chapter], actions: &mut Vec<InteractionAction>, now: Instant) {
230:    fn handle_primary_released(&mut self, pointer: &egui::PointerState, current_pos: Pos2, actions: &mut Vec<InteractionAction>) {
252:    fn handle_right_click(&mut self, current_pos: Pos2, chapters: &[crate::chapter::Chapter], actions: &mut Vec<InteractionAction>) {
264:    fn handle_keyboard_input(&mut self, ctx: &egui::Context, actions: &mut Vec<InteractionAction>) {
288:    fn is_double_click(&mut self, pos: Pos2, now: Instant) -> bool {
311:    fn select_node(&mut self, node_id: Uuid, actions: &mut Vec<InteractionAction>) {
321:    fn start_multi_select(&mut self, pos: Pos2, actions: &mut Vec<InteractionAction>) {
332:    fn end_multi_select(&mut self, actions: &mut Vec<InteractionAction>) {
338:    pub fn get_node_at_position(&self, pos: Pos2, chapters: &[crate::chapter::Chapter]) -> Option<Uuid> {
352:    pub fn screen_to_world(&self, screen_pos: Pos2) -> Pos2 {
357:    pub fn world_to_screen(&self, world_pos: Pos2) -> Pos2 {
363:    fn default() -> Self {

## Visual Effects (visual_effects.rs)
5:pub fn apply_hover_glow(painter: &egui::Painter, rect: Rect, base_color: Color32, intensity: f32) {
19:pub fn apply_selection_pulse(painter: &egui::Painter, rect: Rect, color: Color32, time: f32) {
27:pub fn render_status_badge(painter: &egui::Painter, pos: Pos2, status: &str) {
37:pub fn render_progress_arc(painter: &egui::Painter, center: Pos2, radius: f32, progress: f32, color: Color32) {

## Touch Optimizations (touch_optimizations.rs)
97:    fn default() -> Self {
118:    pub fn new() -> Self {
122:    pub fn detect_touch_device(&mut self) {
128:    pub fn configure_for_touch(&mut self) {
141:    pub fn configure_for_desktop(&mut self) {
150:    pub fn handle_touch_input(&mut self, ctx: &egui::Context) -> Vec<TouchAction> {
173:    pub fn show_touch_ui(&mut self, ui: &mut egui::Ui) {
188:    pub fn create_touch_button(&self, text: &str, icon: Option<&str>) -> egui::Button {
200:    pub fn create_touch_toolbar(&self) -> TouchToolbar {
216:    fn default() -> Self {
229:    pub fn new() -> Self {
233:    pub fn process_touch(&mut self, touch: TouchPoint) -> Vec<TouchAction> {
264:    fn update_gesture(
312:    pub fn end_gesture(&mut self, touch_id: u64) -> Vec<TouchAction> {
389:    pub fn new(optimizer: &TouchOptimizer) -> Self {
486:    pub fn show(&mut self, ctx: &egui::Context) -> Vec<TouchToolbarAction> {
556:    pub fn toggle_visibility(&mut self) {
577:    fn default() -> Self {
588:    pub fn new() -> Self {
592:    pub fn show(&mut self, ui: &mut egui::Ui) -> Option<String> {
639:    pub fn toggle_visibility(&mut self) {
650:    fn default() -> Self {
659:    pub fn new() -> Self {
663:    pub fn tap(&self) {
670:    pub fn long_press(&self) {
676:    pub fn error(&self) {

## Writing Modes (writing_modes.rs)
53:    pub fn new() -> Self {
62:    pub fn set_mode(&mut self, mode: WritingMode) {
66:    pub fn get_current_mode(&self) -> &str {
75:    pub fn is_typewriter_mode(&self) -> bool {
79:    pub fn is_distraction_free_mode(&self) -> bool {
83:    pub fn is_hemingway_mode(&self) -> bool {
87:    pub fn apply_typewriter_settings(&self, content: &str) -> TypewriterView {
100:    pub fn apply_hemingway_analysis(&self, content: &str) -> HemingwayAnalysis {
147:    fn calculate_readability_score(&self, content: &str) -> f64 {
167:    fn count_syllables(&self, word: &str) -> usize {
197:    pub fn get_distraction_free_stylesheet(&self) -> String {
222:    fn default() -> Self {
235:    fn default() -> Self {
249:    fn default() -> Self {
264:    fn default() -> Self {
288:    pub fn get_issues_count(&self) -> usize {
292:    pub fn get_summary(&self) -> String {
307:    pub fn get_grade_level(&self) -> String {
326:    fn test_writing_mode_manager() {
335:    fn test_typewriter_mode() {
347:    fn test_hemingway_analysis() {
363:    fn test_syllable_count() {
372:    fn test_distraction_free_stylesheet() {
382:    fn test_readability_score() {
395:    fn test_hemingway_summary() {
408:    fn test_grade_level() {

## Settings (settings.rs)
130:    fn default() -> Self {
191:    fn default() -> Self {
205:    fn default() -> Self {
216:    fn default() -> Self {
229:    fn default() -> Self {
263:    fn default() -> Self {
275:    pub fn new() -> Self {
279:    pub fn show(&mut self, ctx: &egui::Context, project: &Arc<Mutex<Project>>) -> bool {
378:    fn show_general_tab(&mut self, ui: &mut egui::Ui) {
406:    fn show_editor_tab(&mut self, ui: &mut egui::Ui) {
467:    fn show_writing_tab(&mut self, ui: &mut egui::Ui) {
502:    fn show_spellcheck_tab(&mut self, ui: &mut egui::Ui) {
557:    fn show_appearance_tab(&mut self, ui: &mut egui::Ui) {
602:    fn show_export_tab(&mut self, ui: &mut egui::Ui) {
670:    fn show_research_tab(&mut self, ui: &mut egui::Ui) {
732:    fn show_performance_tab(&mut self, ui: &mut egui::Ui) {
758:    fn show_privacy_tab(&mut self, ui: &mut egui::Ui) {
777:    pub fn apply_settings(&self, project: &Arc<Mutex<Project>>) {
784:    pub fn load_from_project(&mut self, project: &Arc<Mutex<Project>>) {
793:pub fn load_settings() -> ApplicationSettings {
798:pub fn save_settings(settings: &ApplicationSettings) -> Result<(), Box<dyn std::error::Error>> {

## Application Core (app.rs)
30:fn parse_hex_color(hex: &str) -> Option<egui::Color32> {
78:    fn default() -> Self {
161:    fn default() -> Self {
167:    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
232:    pub fn new_project(&mut self) {
254:    pub fn open_project(&mut self, path: PathBuf) -> Result<(), String> {
271:    pub fn save_project(&mut self) -> Result<(), String> {
290:    pub fn save_project_as(&mut self) -> Result<(), String> {
315:    pub fn create_chapter(&mut self, position: Vec2) -> String {
338:    pub fn delete_chapter(&mut self, id: &str) {
354:    pub fn update_chapter(&mut self, id: &str, content: String) {
364:    pub fn create_connection(&mut self, from_id: String, to_id: String) {
381:    pub fn delete_connection(&mut self, id: &str) {
387:    pub fn apply_layout(&mut self, mut layout: impl LayoutAlgorithm) {
402:    pub fn add_research_item(&mut self, item: ResearchItem) {
408:    pub fn delete_research_item(&mut self, id: &str) {
414:    fn mark_dirty(&mut self) {
418:    pub fn get_total_word_count(&self) -> u32 {
422:    pub fn get_chapter_by_id(&self, id: &str) -> Option<&Chapter> {
426:    pub fn get_chapter_mut(&mut self, id: &str) -> Option<&mut Chapter> {
430:    pub fn set_selected_chapter(&mut self, id: Option<String>) {
434:    pub fn get_selected_chapter(&self) -> Option<&Chapter> {
439:    pub fn get_selected_chapter_mut(&mut self) -> Option<&mut Chapter> {
445:    pub fn toggle_chapters_panel(&mut self) {
449:    pub fn toggle_research_panel(&mut self) {
453:    pub fn toggle_statistics_panel(&mut self) {
457:    pub fn toggle_properties_panel(&mut self) {
461:    pub fn set_zoom(&mut self, zoom: f32) {
465:    pub fn zoom_in(&mut self) {
469:    pub fn zoom_out(&mut self) {
473:    pub fn reset_zoom(&mut self) {
478:    pub fn fit_to_view(&mut self) {
509:    pub fn update_daily_stats(&mut self) {
523:    pub fn get_writing_streak(&self) -> u32 {
541:    fn save(&mut self, storage: &mut dyn eframe::Storage) {
545:    fn update(&mut self, ctx: &egui::Context, frame: &mut Frame) {
568:    fn show_welcome_screen(&mut self, ctx: &egui::Context) {
621:    fn show_main_interface(&mut self, ctx: &egui::Context) {
812:    fn show_main_content(&mut self, ctx: &egui::Context) {
821:    fn show_plot_view(&mut self, ctx: &egui::Context) {
860:    fn show_writing_view(&mut self, ctx: &egui::Context) {
881:    fn show_chapters_panel_ui(&mut self, ui: &mut egui::Ui) {
913:    fn show_writing_chapters_panel_ui(&mut self, ui: &mut egui::Ui) {
945:    fn show_writing_editor_ui(&mut self, ui: &mut egui::Ui) {
993:    fn show_writing_tools_ui(&mut self, ui: &mut egui::Ui) {
1048:    fn show_settings_view(&mut self, ctx: &egui::Context) {
1059:    fn show_research_view(&mut self, ctx: &egui::Context) {
1080:    fn show_canvas(&mut self, ui: &mut egui::Ui) {
1157:    fn show_research_panel_ui(&mut self, ui: &mut egui::Ui) {
1180:    fn show_statistics_ui(&mut self, ui: &mut egui::Ui) {
1196:    fn show_chapter_properties_ui(&mut self, ui: &mut egui::Ui, chapter_id: &str) {
1246:    fn show_presentation_mode(&mut self, ctx: &egui::Context) {
1286:    fn draw_grid(&self, painter: &egui::Painter, rect: &egui::Rect) {
1313:    fn draw_hierarchy_tree_lines(&self, painter: &egui::Painter, transform: &egui::emath::TSTransform) {
1341:    fn draw_connection(&self, painter: &egui::Painter, connection: &crate::connection::Connection, transform: &egui::emath::TSTransform) {
1396:    fn draw_comment_boxes(&self, ui: &mut egui::Ui, painter: &egui::Painter, transform: &egui::emath::TSTransform) {
1446:    fn draw_chapter_node(&self, ui: &mut egui::Ui, painter: &egui::Painter, chapter: &crate::chapter::Chapter, is_selected: bool, transform: &egui::emath::TSTransform) -> Option<egui::Response> {
1497:    fn show_settings_view(&mut self, ctx: &egui::Context) {
1508:    fn show_settings_ui(&mut self, ui: &mut egui::Ui) {
1585:    fn show_research_view(&mut self, ctx: &egui::Context) {
1606:    fn show_research_categories_ui(&mut self, ui: &mut egui::Ui) {
1651:    fn show_research_content_ui(&mut self, ui: &mut egui::Ui) {
1677:    fn show_research_tools_ui(&mut self, ui: &mut egui::Ui) {

## About Dialog (about_dialog.rs)
20:    fn default() -> Self {
31:    pub fn new() -> Self {
35:    pub fn show_dialog(&mut self, ctx: &egui::Context) -> bool {
117:    fn show_about_tab(&self, ui: &mut egui::Ui) {
198:    fn show_credits_tab(&self, ui: &mut egui::Ui) {
275:    fn show_license_tab(&self, ui: &mut egui::Ui) {
344:    fn show_third_party_tab(&self, ui: &mut egui::Ui) {
423:    fn show_updates_tab(&self, ui: &mut egui::Ui) {
529:    pub fn show(&mut self) {
533:    pub fn hide(&mut self) {
556:    fn default() -> Self {
566:    pub fn new() -> Self {
570:    pub fn show_help(&mut self, ctx: &egui::Context) -> bool {
715:    fn show_welcome_content(&self, ui: &mut egui::Ui) {
756:    fn show_user_guide_content(&self, ui: &mut egui::Ui) {
764:    fn show_quick_start_content(&self, ui: &mut egui::Ui) {
772:    fn show_features_content(&self, ui: &mut egui::Ui) {
780:    fn show_troubleshooting_content(&self, ui: &mut egui::Ui) {
788:    fn show_faq_content(&self, ui: &mut egui::Ui) {
796:    fn show_contact_content(&self, ui: &mut egui::Ui) {
826:    pub fn show(&mut self) {
830:    pub fn hide(&mut self) {

## Test Suite (tests.rs)
34:    fn test_project_creation() {
42:    fn test_add_chapter() {
53:    fn test_remove_chapter() {
63:    fn test_project_serialization() {
81:    fn test_rich_text_document() {
93:    fn test_text_statistics() {
105:    fn test_spell_checker() {
119:    fn test_template_manager() {
136:    fn test_layout_algorithms() {
161:    fn test_connection_manager() {

## Summary

This function inventory provides a comprehensive overview of all public and private functions across the StoryForge Pro codebase. The application is organized into the following major functional areas:

- **Core Application**: Main UI logic and application state management
- **Project Management**: Project creation, loading, saving, and metadata handling
- **Rich Text Editor**: Advanced text editing with formatting capabilities
- **Chapter Management**: Chapter creation, organization, and navigation
- **Story Connections**: Linking chapters and story elements
- **Comments System**: Inline and chapter-level commenting
- **Research Database**: External research material management
- **Templates**: Project and chapter templates
- **Layout Algorithms**: Visual story planning and organization
- **Theme System**: UI theming and customization
- **Spell Check**: Writing assistance and proofreading
- **Undo/Redo**: Change history management
- **Autosave**: Automatic project saving
- **Snapshot System**: Project versioning
- **Daily Statistics**: Writing analytics and progress tracking
- **Find & Replace**: Text search and modification
- **Keyboard Shortcuts**: Input handling and shortcuts
- **Presentation Mode**: Story presentation and reading
- **Preview Line**: Text preview functionality
- **UI Components**: Sidebar, toolbar, status bar, main menu
- **User Interaction**: Input handling and user experience
- **Visual Effects**: UI animations and visual enhancements
- **Touch Optimizations**: Mobile and touch device support
- **Writing Modes**: Different writing interfaces and modes
- **Settings**: Application configuration and preferences
- **About Dialog**: Application information and credits
- **Test Suite**: Comprehensive testing framework
