//! A deliberately small text editor model.

/// An action produced by the keyboard adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    Insert(char),
    Newline,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
}

/// Editable UTF-8 text and its cursor position.
///
/// The cursor is a byte offset, but is always kept on a character boundary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    text: String,
    cursor: usize,
    dirty: bool,
}

impl Document {
    #[must_use]
    pub fn new(text: String) -> Self {
        let cursor = text.len();
        Self {
            text,
            cursor,
            dirty: false,
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    #[must_use]
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub const fn mark_saved(&mut self) {
        self.dirty = false;
    }

    pub fn apply(&mut self, command: EditorCommand) {
        match command {
            EditorCommand::Insert(c) => {
                self.text.insert(self.cursor, c);
                self.cursor += c.len_utf8();
                self.dirty = true;
            }
            EditorCommand::Newline => self.apply(EditorCommand::Insert('\n')),
            EditorCommand::Backspace => {
                if let Some(previous) = self.text[..self.cursor]
                    .char_indices()
                    .next_back()
                    .map(|(i, _)| i)
                {
                    self.text.drain(previous..self.cursor);
                    self.cursor = previous;
                    self.dirty = true;
                }
            }
            EditorCommand::Delete => {
                if let Some(c) = self.text[self.cursor..].chars().next() {
                    self.text.drain(self.cursor..self.cursor + c.len_utf8());
                    self.dirty = true;
                }
            }
            EditorCommand::Left => {
                if let Some(previous) = self.text[..self.cursor]
                    .char_indices()
                    .next_back()
                    .map(|(i, _)| i)
                {
                    self.cursor = previous;
                }
            }
            EditorCommand::Right => {
                if let Some(c) = self.text[self.cursor..].chars().next() {
                    self.cursor += c.len_utf8();
                }
            }
            EditorCommand::Home => {
                self.cursor = self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1);
            }
            EditorCommand::End => {
                self.cursor += self.text[self.cursor..]
                    .find('\n')
                    .unwrap_or(self.text.len() - self.cursor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_unicode_without_splitting_characters() {
        let mut document = Document::new("a🦀b".into());
        document.apply(EditorCommand::Left);
        document.apply(EditorCommand::Backspace);
        assert_eq!(document.text(), "ab");
        assert_eq!(document.cursor(), 1);
    }

    #[test]
    fn home_and_end_stay_on_current_line() {
        let mut document = Document::new("one\ntwo\nthree".into());
        document.apply(EditorCommand::Home);
        assert_eq!(document.cursor(), 8);
        document.apply(EditorCommand::End);
        assert_eq!(document.cursor(), 13);
    }
}
