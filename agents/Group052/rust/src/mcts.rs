use std::time::{Duration, Instant};

use crate::board::{Board, Cell, CELLS};
use crate::options::Options;
use crate::{edge, patterns, threats};

// лимит узлов дерева, чтобы памяти уходило мало
const MAX_NODES: usize = 10_000_000;

const NO_PARENT: u32 = u32::MAX;
const NO_MOVE: u8 = u8::MAX;

// быстрый генератор случайных чисел (xorshift)
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: if seed != 0 { seed } else { 0x9E37_79B9_7F4A_7C15 } }
    }

    pub fn next(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

pub struct SearchResult {
    pub mv: usize,
    pub iterations: u64,
    pub win_rate: f64,
}

// узел дерева: посещения, победы и RAVE-статистика и узлы лежат в одном Vec
#[derive(Clone, Copy)]
struct Node {
    parent: u32,
    first_child: u32,
    mv: u8,
    num_children: u8,
    player: Cell,
    visits: u32,
    wins: f32,
    rave_visits: u32,
    rave_wins: f32,
}

pub struct Mcts {
    opts: Options,
    nodes: Vec<Node>,
    rng: Rng,
    max_nodes: usize,
}

impl Mcts {
    pub fn new(seed: u64, opts: Options) -> Mcts {
        Mcts {
            opts,
            nodes: Vec::new(),
            rng: Rng::new(seed),
            max_nodes: MAX_NODES / opts.threads.max(1),
        }
    }

    // главный поиск: крутим MCTS до конца времени на ход

    pub fn search(&mut self, position: &Board, time_ms: u64) -> SearchResult {
        let deadline = Instant::now() + Duration::from_millis(time_ms);
        let me = position.to_move();

        if self.opts.threats {
            if let Some(win) = threats::find_winning_move(position, me) {
                return SearchResult { mv: win, iterations: 0, win_rate: 1.0 };
            }
            if let Some(block) = threats::find_winning_move(position, me.opponent()) {
                return SearchResult { mv: block, iterations: 0, win_rate: 0.0 };
            }
        }

        if self.opts.threads > 1 {
            return self.search_parallel(position, deadline);
        }

        let iterations = self.grow(position, deadline);
        let (visits, wins) = self.root_stats();

        let best = best_move(position, &visits);
        let v = visits[best];
        SearchResult {
            mv: best,
            iterations,
            win_rate: if v > 0 { wins[best] as f64 / v as f64 } else { 0.0 },
        }
    }

    fn root_stats(&self) -> ([u32; CELLS], [f32; CELLS]) {
        let mut visits = [0u32; CELLS];
        let mut wins = [0f32; CELLS];
        let root = &self.nodes[0];
        let first = root.first_child as usize;
        for child in &self.nodes[first..first + root.num_children as usize] {
            visits[child.mv as usize] = child.visits;
            wins[child.mv as usize] = child.wins;
        }
        (visits, wins)
    }

    fn search_parallel(&mut self, position: &Board, deadline: Instant) -> SearchResult {
        let opts = self.opts;
        let seeds: Vec<u64> = (0..opts.threads).map(|_| self.rng.next()).collect();

        let results: Vec<(u64, [u32; CELLS], [f32; CELLS])> = std::thread::scope(|s| {
            let handles: Vec<_> = seeds
                .iter()
                .map(|&seed| {
                    s.spawn(move || {
                        let mut worker = Mcts::new(seed, opts);
                        let iterations = worker.grow(position, deadline);
                        let (visits, wins) = worker.root_stats();
                        (iterations, visits, wins)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().expect("search thread failed")).collect()
        });

        let mut visits = [0u32; CELLS];
        let mut wins = [0f32; CELLS];
        let mut total = 0;
        for (iterations, v, w) in &results {
            total += iterations;
            for cell in 0..CELLS {
                visits[cell] += v[cell];
                wins[cell] += w[cell];
            }
        }
        let best = best_move(position, &visits);
        let v = visits[best];
        SearchResult {
            mv: best,
            iterations: total,
            win_rate: if v > 0 { wins[best] as f64 / v as f64 } else { 0.0 },
        }
    }

    fn grow(&mut self, position: &Board, deadline: Instant) -> u64 {
        self.nodes.clear();
        self.nodes.push(Node {
            parent: NO_PARENT,
            first_child: 0,
            mv: NO_MOVE,
            num_children: 0,
            player: position.to_move().opponent(),
            visits: 0,
            wins: 0.0,
            rave_visits: 0,
            rave_wins: 0.0,
        });
        self.expand(0, position);

        let mut iterations: u64 = 0;
        loop {
            if iterations & 255 == 0 && Instant::now() >= deadline {
                break;
            }
            iterations += 1;

            let mut board = *position;
            let mut node = 0;

            while self.nodes[node].num_children > 0 {
                node = self.select_child(node);
                board.play(self.nodes[node].mv as usize, self.nodes[node].player);
            }

            if self.nodes[node].visits > 0 && self.nodes.len() + CELLS < self.max_nodes {
                self.expand(node, &board);
                if self.nodes[node].num_children > 0 {
                    node = self.nodes[node].first_child as usize;
                    board.play(self.nodes[node].mv as usize, self.nodes[node].player);
                }
            }

            let n = self.nodes[node];
            let last = if n.mv == NO_MOVE { None } else { Some(n.mv as usize) };
            let winner = self.playout(&mut board, n.player.opponent(), last);

            let mut i = node as u32;
            while i != NO_PARENT {
                if self.opts.rave {
                    amaf_update(&mut self.nodes, i as usize, &board, winner);
                }
                let nd = &mut self.nodes[i as usize];
                nd.visits += 1;
                if nd.player == winner {
                    nd.wins += 1.0;
                }
                i = nd.parent;
            }
        }
        iterations
    }

    fn expand(&mut self, node: usize, board: &Board) {
        let mut moves = board.empty_cells();
        if moves.is_empty() {
            return;
        }

        if self.opts.dead_cells {
            let all = moves.clone();
            threats::remove_dead_cells(board, &mut moves);
            if moves.is_empty() {
                moves = all;
            }
        }

        if self.opts.must_play && node == 0 {
            if let Some(region) = threats::must_play_region(board, self.nodes[0].player.opponent()) {
                let kept: Vec<usize> = moves.iter().copied().filter(|m| region.contains(m)).collect();
                if !kept.is_empty() {
                    moves = kept;
                }
            }
        }

        self.rng.shuffle(&mut moves);

        let mover = self.nodes[node].player.opponent();
        let first = self.nodes.len() as u32;
        for &m in &moves {
            self.nodes.push(Node {
                parent: node as u32,
                first_child: 0,
                mv: m as u8,
                num_children: 0,
                player: mover,
                visits: 0,
                wins: 0.0,
                rave_visits: 0,
                rave_wins: 0.0,
            });
        }
        self.nodes[node].first_child = first;
        self.nodes[node].num_children = moves.len() as u8;
    }

    // выбор ребёнка по UCT + RAVE
    fn select_child(&self, node: usize) -> usize {
        let parent = &self.nodes[node];
        let log_visits = (parent.visits as f64).ln();
        let first = parent.first_child as usize;
        let mut best = first;
        let mut best_score = f64::NEG_INFINITY;

        for c in first..first + parent.num_children as usize {
            let child = &self.nodes[c];
            if child.visits == 0 {
                if !self.opts.rave {
                    return c;
                }
                let amaf = if child.rave_visits > 0 { child.rave_wins as f64 / child.rave_visits as f64 } else { 0.5 };
                let score = 1e9 + amaf;
                if score > best_score {
                    best_score = score;
                    best = c;
                }
                continue;
            }
            let score = rave_value(child, self.opts) + self.opts.exploration * (log_visits / child.visits as f64).sqrt();
            if score > best_score {
                best_score = score;
                best = c;
            }
        }
        best
    }

    //случайная партия до конца с паттернами мостов и краёв
    fn playout(&mut self, board: &mut Board, to_move: Cell, mut last_move: Option<usize>) -> Cell {
        let mut empty = [0u8; CELLS];
        let mut n = 0;
        for c in 0..CELLS {
            if board.is_empty(c) {
                empty[n] = c as u8;
                n += 1;
            }
        }
        let empty = &mut empty[..n];
        self.rng.shuffle(empty);

        if !self.opts.any_pattern() {
            let mut colour = to_move;
            for &c in empty.iter() {
                board.cells[c as usize] = colour;
                colour = colour.opponent();
            }
            return if board.has_won(Cell::Red) { Cell::Red } else { Cell::Blue };
        }

        let mut colour = to_move;
        let mut next = 0;
        for _ in 0..n {
            let mut mv = None;
            if let Some(last) = last_move {
                if self.opts.bridges {
                    mv = patterns::bridge_response(board, last, colour);
                }
                if mv.is_none() && self.opts.ladders {
                    mv = patterns::ladder_response(board, last, colour);
                }
                if mv.is_none() && self.opts.edge_templates {
                    mv = edge::edge_template_response(board, last, colour);
                }
            }
            let m = match mv {
                Some(m) if board.is_empty(m) => m,
                _ => {
                    while !board.is_empty(empty[next] as usize) {
                        next += 1;
                    }
                    next += 1;
                    empty[next - 1] as usize
                }
            };
            board.play(m, colour);
            last_move = Some(m);
            colour = colour.opponent();
        }
        if board.has_won(Cell::Red) { Cell::Red } else { Cell::Blue }
    }
}

// RAVE
fn amaf_update(nodes: &mut [Node], parent: usize, final_board: &Board, winner: Cell) {
    let first = nodes[parent].first_child as usize;
    let count = nodes[parent].num_children as usize;
    for child in &mut nodes[first..first + count] {
        if final_board.cells[child.mv as usize] == child.player {
            child.rave_visits += 1;
            if child.player == winner {
                child.rave_wins += 1.0;
            }
        }
    }
}

// смешиваем RAVE и настоящий результат beta для весов
fn rave_value(child: &Node, opts: Options) -> f64 {
    let n = child.visits as f64;
    let q = child.wins as f64 / n;
    if !opts.rave || child.rave_visits == 0 {
        return q;
    }
    let rv = child.rave_visits as f64;
    let amaf = child.rave_wins as f64 / rv;
    let beta = rv / (rv + n + rv * n / opts.rave_k);
    (1.0 - beta) * q + beta * amaf
}

//самый посещённый ход
fn best_move(position: &Board, visits: &[u32; CELLS]) -> usize {
    let mut best = None;
    for cell in 0..CELLS {
        if position.is_empty(cell) && best.map_or(true, |b: usize| visits[cell] > visits[b]) {
            best = Some(cell);
        }
    }
    best.unwrap_or(0)
}
