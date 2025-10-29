//! Input field module for editable text inputs.
//!
//! This module provides the `InputField` widget which displays an editable text input
//! with cursor support and different visual states.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Widget};

/// Represents an editable input field with cursor position tracking.
#[derive(Debug, Clone)]
pub struct InputField {
    /// The current text content
    content: String,
    /// Position of cursor in the editor area (character index, not byte index)
    character_index: usize,
    /// Label for this input field
    label: String,
    /// Whether this field is currently being edited
    is_editing: bool,
    /// Whether this field is currently being hovered
    is_hovered: bool,
}

impl InputField {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            content: String::new(),
            character_index: 0,
            label: label.into(),
            is_editing: false,
            is_hovered: false,
        }
    }

    pub fn with_content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self.character_index = self.content.chars().count();
        self
    }

    pub fn set_content(&mut self, content: impl Into<String>) {
        self.content = content.into();
        self.character_index = self.clamp_cursor(self.character_index);
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn set_editing(&mut self, editing: bool) {
        self.is_editing = editing;
        if editing && self.character_index > self.content.chars().count() {
            self.character_index = self.content.chars().count();
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.is_hovered = hovered;
    }

    pub fn is_editing(&self) -> bool {
        self.is_editing
    }

    pub fn move_cursor_left(&mut self) {
        let cursor_moved_left = self.character_index.saturating_sub(1);
        self.character_index = self.clamp_cursor(cursor_moved_left);
    }

    pub fn move_cursor_right(&mut self) {
        let cursor_moved_right = self.character_index.saturating_add(1);
        self.character_index = self.clamp_cursor(cursor_moved_right);
    }

    pub fn move_cursor_to_start(&mut self) {
        self.character_index = 0;
    }

    pub fn move_cursor_to_end(&mut self) {
        self.character_index = self.content.chars().count();
    }

    // pub fn enter_char(&mut self, new_char: char) {
    //     let index = self.byte_index();
    //     self.content.insert(index, new_char);
    //     self.move_cursor_right();
    // }

    pub fn delete_char(&mut self) {
        let is_not_cursor_leftmost = self.character_index != 0;
        if is_not_cursor_leftmost {
            let current_index = self.character_index;
            let from_left_to_current_index = current_index - 1;

            let before_char_to_delete = self.content.chars().take(from_left_to_current_index);
            let after_char_to_delete = self.content.chars().skip(current_index);

            self.content = before_char_to_delete.chain(after_char_to_delete).collect();
            self.move_cursor_left();
        }
    }

    pub fn cursor_position(&self) -> usize {
        self.character_index
    }

    pub fn set_cursor_position(&mut self, position: usize) {
        self.character_index = self.clamp_cursor(position);
    }

    /// Returns the byte index based on the character position.
    // fn byte_index(&self) -> usize {
    //     self.content
    //         .char_indices()
    //         .map(|(i, _)| i)
    //         .nth(self.character_index)
    //         .unwrap_or(self.content.len())
    // }

    fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.content.chars().count())
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer, show_cursor: bool) -> Option<(u16, u16)> {
        let style = if self.is_editing {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else if self.is_hovered {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title(self.label.as_str())
            .style(if self.is_editing {
                Style::default().fg(Color::Yellow)
            } else if self.is_hovered {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            });

        let inner = block.inner(area);
        block.render(area, buf);

        // Render the content
        let content_width = inner.width as usize;
        let content_chars: Vec<char> = self.content.chars().collect();

        // Calculate visible window based on cursor position when editing
        // Always center the text within the available width
        let visible_start = if self.is_editing && self.character_index >= content_width {
            self.character_index - content_width + 1
        } else {
            0
        };

        let visible_end = (visible_start + content_width).min(content_chars.len());
        let visible_len = visible_end - visible_start;

        // Center the visible text
        let x_offset = if visible_len < content_width {
            (content_width - visible_len) / 2
        } else {
            0
        };

        let visible_text: String = content_chars[visible_start..visible_end].iter().collect();

        // Render visible text with offset
        for (i, ch) in visible_text.chars().enumerate() {
            let x_pos = x_offset + i;
            if x_pos < inner.width as usize {
                buf[(inner.x + x_pos as u16, inner.y)]
                    .set_char(ch)
                    .set_style(style);
            }
        }

        // Return cursor position if we should show it
        if show_cursor && self.is_editing {
            let cursor_x =
                inner.x + x_offset as u16 + (self.character_index - visible_start) as u16;
            let cursor_y = inner.y;
            Some((cursor_x, cursor_y))
        } else {
            None
        }
    }
}

impl Default for InputField {
    fn default() -> Self {
        Self::new("")
    }
}
