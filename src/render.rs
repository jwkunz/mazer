use std::io::{self, Stdout, Write};

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{Attribute, Print, SetAttribute};
use crossterm::terminal::{self, Clear, ClearType};

use crate::game::{Game, GameMode, MenuChoice};
use crate::maze::Position;

pub fn draw(stdout: &mut Stdout, game: &Game) -> io::Result<()> {
    let (term_width, term_height) = terminal::size()?;
    queue!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;

    let wall_grid = game.maze().wall_grid();
    let maze_width = wall_grid[0].len() as u16;
    let maze_height = wall_grid.len() as u16;
    let required_height = maze_height + 4;

    if term_width < maze_width || term_height < required_height {
        queue!(
            stdout,
            Print("Terminal too small for this maze.\n"),
            Print("Resize the window or restart for a smaller random maze.\n"),
            Print("Press q or Esc to exit.\n")
        )?;
        stdout.flush()?;
        return Ok(());
    }

    draw_status_line(stdout, game)?;

    let player_grid = to_grid_position(game.player());
    let exit_grid = to_grid_position(game.maze().exit());

    for (y, row) in wall_grid.iter().enumerate() {
        queue!(stdout, MoveTo(0, (y + 1) as u16))?;
        for (x, is_wall) in row.iter().enumerate() {
            let grid_pos = Position { x, y };
            let ch = if grid_pos == player_grid {
                '@'
            } else if grid_pos == exit_grid {
                'X'
            } else if *is_wall {
                wall_glyph(&wall_grid, x, y)
            } else {
                ' '
            };
            queue!(stdout, Print(ch))?;
        }
    }

    match game.mode() {
        GameMode::Playing => {
            queue!(
                stdout,
                MoveTo(0, maze_height + 2),
                Print("Reach the exit marked with X.")
            )?;
        }
        GameMode::Won => draw_win_menu(stdout, maze_height + 2, game)?,
    }

    stdout.flush()
}

pub fn draw_status_line(stdout: &mut Stdout, game: &Game) -> io::Result<()> {
    let (term_width, _) = terminal::size()?;
    let status = format!(
        "Maze Escape   Time: {}   Use arrow keys to move   q: quit",
        format_duration(game.elapsed())
    );
    let padded = format!("{status:<width$}", width = term_width as usize);

    queue!(stdout, MoveTo(0, 0), Print(padded))?;
    stdout.flush()
}

fn draw_win_menu(stdout: &mut Stdout, start_row: u16, game: &Game) -> io::Result<()> {
    queue!(
        stdout,
        MoveTo(0, start_row),
        SetAttribute(Attribute::Bold),
        Print(format!(
            "You escaped in {}",
            format_duration(game.elapsed())
        )),
        SetAttribute(Attribute::Reset),
        MoveTo(0, start_row + 1),
        Print("Choose an option with arrow keys and press Enter.")
    )?;

    for (idx, choice) in game.menu_options().iter().enumerate() {
        let cursor = if idx == game.menu_selection() {
            ">"
        } else {
            " "
        };
        queue!(
            stdout,
            MoveTo(0, start_row + 3 + idx as u16),
            Print(format!("{cursor} {}", menu_label(*choice)))
        )?;
    }

    Ok(())
}

fn menu_label(choice: MenuChoice) -> &'static str {
    match choice {
        MenuChoice::NewGame => "New Game",
        MenuChoice::Exit => "Exit",
    }
}

fn format_duration(duration: std::time::Duration) -> String {
    let total_seconds = duration.as_secs();
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes:02}:{seconds:02}")
}

fn to_grid_position(pos: crate::maze::Position) -> Position {
    Position {
        x: pos.x * 2 + 1,
        y: pos.y * 2 + 1,
    }
}

fn wall_glyph(grid: &[Vec<bool>], x: usize, y: usize) -> char {
    let up = y > 0 && grid[y - 1][x];
    let right = x + 1 < grid[y].len() && grid[y][x + 1];
    let down = y + 1 < grid.len() && grid[y + 1][x];
    let left = x > 0 && grid[y][x - 1];

    match (up, right, down, left) {
        (true, true, true, true) => '┼',
        (true, true, true, false) => '├',
        (true, true, false, true) => '┴',
        (true, false, true, true) => '┤',
        (false, true, true, true) => '┬',
        (true, true, false, false) => '└',
        (true, false, false, true) => '┘',
        (false, false, true, true) => '┐',
        (false, true, true, false) => '┌',
        (true, false, true, false) => '│',
        (false, true, false, true) => '─',
        (true, false, false, false) => '│',
        (false, true, false, false) => '─',
        (false, false, true, false) => '│',
        (false, false, false, true) => '─',
        (false, false, false, false) => ' ',
    }
}
