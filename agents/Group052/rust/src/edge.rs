use crate::board::{col_of, index, row_of, Board, Cell, N};

#[derive(Clone, Copy, PartialEq, Debug)]
struct Off {
    r: i32,
    c: i32,
}

const fn off(r: i32, c: i32) -> Off {
    Off { r, c }
}

const fn mirror(o: Off) -> Off {
    Off { r: o.r, c: -o.c - o.r }
}

const fn mirror_all<const K: usize>(a: [Off; K]) -> [Off; K] {
    let mut out = a;
    let mut i = 0;
    while i < K {
        out[i] = mirror(a[i]);
        i += 1;
    }
    out
}

struct Shape {
    stone_row: i32,
    carrier: &'static [Off],
    right_part: &'static [Off],
    if_right: Off,
    otherwise: Off,
}

const II_CARRIER: [Off; 2] = [off(-1, 0), off(-1, 1)];
const ZIG_CARRIER: [Off; 8] = [
    off(0, -1), off(-1, -1), off(-1, 0), off(-1, 1),
    off(-2, -1), off(-2, 0), off(-2, 1), off(-2, 2),
];
const ZIG_RIGHT: [Off; 3] = [off(-1, 1), off(-2, 1), off(-2, 2)];
const ZIG_MIRROR_CARRIER: [Off; 8] = mirror_all(ZIG_CARRIER);
const ZIG_MIRROR_RIGHT: [Off; 3] = mirror_all(ZIG_RIGHT);

// шаблоны у края зиккурат
static TEMPLATE_II: Shape = Shape {
    stone_row: 1,
    carrier: &II_CARRIER,
    right_part: &[],
    if_right: off(0, 0),
    otherwise: off(0, 0),
};
static ZIGGURAT: Shape = Shape {
    stone_row: 2,
    carrier: &ZIG_CARRIER,
    right_part: &ZIG_RIGHT,
    if_right: off(-1, -1),
    otherwise: off(-1, 1),
};
static ZIGGURAT_MIRROR: Shape = Shape {
    stone_row: 2,
    carrier: &ZIG_MIRROR_CARRIER,
    right_part: &ZIG_MIRROR_RIGHT,
    if_right: mirror(off(-1, -1)),
    otherwise: mirror(off(-1, 1)),
};
static SHAPES: [&Shape; 3] = [&TEMPLATE_II, &ZIGGURAT, &ZIGGURAT_MIRROR];

pub(crate) fn frame(colour: Cell, edge: usize, a: i32, b: i32) -> (i32, i32) {
    let m = N as i32 - 1;
    match (colour, edge) {
        (Cell::Red, 0) => (a, b),
        (Cell::Red, _) => (m - a, m - b),
        (_, 0) => (b, a),
        (_, _) => (m - b, m - a),
    }
}

pub(crate) fn cell_at(colour: Cell, edge: usize, r: i32, c: i32) -> Option<usize> {
    let (x, y) = frame(colour, edge, r, c);
    let n = N as i32;
    if x < 0 || x >= n || y < 0 || y >= n {
        return None;
    }
    Some(index(x as usize, y as usize))
}

fn answer_for(shape: &Shape, intrusion: Off) -> Off {
    if shape.right_part.is_empty() {
        return if intrusion == shape.carrier[0] { shape.carrier[1] } else { shape.carrier[0] };
    }
    if shape.right_part.contains(&intrusion) {
        shape.if_right
    } else {
        shape.otherwise
    }
}

// соперник влез в шаблон - отвечаем, чтобы связь с краем осталась
pub fn edge_template_response(board: &Board, last_move: usize, to_move: Cell) -> Option<usize> {
    for edge in 0..2 {
        let (lr, lc) = frame(to_move, edge, row_of(last_move) as i32, col_of(last_move) as i32);
        if lr > 2 {
            continue;
        }

        for shape in SHAPES.iter() {
            for &o in shape.carrier {
                let (sr, sc) = (lr - o.r, lc - o.c);
                if sr != shape.stone_row {
                    continue;
                }
                let Some(s) = cell_at(to_move, edge, sr, sc) else { continue };
                if board.cells[s] != to_move {
                    continue;
                }

                let intact = shape.carrier.iter().all(|k| match cell_at(to_move, edge, sr + k.r, sc + k.c) {
                    Some(cell) => cell == last_move || board.is_empty(cell),
                    None => false,
                });
                if !intact {
                    continue;
                }

                let a = answer_for(shape, o);
                if let Some(answer) = cell_at(to_move, edge, sr + a.r, sc + a.c) {
                    if board.is_empty(answer) {
                        return Some(answer);
                    }
                }
            }
        }
    }
    None
}
