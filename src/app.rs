//! Application state and core logic for the register manipulator.
//!
//! This module contains the main application structure that manages the register,
//! input fields, and interaction state.

use crate::bool_button::ButtonState;
use crate::input_field::InputField;
use crate::register::Register;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Position, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph};

/// Input mode for the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    EditingDecimal,
    EditingHex,
    EditingBinary,
}

/// Main application state
pub struct App {
    pub register: Register,
    pub selected_button: Option<usize>,
    pub mouse_pressed: bool,
    pub input_mode: InputMode,
    pub decimal_input: InputField,
    pub hex_input: InputField,
    pub binary_input: InputField,
    pub show_help_popup: bool,
}

impl App {
    pub fn new() -> Self {
        let register = Register::new();
        let uint_value = register.to_uint();
        Self {
            register,
            selected_button: None,
            mouse_pressed: false,
            input_mode: InputMode::Normal,
            decimal_input: InputField::new("Decimal").with_content(uint_value.to_string()),
            hex_input: InputField::new("Hex").with_content(format!("{:02X}", uint_value)),
            binary_input: InputField::new("Binary").with_content(format!("{:b}", uint_value)),
            show_help_popup: false,
        }
    }

    /// Updates all input fields to reflect the current register value
    pub fn update_inputs_from_register(&mut self) {
        let uint_value = self.register.to_uint();
        self.decimal_input.set_content(uint_value.to_string());
        self.hex_input.set_content(format!("{:02X}", uint_value));
        self.binary_input.set_content(format!("{:b}", uint_value));
    }

    /// Submits the decimal input value to the register
    pub fn submit_decimal(&mut self) {
        if let Ok(value) = self.decimal_input.content().parse::<u64>() {
            self.register.set_value(value);
            self.update_inputs_from_register();
        }
    }

    /// Submits the hexadecimal input value to the register
    pub fn submit_hex(&mut self) {
        let content = self.hex_input.content().trim();
        let hex_str = content
            .strip_prefix("0x")
            .or_else(|| content.strip_prefix("0X"))
            .unwrap_or(content);
        if let Ok(value) = u64::from_str_radix(hex_str, 16) {
            self.register.set_value(value);
            self.update_inputs_from_register();
        }
    }

    /// Submits the binary input value to the register
    pub fn submit_binary(&mut self) {
        let content = self.binary_input.content().trim();
        let bin_str = content
            .strip_prefix("0b")
            .or_else(|| content.strip_prefix("0B"))
            .unwrap_or(content);
        if let Ok(value) = u64::from_str_radix(bin_str, 2) {
            self.register.set_value(value);
            self.update_inputs_from_register();
        }
    }

    /// Selects the button to the left of the currently selected button
    pub fn select_button_left(&mut self) {
        // Clear the previous selection state if one exists
        if let Some(current_idx) = self.selected_button {
            let current_state = self.register.get_button_state(current_idx);
            match current_state {
                ButtonState::Hovered => self
                    .register
                    .set_button_state(current_idx, ButtonState::Idle),
                ButtonState::SetHovered => self
                    .register
                    .set_button_state(current_idx, ButtonState::Set),
                ButtonState::Pressed | ButtonState::SetPressed => (),
                _ => (),
            }
        }

        // Calculate new index
        let new_idx = match self.selected_button {
            Some(idx) if idx == 0 => self.register.num_bits() - 1,
            Some(idx) => idx - 1,
            None => self.register.num_bits() - 1, // Start from the rightmost when nothing selected
        };

        self.selected_button = Some(new_idx);
        let new_bit_value = self.register.get_button_value(new_idx);
        if new_bit_value {
            self.register
                .set_button_state(new_idx, ButtonState::SetHovered);
        } else {
            self.register
                .set_button_state(new_idx, ButtonState::Hovered);
        }
    }

    /// Selects the button to the right of the currently selected button
    pub fn select_button_right(&mut self) {
        // Clear the previous selection state if one exists
        if let Some(current_idx) = self.selected_button {
            let current_state = self.register.get_button_state(current_idx);
            match current_state {
                ButtonState::Hovered => self
                    .register
                    .set_button_state(current_idx, ButtonState::Idle),
                ButtonState::SetHovered => self
                    .register
                    .set_button_state(current_idx, ButtonState::Set),
                ButtonState::Pressed | ButtonState::SetPressed => (),
                _ => (),
            }
        }

        // Calculate new index
        let new_idx = match self.selected_button {
            Some(idx) if idx >= self.register.num_bits() - 1 => 0,
            Some(idx) => idx + 1,
            None => 0, // Start from the leftmost when nothing selected
        };

        self.selected_button = Some(new_idx);
        let new_bit_value = self.register.get_button_value(new_idx);
        if new_bit_value {
            self.register
                .set_button_state(new_idx, ButtonState::SetHovered);
        } else {
            self.register
                .set_button_state(new_idx, ButtonState::Hovered);
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Renders the application UI and returns the input areas and button area for mouse interaction.
    pub fn render(
        &mut self,
        frame: &mut Frame,
        num_bits: usize,
        button_width: u16,
        button_spacing: u16,
    ) -> ([Rect; 3], Rect) {
        // Main vertical layout: flexible space, content, flexible space, help
        let main_layout = Layout::vertical([
            Constraint::Min(0),    // Flexible space at top
            Constraint::Length(1), // Title
            Constraint::Length(1), // Spacing line after title
            Constraint::Length(4), // Register buttons
            Constraint::Length(1), // Spacing line
            Constraint::Length(3), // Input fields
            Constraint::Min(0),    // Flexible space in middle
            Constraint::Length(1), // Help text at bottom
        ])
        .flex(Flex::Center);
        let main_areas = main_layout.split(frame.area());

        // Center title horizontally
        let title_h_layout = Layout::horizontal([
            Constraint::Min(0),
            Constraint::Length(40),
            Constraint::Min(0),
        ])
        .flex(Flex::Center);
        let title_areas = title_h_layout.split(main_areas[1]);

        frame.render_widget(
            Paragraph::new("═══ Register Manipulator (regiman) ═══")
                .style(Style::default().fg(Color::Yellow).bold())
                .alignment(Alignment::Center),
            title_areas[1],
        );

        // main_areas[2] is the spacing line after title - intentionally left empty

        // Center register buttons horizontally
        let register_width =
            (button_width * num_bits as u16) + (button_spacing * (num_bits as u16 - 1));
        let register_h_layout = Layout::horizontal([
            Constraint::Min(0),
            Constraint::Length(register_width),
            Constraint::Min(0),
        ])
        .flex(Flex::Center);
        let register_areas = register_h_layout.split(main_areas[3]);
        self.register.render(frame, register_areas[1]);

        // main_areas[4] is the spacing line - intentionally left empty

        // Center input fields horizontally
        let input_total_width = 12 + 1 + 12 + 1 + 12; // 38 total (12 = 8 inner + 2 padding + 2 border)
        let input_h_outer = Layout::horizontal([
            Constraint::Min(0),
            Constraint::Length(input_total_width),
            Constraint::Min(0),
        ])
        .flex(Flex::Center);
        let input_outer_areas = input_h_outer.split(main_areas[5]);

        // Render input fields in a horizontal row
        let input_layout = Layout::horizontal([
            Constraint::Length(12),
            Constraint::Length(1),
            Constraint::Length(12),
            Constraint::Length(1),
            Constraint::Length(12),
        ]);
        let input_areas = input_layout.split(input_outer_areas[1]);

        let cursor_pos = self.decimal_input.render(
            input_areas[0],
            frame.buffer_mut(),
            self.input_mode == InputMode::EditingDecimal,
        );
        if let Some((x, y)) = cursor_pos {
            frame.set_cursor_position(Position::new(x, y));
        }

        let cursor_pos = self.hex_input.render(
            input_areas[2],
            frame.buffer_mut(),
            self.input_mode == InputMode::EditingHex,
        );
        if let Some((x, y)) = cursor_pos {
            frame.set_cursor_position(Position::new(x, y));
        }

        let cursor_pos = self.binary_input.render(
            input_areas[4],
            frame.buffer_mut(),
            self.input_mode == InputMode::EditingBinary,
        );
        if let Some((x, y)) = cursor_pos {
            frame.set_cursor_position(Position::new(x, y));
        }

        // Render help text at the bottom (centered)
        let help_text = "Press F1 for help, q to quit";
        frame.render_widget(
            Paragraph::new(help_text).alignment(Alignment::Center),
            main_areas[7],
        );

        // Render help popup if flag is set
        if self.show_help_popup {
            self.render_help_popup(frame);
        }

        // Return the input areas and button area for mouse click detection
        (
            [input_areas[0], input_areas[2], input_areas[4]],
            register_areas[1],
        )
    }

    /// Renders the help popup overlay
    fn render_help_popup(&self, frame: &mut Frame) {
        let area = frame.area();
        let popup_area = Self::centered_area(area, 70, 60);

        // Clear the area and render the popup block
        frame.render_widget(Clear, popup_area);

        let block = Block::bordered()
            .title(" Help - Press F1 or Esc to close ")
            .style(Style::default().bg(Color::Black));

        let inner = block.inner(popup_area);
        frame.render_widget(block, popup_area);

        let help_content = match self.input_mode {
            InputMode::Normal => {
                vec![
                    Line::from("").bold(),
                    Line::from("Navigation & Selection:").bold().yellow(),
                    Line::from("  ← → h l        Select bit left/right"),
                    Line::from("  Space          Toggle selected bit"),
                    Line::from("  Esc            Unselect bit"),
                    Line::from(""),
                    Line::from("Modify Register:").bold().yellow(),
                    Line::from("  ↑ ↓ k j        Increment/decrement value"),
                    Line::from("  Scroll Up/Down Increment/decrement value"),
                    Line::from("  < >            Shift bits left/right"),
                    Line::from("  ~              Invert all bits"),
                    Line::from("  0              Set all bits to 0"),
                    Line::from("  1              Set all bits to 1"),
                    Line::from(""),
                    Line::from("Edit Input Fields:").bold().yellow(),
                    Line::from("  d              Edit decimal input"),
                    Line::from("  x              Edit hexadecimal input"),
                    Line::from("  b              Edit binary input"),
                    Line::from(""),
                    Line::from("General:").bold().yellow(),
                    Line::from("  F1             Toggle this help"),
                    Line::from("  q              Quit application"),
                ]
            }
            InputMode::EditingDecimal | InputMode::EditingHex | InputMode::EditingBinary => {
                vec![
                    Line::from("").bold(),
                    Line::from("Editing Mode:").bold().yellow(),
                    Line::from("  Enter          Submit value"),
                    Line::from("  Esc            Cancel editing"),
                    Line::from("  ← →            Move cursor"),
                    Line::from("  Home           Jump to start"),
                    Line::from("  End            Jump to end"),
                    Line::from("  Backspace      Delete character"),
                    Line::from(""),
                    Line::from("  F1             Toggle this help"),
                ]
            }
        };

        let help_paragraph = Paragraph::new(help_content).style(Style::default().fg(Color::White));

        frame.render_widget(help_paragraph, inner);
    }

    /// Create a centered rect using up certain percentage of the available rect
    fn centered_area(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
        let vertical = Layout::vertical([Constraint::Percentage(percent_y)]).flex(Flex::Center);
        let horizontal = Layout::horizontal([Constraint::Percentage(percent_x)]).flex(Flex::Center);
        let vertical_areas = vertical.split(area);
        let horizontal_areas = horizontal.split(vertical_areas[0]);
        horizontal_areas[0]
    }
}
