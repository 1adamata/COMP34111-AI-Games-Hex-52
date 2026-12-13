use crate::board::{index, N};
use crate::swap_table::RED_WIN_RATE;

// свап если он слишком сильный
pub fn should_swap(x: usize, y: usize, use_table: bool) -> bool {
    if use_table {
        return RED_WIN_RATE[index(x, y)] > 0.5;
    }
    let on_edge = x == 0 || y == 0 || x == N - 1 || y == N - 1;
    !on_edge
}

//наш первый ход
pub fn opening_move(use_table: bool) -> usize {
    if use_table {
        return index(0, 9);
    }
    index(2, 0)
}
