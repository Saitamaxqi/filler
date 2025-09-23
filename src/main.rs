mod constants;
mod game_state;
mod piece;

use std::io::{BufRead, BufReader, stdin, Write};
use std::fs::OpenOptions;
use game_state::GameState;
use piece::Piece;

fn log_debug(message: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/home/ahmmohammed/filler/mycalls.txt") {
        writeln!(file, "{}", message).ok();
    }
}

fn main() {
    let stdin = stdin();
    let mut reader = BufReader::new(stdin);

    let mut is_first_turn = true;
    let mut player_char = 'a';

    loop {
        log_debug("=== BOT CALLED ===");
        let mut all_input = Vec::new();
        let mut line = String::new();

        if is_first_turn {
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Player info: {}", line.trim()));
                all_input.push(line.clone());

                let player_num = if line.contains("p1") { 1 } else { 2 };
                player_char = if player_num == 1 { 'a' } else { 's' };
                log_debug(&format!("Player: {} ({})", player_num, player_char));
            }

            line.clear();
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Board header: {}", line.trim()));
                all_input.push(line.clone());
            }

            is_first_turn = false;
        } else {
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Board header: {}", line.trim()));
                all_input.push(line.clone());
            }
        }

        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.len() < 3 {
            log_debug("ERROR: Invalid board header");
            println!("0 0");
            std::io::stdout().flush().unwrap();
            continue;
        }

        let width: usize = match parts[1].parse() {
            Ok(w) => w,
            Err(_) => {
                log_debug("ERROR: Invalid width");
                println!("0 0");
                std::io::stdout().flush().unwrap();
                continue;
            }
        };
        let height: usize = match parts[2].trim_end_matches(':').parse() {
            Ok(h) => h,
            Err(_) => {
                log_debug("ERROR: Invalid height");
                println!("0 0");
                std::io::stdout().flush().unwrap();
                continue;
            }
        };

        log_debug(&format!("Board size: {}x{}", width, height));

        let mut game_state = GameState::new(width, height, player_char);

        line.clear();
        if reader.read_line(&mut line).is_ok() {
            log_debug(&format!("Coordinate header: {}", line.trim()));
        }

        let mut board_lines = Vec::new();
        for i in 0..height {
            line.clear();
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Board[{}]: {}", i, line.trim()));
                board_lines.push(line.trim().to_string());
            }
        }

        line.clear();
        if reader.read_line(&mut line).is_ok() {
            log_debug(&format!("Next line: {}", line.trim()));
            if !line.trim().starts_with("Piece") {
                line.clear();
                if reader.read_line(&mut line).is_ok() {
                    log_debug(&format!("Piece header: {}", line.trim()));
                }
            }
        }

        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.len() < 3 {
            log_debug("ERROR: Invalid piece header");
            println!("0 0");
            std::io::stdout().flush().unwrap();
            return;
        }

        let piece_width: usize = match parts[1].parse() {
            Ok(w) => w,
            Err(_) => {
                log_debug("ERROR: Invalid piece width");
                println!("0 0");
                std::io::stdout().flush().unwrap();
                return;
            }
        };
        let piece_height: usize = match parts[2].trim_end_matches(':').parse() {
            Ok(h) => h,
            Err(_) => {
                log_debug("ERROR: Invalid piece height");
                println!("0 0");
                std::io::stdout().flush().unwrap();
                return;
            }
        };

        log_debug(&format!("Piece size: {}x{}", piece_height, piece_width));

        let mut piece_shape = Vec::new();
        for i in 0..piece_height {
            line.clear();
            if reader.read_line(&mut line).is_ok() {
                let full_line = line.trim();
                log_debug(&format!("Raw piece line[{}]: '{}' (len={})", i, full_line, full_line.len()));
                let piece_line: Vec<char> = full_line.chars().collect();
                log_debug(&format!("Piece[{}]: {:?}", i, piece_line));
                piece_shape.push(piece_line);
            }
        }

        let piece = Piece {
            shape: piece_shape,
            width: piece_width,
            height: piece_height,
        };

        game_state.update_board(board_lines);

        let mut territory_cells = Vec::new();
        for row in 0..game_state.height {
            for col in 0..game_state.width {
                if game_state.is_my_territory(row, col) {
                    territory_cells.push((row, col));
                }
            }
        }
        log_debug(&format!("Our territory cells: {:?}", territory_cells));

        if let Some((row, col)) = game_state.find_best_move(&piece) {
            log_debug(&format!("Best move found at row={}, col={}", row, col));
            println!("{} {}", col, row);
        } else {
            log_debug("OUTPUT: 0 0 (no valid move found)");
            println!("0 0");
        }

        log_debug("=== BOT FINISHED ===\n");
        std::io::stdout().flush().unwrap();
    }
}