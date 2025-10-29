//! Input handling module for keyboard and mouse events.
//!
//! This module contains all the logic for handling user input, including
//! keyboard events, mouse events, validation, and parsing functions.

use std::ops::ControlFlow;

use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::app::{App, InputMode};
use crate::bool_button::ButtonState;

/// Handles key events and routes them to the appropriate handler based on input mode
pub fn handle_key_event(key: KeyEvent, app: &mut App) -> ControlFlow<()> {
    if !key.is_press() {
        return ControlFlow::Continue(());
    }

    // F1 toggles help popup globally
    if key.code == KeyCode::F(1) {
        app.show_help_popup = !app.show_help_popup;
        return ControlFlow::Continue(());
    }

    // If help popup is showing, Esc closes it
    if app.show_help_popup && key.code == KeyCode::Esc {
        app.show_help_popup = false;
        return ControlFlow::Continue(());
    }

    match app.input_mode {
        InputMode::Normal => handle_normal_mode_key(key, app),
        InputMode::EditingDecimal => handle_editing_mode_key(key, app, InputMode::EditingDecimal),
        InputMode::EditingHex => handle_editing_mode_key(key, app, InputMode::EditingHex),
        InputMode::EditingBinary => handle_editing_mode_key(key, app, InputMode::EditingBinary),
    }
}

/// Handles keyboard input in normal mode (navigation and button manipulation)
pub fn handle_normal_mode_key(key: KeyEvent, app: &mut App) -> ControlFlow<()> {
    match key.code {
        KeyCode::Char('q') => return ControlFlow::Break(()),
        KeyCode::Char('0') => {
            app.register.set_value(0);
            app.update_inputs_from_register();
        }
        KeyCode::Char('1') => {
            app.register.set_value(0xFF);
            app.update_inputs_from_register();
        }
        KeyCode::Char('~') => {
            let current_value = app.register.to_uint();
            app.register.set_value(!current_value);
            app.update_inputs_from_register();
        }
        KeyCode::Char('d') => {
            app.input_mode = InputMode::EditingDecimal;
            app.decimal_input.set_editing(true);
            app.decimal_input.move_cursor_to_end();
        }
        KeyCode::Char('x') => {
            app.input_mode = InputMode::EditingHex;
            app.hex_input.set_editing(true);
            app.hex_input.move_cursor_to_end();
        }
        KeyCode::Char('b') => {
            app.input_mode = InputMode::EditingBinary;
            app.binary_input.set_editing(true);
            app.binary_input.move_cursor_to_end();
        }
        KeyCode::Esc => {
            // Unselect current button
            if let Some(idx) = app.selected_button {
                let bit_value = app.register.get_button_value(idx);
                if bit_value {
                    app.register.set_button_state(idx, ButtonState::Set);
                } else {
                    app.register.set_button_state(idx, ButtonState::Idle);
                }
                app.selected_button = None;
            }
        }
        KeyCode::Char('<') => {
            app.register.shift_left();
            app.update_inputs_from_register();
        }
        KeyCode::Char('>') => {
            app.register.shift_right();
            app.update_inputs_from_register();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            let current_value = app.register.to_uint();
            app.register.set_value(current_value.wrapping_add(1));
            app.update_inputs_from_register();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let current_value = app.register.to_uint();
            app.register.set_value(current_value.wrapping_sub(1));
            app.update_inputs_from_register();
        }
        KeyCode::Left => {
            app.select_button_left();
        }
        KeyCode::Right => {
            app.select_button_right();
        }
        KeyCode::Char('h') => {
            app.select_button_left();
        }
        KeyCode::Char('l') => {
            app.select_button_right();
        }
        KeyCode::Char(' ') => {
            if let Some(idx) = app.selected_button {
                let current_bit_value = app.register.get_button_value(idx);
                if current_bit_value {
                    app.register.set_button_state(idx, ButtonState::Hovered);
                    app.register.set_button_value(idx, false);
                } else {
                    app.register.set_button_state(idx, ButtonState::SetHovered);
                    app.register.set_button_value(idx, true);
                }
                app.update_inputs_from_register();
            }
        }
        _ => (),
    }
    ControlFlow::Continue(())
}

/// Handles keyboard input in editing mode (text input and navigation)
pub fn handle_editing_mode_key(key: KeyEvent, app: &mut App, mode: InputMode) -> ControlFlow<()> {
    match key.code {
        KeyCode::Enter => {
            match mode {
                InputMode::EditingDecimal => {
                    app.submit_decimal();
                    app.decimal_input.set_editing(false);
                    app.decimal_input.set_hovered(false);
                }
                InputMode::EditingHex => {
                    app.submit_hex();
                    app.hex_input.set_editing(false);
                    app.hex_input.set_hovered(false);
                }
                InputMode::EditingBinary => {
                    app.submit_binary();
                    app.binary_input.set_editing(false);
                    app.binary_input.set_hovered(false);
                }
                _ => (),
            }
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Esc => {
            match mode {
                InputMode::EditingDecimal => {
                    app.decimal_input.set_editing(false);
                    app.decimal_input.set_hovered(false);
                }
                InputMode::EditingHex => {
                    app.hex_input.set_editing(false);
                    app.hex_input.set_hovered(false);
                }
                InputMode::EditingBinary => {
                    app.binary_input.set_editing(false);
                    app.binary_input.set_hovered(false);
                }
                _ => (),
            }
            app.input_mode = InputMode::Normal;
            app.update_inputs_from_register();
        }
        KeyCode::Char(c) => {
            let max_value = (1u64 << app.register.num_bits()) - 1;

            match mode {
                InputMode::EditingDecimal => {
                    // Validate character and tentatively check if the new value would be in range
                    if is_valid_decimal_char(c) {
                        let mut test_content = app.decimal_input.content().to_string();
                        let pos = app.decimal_input.cursor_position();
                        test_content.insert(pos, c);

                        // Trim leading zeros only as needed to fit within character limit
                        let trimmed = trim_leading_zeros_to_fit(&test_content, 3);
                        let zeros_removed = test_content.len() - trimmed.len();

                        // Only allow the character if the resulting value is in range
                        if let Some(value) = try_parse_decimal(&trimmed, max_value) {
                            app.decimal_input.set_content(&trimmed);
                            // Adjust cursor: advance by 1 for new char, subtract zeros removed from front
                            let new_cursor_pos =
                                pos.saturating_add(1).saturating_sub(zeros_removed);
                            app.decimal_input.set_cursor_position(new_cursor_pos);
                            // Update register in real-time
                            app.register.set_value(value);
                            // Update other input fields
                            app.hex_input.set_content(format!("{:02X}", value));
                            app.binary_input.set_content(format!("{:b}", value));
                        }
                    }
                }
                InputMode::EditingHex => {
                    if is_valid_hex_char(c) {
                        let mut test_content = app.hex_input.content().to_string();
                        let pos = app.hex_input.cursor_position();
                        test_content.insert(pos, c);

                        // Trim leading zeros only as needed to fit within character limit
                        let trimmed = trim_leading_zeros_to_fit(&test_content, 2);
                        let zeros_removed = test_content.len() - trimmed.len();

                        if let Some(value) = try_parse_hex(&trimmed, max_value) {
                            app.hex_input.set_content(&trimmed);
                            // Adjust cursor: advance by 1 for new char, subtract zeros removed from front
                            let new_cursor_pos =
                                pos.saturating_add(1).saturating_sub(zeros_removed);
                            app.hex_input.set_cursor_position(new_cursor_pos);
                            // Update register in real-time
                            app.register.set_value(value);
                            // Update other input fields
                            app.decimal_input.set_content(format!("{}", value));
                            app.binary_input.set_content(format!("{:b}", value));
                        }
                    }
                }
                InputMode::EditingBinary => {
                    if is_valid_binary_char(c) {
                        let mut test_content = app.binary_input.content().to_string();
                        let pos = app.binary_input.cursor_position();
                        test_content.insert(pos, c);

                        // Trim leading zeros only as needed to fit within character limit
                        let trimmed = trim_leading_zeros_to_fit(&test_content, 8);
                        let zeros_removed = test_content.len() - trimmed.len();

                        if let Some(value) = try_parse_binary(&trimmed, max_value) {
                            app.binary_input.set_content(&trimmed);
                            // Adjust cursor: advance by 1 for new char, subtract zeros removed from front
                            let new_cursor_pos =
                                pos.saturating_add(1).saturating_sub(zeros_removed);
                            app.binary_input.set_cursor_position(new_cursor_pos);
                            // Update register in real-time
                            app.register.set_value(value);
                            // Update other input fields
                            app.decimal_input.set_content(format!("{}", value));
                            app.hex_input.set_content(format!("{:02X}", value));
                        }
                    }
                }
                _ => (),
            }
        }
        KeyCode::Backspace => {
            let max_value = (1u64 << app.register.num_bits()) - 1;

            match mode {
                InputMode::EditingDecimal => {
                    app.decimal_input.delete_char();
                    // Update register in real-time after deletion
                    if let Some(value) = try_parse_decimal(app.decimal_input.content(), max_value) {
                        app.register.set_value(value);
                        app.hex_input.set_content(format!("{:02X}", value));
                        app.binary_input.set_content(format!("{:b}", value));
                    }
                }
                InputMode::EditingHex => {
                    app.hex_input.delete_char();
                    if let Some(value) = try_parse_hex(app.hex_input.content(), max_value) {
                        app.register.set_value(value);
                        app.decimal_input.set_content(format!("{}", value));
                        app.binary_input.set_content(format!("{:b}", value));
                    }
                }
                InputMode::EditingBinary => {
                    app.binary_input.delete_char();
                    if let Some(value) = try_parse_binary(app.binary_input.content(), max_value) {
                        app.register.set_value(value);
                        app.decimal_input.set_content(format!("{}", value));
                        app.hex_input.set_content(format!("{:02X}", value));
                    }
                }
                _ => (),
            }
        }
        KeyCode::Left => {
            let input = match mode {
                InputMode::EditingDecimal => &mut app.decimal_input,
                InputMode::EditingHex => &mut app.hex_input,
                InputMode::EditingBinary => &mut app.binary_input,
                _ => return ControlFlow::Continue(()),
            };
            input.move_cursor_left();
        }
        KeyCode::Right => {
            let input = match mode {
                InputMode::EditingDecimal => &mut app.decimal_input,
                InputMode::EditingHex => &mut app.hex_input,
                InputMode::EditingBinary => &mut app.binary_input,
                _ => return ControlFlow::Continue(()),
            };
            input.move_cursor_right();
        }
        KeyCode::Home => {
            let input = match mode {
                InputMode::EditingDecimal => &mut app.decimal_input,
                InputMode::EditingHex => &mut app.hex_input,
                InputMode::EditingBinary => &mut app.binary_input,
                _ => return ControlFlow::Continue(()),
            };
            input.move_cursor_to_start();
        }
        KeyCode::End => {
            let input = match mode {
                InputMode::EditingDecimal => &mut app.decimal_input,
                InputMode::EditingHex => &mut app.hex_input,
                InputMode::EditingBinary => &mut app.binary_input,
                _ => return ControlFlow::Continue(()),
            };
            input.move_cursor_to_end();
        }
        _ => (),
    }
    ControlFlow::Continue(())
}

/// Handles mouse events for button and input field interaction
pub fn handle_mouse_event(
    mouse: MouseEvent,
    app: &mut App,
    input_areas: &[Rect; 3],
    button_area: &Rect,
    num_bits: usize,
) {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            // Check if click is on any input box
            if is_point_in_rect(mouse.column, mouse.row, input_areas[0]) {
                // Clicked on decimal input - deselect others first
                app.hex_input.set_editing(false);
                app.hex_input.set_hovered(false);
                app.binary_input.set_editing(false);
                app.binary_input.set_hovered(false);
                app.input_mode = InputMode::EditingDecimal;
                app.decimal_input.set_editing(true);
                app.decimal_input.move_cursor_to_end();
                return;
            } else if is_point_in_rect(mouse.column, mouse.row, input_areas[1]) {
                // Clicked on hex input - deselect others first
                app.decimal_input.set_editing(false);
                app.decimal_input.set_hovered(false);
                app.binary_input.set_editing(false);
                app.binary_input.set_hovered(false);
                app.input_mode = InputMode::EditingHex;
                app.hex_input.set_editing(true);
                app.hex_input.move_cursor_to_end();
                return;
            } else if is_point_in_rect(mouse.column, mouse.row, input_areas[2]) {
                // Clicked on binary input - deselect others first
                app.decimal_input.set_editing(false);
                app.decimal_input.set_hovered(false);
                app.hex_input.set_editing(false);
                app.hex_input.set_hovered(false);
                app.input_mode = InputMode::EditingBinary;
                app.binary_input.set_editing(true);
                app.binary_input.move_cursor_to_end();
                return;
            }

            // If we're in editing mode and clicked outside input boxes, exit editing mode
            if app.input_mode != InputMode::Normal {
                app.decimal_input.set_editing(false);
                app.hex_input.set_editing(false);
                app.binary_input.set_editing(false);
                app.decimal_input.set_hovered(false);
                app.hex_input.set_hovered(false);
                app.binary_input.set_hovered(false);
                app.input_mode = InputMode::Normal;
                app.update_inputs_from_register();
            }

            // Otherwise handle button clicks
            app.mouse_pressed = true;
            if let Some(idx) = app.selected_button {
                let current_state = app.register.get_button_state(idx);
                match current_state {
                    ButtonState::Hovered => {
                        app.register.set_button_state(idx, ButtonState::Pressed);
                    }
                    ButtonState::SetHovered => {
                        app.register.set_button_state(idx, ButtonState::SetPressed);
                    }
                    _ => (),
                }
            }
        }
        MouseEventKind::Moved => {
            // Check if hovering over input fields
            let hovering_decimal = is_point_in_rect(mouse.column, mouse.row, input_areas[0]);
            let hovering_hex = is_point_in_rect(mouse.column, mouse.row, input_areas[1]);
            let hovering_binary = is_point_in_rect(mouse.column, mouse.row, input_areas[2]);

            // Update hover states for input fields (don't override editing state)
            if !app.decimal_input.is_editing() {
                app.decimal_input.set_hovered(hovering_decimal);
            }
            if !app.hex_input.is_editing() {
                app.hex_input.set_hovered(hovering_hex);
            }
            if !app.binary_input.is_editing() {
                app.binary_input.set_hovered(hovering_binary);
            }

            let old_selected_button = app.selected_button;
            if let Some(button_idx) =
                get_button_index(mouse.column, mouse.row, button_area, num_bits)
            {
                app.selected_button = Some(button_idx);
                if old_selected_button != Some(button_idx) {
                    if let Some(old_idx) = old_selected_button {
                        let old_bit_value = app.register.get_button_value(old_idx);
                        if old_bit_value {
                            app.register.set_button_state(old_idx, ButtonState::Set);
                        } else {
                            app.register.set_button_state(old_idx, ButtonState::Idle);
                        }
                    }
                }

                // If mouse is pressed while moving, don't highlight
                if !app.mouse_pressed {
                    let current_bit_value = app.register.get_button_value(button_idx);
                    if current_bit_value {
                        app.register
                            .set_button_state(button_idx, ButtonState::SetHovered);
                    } else {
                        app.register
                            .set_button_state(button_idx, ButtonState::Hovered);
                    }
                }
            } else {
                // Mouse is not over any button, reset the previously selected button
                if let Some(old_idx) = old_selected_button {
                    let old_bit_value = app.register.get_button_value(old_idx);
                    if old_bit_value {
                        app.register.set_button_state(old_idx, ButtonState::Set);
                    } else {
                        app.register.set_button_state(old_idx, ButtonState::Idle);
                    }
                }
                app.selected_button = None;
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            app.mouse_pressed = false;
            if let Some(idx) = app.selected_button {
                let current_state = app.register.get_button_state(idx);
                match current_state {
                    ButtonState::Pressed => {
                        app.register.set_button_state(idx, ButtonState::SetHovered);
                        app.register.set_button_value(idx, true);
                        app.update_inputs_from_register();
                    }
                    ButtonState::SetPressed => {
                        app.register.set_button_state(idx, ButtonState::Hovered);
                        app.register.set_button_value(idx, false);
                        app.update_inputs_from_register();
                    }
                    _ => (),
                }
            }
        }
        MouseEventKind::ScrollUp => {
            // Scroll up increments the register value (like up arrow / 'k')
            let current_value = app.register.to_uint();
            app.register.set_value(current_value.wrapping_add(1));
            app.update_inputs_from_register();
        }
        MouseEventKind::ScrollDown => {
            // Scroll down decrements the register value (like down arrow / 'j')
            let current_value = app.register.to_uint();
            app.register.set_value(current_value.wrapping_sub(1));
            app.update_inputs_from_register();
        }
        _ => (),
    }
}

/// Determines which button (if any) is at the given mouse coordinates
pub fn get_button_index(x: u16, y: u16, button_area: &Rect, num_bits: usize) -> Option<usize> {
    // Check if the point is within the button area bounds
    if !is_point_in_rect(x, y, *button_area) {
        return None;
    }

    // Calculate relative position within the button area
    let relative_x = x.saturating_sub(button_area.x);
    let relative_y = y.saturating_sub(button_area.y);

    // Check if within button height (0-2 for the button itself, excluding labels)
    if relative_y >= 3 {
        return None;
    }

    const BUTTON_WIDTH: u16 = 7;
    const BUTTON_SPACING: u16 = 1;
    let section_width = BUTTON_WIDTH + BUTTON_SPACING;
    let button_idx = (relative_x / section_width) as usize;
    let x_within_section = relative_x % section_width;

    if button_idx < num_bits && x_within_section < BUTTON_WIDTH {
        Some(button_idx)
    } else {
        None
    }
}

/// Checks if a point is within a rectangle
pub fn is_point_in_rect(x: u16, y: u16, rect: Rect) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

// Validation functions

/// Validates if a character is valid for decimal input (0-9)
pub fn is_valid_decimal_char(c: char) -> bool {
    c.is_ascii_digit()
}

/// Validates if a character is valid for hex input (0-9, a-f, A-F)
pub fn is_valid_hex_char(c: char) -> bool {
    c.is_ascii_hexdigit()
}

/// Validates if a character is valid for binary input (0-1)
pub fn is_valid_binary_char(c: char) -> bool {
    c == '0' || c == '1'
}

// Parsing functions

/// Attempts to parse and validate a decimal string, returns Some(value) if valid and in range
pub fn try_parse_decimal(s: &str, max_value: u64) -> Option<u64> {
    if s.is_empty() {
        return Some(0);
    }
    s.parse::<u64>().ok().filter(|&v| v <= max_value)
}

/// Attempts to parse and validate a hex string, returns Some(value) if valid and in range
pub fn try_parse_hex(s: &str, max_value: u64) -> Option<u64> {
    if s.is_empty() {
        return Some(0);
    }
    let hex_str = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    u64::from_str_radix(hex_str, 16)
        .ok()
        .filter(|&v| v <= max_value)
}

/// Attempts to parse and validate a binary string, returns Some(value) if valid and in range
pub fn try_parse_binary(s: &str, max_value: u64) -> Option<u64> {
    if s.is_empty() {
        return Some(0);
    }
    let bin_str = s
        .strip_prefix("0b")
        .or_else(|| s.strip_prefix("0B"))
        .unwrap_or(s);
    u64::from_str_radix(bin_str, 2)
        .ok()
        .filter(|&v| v <= max_value)
}

/// Trims leading zeros from a string only as needed to fit within max_len
/// Removes the minimum number of leading zeros required to satisfy the length constraint
/// Returns the trimmed string, or the original if no trimming is needed
fn trim_leading_zeros_to_fit(s: &str, max_len: usize) -> String {
    let current_len = s.chars().count();

    // If already within limit, no trimming needed
    if current_len <= max_len {
        return s.to_string();
    }

    // Calculate how many characters we need to remove
    let chars_to_remove = current_len - max_len;

    // Count leading zeros
    let leading_zeros = s.chars().take_while(|&c| c == '0').count();

    // Can only remove up to the number of leading zeros
    let zeros_to_remove = chars_to_remove.min(leading_zeros);

    // Return string with leading zeros removed
    s.chars().skip(zeros_to_remove).collect()
}
