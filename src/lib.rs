#![forbid(unsafe_code)]
//! SigmaOS Tools Plain - Configuration file text editor.
//!
//! Provides buffer management, line numbers, atomic saving, syntax detection,
//! and dirty tracking following zero-stub domain logic.

use std::path::{Path, PathBuf};

/// Supported file formats for syntax hint detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxType {
    Conf,
    Toml,
    Yaml,
    Json,
    Rust,
    Shell,
    Unknown,
}

/// In-memory editing buffer with atomic file persistence.
#[derive(Debug, Clone)]
pub struct TextBuffer {
    file_path: Option<PathBuf>,
    lines: Vec<String>,
    dirty: bool,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            file_path: None,
            lines: vec![String::new()],
            dirty: false,
        }
    }

    pub fn from_string(content: &str) -> Self {
        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        let lines = if lines.is_empty() {
            vec![String::new()]
        } else {
            lines
        };
        Self {
            file_path: None,
            lines,
            dirty: false,
        }
    }

    pub fn set_path<P: AsRef<Path>>(&mut self, path: P) {
        self.file_path = Some(path.as_ref().to_path_buf());
    }

    pub fn get_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn get_line(&self, idx: usize) -> Option<&str> {
        self.lines.get(idx).map(|s| s.as_str())
    }

    pub fn insert_line(&mut self, idx: usize, content: &str) {
        let clamped = idx.min(self.lines.len());
        self.lines.insert(clamped, content.to_string());
        self.dirty = true;
    }

    pub fn update_line(&mut self, idx: usize, content: &str) -> bool {
        if let Some(line) = self.lines.get_mut(idx) {
            *line = content.to_string();
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn delete_line(&mut self, idx: usize) -> bool {
        if self.lines.len() > 1 && idx < self.lines.len() {
            self.lines.remove(idx);
            self.dirty = true;
            true
        } else if self.lines.len() == 1 && idx == 0 {
            self.lines[0].clear();
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn render_content(&self) -> String {
        self.lines.join("\n")
    }

    pub fn detect_syntax(&self) -> SyntaxType {
        let ext = self
            .file_path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .unwrap_or("");

        match ext {
            "conf" | "config" => SyntaxType::Conf,
            "toml" => SyntaxType::Toml,
            "yaml" | "yml" => SyntaxType::Yaml,
            "json" | "jsonc" => SyntaxType::Json,
            "rs" => SyntaxType::Rust,
            "sh" | "bash" | "zsh" | "fish" => SyntaxType::Shell,
            _ => SyntaxType::Unknown,
        }
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }
}

impl TextBuffer {
    /// Load a file into the buffer; missing file yields an empty buffer
    /// bound to that path.
    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let path = path.as_ref();
        let mut buf = match std::fs::read_to_string(path) {
            Ok(content) => Self::from_string(&content),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::new(),
            Err(e) => return Err(e),
        };
        buf.set_path(path);
        Ok(buf)
    }

    /// Save atomically: write to `<file>.tmp` then rename over the target.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = &self.file_path else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "buffer has no file path",
            ));
        };
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.render_content())?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Iterate lines with 1-based numbers.
    pub fn lines(&self) -> impl Iterator<Item = (usize, &str)> {
        self.lines
            .iter()
            .enumerate()
            .map(|(i, l)| (i + 1, l.as_str()))
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_operations_aaa() {
        // Arrange
        let mut buf = TextBuffer::new();
        assert_eq!(buf.line_count(), 1);
        assert!(!buf.is_dirty());

        // Act
        buf.update_line(0, "# Hyprland Configuration");
        buf.insert_line(1, "monitor=,preferred,auto,1");
        buf.insert_line(2, "exec-once = waybar");

        // Assert
        assert_eq!(buf.line_count(), 3);
        assert!(buf.is_dirty());
        assert_eq!(buf.get_line(1), Some("monitor=,preferred,auto,1"));

        let content = buf.render_content();
        assert!(content.contains("exec-once = waybar"));

        buf.mark_saved();
        assert!(!buf.is_dirty());
    }

    #[test]
    fn syntax_detection_aaa() {
        // Arrange
        let mut buf = TextBuffer::new();

        // Act & Assert
        buf.set_path("config.toml");
        assert_eq!(buf.detect_syntax(), SyntaxType::Toml);

        buf.set_path("hyprland.conf");
        assert_eq!(buf.detect_syntax(), SyntaxType::Conf);

        buf.set_path("script.sh");
        assert_eq!(buf.detect_syntax(), SyntaxType::Shell);

        buf.set_path("unknown.bin");
        assert_eq!(buf.detect_syntax(), SyntaxType::Unknown);
    }
}
