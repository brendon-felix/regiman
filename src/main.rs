/// A Ratatui example that demonstrates how to create a custom widget that can be interacted
/// with using the mouse.
///
/// This example runs with the Ratatui library code in the branch that you are currently
/// reading. See the [`latest`] branch for the code which works with the most recent Ratatui
/// release.
///
/// [`latest`]: https://github.com/ratatui/ratatui/tree/latest
mod app;
mod bool_button;
mod input_field;
mod input_handlers;
mod register;

use std::{io::stdout, time::Duration};

use color_eyre::Result;
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use ratatui::DefaultTerminal;

use app::App;
use input_handlers::{handle_key_event, handle_mouse_event};

const NUM_BITS: usize = 8;
const BUTTON_WIDTH: u16 = 7;
const BUTTON_SPACING: u16 = 1;

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    execute!(stdout(), EnableMouseCapture)?;
    let app_result = run(terminal);
    ratatui::restore();
    if let Err(err) = execute!(stdout(), DisableMouseCapture) {
        eprintln!("Error disabling mouse capture: {err}");
    }
    app_result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    let mut app = App::new();
    let mut input_areas = [ratatui::layout::Rect::default(); 3];
    let mut button_area = ratatui::layout::Rect::default();
    loop {
        terminal.draw(|frame| {
            let (areas, btn_area) = app.render(frame, NUM_BITS, BUTTON_WIDTH, BUTTON_SPACING);
            input_areas = areas;
            button_area = btn_area;
        })?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        match event::read()? {
            Event::Key(key) => {
                if handle_key_event(key, &mut app).is_break() {
                    break;
                }
            }
            Event::Mouse(mouse) => {
                handle_mouse_event(mouse, &mut app, &input_areas, &button_area, NUM_BITS);
            }
            _ => (),
        }
    }
    Ok(())
}
