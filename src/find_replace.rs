use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindReplaceManager {
    pub search_history: Vec<SearchQuery>,
    pub replace_history: Vec<ReplaceOperation>,
    pub current_match_index: usize,
    pub max_history_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub use_regex: bool,
    pub search_scope: SearchScope,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplaceOperation {
    pub query: String,
    pub replacement: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub use_regex: bool,
    pub replacements_made: usize,
    pub timestamp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchScope {
    CurrentChapter,
    AllChapters,
    Research,
    AllContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub chapter_id: Option<u32>,
    pub research_id: Option<String>,
    pub line_number: usize,
    pub start_position: usize,
    pub end_position: usize,
    pub matched_text: String,
    pub context_before: String,
    pub context_after: String,
    pub context_length: usize,
}

impl FindReplaceManager {
    pub fn new() -> Self {
        Self {
            search_history: Vec::new(),
            replace_history: Vec::new(),
            current_match_index: 0,
            max_history_size: 50,
        }
    }

    pub fn find(
        &mut self,
        query: &str,
        text: &str,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
        chapter_id: Option<u32>,
        research_id: Option<String>,
    ) -> Vec<SearchResult> {
        if query.is_empty() {
            return Vec::new();
        }

        // Add to history
        self.add_search_history(query, case_sensitive, whole_word, use_regex);

        let mut results = Vec::new();
        let lines: Vec<&str> = text.lines().collect();

        if use_regex {
            self.find_with_regex(
                query,
                text,
                case_sensitive,
                chapter_id,
                research_id,
                &mut results,
            );
        } else {
            self.find_with_text(
                query,
                text,
                case_sensitive,
                whole_word,
                chapter_id,
                research_id,
                &lines,
                &mut results,
            );
        }

        results
    }

    fn find_with_text(
        &self,
        query: &str,
        text: &str,
        case_sensitive: bool,
        whole_word: bool,
        chapter_id: Option<u32>,
        research_id: Option<String>,
        lines: &[&str],
        results: &mut Vec<SearchResult>,
    ) {
        let search_text = if case_sensitive {
            text.to_string()
        } else {
            text.to_lowercase()
        };

        let search_query = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        let mut pos = 0;
        while pos < search_text.len() {
            if let Some(found) = search_text[pos..].find(&search_query) {
                let start = pos + found;
                let end = start + query.len();

                // Check whole word constraint
                if whole_word {
                    let before = start
                        .checked_sub(1)
                        .and_then(|i| search_text.chars().nth(i));
                    let after = search_text.chars().nth(end);

                    let is_word_boundary =
                        |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric() && c != '_');

                    if !is_word_boundary(before) || !is_word_boundary(after) {
                        pos = end;
                        continue;
                    }
                }

                // Find line number
                let mut line_number = 0;
                let mut line_start = 0;
                for (i, line) in lines.iter().enumerate() {
                    let line_end = line_start + line.len() + 1; // +1 for newline
                    if start >= line_start && start < line_end {
                        line_number = i + 1;
                        break;
                    }
                    line_start = line_end;
                }

                // Get context
                let context_length = 50;
                let context_start = start.saturating_sub(context_length);
                let context_end = (end + context_length).min(text.len());

                let matched_text = text[start..end].to_string();
                let context_before = text[context_start..start].to_string();
                let context_after = text[end..context_end].to_string();

                results.push(SearchResult {
                    chapter_id,
                    research_id: research_id.clone(),
                    line_number,
                    start_position: start,
                    end_position: end,
                    matched_text,
                    context_before,
                    context_after,
                    context_length,
                });

                pos = end;
            } else {
                break;
            }
        }
    }

    fn find_with_regex(
        &self,
        pattern: &str,
        text: &str,
        case_sensitive: bool,
        chapter_id: Option<u32>,
        research_id: Option<String>,
        results: &mut Vec<SearchResult>,
    ) {
        let mut regex_builder = regex::RegexBuilder::new(pattern);

        if !case_sensitive {
            regex_builder.case_insensitive(true);
        }

        let regex = match regex_builder.build() {
            Ok(r) => r,
            Err(_) => return, // Invalid regex pattern
        };

        let lines: Vec<&str> = text.lines().collect();

        for (line_num, line) in lines.iter().enumerate() {
            for mat in regex.find_iter(line) {
                let start = mat.start();
                let end = mat.end();

                let context_length = 50;
                let line_start = line_num * (line.len() + 1);
                let absolute_start = line_start + start;
                let absolute_end = line_start + end;

                let context_start = start.saturating_sub(context_length);
                let context_end = (end + context_length).min(line.len());

                results.push(SearchResult {
                    chapter_id,
                    research_id: research_id.clone(),
                    line_number: line_num + 1,
                    start_position: absolute_start,
                    end_position: absolute_end,
                    matched_text: mat.as_str().to_string(),
                    context_before: line[context_start..start].to_string(),
                    context_after: line[end..context_end].to_string(),
                    context_length,
                });
            }
        }
    }

    pub fn find_all(
        &mut self,
        query: &str,
        chapters: &[(u32, String)],
        research_items: &[(String, String)],
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) -> Vec<SearchResult> {
        let mut all_results = Vec::new();

        // Search in chapters
        for (chapter_id, content) in chapters {
            let results = self.find(
                query,
                content,
                case_sensitive,
                whole_word,
                use_regex,
                Some(*chapter_id),
                None,
            );
            all_results.extend(results);
        }

        // Search in research
        for (research_id, content) in research_items {
            let results = self.find(
                query,
                content,
                case_sensitive,
                whole_word,
                use_regex,
                None,
                Some(research_id.clone()),
            );
            all_results.extend(results);
        }

        all_results
    }

    pub fn replace(
        &mut self,
        query: &str,
        replacement: &str,
        text: &str,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) -> (String, usize) {
        if query.is_empty() {
            return (text.to_string(), 0);
        }

        let mut result = String::new();
        let mut replacements = 0;

        if use_regex {
            let mut regex_builder = regex::RegexBuilder::new(query);
            if !case_sensitive {
                regex_builder.case_insensitive(true);
            }

            if let Ok(regex) = regex_builder.build() {
                let mut last_end = 0;
                for mat in regex.find_iter(text) {
                    result.push_str(&text[last_end..mat.start()]);
                    result.push_str(replacement);
                    last_end = mat.end();
                    replacements += 1;
                }
                result.push_str(&text[last_end..]);
            } else {
                return (text.to_string(), 0);
            }
        } else {
            let search_text = if case_sensitive {
                text.to_string()
            } else {
                text.to_lowercase()
            };

            let search_query = if case_sensitive {
                query.to_string()
            } else {
                query.to_lowercase()
            };

            let mut pos = 0;
            while pos < search_text.len() {
                if let Some(found) = search_text[pos..].find(&search_query) {
                    let start = pos + found;
                    let end = start + query.len();

                    // Check whole word constraint
                    if whole_word {
                        let before = start
                            .checked_sub(1)
                            .and_then(|i| search_text.chars().nth(i));
                        let after = search_text.chars().nth(end);

                        let is_word_boundary =
                            |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric() && c != '_');

                        if !is_word_boundary(before) || !is_word_boundary(after) {
                            pos = end;
                            continue;
                        }
                    }

                    result.push_str(&text[pos..start]);
                    result.push_str(replacement);
                    replacements += 1;
                    pos = end;
                } else {
                    result.push_str(&text[pos..]);
                    break;
                }
            }
        }

        self.add_replace_history(
            query,
            replacement,
            case_sensitive,
            whole_word,
            use_regex,
            replacements,
        );

        (result, replacements)
    }

    pub fn replace_all(
        &mut self,
        query: &str,
        replacement: &str,
        chapters: &mut Vec<(u32, String)>,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) -> usize {
        let mut total_replacements = 0;

        for (chapter_id, content) in chapters.iter_mut() {
            let (new_content, count) = self.replace(
                query,
                replacement,
                content,
                case_sensitive,
                whole_word,
                use_regex,
            );
            *content = new_content;
            total_replacements += count;
        }

        total_replacements
    }

    pub fn navigate_to_next_match<'a>(
        &mut self,
        results: &'a [SearchResult],
    ) -> Option<&'a SearchResult> {
        if results.is_empty() {
            return None;
        }

        self.current_match_index = (self.current_match_index + 1) % results.len();
        Some(&results[self.current_match_index])
    }

    pub fn navigate_to_previous_match<'a>(
        &mut self,
        results: &'a [SearchResult],
    ) -> Option<&'a SearchResult> {
        if results.is_empty() {
            return None;
        }

        self.current_match_index = if self.current_match_index == 0 {
            results.len() - 1
        } else {
            self.current_match_index - 1
        };
        Some(&results[self.current_match_index])
    }

    pub fn get_current_match<'a>(&self, results: &'a [SearchResult]) -> Option<&'a SearchResult> {
        if results.is_empty() {
            return None;
        }
        results.get(self.current_match_index)
    }

    pub fn get_match_count(&self) -> usize {
        self.search_history
            .last()
            .map(|q| self.count_matches_in_last_query(q))
            .unwrap_or(0)
    }

    fn count_matches_in_last_query(&self, query: &SearchQuery) -> usize {
        // This would need access to the content to count actual matches
        // For now, return a placeholder
        0
    }

    fn add_search_history(
        &mut self,
        query: &str,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
    ) {
        let search_query = SearchQuery {
            query: query.to_string(),
            case_sensitive,
            whole_word,
            use_regex,
            search_scope: SearchScope::AllContent,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        self.search_history.retain(|q| q.query != query);
        self.search_history.insert(0, search_query);

        if self.search_history.len() > self.max_history_size {
            self.search_history.truncate(self.max_history_size);
        }

        self.current_match_index = 0;
    }

    fn add_replace_history(
        &mut self,
        query: &str,
        replacement: &str,
        case_sensitive: bool,
        whole_word: bool,
        use_regex: bool,
        replacements_made: usize,
    ) {
        let operation = ReplaceOperation {
            query: query.to_string(),
            replacement: replacement.to_string(),
            case_sensitive,
            whole_word,
            use_regex,
            replacements_made,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        self.replace_history.insert(0, operation);

        if self.replace_history.len() > self.max_history_size {
            self.replace_history.truncate(self.max_history_size);
        }
    }

    pub fn get_search_history(&self) -> Vec<&SearchQuery> {
        self.search_history.iter().collect()
    }

    pub fn get_replace_history(&self) -> Vec<&ReplaceOperation> {
        self.replace_history.iter().collect()
    }

    pub fn clear_search_history(&mut self) {
        self.search_history.clear();
        self.current_match_index = 0;
    }

    pub fn clear_replace_history(&mut self) {
        self.replace_history.clear();
    }
}

impl Default for FindReplaceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_text() {
        let mut manager = FindReplaceManager::new();
        let text = "Hello world, hello universe";

        let results = manager.find("hello", text, false, false, false, Some(1), None);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_find_case_sensitive() {
        let mut manager = FindReplaceManager::new();
        let text = "Hello world, hello universe";

        let results = manager.find("Hello", text, true, false, false, Some(1), None);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_find_whole_word() {
        let mut manager = FindReplaceManager::new();
        let text = "The cat sat on the caterpillar";

        let results = manager.find("cat", text, false, true, false, Some(1), None);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_replace_text() {
        let mut manager = FindReplaceManager::new();
        let text = "Hello world, hello universe";

        let (new_text, count) = manager.replace("hello", "Hi", text, false, false, false);
        assert_eq!(count, 2);
        assert_eq!(new_text, "Hi world, Hi universe");
    }

    #[test]
    fn test_replace_case_sensitive() {
        let mut manager = FindReplaceManager::new();
        let text = "Hello world, hello universe";

        let (new_text, count) = manager.replace("Hello", "Hi", text, true, false, false);
        assert_eq!(count, 1);
        assert_eq!(new_text, "Hi world, hello universe");
    }

    #[test]
    fn test_search_history() {
        let mut manager = FindReplaceManager::new();
        manager.find("test", "test text", false, false, false, Some(1), None);
        manager.find("hello", "hello world", false, false, false, Some(1), None);

        let history = manager.get_search_history();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].query, "hello");
    }

    #[test]
    fn test_navigation() {
        let mut manager = FindReplaceManager::new();
        let text = "one two three one two three";

        let results = manager.find("one", text, false, false, false, Some(1), None);

        if let Some(match1) = manager.navigate_to_next_match(&results) {
            assert_eq!(match1.line_number, 1);
        }

        if let Some(match2) = manager.navigate_to_next_match(&results) {
            assert_eq!(match2.line_number, 1);
        }
    }

    #[test]
    fn test_find_all() {
        let mut manager = FindReplaceManager::new();
        let chapters = vec![
            (1, "Hello world".to_string()),
            (2, "Hello universe".to_string()),
        ];

        let results = manager.find_all("hello", &chapters, &[], false, false, false);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_context() {
        let mut manager = FindReplaceManager::new();
        let text = "The quick brown fox jumps over the lazy dog";

        let results = manager.find("fox", text, false, false, false, Some(1), None);
        assert_eq!(results.len(), 1);
        assert!(results[0].context_before.contains("brown"));
        assert!(results[0].context_after.contains("jumps"));
    }
}
