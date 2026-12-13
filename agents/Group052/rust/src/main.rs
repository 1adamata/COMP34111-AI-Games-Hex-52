mod board;
mod edge;
mod mcts;
mod opening;
mod options;
mod patterns;
mod swap_table;
mod threats;

use std::io::{self, BufRead, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use board::{col_of, row_of, Board};
use mcts::Mcts;
use options::Options;

// точка входа: читаем ход из stdin, отвечаем "x,y" в stdout
fn main() {
    let mut move_time_ms: u64 = 1000;
    let mut verbose = false;
    let mut opts = Options::default();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = || {
            i += 1;
            args.get(i).cloned().unwrap_or_default()
        };
        match arg {
            "-v" => verbose = true,
            "-c" => opts.exploration = value().parse().unwrap_or(opts.exploration),
            "-threads" => opts.threads = value().parse().unwrap_or(1).max(1),
            "-bridges" => opts.bridges = true,
            "-ladders" => opts.ladders = true,
            "-edge" => opts.edge_templates = true,
            "-rave" => opts.rave = true,
            "-threats" => opts.threats = true,
            "-deadcells" => opts.dead_cells = true,
            "-mustplay" => opts.must_play = true,
            "-ravek" => opts.rave_k = value().parse().unwrap_or(opts.rave_k),
            "-swaptable" => opts.swap_table = true,
            _ if !arg.starts_with('-') => move_time_ms = arg.parse().unwrap_or(move_time_ms),
            _ => eprintln!("hexengine-rs: unknown option {arg}"),
        }
        i += 1;
    }

    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let mut mcts = Mcts::new(seed, opts);

    let stdin = io::stdin();
    let mut out = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim_end_matches('\r');
        let parts: Vec<&str> = line.split(';').collect();
        if parts.len() < 4 {
            eprintln!("hexengine-rs: bad message: {line}");
            continue;
        }
        let command = parts[0];
        let turn: u32 = parts[3].parse().unwrap_or(0);

        let board = Board::parse(parts[2]).unwrap_or_else(|| {
            eprintln!("hexengine-rs: bad board: {}", parts[2]);
            Board::new()
        });

        // ход 1 - из таблицы открытий, ход 2 - решаем про свап, дальше MCTS
        let answer = if turn == 1 {
            let m = opening::opening_move(opts.swap_table);
            format!("{},{}", row_of(m), col_of(m))
        } else if turn == 2 && command == "CHANGE" && wants_swap(parts[1], opts.swap_table) {
            "-1,-1".to_string()
        } else {
            let r = mcts.search(&board, move_time_ms);
            if verbose {
                eprintln!(
                    "turn {turn}: {} playouts, move {},{}, win rate {:.3}",
                    r.iterations,
                    row_of(r.mv),
                    col_of(r.mv),
                    r.win_rate
                );
            }
            format!("{},{}", row_of(r.mv), col_of(r.mv))
        };

        // flush обязателен, иначе игра ждёт наш ход вечно
        writeln!(out, "{answer}").expect("stdout closed");
        out.flush().expect("stdout closed");
    }
}

// брать ли первый камень соперника (свап)
fn wants_swap(mv: &str, use_table: bool) -> bool {
    let mut xy = mv.split(',').map(|s| s.trim().parse::<usize>());
    match (xy.next(), xy.next()) {
        (Some(Ok(x)), Some(Ok(y))) if x < board::N && y < board::N => opening::should_swap(x, y, use_table),
        _ => false,
    }
}
