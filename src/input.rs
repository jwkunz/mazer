use std::io;

use crossterm::event::{Event, KeyCode, read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Exit,
    None,
}

pub fn read_action() -> io::Result<Action> {
    let event = read()?;
    let action = match event {
        Event::Key(key_event) => match key_event.code {
            KeyCode::Up => Action::Up,
            KeyCode::Down => Action::Down,
            KeyCode::Left => Action::Left,
            KeyCode::Right => Action::Right,
            KeyCode::Enter => Action::Confirm,
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => Action::Exit,
            _ => Action::None,
        },
        _ => Action::None,
    };

    Ok(action)
}
