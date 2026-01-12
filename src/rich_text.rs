use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextStyle {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Code,
    Superscript,
    Subscript,
    Highlight,
    Blockquote,
    Heading1,
    Heading2,
    Heading3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextFormat {
    pub style: HashMap<TextStyle, bool>,
    pub alignment: TextAlignment,
    pub font_size: u32,
    pub font_family: String,
    pub color: Option<String>,
    pub background_color: Option<String>,
}

impl Default for TextFormat {
    fn default() -> Self {
        let mut style = HashMap::new();
        style.insert(TextStyle::Bold, false);
        style.insert(TextStyle::Italic, false);
        style.insert(TextStyle::Underline, false);
        style.insert(TextStyle::Strikethrough, false);
        style.insert(TextStyle::Code, false);

        Self {
            style,
            alignment: TextAlignment::Left,
            font_size: 12,
            font_family: "Arial".to_string(),
            color: None,
            background_color: None,
        }
    }
}

impl TextFormat {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_style(&mut self, style: TextStyle, enabled: bool) {
        self.style.insert(style, enabled);
    }

    pub fn is_style_enabled(&self, style: TextStyle) -> bool {
        *self.style.get(&style).unwrap_or(&false)
    }

    pub fn toggle_style(&mut self, style: TextStyle) {
        let current = self.is_style_enabled(style);
        self.set_style(style, !current);
    }

    pub fn clear_styles(&mut self) {
        let keys: Vec<TextStyle> = self.style.keys().cloned().collect();
        for key in keys {
            self.style.insert(key, false);
        }
    }

    pub fn to_html(&self) -> String {
        let mut html = String::new();

        if self.is_style_enabled(TextStyle::Bold) {
            html.push_str("<strong>");
        }
        if self.is_style_enabled(TextStyle::Italic) {
            html.push_str("<em>");
        }
        if self.is_style_enabled(TextStyle::Underline) {
            html.push_str("<u>");
        }
        if self.is_style_enabled(TextStyle::Strikethrough) {
            html.push_str("<s>");
        }
        if self.is_style_enabled(TextStyle::Code) {
            html.push_str("<code>");
        }

        html
    }

    pub fn to_html_close(&self) -> String {
        let mut html = String::new();

        if self.is_style_enabled(TextStyle::Code) {
            html.push_str("</code>");
        }
        if self.is_style_enabled(TextStyle::Strikethrough) {
            html.push_str("</s>");
        }
        if self.is_style_enabled(TextStyle::Underline) {
            html.push_str("</u>");
        }
        if self.is_style_enabled(TextStyle::Italic) {
            html.push_str("</em>");
        }
        if self.is_style_enabled(TextStyle::Bold) {
            html.push_str("</strong>");
        }

        html
    }

    pub fn to_markdown(&self) -> String {
        let mut md = String::new();

        if self.is_style_enabled(TextStyle::Bold) {
            md.push_str("**");
        }
        if self.is_style_enabled(TextStyle::Italic) {
            md.push_str("*");
        }
        if self.is_style_enabled(TextStyle::Strikethrough) {
            md.push_str("~~");
        }
        if self.is_style_enabled(TextStyle::Code) {
            md.push_str("`");
        }

        md
    }

    pub fn to_markdown_close(&self) -> String {
        let mut md = String::new();

        if self.is_style_enabled(TextStyle::Code) {
            md.push_str("`");
        }
        if self.is_style_enabled(TextStyle::Strikethrough) {
            md.push_str("~~");
        }
        if self.is_style_enabled(TextStyle::Italic) {
            md.push_str("*");
        }
        if self.is_style_enabled(TextStyle::Bold) {
            md.push_str("**");
        }

        md
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextSegment {
    pub text: String,
    pub format: TextFormat,
}

impl RichTextSegment {
    pub fn new(text: String) -> Self {
        Self {
            text,
            format: TextFormat::default(),
        }
    }

    pub fn with_format(text: String, format: TextFormat) -> Self {
        Self { text, format }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextDocument {
    pub segments: Vec<RichTextSegment>,
    pub default_format: TextFormat,
}

impl Default for RichTextDocument {
    fn default() -> Self {
        Self {
            segments: Vec::new(),
            default_format: TextFormat::default(),
        }
    }
}

impl RichTextDocument {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_plain_text(text: String) -> Self {
        let segment = RichTextSegment::new(text);
        Self {
            segments: vec![segment],
            default_format: TextFormat::default(),
        }
    }

    pub fn get_plain_text(&self) -> String {
        self.segments.iter().map(|s| s.text.clone()).collect()
    }

    pub fn set_plain_text(&mut self, text: String) {
        self.segments = vec![RichTextSegment::new(text)];
    }

    pub fn append_text(&mut self, text: String) {
        if let Some(last_segment) = self.segments.last_mut() {
            last_segment.text.push_str(&text);
        } else {
            self.segments.push(RichTextSegment::new(text));
        }
    }

    pub fn insert_text(&mut self, position: usize, text: String) {
        let mut pos = position;
        let mut inserted = false;
        let mut new_segments = Vec::new();

        for segment in &self.segments {
            if pos <= segment.text.len() {
                let (before, after) = segment.text.split_at(pos);
                new_segments.push(RichTextSegment::with_format(
                    before.to_string(),
                    segment.format.clone(),
                ));
                new_segments.push(RichTextSegment::with_format(
                    text.clone(),
                    segment.format.clone(),
                ));
                new_segments.push(RichTextSegment::with_format(
                    after.to_string(),
                    segment.format.clone(),
                ));
                inserted = true;
            } else {
                pos -= segment.text.len();
                new_segments.push(segment.clone());
            }
        }

        if !inserted {
            self.segments.push(RichTextSegment::new(text));
        } else {
            self.segments = new_segments;
        }
    }

    pub fn delete_range(&mut self, start: usize, end: usize) {
        let mut pos = 0;
        let mut new_segments = Vec::new();

        for segment in &self.segments {
            let segment_start = pos;
            let segment_end = pos + segment.text.len();

            if segment_end <= start || segment_start >= end {
                // Segment is completely outside the deletion range
                new_segments.push(segment.clone());
            } else {
                // Segment is partially or fully within the deletion range
                if segment_start < start {
                    let keep = &segment.text[..start - segment_start];
                    new_segments.push(RichTextSegment::with_format(
                        keep.to_string(),
                        segment.format.clone(),
                    ));
                }
                if segment_end > end {
                    let keep = &segment.text[end - segment_start..];
                    new_segments.push(RichTextSegment::with_format(
                        keep.to_string(),
                        segment.format.clone(),
                    ));
                }
            }

            pos = segment_end;
        }

        self.segments = new_segments;
    }

    pub fn apply_format_to_range(&mut self, start: usize, end: usize, style: TextStyle) {
        let mut pos = 0;

        for segment in &mut self.segments {
            let segment_start = pos;
            let segment_end = pos + segment.text.len();

            if segment_end > start && segment_start < end {
                segment.format.toggle_style(style);
            }

            pos = segment_end;
        }
    }

    pub fn get_word_count(&self) -> usize {
        self.get_plain_text().split_whitespace().count()
    }

    pub fn get_character_count(&self) -> usize {
        self.get_plain_text().chars().count()
    }

    pub fn get_paragraph_count(&self) -> usize {
        self.get_plain_text()
            .split("\n\n")
            .filter(|p| !p.trim().is_empty())
            .count()
    }

    pub fn get_sentence_count(&self) -> usize {
        let text = self.get_plain_text();
        text.split(&['.', '!', '?'][..])
            .filter(|s| !s.trim().is_empty())
            .count()
    }

    pub fn to_html(&self) -> String {
        let mut html = String::new();

        for segment in &self.segments {
            html.push_str(&segment.format.to_html());
            html.push_str(&html_escape::encode_text(&segment.text));
            html.push_str(&segment.format.to_html_close());
        }

        html
    }

    pub fn to_markdown(&self) -> String {
        let mut md = String::new();

        for segment in &self.segments {
            md.push_str(&segment.format.to_markdown());
            md.push_str(&segment.text);
            md.push_str(&segment.format.to_markdown_close());
        }

        md
    }

    pub fn find(&self, query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
        let text = self.get_plain_text();
        let mut matches = Vec::new();

        let search_text = if case_sensitive {
            text.clone()
        } else {
            text.to_lowercase()
        };

        let query_text = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        let mut pos = 0;
        while pos < search_text.len() {
            if let Some(found) = search_text[pos..].find(&query_text) {
                matches.push((pos + found, pos + found + query.len()));
                pos += found + query.len();
            } else {
                break;
            }
        }

        matches
    }

    pub fn replace(&mut self, query: &str, replacement: &str, case_sensitive: bool) -> usize {
        let text = self.get_plain_text();

        let search_text = if case_sensitive {
            text.clone()
        } else {
            text.to_lowercase()
        };

        let query_text = if case_sensitive {
            query.to_string()
        } else {
            query.to_lowercase()
        };

        let mut count = 0;
        let mut result = String::new();
        let mut pos = 0;

        while pos < search_text.len() {
            if let Some(found) = search_text[pos..].find(&query_text) {
                result.push_str(&text[pos..pos + found]);
                result.push_str(replacement);
                pos += found + query.len();
                count += 1;
            } else {
                result.push_str(&text[pos..]);
                break;
            }
        }

        self.set_plain_text(result);
        count
    }

    pub fn get_statistics(&self) -> TextStatistics {
        TextStatistics {
            word_count: self.get_word_count(),
            character_count: self.get_character_count(),
            paragraph_count: self.get_paragraph_count(),
            sentence_count: self.get_sentence_count(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextStatistics {
    pub word_count: usize,
    pub character_count: usize,
    pub paragraph_count: usize,
    pub sentence_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plain_text_creation() {
        let doc = RichTextDocument::from_plain_text("Hello world".to_string());
        assert_eq!(doc.get_plain_text(), "Hello world");
        assert_eq!(doc.get_word_count(), 2);
    }

    #[test]
    fn test_text_insertion() {
        let mut doc = RichTextDocument::from_plain_text("Hello world".to_string());
        doc.insert_text(5, " beautiful".to_string());
        assert_eq!(doc.get_plain_text(), "Hello beautiful world");
    }

    #[test]
    fn test_text_deletion() {
        let mut doc = RichTextDocument::from_plain_text("Hello beautiful world".to_string());
        doc.delete_range(5, 15);
        assert_eq!(doc.get_plain_text(), "Hello world");
    }

    #[test]
    fn test_format_application() {
        let mut doc = RichTextDocument::from_plain_text("Hello world".to_string());
        doc.apply_format_to_range(0, 5, TextStyle::Bold);
        assert!(doc.segments[0].format.is_style_enabled(TextStyle::Bold));
    }

    #[test]
    fn test_find() {
        let doc = RichTextDocument::from_plain_text("Hello world, hello universe".to_string());
        let matches = doc.find("hello", false);
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_replace() {
        let mut doc = RichTextDocument::from_plain_text("Hello world, hello universe".to_string());
        let count = doc.replace("hello", "Hi", false);
        assert_eq!(count, 2);
        assert_eq!(doc.get_plain_text(), "Hi world, Hi universe");
    }

    #[test]
    fn test_html_conversion() {
        let mut doc = RichTextDocument::from_plain_text("Hello world".to_string());
        doc.apply_format_to_range(0, 5, TextStyle::Bold);
        let html = doc.to_html();
        assert!(html.contains("<strong>Hello</strong>"));
    }

    #[test]
    fn test_markdown_conversion() {
        let mut doc = RichTextDocument::from_plain_text("Hello world".to_string());
        doc.apply_format_to_range(0, 5, TextStyle::Bold);
        let md = doc.to_markdown();
        assert!(md.contains("**Hello**"));
    }
}
