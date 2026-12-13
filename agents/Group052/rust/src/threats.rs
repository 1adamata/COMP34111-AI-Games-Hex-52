use crate::board::{index, Board, Cell, CELLS, N, NB, RING};
use crate::edge::cell_at;

// угрозы
pub fn find_winning_move(board: &Board, colour: Cell) -> Option<usize> {
    let mut b = *board;
    for cell in 0..N * N {
        if !b.is_empty(cell) || !touches(board, cell, colour) {
            continue;
        }
        b.play(cell, colour);
        let won = b.has_won(colour);
        b.play(cell, Cell::Empty);
        if won {
            return Some(cell);
        }
    }
    None
}

fn touches(board: &Board, cell: usize, colour: Cell) -> bool {
    (0..NB.count[cell] as usize).any(|k| board.cells[NB.list[cell][k] as usize] == colour)
}

fn ring_of(board: &Board, cell: usize) -> Option<[Cell; 6]> {
    let (x, y) = ((cell / N) as i32, (cell % N) as i32);
    let n = N as i32;
    let mut ring = [Cell::Empty; 6];
    let mut off_red = false;
    let mut off_blue = false;
    for (k, (dx, dy)) in RING.iter().enumerate() {
        let (nx, ny) = (x + dx, y + dy);
        ring[k] = if nx < 0 || nx >= n {
            off_red = true;
            Cell::Red
        } else if ny < 0 || ny >= n {
            off_blue = true;
            Cell::Blue
        } else {
            board.cells[index(nx as usize, ny as usize)]
        };
    }
    if off_red && off_blue {
        return None;
    }
    Some(ring)
}

fn useless_for(ring: &[Cell; 6], c: Cell) -> bool {
    let usable = |k: usize| ring[k] != c.opponent();
    for a in 0..6 {
        for b in a + 1..6 {
            if !usable(a) || !usable(b) {
                continue;
            }
            let between_all_c = |from: usize, to: usize| {
                let mut k = (from + 1) % 6;
                while k != to {
                    if ring[k] != c {
                        return false;
                    }
                    k = (k + 1) % 6;
                }
                true
            };
            if !between_all_c(a, b) && !between_all_c(b, a) {
                return false;
            }
        }
    }
    true
}

// мёртвая клетка
pub fn is_dead(board: &Board, cell: usize) -> bool {
    match ring_of(board, cell) {
        Some(ring) => useless_for(&ring, Cell::Red) && useless_for(&ring, Cell::Blue),
        None => false,
    }
}

pub fn remove_dead_cells(board: &Board, moves: &mut Vec<usize>) {
    moves.retain(|&m| !is_dead(board, m));
}

fn bit(cell: usize) -> u128 {
    1u128 << cell
}

fn edge_link(board: &Board, colour: Cell, edge: usize, cell: usize) -> Option<u128> {
    for c in 0..N as i32 {
        if cell_at(colour, edge, 0, c) == Some(cell) {
            return Some(0);
        }
        if cell_at(colour, edge, 1, c) == Some(cell) {
            let a = cell_at(colour, edge, 0, c)?;
            let b = cell_at(colour, edge, 0, c + 1)?;
            return (board.is_empty(a) && board.is_empty(b)).then(|| bit(a) | bit(b));
        }
    }
    None
}

fn bridges_of(board: &Board, s: usize, colour: Cell) -> impl Iterator<Item = (usize, u128)> + '_ {
    (0..6).filter_map(move |k| {
        let (x, y) = ((s / N) as i32, (s % N) as i32);
        let (a, b) = (RING[k], RING[(k + 1) % 6]);
        let (px, py) = (x + a.0 + b.0, y + a.1 + b.1);
        if px < 0 || py < 0 || px >= N as i32 || py >= N as i32 {
            return None;
        }
        let p = index(px as usize, py as usize);
        let c1 = index((x + a.0) as usize, (y + a.1) as usize);
        let c2 = index((x + b.0) as usize, (y + b.1) as usize);
        let ok = board.cells[p] == colour && board.is_empty(c1) && board.is_empty(c2);
        ok.then(|| (p, bit(c1) | bit(c2)))
    })
}

// виртуальная победа
pub fn virtual_win(board: &Board, colour: Cell) -> Option<u128> {
    let mut seen = [false; CELLS];
    let mut queue: Vec<(usize, u128)> = Vec::new();
    for s in 0..CELLS {
        if board.cells[s] == colour {
            if let Some(c) = edge_link(board, colour, 0, s) {
                seen[s] = true;
                queue.push((s, c));
            }
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let (s, mask) = queue[head];
        head += 1;
        if let Some(c) = edge_link(board, colour, 1, s) {
            if c & mask == 0 {
                return Some(c | mask);
            }
        }
        for k in 0..NB.count[s] as usize {
            let t = NB.list[s][k] as usize;
            if board.cells[t] == colour && !seen[t] {
                seen[t] = true;
                queue.push((t, mask));
            }
        }
        for (t, c) in bridges_of(board, s, colour) {
            if !seen[t] && c & mask == 0 {
                seen[t] = true;
                queue.push((t, mask | c));
            }
        }
    }
    None
}

//must-play
pub fn must_play_region(board: &Board, me: Cell) -> Option<Vec<usize>> {
    let opp = me.opponent();
    let carrier = virtual_win(board, opp)?;
    let mut region = Vec::new();
    let mut b = *board;
    for cell in 0..CELLS {
        if carrier & bit(cell) != 0 && b.is_empty(cell) {
            b.play(cell, me);
            if virtual_win(&b, opp).is_none() {
                region.push(cell);
            }
            b.play(cell, Cell::Empty);
        }
    }
    (!region.is_empty()).then_some(region)
}
