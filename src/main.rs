mod game;
mod input;
mod maze;
mod render;

use std::io::{self, Stdout};
use std::time::Duration;

use crossterm::cursor::{Hide, Show};
use crossterm::event;
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use game::{Direction, Game, GameMode, MenuChoice};
use input::Action;

fn main() -> io::Result<()> {
    let mut terminal = TerminalSession::start()?;
    let mut game = Game::new_random();

    loop {
        render::draw(&mut terminal.stdout, &game)?;

        if event::poll(Duration::from_millis(100))? {
            let action = input::read_action()?;

            match action {
                Action::Up => match game.mode() {
                    GameMode::Playing => game.try_move(Direction::Up),
                    GameMode::Won => game.move_menu_selection(-1),
                },
                Action::Down => match game.mode() {
                    GameMode::Playing => game.try_move(Direction::Down),
                    GameMode::Won => game.move_menu_selection(1),
                },
                Action::Left => {
                    if game.mode() == GameMode::Playing {
                        game.try_move(Direction::Left);
                    }
                }
                Action::Right => {
                    if game.mode() == GameMode::Playing {
                        game.try_move(Direction::Right);
                    }
                }
                Action::Confirm => {
                    if let Some(choice) = game.confirm_menu() {
                        match choice {
                            MenuChoice::NewGame => game = Game::new_random(),
                            MenuChoice::Exit => break,
                        }
                    }
                }
                Action::Exit => break,
                Action::None => {}
            }
        }
    }

    Ok(())
}

struct TerminalSession {
    stdout: Stdout,
}

impl TerminalSession {
    fn start() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide)?;
        Ok(Self { stdout })
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = execute!(self.stdout, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}
