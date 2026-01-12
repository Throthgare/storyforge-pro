use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellingError {
    pub word: String,
    pub position: usize,
    pub length: usize,
    pub suggestions: Vec<String>,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDictionary {
    pub words: HashSet<String>,
}

impl UserDictionary {
    pub fn new() -> Self {
        Self {
            words: HashSet::new(),
        }
    }

    pub fn add_word(&mut self, word: String) {
        self.words.insert(word.to_lowercase());
    }

    pub fn remove_word(&mut self, word: String) {
        self.words.remove(&word.to_lowercase());
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(&word.to_lowercase())
    }

    pub fn clear(&mut self) {
        self.words.clear();
    }

    pub fn word_count(&self) -> usize {
        self.words.len()
    }
}

impl Default for UserDictionary {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellChecker {
    dictionary: HashSet<String>,
    user_dictionary: UserDictionary,
    ignore_urls: bool,
    ignore_emails: bool,
    ignore_numbers: bool,
    min_word_length: usize,
}

impl SpellChecker {
    pub fn new() -> Self {
        Self {
            dictionary: HashSet::new(),
            user_dictionary: UserDictionary::new(),
            ignore_urls: true,
            ignore_emails: true,
            ignore_numbers: true,
            min_word_length: 2,
        }
    }

    pub fn load_default_dictionary(&mut self) -> Result<(), String> {
        // Common English words dictionary
        let common_words = vec![
            "the",
            "be",
            "to",
            "of",
            "and",
            "a",
            "in",
            "that",
            "have",
            "i",
            "it",
            "for",
            "not",
            "on",
            "with",
            "he",
            "as",
            "you",
            "do",
            "at",
            "this",
            "but",
            "his",
            "by",
            "from",
            "they",
            "we",
            "say",
            "her",
            "she",
            "or",
            "an",
            "will",
            "my",
            "one",
            "all",
            "would",
            "there",
            "their",
            "what",
            "so",
            "up",
            "out",
            "if",
            "about",
            "who",
            "get",
            "which",
            "go",
            "me",
            "when",
            "make",
            "can",
            "like",
            "time",
            "no",
            "just",
            "him",
            "know",
            "take",
            "people",
            "into",
            "year",
            "your",
            "good",
            "some",
            "could",
            "them",
            "see",
            "other",
            "than",
            "then",
            "now",
            "look",
            "only",
            "come",
            "its",
            "over",
            "think",
            "also",
            "back",
            "after",
            "use",
            "two",
            "how",
            "our",
            "work",
            "first",
            "well",
            "way",
            "even",
            "new",
            "want",
            "because",
            "any",
            "these",
            "give",
            "day",
            "most",
            "us",
            "is",
            "are",
            "was",
            "were",
            "been",
            "being",
            "has",
            "had",
            "did",
            "does",
            "am",
            "hello",
            "world",
            "story",
            "writing",
            "chapter",
            "character",
            "plot",
            "scene",
            "dialogue",
            "narrative",
            "prose",
            "fiction",
            "novel",
            "book",
            "author",
            "writer",
            "creative",
            "imagination",
            "inspiration",
            "ideas",
            "theme",
            "setting",
            "protagonist",
            "antagonist",
            "conflict",
            "resolution",
            "climax",
            "exposition",
            "rising",
            "falling",
            "action",
            "point",
            "view",
            "pacing",
            "tension",
            "mood",
            "tone",
            "voice",
            "style",
            "genre",
            "fantasy",
            "science",
            "mystery",
            "romance",
            "thriller",
            "horror",
            "adventure",
            "historical",
            "literary",
            "drama",
            "comedy",
            "tragedy",
            "satire",
            "walked",
            "ran",
            "jumped",
            "flew",
            "swam",
            "drove",
            "rode",
            "sat",
            "stood",
            "lay",
            "slept",
            "ate",
            "drank",
            "saw",
            "heard",
            "felt",
            "thought",
            "knew",
            "believed",
            "hoped",
            "dreamed",
            "wished",
            "wanted",
            "needed",
            "loved",
            "hated",
            "feared",
            "trusted",
            "doubted",
            "suspected",
            "accused",
            "blamed",
            "forgave",
            "accepted",
            "rejected",
            "chose",
            "decided",
            "planned",
            "prepared",
            "started",
            "finished",
            "completed",
            "failed",
            "succeeded",
            "tried",
            "attempted",
            "managed",
            "controlled",
            "influenced",
            "persuaded",
            "convinced",
            "deceived",
            "lied",
            "told",
            "spoke",
            "shouted",
            "whispered",
            "screamed",
            "cried",
            "laughed",
            "smiled",
            "frowned",
            "nodded",
            "shook",
            "pointed",
            "waved",
            "touched",
            "held",
            "grabbed",
            "threw",
            "caught",
            "dropped",
            "picked",
            "carried",
            "moved",
            "pushed",
            "pulled",
            "opened",
            "closed",
            "locked",
            "unlocked",
            "entered",
            "exited",
            "escaped",
            "followed",
            "led",
            "guided",
            "directed",
            "obeyed",
            "disobeyed",
            "helped",
            "hurt",
            "healed",
            "cured",
            "killed",
            "saved",
            "rescued",
            "protected",
            "defended",
            "attacked",
            "fought",
            "battled",
            "won",
            "lost",
            "died",
            "lived",
            "grew",
            "changed",
            "remained",
            "stayed",
            "left",
            "arrived",
            "returned",
            "departed",
            "traveled",
            "journeyed",
            "explored",
            "discovered",
            "invented",
            "created",
            "built",
            "constructed",
            "destroyed",
            "demolished",
            "rebuilt",
            "restored",
            "fixed",
            "repaired",
            "broke",
            "damaged",
            "ruined",
            "improved",
            "enhanced",
            "developed",
            "progressed",
            "regressed",
            "advanced",
            "retreated",
            "continued",
            "stopped",
            "paused",
            "waited",
            "rushed",
            "hurried",
            "lingered",
            "stayed",
            "remained",
            "disappeared",
            "vanished",
            "appeared",
            "emerged",
            "arose",
            "rose",
            "fell",
            "dropped",
            "climbed",
            "descended",
            "ascended",
            "jumped",
            "leaped",
            "hopped",
            "skipped",
            "danced",
            "sang",
            "played",
            "worked",
            "studied",
            "learned",
            "taught",
            "educated",
            "trained",
            "practiced",
            "exercised",
            "rested",
            "relaxed",
            "slept",
            "dreamed",
            "imagined",
            "remembered",
            "forgot",
            "recalled",
            "reminded",
            "recognized",
            "identified",
            "named",
            "called",
            "described",
            "explained",
            "clarified",
            "defined",
            "illustrated",
            "demonstrated",
            "showed",
            "displayed",
            "presented",
            "introduced",
            "mentioned",
            "referred",
            "alluded",
            "suggested",
            "implied",
            "meant",
            "intended",
            "planned",
            "designed",
            "organized",
            "arranged",
            "sorted",
            "classified",
            "categorized",
            "grouped",
            "collected",
            "gathered",
            "assembled",
            "accumulated",
            "saved",
            "stored",
            "kept",
            "preserved",
            "maintained",
            "sustained",
            "supported",
            "assisted",
            "helped",
            "served",
            "provided",
            "supplied",
            "offered",
            "gave",
            "donated",
            "contributed",
            "shared",
            "distributed",
            "allocated",
            "assigned",
            "granted",
            "awarded",
            "rewarded",
            "honored",
            "praised",
            "criticized",
            "blamed",
            "accused",
            "charged",
            "convicted",
            "sentenced",
            "punished",
            "fined",
            "jailed",
            "imprisoned",
            "released",
            "freed",
            "liberated",
            "captured",
            "arrested",
            "detained",
            "questioned",
            "interrogated",
            "investigated",
            "examined",
            "inspected",
            "checked",
            "tested",
            "analyzed",
            "evaluated",
            "assessed",
            "measured",
            "calculated",
            "computed",
            "estimated",
            "determined",
            "decided",
            "concluded",
            "deduced",
            "inferred",
            "assumed",
            "presumed",
            "guessed",
            "speculated",
            "theorized",
            "hypothesized",
            "predicted",
            "forecast",
            "prophesied",
            "prophesied",
            "prognosticated",
            "anticipated",
            "expected",
            "hoped",
            "wished",
            "desired",
            "wanted",
            "needed",
            "required",
            "demanded",
            "requested",
            "asked",
            "begged",
            "pleaded",
            "implored",
            "prayed",
            "cursed",
            "swore",
            "promised",
            "vowed",
            "pledged",
            "swore",
            "agreed",
            "disagreed",
            "argued",
            "debated",
            "discussed",
            "negotiated",
            "bargained",
            "compromised",
            "accepted",
            "rejected",
            "refused",
            "denied",
            "admitted",
            "confessed",
            "acknowledged",
            "recognized",
            "realized",
            "understood",
            "comprehended",
            "grasped",
            "perceived",
            "noticed",
            "observed",
            "watched",
            "looked",
            "saw",
            "viewed",
            "witnessed",
            "experienced",
            "endured",
            "suffered",
            "tolerated",
            "bore",
            "withstood",
            "resisted",
            "opposed",
            "fought",
            "battled",
            "struggled",
            "competed",
            "contested",
            "challenged",
            "dared",
            "risked",
            "ventured",
            "braved",
            "faced",
            "confronted",
            "encountered",
            "met",
            "greeted",
            "welcomed",
            "received",
            "accepted",
            "entertained",
            "hosted",
            "visited",
            "toured",
            "explored",
            "traveled",
            "journeyed",
            "voyaged",
            "sailed",
            "flew",
            "drove",
            "rode",
            "walked",
            "ran",
            "jogged",
            "hiked",
            "climbed",
            "descended",
            "fell",
            "dropped",
            "jumped",
            "leaped",
            "hopped",
            "skipped",
            "bounded",
            "sprang",
            "dashed",
            "rushed",
            "hurried",
            "sprinted",
            "raced",
            "galloped",
            "cantered",
            "trotted",
            "ambled",
            "strolled",
            "wandered",
            "roamed",
            "drifted",
            "floated",
            "sailed",
            "swam",
            "dove",
            "dived",
            "plunged",
            "submerged",
            "surfaced",
            "emerged",
            "appeared",
            "vanished",
            "disappeared",
            "faded",
            "dimmed",
            "brightened",
            "shone",
            "glowed",
            "radiated",
            "sparkled",
            "twinkled",
            "glittered",
            "flashed",
            "blinked",
            "winked",
        ];

        for word in common_words {
            self.dictionary.insert(word.to_string());
        }

        Ok(())
    }

    pub fn add_to_dictionary(&mut self, word: String) {
        self.dictionary.insert(word.to_lowercase());
    }

    pub fn add_to_user_dictionary(&mut self, word: String) {
        self.user_dictionary.add_word(word);
    }

    pub fn check_text(&self, text: &str) -> Vec<SpellingError> {
        let mut errors = Vec::new();
        let lines: Vec<&str> = text.lines().collect();

        for (line_num, line) in lines.iter().enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let mut column = 0;

            for word in words {
                let word_start = column;
                let word_len = word.len();
                let word_clean = self.clean_word(word);

                if self.should_check_word(&word_clean) {
                    if !self.is_valid_word(&word_clean) {
                        let suggestions = self.get_suggestions(&word_clean);
                        errors.push(SpellingError {
                            word: word_clean.clone(),
                            position: word_start,
                            length: word_len,
                            suggestions,
                            line: line_num + 1,
                            column: word_start + 1,
                        });
                    }
                }

                column += word_len + 1; // +1 for space
            }
        }

        errors
    }

    fn clean_word(&self, word: &str) -> String {
        // Remove punctuation from start and end
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        word.to_lowercase()
    }

    fn should_check_word(&self, word: &str) -> bool {
        // Skip empty words
        if word.is_empty() {
            return false;
        }

        // Skip words shorter than minimum length
        if word.len() < self.min_word_length {
            return false;
        }

        // Skip numbers
        if self.ignore_numbers && word.chars().all(|c| c.is_numeric()) {
            return false;
        }

        // Skip URLs
        if self.ignore_urls
            && (word.starts_with("http://")
                || word.starts_with("https://")
                || word.starts_with("www."))
        {
            return false;
        }

        // Skip emails
        if self.ignore_emails && word.contains('@') {
            return false;
        }

        true
    }

    fn is_valid_word(&self, word: &str) -> bool {
        let word_lower = word.to_lowercase();
        self.dictionary.contains(&word_lower) || self.user_dictionary.contains(word)
    }

    fn get_suggestions(&self, word: &str) -> Vec<String> {
        let mut suggestions: Vec<String> = self
            .dictionary
            .iter()
            .filter(|dict_word| self.similarity(word, dict_word) > 0.6)
            .map(|s| s.clone())
            .collect();

        suggestions.sort_by(|a, b| {
            let sim_a = self.similarity(word, a);
            let sim_b = self.similarity(word, b);
            sim_b
                .partial_cmp(&sim_a)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        suggestions.truncate(5);
        suggestions
    }

    fn similarity(&self, word1: &str, word2: &str) -> f64 {
        // Simple Levenshtein distance-based similarity
        let distance = self.levenshtein_distance(word1, word2);
        let max_len = word1.len().max(word2.len());

        if max_len == 0 {
            return 1.0;
        }

        1.0 - (distance as f64 / max_len as f64)
    }

    fn levenshtein_distance(&self, s1: &str, s2: &str) -> usize {
        let chars1: Vec<char> = s1.chars().collect();
        let chars2: Vec<char> = s2.chars().collect();
        let len1 = chars1.len();
        let len2 = chars2.len();

        if len1 == 0 {
            return len2;
        }
        if len2 == 0 {
            return len1;
        }

        let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];

        for i in 0..=len1 {
            matrix[i][0] = i;
        }
        for j in 0..=len2 {
            matrix[0][j] = j;
        }

        for i in 1..=len1 {
            for j in 1..=len2 {
                let cost = if chars1[i - 1] == chars2[j - 1] { 0 } else { 1 };
                matrix[i][j] = [
                    matrix[i - 1][j] + 1,
                    matrix[i][j - 1] + 1,
                    matrix[i - 1][j - 1] + cost,
                ]
                .iter()
                .min()
                .copied()
                .unwrap();
            }
        }

        matrix[len1][len2]
    }

    pub fn set_ignore_urls(&mut self, ignore: bool) {
        self.ignore_urls = ignore;
    }

    pub fn set_ignore_emails(&mut self, ignore: bool) {
        self.ignore_emails = ignore;
    }

    pub fn set_ignore_numbers(&mut self, ignore: bool) {
        self.ignore_numbers = ignore;
    }

    pub fn set_min_word_length(&mut self, length: usize) {
        self.min_word_length = length;
    }

    pub fn get_dictionary_size(&self) -> usize {
        self.dictionary.len()
    }

    pub fn get_user_dictionary_size(&self) -> usize {
        self.user_dictionary.word_count()
    }

    pub fn export_user_dictionary(&self, path: &PathBuf) -> std::io::Result<()> {
        let content: String = self
            .user_dictionary
            .words
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(path, content)
    }

    pub fn import_user_dictionary(&mut self, path: &PathBuf) -> std::io::Result<()> {
        let content = std::fs::read_to_string(path)?;
        for word in content.lines() {
            self.user_dictionary.add_word(word.to_string());
        }
        Ok(())
    }
}

impl Default for SpellChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spellchecker_creation() {
        let checker = SpellChecker::new();
        assert_eq!(checker.get_dictionary_size(), 0);
    }

    #[test]
    fn test_load_dictionary() {
        let mut checker = SpellChecker::new();
        checker.load_default_dictionary().unwrap();
        assert!(checker.get_dictionary_size() > 0);
    }

    #[test]
    fn test_word_validation() {
        let mut checker = SpellChecker::new();
        checker.load_default_dictionary().unwrap();
        assert!(checker.is_valid_word("hello"));
        assert!(!checker.is_valid_word("helo"));
    }

    #[test]
    fn test_text_checking() {
        let mut checker = SpellChecker::new();
        checker.load_default_dictionary().unwrap();
        let text = "Hello world this is a tst";
        let errors = checker.check_text(text);
        assert!(errors.len() > 0);
        assert_eq!(errors[0].word, "tst");
    }

    #[test]
    fn test_user_dictionary() {
        let mut checker = SpellChecker::new();
        checker.add_to_user_dictionary("customword".to_string());
        assert!(checker.is_valid_word("customword"));
    }

    #[test]
    fn test_suggestions() {
        let mut checker = SpellChecker::new();
        checker.load_default_dictionary().unwrap();
        let suggestions = checker.get_suggestions("helo");
        assert!(suggestions.len() > 0);
        assert!(suggestions.contains(&"hello".to_string()));
    }

    #[test]
    fn test_levenshtein_distance() {
        let checker = SpellChecker::new();
        let dist = checker.levenshtein_distance("hello", "hello");
        assert_eq!(dist, 0);
        let dist = checker.levenshtein_distance("hello", "helo");
        assert_eq!(dist, 1);
    }
}
