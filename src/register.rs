use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::bool_button::{BoolButton, ButtonState};
use crate::{BUTTON_SPACING, BUTTON_WIDTH, NUM_BITS};

#[derive(Debug, Clone)]
pub struct Register {
    button_states: [ButtonState; NUM_BITS],
    value: u8,
}

impl Register {
    pub fn new() -> Self {
        Register {
            button_states: [ButtonState::Idle; NUM_BITS],
            value: 0,
        }
    }

    pub fn num_bits(&self) -> usize {
        NUM_BITS
    }

    /// Syncs button states to match the actual bit values in the register
    /// Preserves interaction states (Idle/Hovered/Pressed) but updates Set variants
    fn sync_button_states(&mut self) {
        for i in 0..NUM_BITS {
            let bit_value = self.get_button_value(i);
            let current_state = self.button_states[i];

            self.button_states[i] = match current_state {
                ButtonState::Idle | ButtonState::Set => {
                    if bit_value {
                        ButtonState::Set
                    } else {
                        ButtonState::Idle
                    }
                }
                ButtonState::Hovered | ButtonState::SetHovered => {
                    if bit_value {
                        ButtonState::SetHovered
                    } else {
                        ButtonState::Hovered
                    }
                }
                ButtonState::Pressed | ButtonState::SetPressed => {
                    if bit_value {
                        ButtonState::SetPressed
                    } else {
                        ButtonState::Pressed
                    }
                }
            };
        }
    }

    /// Returns the unsigned integer representation of the register
    pub fn to_uint(&self) -> u64 {
        self.value as u64
    }

    pub fn get_button_state(&self, index: usize) -> ButtonState {
        self.button_states[index]
    }

    pub fn set_button_state(&mut self, index: usize, state: ButtonState) {
        self.button_states[index] = state;
    }

    pub fn get_button_value(&self, index: usize) -> bool {
        (self.value & (1 << (NUM_BITS - 1 - index))) != 0
    }

    pub fn set_button_value(&mut self, index: usize, bit_value: bool) {
        if bit_value {
            // Set the bit
            self.value |= 1 << (NUM_BITS - 1 - index);
        } else {
            // Clear the bit
            self.value &= !(1 << (NUM_BITS - 1 - index));
        }
    }

    pub fn set_value(&mut self, value: u64) {
        self.value = value as u8;
        self.sync_button_states();
    }

    pub fn shift_left(&mut self) {
        self.value = self.value.wrapping_shl(1);
        self.sync_button_states();
    }

    pub fn shift_right(&mut self) {
        self.value = self.value.wrapping_shr(1);
        self.sync_button_states();
    }

    /// Renders the register buttons to the given area
    pub fn render(&self, frame: &mut Frame<'_>, area: Rect) {
        // Split the area vertically: buttons on top, labels below
        let vertical_layout = Layout::vertical([
            Constraint::Length(3), // Button height
            Constraint::Length(1), // Label height
        ])
        .split(area);

        // Create horizontal layout for buttons and labels
        let mut constraints = Vec::new();
        for i in 0..NUM_BITS {
            constraints.push(Constraint::Length(BUTTON_WIDTH));
            if i < NUM_BITS - 1 {
                constraints.push(Constraint::Length(BUTTON_SPACING));
            }
        }
        let horizontal_layout = Layout::horizontal(constraints).flex(Flex::Start);
        let button_areas = horizontal_layout.split(vertical_layout[0]);
        let label_areas = horizontal_layout.split(vertical_layout[1]);

        // Render buttons and labels
        for i in 0..NUM_BITS {
            let bit_value = self.get_button_value(i);
            frame.render_widget(
                BoolButton::new()
                    .set_state(self.button_states[i])
                    .set_value(bit_value),
                button_areas[i * 2],
            );

            // Render bit label (Bit 7 is leftmost, so bit_index = NUM_BITS - 1 - i)
            let bit_index = NUM_BITS - 1 - i;
            let label = format!("Bit {}", bit_index);
            let label_widget = Paragraph::new(Line::from(label))
                .style(Style::default().fg(Color::Rgb(175, 175, 175)))
                .alignment(Alignment::Center);
            frame.render_widget(label_widget, label_areas[i * 2]);
        }
    }
}

impl Default for Register {
    fn default() -> Self {
        Self::new()
    }
}
