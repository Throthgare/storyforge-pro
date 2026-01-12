use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingModeManager {
    pub current_mode: WritingMode,
    pub typewriter_settings: TypewriterSettings,
    pub distraction_free_settings: DistractionFreeSettings,
    pub hemingway_settings: HemingwaySettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WritingMode {
    Normal,
    Typewriter,
    DistractionFree,
    Hemingway,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypewriterSettings {
    pub enabled: bool,
    pub line_height: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub show_progress_indicator: bool,
    pub center_text: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistractionFreeSettings {
    pub enabled: bool,
    pub hide_sidebar: bool,
    pub hide_toolbar: bool,
    pub hide_statusbar: bool,
    pub background_color: String,
    pub text_color: String,
    pub font_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HemingwaySettings {
    pub enabled: bool,
    pub highlight_complex_sentences: bool,
    pub highlight_adverbs: bool,
    pub highlight_passive_voice: bool,
    pub complex_sentence_threshold: usize,
    pub adverb_color: String,
    pub complex_color: String,
    pub passive_color: String,
}

impl WritingModeManager {
    pub fn new() -> Self {
        Self {
            current_mode: WritingMode::Normal,
            typewriter_settings: TypewriterSettings::default(),
            distraction_free_settings: DistractionFreeSettings::default(),
            hemingway_settings: HemingwaySettings::default(),
        }
    }

    pub fn set_mode(&mut self, mode: WritingMode) {
        self.current_mode = mode;
    }

    pub fn get_current_mode(&self) -> &str {
        match self.current_mode {
            WritingMode::Normal => "normal",
            WritingMode::Typewriter => "typewriter",
            WritingMode::DistractionFree => "distraction_free",
            WritingMode::Hemingway => "hemingway",
        }
    }

    pub fn is_typewriter_mode(&self) -> bool {
        self.current_mode == WritingMode::Typewriter
    }

    pub fn is_distraction_free_mode(&self) -> bool {
        self.current_mode == WritingMode::DistractionFree
    }

    pub fn is_hemingway_mode(&self) -> bool {
        self.current_mode == WritingMode::Hemingway
    }

    pub fn apply_typewriter_settings(&self, content: &str) -> TypewriterView {
        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        let focus_line_index = lines.len() / 2;

        TypewriterView {
            lines,
            focus_line_index,
            padding_top: self.typewriter_settings.padding_top,
            padding_bottom: self.typewriter_settings.padding_bottom,
            show_progress: self.typewriter_settings.show_progress_indicator,
        }
    }

    pub fn apply_hemingway_analysis(&self, content: &str) -> HemingwayAnalysis {
        let mut complex_sentences = Vec::new();
        let mut adverbs = Vec::new();
        let mut passive_voice = Vec::new();

        let sentences: Vec<&str> = content.split(&['.', '!', '?'][..]).collect();

        for (i, sentence) in sentences.iter().enumerate() {
            let sentence = sentence.trim();
            if sentence.is_empty() {
                continue;
            }

            // Check for complex sentences (based on word count)
            let word_count = sentence.split_whitespace().count();
            if word_count > self.hemingway_settings.complex_sentence_threshold {
                complex_sentences.push((i, sentence.to_string(), word_count));
            }

            // Check for adverbs (words ending in -ly)
            let words: Vec<&str> = sentence.split_whitespace().collect();
            for word in &words {
                if word.to_lowercase().ends_with("ly") && word.len() > 3 {
                    adverbs.push((i, word.to_string()));
                }
            }

            // Simple passive voice detection (is/are/was/were + past participle)
            let lower = sentence.to_lowercase();
            if lower.contains("is ")
                || lower.contains("are ")
                || lower.contains("was ")
                || lower.contains("were ")
            {
                passive_voice.push((i, sentence.to_string()));
            }
        }

        HemingwayAnalysis {
            complex_sentences,
            adverbs,
            passive_voice,
            total_sentences: sentences.len(),
            readability_score: self.calculate_readability_score(content),
        }
    }

    fn calculate_readability_score(&self, content: &str) -> f64 {
        let words: Vec<&str> = content.split_whitespace().collect();
        let sentences: Vec<&str> = content
            .split(&['.', '!', '?'][..])
            .filter(|s| !s.trim().is_empty())
            .collect();
        let syllables = words.iter().map(|w| self.count_syllables(w)).sum::<usize>();

        if words.is_empty() || sentences.is_empty() {
            return 0.0;
        }

        // Flesch Reading Ease
        let avg_sentence_length = words.len() as f64 / sentences.len() as f64;
        let avg_syllables_per_word = syllables as f64 / words.len() as f64;

        let score = 206.835 - (1.015 * avg_sentence_length) - (84.6 * avg_syllables_per_word);
        score.max(0.0).min(100.0)
    }

    fn count_syllables(&self, word: &str) -> usize {
        let word = word.to_lowercase();
        let word = word.trim_matches(|c: char| !c.is_alphabetic());

        if word.is_empty() {
            return 0;
        }

        let mut count = 0;
        let mut prev_char_was_vowel = false;
        let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];

        for (i, c) in word.chars().enumerate() {
            let is_vowel = vowels.contains(&c);

            if is_vowel && !prev_char_was_vowel {
                count += 1;
            }

            // Handle silent 'e' at the end
            if i == word.len() - 1 && c == 'e' && count > 1 {
                count -= 1;
            }

            prev_char_was_vowel = is_vowel;
        }

        count.max(1)
    }

    pub fn get_distraction_free_stylesheet(&self) -> String {
        let settings = &self.distraction_free_settings;

        format!(
            r#"
            body {{
                background-color: {};
                color: {};
                font-size: {}px;
                margin: 0;
                padding: 40px;
                line-height: 1.8;
            }}
            .editor {{
                max-width: 800px;
                margin: 0 auto;
                font-family: Georgia, serif;
            }}
            "#,
            settings.background_color, settings.text_color, settings.font_size
        )
    }
}

impl Default for TypewriterSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            line_height: 1.5,
            padding_top: 200.0,
            padding_bottom: 200.0,
            show_progress_indicator: true,
            center_text: true,
        }
    }
}

impl Default for DistractionFreeSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            hide_sidebar: true,
            hide_toolbar: true,
            hide_statusbar: true,
            background_color: "#2C2C2C".to_string(),
            text_color: "#E0E0E0".to_string(),
            font_size: 16,
        }
    }
}

impl Default for HemingwaySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            highlight_complex_sentences: true,
            highlight_adverbs: true,
            highlight_passive_voice: true,
            complex_sentence_threshold: 20,
            adverb_color: "#FF6B6B".to_string(),
            complex_color: "#FFE66D".to_string(),
            passive_color: "#4ECDC4".to_string(),
        }
    }
}

impl Default for WritingModeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct TypewriterView {
    pub lines: Vec<String>,
    pub focus_line_index: usize,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub show_progress: bool,
}

#[derive(Debug, Clone)]
pub struct HemingwayAnalysis {
    pub complex_sentences: Vec<(usize, String, usize)>,
    pub adverbs: Vec<(usize, String)>,
    pub passive_voice: Vec<(usize, String)>,
    pub total_sentences: usize,
    pub readability_score: f64,
}

impl HemingwayAnalysis {
    pub fn get_issues_count(&self) -> usize {
        self.complex_sentences.len() + self.adverbs.len() + self.passive_voice.len()
    }

    pub fn get_summary(&self) -> String {
        format!(
            "Readability Score: {:.1}/100\n\
             Total Sentences: {}\n\
             Complex Sentences: {}\n\
             Adverbs Found: {}\n\
             Passive Voice Instances: {}",
            self.readability_score,
            self.total_sentences,
            self.complex_sentences.len(),
            self.adverbs.len(),
            self.passive_voice.len()
        )
    }

    pub fn get_grade_level(&self) -> String {
        match self.readability_score {
            90.0..=100.0 => "5th Grade".to_string(),
            80.0..=89.9 => "6th Grade".to_string(),
            70.0..=79.9 => "7th Grade".to_string(),
            60.0..=69.9 => "8th/9th Grade".to_string(),
            50.0..=59.9 => "10th-12th Grade".to_string(),
            30.0..=49.9 => "College".to_string(),
            0.0..=29.9 => "College Graduate".to_string(),
            _ => "Unknown".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_writing_mode_manager() {
        let manager = WritingModeManager::new();
        assert_eq!(manager.get_mode(), WritingMode::Normal);

        manager.set_mode(WritingMode::Typewriter);
        assert!(manager.is_typewriter_mode());
    }

    #[test]
    fn test_typewriter_mode() {
        let mut manager = WritingModeManager::new();
        manager.set_mode(WritingMode::Typewriter);

        let content = "Line 1\nLine 2\nLine 3\nLine 4\nLine 5";
        let view = manager.apply_typewriter_settings(content);

        assert_eq!(view.lines.len(), 5);
        assert_eq!(view.focus_line_index, 2);
    }

    #[test]
    fn test_hemingway_analysis() {
        let mut manager = WritingModeManager::new();
        manager.set_mode(WritingMode::Hemingway);

        let content = "The cat quickly ran across the street. \
                       The dog was chasing it very rapidly. \
                       This is a very long sentence that contains many words and goes on for quite some time without really ending or stopping at any point in the near future.";

        let analysis = manager.apply_hemingway_analysis(content);

        assert!(analysis.complex_sentences.len() > 0);
        assert!(analysis.adverbs.len() > 0);
        assert!(analysis.readability_score >= 0.0 && analysis.readability_score <= 100.0);
    }

    #[test]
    fn test_syllable_count() {
        let manager = WritingModeManager::new();

        assert_eq!(manager.count_syllables("hello"), 2);
        assert_eq!(manager.count_syllables("cat"), 1);
        assert_eq!(manager.count_syllables("beautiful"), 3);
    }

    #[test]
    fn test_distraction_free_stylesheet() {
        let manager = WritingModeManager::new();
        let css = manager.get_distraction_free_stylesheet();

        assert!(css.contains("background-color"));
        assert!(css.contains("color"));
        assert!(css.contains("font-size"));
    }

    #[test]
    fn test_readability_score() {
        let manager = WritingModeManager::new();

        let simple_text = "The cat sat. The dog ran.";
        let score = manager.calculate_readability_score(simple_text);
        assert!(score > 80.0);

        let complex_text = "The magnificent feline creature, having been previously seated upon the velvet cushion, decided to relocate its position to an alternative location within the room.";
        let score = manager.calculate_readability_score(complex_text);
        assert!(score < 80.0);
    }

    #[test]
    fn test_hemingway_summary() {
        let mut manager = WritingModeManager::new();
        manager.set_mode(WritingMode::Hemingway);

        let content = "The cat ran. The dog ran.";
        let analysis = manager.apply_hemingway_analysis(content);
        let summary = analysis.get_summary();

        assert!(summary.contains("Readability Score"));
        assert!(summary.contains("Total Sentences"));
    }

    #[test]
    fn test_grade_level() {
        let manager = WritingModeManager::new();

        let analysis = HemingwayAnalysis {
            complex_sentences: vec![],
            adverbs: vec![],
            passive_voice: vec![],
            total_sentences: 10,
            readability_score: 85.0,
        };

        assert_eq!(analysis.get_grade_level(), "6th Grade");
    }
}
