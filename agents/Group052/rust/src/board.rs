pub const N: usize = 11;
pub const CELLS: usize = N * N;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cell {
    Empty = 0,
    Red = 1,
    Blue = 2,
}

impl Cell {
    pub fn opponent(self) -> Cell {
        match self {
            Cell::Red => Cell::Blue,
            _ => Cell::Red,
        }
    }
}

pub fn index(x: usize, y: usize) -> usize {
    x * N + y
}
pub fn row_of(cell: usize) -> usize {
    cell / N
}
pub fn col_of(cell: usize) -> usize {
    cell % N
}

pub struct Neighbours {
    pub count: [u8; CELLS],
    pub list: [[u8; 6]; CELLS],
}

const fn build_neighbours() -> Neighbours {
    let dx: [i32; 6] = [0, 0, -1, -1, 1, 1];
    let dy: [i32; 6] = [-1, 1, 0, 1, -1, 0];
    let mut nb = Neighbours { count: [0; CELLS], list: [[0; 6]; CELLS] };
    let mut x = 0;
    while x < N {
        let mut y = 0;
        while y < N {
            let c = x * N + y;
            let mut d = 0;
            while d < 6 {
                let nx = x as i32 + dx[d];
                let ny = y as i32 + dy[d];
                if nx >= 0 && nx < N as i32 && ny >= 0 && ny < N as i32 {
                    nb.list[c][nb.count[c] as usize] = (nx as usize * N + ny as usize) as u8;
                    nb.count[c] += 1;
                }
                d += 1;
            }
            y += 1;
        }
        x += 1;
    }
    nb
}

// соседи каждой клетки считаются один раз при компиляции
pub static NB: Neighbours = build_neighbours();

pub const RING: [(i32, i32); 6] = [(-1, 0), (-1, 1), (0, 1), (1, 0), (1, -1), (0, -1)];

pub fn ring_cell(cell: usize, k: usize) -> Option<usize> {
    let (dx, dy) = RING[k % 6];
    let x = (cell / N) as i32 + dx;
    let y = (cell % N) as i32 + dy;
    if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
        return None;
    }
    Some(index(x as usize, y as usize))
}

#[derive(Clone, Copy)]
pub struct Board {
    pub cells: [Cell; CELLS],
}

impl Board {
    pub fn new() -> Board {
        Board { cells: [Cell::Empty; CELLS] }
    }

    pub fn play(&mut self, cell: usize, colour: Cell) {
        self.cells[cell] = colour;
    }

    pub fn is_empty(&self, cell: usize) -> bool {
        self.cells[cell] == Cell::Empty
    }

    pub fn empty_cells(&self) -> Vec<usize> {
        (0..CELLS).filter(|&c| self.is_empty(c)).collect()
    }

    pub fn to_move(&self) -> Cell {
        let red = self.cells.iter().filter(|&&c| c == Cell::Red).count();
        let blue = self.cells.iter().filter(|&&c| c == Cell::Blue).count();
        if red == blue {
            Cell::Red
        } else {
            Cell::Blue
        }
    }

    // победа: красный соединяет верх и низ, синий лево и право
    pub fn has_won(&self, colour: Cell) -> bool {
        let mut stack = [0u8; CELLS];
        let mut seen = [false; CELLS];
        let mut top = 0;

        for i in 0..N {
            let start = if colour == Cell::Red { index(0, i) } else { index(i, 0) };
            if self.cells[start] == colour {
                stack[top] = start as u8;
                top += 1;
                seen[start] = true;
            }
        }

        while top > 0 {
            top -= 1;
            let c = stack[top] as usize;
            let reached = if colour == Cell::Red { row_of(c) == N - 1 } else { col_of(c) == N - 1 };
            if reached {
                return true;
            }
            for k in 0..NB.count[c] as usize {
                let n = NB.list[c][k] as usize;
                if !seen[n] && self.cells[n] == colour {
                    seen[n] = true;
                    stack[top] = n as u8;
                    top += 1;
                }
            }
        }
        false
    }

    // читаем доску из сообщения игры
    pub fn parse(text: &str) -> Option<Board> {
        let rows: Vec<&str> = text.split(',').collect();
        if rows.len() != N {
            return None;
        }
        let mut board = Board::new();
        for (x, row) in rows.iter().enumerate() {
            if row.len() != N {
                return None;
            }
            for (y, ch) in row.chars().enumerate() {
                board.cells[index(x, y)] = match ch {
                    'R' => Cell::Red,
                    'B' => Cell::Blue,
                    _ => Cell::Empty,
                };
            }
        }
        Some(board)
    }
}
