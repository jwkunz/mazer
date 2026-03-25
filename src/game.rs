use std::time::{Duration, Instant};

use crate::maze::{Maze, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Playing,
    Won,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuChoice {
    NewGame,
    Exit,
}

pub struct Game {
    maze: Maze,
    player: Position,
    mode: GameMode,
    started_at: Instant,
    finished_time: Option<Duration>,
    menu_selection: usize,
}

impl Game {
    pub fn new_random() -> Self {
        let maze = Maze::random();
        let player = maze.start();
        Self {
            maze,
            player,
            mode: GameMode::Playing,
            started_at: Instant::now(),
            finished_time: None,
            menu_selection: 0,
        }
    }

    pub fn maze(&self) -> &Maze {
        &self.maze
    }

    pub fn player(&self) -> Position {
        self.player
    }

    pub fn mode(&self) -> GameMode {
        self.mode
    }

    pub fn elapsed(&self) -> Duration {
        self.finished_time
            .unwrap_or_else(|| Instant::now().duration_since(self.started_at))
    }

    pub fn menu_selection(&self) -> usize {
        self.menu_selection
    }

    pub fn try_move(&mut self, direction: Direction) -> bool {
        if self.mode != GameMode::Playing {
            return false;
        }

        let next = match direction {
            Direction::Up if self.player.y > 0 => Some(Position {
                x: self.player.x,
                y: self.player.y - 1,
            }),
            Direction::Down => Some(Position {
                x: self.player.x,
                y: self.player.y + 1,
            }),
            Direction::Left if self.player.x > 0 => Some(Position {
                x: self.player.x - 1,
                y: self.player.y,
            }),
            Direction::Right => Some(Position {
                x: self.player.x + 1,
                y: self.player.y,
            }),
            _ => None,
        };

        let Some(next) = next else {
            return false;
        };

        if self.maze.can_move(self.player, next) {
            self.player = next;
            if self.player == self.maze.exit() {
                self.mode = GameMode::Won;
                self.finished_time = Some(Instant::now().duration_since(self.started_at));
                self.menu_selection = 0;
            }
            true
        } else {
            false
        }
    }

    pub fn move_menu_selection(&mut self, delta: isize) {
        if self.mode != GameMode::Won {
            return;
        }

        let options = self.menu_options().len() as isize;
        let current = self.menu_selection as isize;
        self.menu_selection = (current + delta).rem_euclid(options) as usize;
    }

    pub fn confirm_menu(&self) -> Option<MenuChoice> {
        if self.mode != GameMode::Won {
            return None;
        }

        Some(self.menu_options()[self.menu_selection])
    }

    pub fn menu_options(&self) -> [MenuChoice; 2] {
        [MenuChoice::NewGame, MenuChoice::Exit]
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Game, GameMode};

    #[test]
    fn new_game_starts_in_playing_mode() {
        let game = Game::new_random();
        assert_eq!(game.mode(), GameMode::Playing);
        assert_eq!(game.player(), game.maze().start());
    }

    #[test]
    fn elapsed_time_is_monotonic() {
        let game = Game::new_random();
        let first = game.elapsed();
        let second = game.elapsed();
        assert!(second >= first);
    }

    #[test]
    fn menu_selection_does_not_move_during_gameplay() {
        let mut game = Game::new_random();
        game.move_menu_selection(1);
        game.try_move(Direction::Right);
        assert_eq!(game.menu_selection(), 0);
    }
}
