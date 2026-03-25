use std::collections::VecDeque;

use rand::Rng;
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone)]
pub struct Maze {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    start: Position,
    exit: Position,
}

#[derive(Debug, Clone, Copy)]
struct Cell {
    walls: [bool; 4],
}

impl Cell {
    fn new() -> Self {
        Self { walls: [true; 4] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn all() -> [Dir; 4] {
        [Dir::Up, Dir::Right, Dir::Down, Dir::Left]
    }

    fn index(self) -> usize {
        match self {
            Dir::Up => 0,
            Dir::Right => 1,
            Dir::Down => 2,
            Dir::Left => 3,
        }
    }

    fn opposite(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
        }
    }

    fn offset(self) -> (isize, isize) {
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }
}

impl Maze {
    pub fn random() -> Self {
        let mut rng = rand::rng();
        let width = rng.random_range(10..=20);
        let height = rng.random_range(8..=16);
        Self::generate(width, height)
    }

    pub fn generate(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);

        let mut cells = vec![Cell::new(); width * height];
        let mut visited = vec![false; width * height];
        let mut stack = vec![Position { x: 0, y: 0 }];
        visited[0] = true;
        let mut rng = rand::rng();

        while let Some(current) = stack.pop() {
            let mut directions = Dir::all();
            directions.shuffle(&mut rng);

            let mut advanced = false;
            for dir in directions {
                if let Some(next) = neighbor_in_bounds(width, height, current, dir) {
                    let next_idx = index(width, next);
                    if visited[next_idx] {
                        continue;
                    }

                    let current_idx = index(width, current);
                    cells[current_idx].walls[dir.index()] = false;
                    cells[next_idx].walls[dir.opposite().index()] = false;
                    visited[next_idx] = true;

                    stack.push(current);
                    stack.push(next);
                    advanced = true;
                    break;
                }
            }

            if !advanced {
                continue;
            }
        }

        let start = Position { x: 0, y: 0 };
        let exit = farthest_reachable(width, height, &cells, start);

        Self {
            width,
            height,
            cells,
            start,
            exit,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn start(&self) -> Position {
        self.start
    }

    pub fn exit(&self) -> Position {
        self.exit
    }

    pub fn can_move(&self, from: Position, to: Position) -> bool {
        if to.x >= self.width || to.y >= self.height {
            return false;
        }

        let direction = if from.x + 1 == to.x && from.y == to.y {
            Some(Dir::Right)
        } else if from.x == to.x + 1 && from.y == to.y {
            Some(Dir::Left)
        } else if from.x == to.x && from.y + 1 == to.y {
            Some(Dir::Down)
        } else if from.x == to.x && from.y == to.y + 1 {
            Some(Dir::Up)
        } else {
            None
        };

        match direction {
            Some(dir) => !self.cells[index(self.width, from)].walls[dir.index()],
            None => false,
        }
    }

    pub fn wall_grid(&self) -> Vec<Vec<bool>> {
        let grid_width = self.width * 2 + 1;
        let grid_height = self.height * 2 + 1;
        let mut grid = vec![vec![true; grid_width]; grid_height];

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[index(self.width, Position { x, y })];
                let gx = x * 2 + 1;
                let gy = y * 2 + 1;
                grid[gy][gx] = false;

                if !cell.walls[Dir::Up.index()] {
                    grid[gy - 1][gx] = false;
                }
                if !cell.walls[Dir::Right.index()] {
                    grid[gy][gx + 1] = false;
                }
                if !cell.walls[Dir::Down.index()] {
                    grid[gy + 1][gx] = false;
                }
                if !cell.walls[Dir::Left.index()] {
                    grid[gy][gx - 1] = false;
                }
            }
        }

        grid
    }
}

fn index(width: usize, pos: Position) -> usize {
    pos.y * width + pos.x
}

fn neighbor_in_bounds(width: usize, height: usize, pos: Position, dir: Dir) -> Option<Position> {
    let (dx, dy) = dir.offset();
    let next_x = pos.x as isize + dx;
    let next_y = pos.y as isize + dy;

    if next_x < 0 || next_y < 0 {
        return None;
    }

    let next = Position {
        x: next_x as usize,
        y: next_y as usize,
    };

    if next.x < width && next.y < height {
        Some(next)
    } else {
        None
    }
}

fn farthest_reachable(width: usize, height: usize, cells: &[Cell], start: Position) -> Position {
    let mut visited = vec![false; width * height];
    let mut queue = VecDeque::new();
    let mut last = start;

    queue.push_back(start);
    visited[index(width, start)] = true;

    while let Some(pos) = queue.pop_front() {
        last = pos;
        let current = cells[index(width, pos)];

        for dir in Dir::all() {
            if current.walls[dir.index()] {
                continue;
            }
            if let Some(next) = neighbor_in_bounds(width, height, pos, dir) {
                let idx = index(width, next);
                if visited[idx] {
                    continue;
                }
                visited[idx] = true;
                queue.push_back(next);
            }
        }
    }

    last
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::{Maze, Position};

    #[test]
    fn generated_maze_reaches_exit() {
        let maze = Maze::generate(12, 10);
        let mut visited = vec![vec![false; maze.width()]; maze.height()];
        let mut queue = VecDeque::from([maze.start()]);
        visited[maze.start().y][maze.start().x] = true;

        while let Some(pos) = queue.pop_front() {
            if pos == maze.exit() {
                return;
            }

            for next in neighbors(pos) {
                if next.x >= maze.width() || next.y >= maze.height() {
                    continue;
                }
                if visited[next.y][next.x] || !maze.can_move(pos, next) {
                    continue;
                }
                visited[next.y][next.x] = true;
                queue.push_back(next);
            }
        }

        panic!("exit was not reachable");
    }

    #[test]
    fn movement_rejects_non_adjacent_positions() {
        let maze = Maze::generate(4, 4);
        assert!(!maze.can_move(Position { x: 0, y: 0 }, Position { x: 2, y: 0 }));
    }

    fn neighbors(pos: Position) -> [Position; 4] {
        [
            Position {
                x: pos.x.saturating_sub(1),
                y: pos.y,
            },
            Position {
                x: pos.x + 1,
                y: pos.y,
            },
            Position {
                x: pos.x,
                y: pos.y.saturating_sub(1),
            },
            Position {
                x: pos.x,
                y: pos.y + 1,
            },
        ]
    }
}
