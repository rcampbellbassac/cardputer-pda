//! File-name validation is a security boundary for both SD and future Wi-Fi access.

use std::fmt;

pub const MAX_STEM_BYTES: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentName(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    Empty,
    TooLong,
    InvalidCharacter,
    Reserved,
}

impl DocumentName {
    /// Accept a simple file name, never a path. `.md` is added if omitted.
    ///
    /// # Errors
    ///
    /// Returns [`NameError`] when the name is empty, oversized, reserved, or
    /// contains characters that could turn it into a path or another file type.
    pub fn parse(input: &str) -> Result<Self, NameError> {
        let input = input.strip_suffix(".md").unwrap_or(input);
        if input.is_empty() {
            return Err(NameError::Empty);
        }
        if input.len() > MAX_STEM_BYTES {
            return Err(NameError::TooLong);
        }
        if input == "." || input == ".." {
            return Err(NameError::Reserved);
        }
        if !input
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' '))
        {
            return Err(NameError::InvalidCharacter);
        }
        Ok(Self(format!("{input}.md")))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Empty => "name cannot be empty",
            Self::TooLong => "name is too long",
            Self::InvalidCharacter => "use only letters, numbers, spaces, '-' and '_'",
            Self::Reserved => "that name is reserved",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for NameError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_extension() {
        assert_eq!(
            DocumentName::parse("daily note").unwrap().as_str(),
            "daily note.md"
        );
        assert_eq!(
            DocumentName::parse("daily.md").unwrap().as_str(),
            "daily.md"
        );
    }

    #[test]
    fn rejects_traversal_and_non_markdown_extensions() {
        for unsafe_name in ["../secret", "/etc/passwd", "note.txt", "a\\b"] {
            assert!(DocumentName::parse(unsafe_name).is_err());
        }
    }
}
