use crate::board::{ring_cell, Board, Cell};
use crate::edge::{cell_at, frame};

// мосты
pub fn bridge_response(board: &Board, last_move: usize, to_move: Cell) -> Option<usize> {
    for k in 0..6 {
        let (Some(a), Some(y), Some(b)) =
            (ring_cell(last_move, k), ring_cell(last_move, k + 1), ring_cell(last_move, k + 2))
        else {
            continue;
        };
        if board.cells[a] == to_move && board.cells[b] == to_move && board.is_empty(y) {
            return Some(y);
        }
    }
    None
}

// лестница
pub fn ladder_response(board: &Board, last_move: usize, to_move: Cell) -> Option<usize> {
    let attacker = to_move.opponent();
    let (x, y) = ((last_move / crate::board::N) as i32, (last_move % crate::board::N) as i32);

    for edge in 0..2 {
        let (r, c) = frame(attacker, edge, x, y);
        if r != 1 && r != 2 {
            continue;
        }
        let is_attacker = |rr: i32, cc: i32| {
            cell_at(attacker, edge, rr, cc).map_or(false, |cell| board.cells[cell] == attacker)
        };
        if !is_attacker(r, c - 1) && !is_attacker(r, c + 1) {
            continue;
        }
        let (Some(p), Some(q)) = (cell_at(attacker, edge, r - 1, c), cell_at(attacker, edge, r - 1, c + 1))
        else {
            continue;
        };
        if board.cells[p] == to_move && board.is_empty(q) {
            return Some(q);
        }
        if board.cells[q] == to_move && board.is_empty(p) {
            return Some(p);
        }
    }
    None
}
