use crate::piece::Piece;
use crate::constants::HEAT_BOUNDARY;

// === Data types and state ===
// The core game state container and all related behavior live in this file.
// Sections below are organized by responsibility: construction, board updates,
// heat map generation, placement validation, scoring, and helpers.
 
#[derive(Clone)]
pub struct GameState {
    pub board: Vec<Vec<char>>,
    pub heat_map: Vec<Vec<i64>>,
    pub width: usize,
    pub height: usize,
    pub player_char: char,
    pub opponent_char: char,
    pub initial_territory_char: char,
    pub opponent_initial_territory_char: char,
}

impl GameState {
    // --- Construction -------------------------------------------------------
    pub fn new(width: usize, height: usize, player_char: char) -> Self {
        let opponent_char = if player_char == 'a' { 's' } else { 'a' };
        let initial_territory_char = if player_char == 'a' { '@' } else { '$' };
        let opponent_initial_territory_char = if player_char == 'a' { '$' } else { '@' };

        GameState {
            board: vec![vec!['.'; width]; height],
            heat_map: vec![vec![0; width]; height],
            width,
            height,
            player_char,
            opponent_char,
            initial_territory_char,
            opponent_initial_territory_char,
        }
    }

    // --- Board ingestion/update --------------------------------------------
    pub fn update_board(&mut self, board_lines: Vec<String>) {
        for (i, line) in board_lines.iter().enumerate() {
            if i < self.height {
                let chars: Vec<char> = line.chars().skip(4).take(self.width).collect();
                for (j, &ch) in chars.iter().enumerate() {
                    if j < self.width {
                        self.board[i][j] = ch;
                    }
                }
            }
        }
        self.generate_heat_map();
    }

    // --- Heat map generation ------------------------------------------------
    pub fn generate_heat_map(&mut self) {
        for i in 0..self.height {
            for j in 0..self.width {
                self.heat_map[i][j] = 1;
            }
        }

        for i in 0..self.height {
            self.heat_map[i][0] = HEAT_BOUNDARY;
            if self.width > 1 {
                self.heat_map[i][self.width - 1] = HEAT_BOUNDARY;
            }
        }
        for j in 0..self.width {
            self.heat_map[0][j] = HEAT_BOUNDARY;
            if self.height > 1 {
                self.heat_map[self.height - 1][j] = HEAT_BOUNDARY;
            }
        }

        let center_row = self.height / 2;
        let center_col = self.width / 2;

        for j in 1..(self.width - 1) {
            if self.heat_map[center_row][j] != HEAT_BOUNDARY {
                self.heat_map[center_row][j] *= 10;
            }
        }

        for i in 1..(self.height - 1) {
            if self.heat_map[i][center_col] != HEAT_BOUNDARY {
                self.heat_map[i][center_col] *= 10;
            }
        }

        self.calculate_quadrant_heat(1, 1, self.height / 2, self.width / 2, 1);
        self.calculate_quadrant_heat(1, self.width / 2, self.height / 2, self.width - 1, 2);
        self.calculate_quadrant_heat(self.height / 2, 1, self.height - 1, self.width / 2, 3);
        self.calculate_quadrant_heat(self.height / 2, self.width / 2, self.height - 1, self.width - 1, 4);

        self.apply_blocking_strategy();
    }

    // Heat calculation per quadrant to guide positional scoring
    fn calculate_quadrant_heat(&mut self, start_row: usize, start_col: usize, end_row: usize, end_col: usize, quadrant: i32) {
        let board_center_row = self.height / 2;
        let board_center_col = self.width / 2;

        let (row_iter, col_iter): (Vec<usize>, Vec<usize>) = match quadrant {
            1 => ((start_row..end_row).collect(), (start_col..end_col).collect()),
            2 => ((start_row..end_row).collect(), (start_col..end_col).rev().collect()),
            3 => ((start_row..end_row).rev().collect(), (start_col..end_col).collect()),
            4 => ((start_row..end_row).rev().collect(), (start_col..end_col).rev().collect()),
            _ => ((start_row..end_row).collect(), (start_col..end_col).collect()),
        };

        for &i in &row_iter {
            for &j in &col_iter {
                if i < self.height && j < self.width && self.heat_map[i][j] != HEAT_BOUNDARY {
                    let cost = self.calculate_cell_cost(i, j, board_center_row, board_center_col, quadrant);
                    if cost > self.heat_map[i][j] {
                        self.heat_map[i][j] = cost;
                    }
                }
            }
        }
    }

    // Per-cell cost function used by the quadrant heat propagation
    fn calculate_cell_cost(&self, row: usize, col: usize, center_row: usize, center_col: usize, quadrant: i32) -> i64 {
        let row_dist = (row as i32 - center_row as i32).abs();
        let col_dist = (col as i32 - center_col as i32).abs();
        let manhattan_distance = row_dist + col_dist;

        let base_cost = 1000 - (manhattan_distance * 5);

        let quadrant_bonus = match quadrant {
            1 => if row < center_row && col < center_col {
                200 + (center_row - row) * 10 + (center_col - col) * 10
            } else { 50 },
            2 => if row < center_row && col >= center_col {
                180 + (center_row - row) * 10 + (col - center_col) * 8
            } else { 40 },
            3 => if row >= center_row && col < center_col {
                160 + (row - center_row) * 8 + (center_col - col) * 10
            } else { 30 },
            4 => if row >= center_row && col >= center_col {
                140 + (row - center_row) * 6 + (col - center_col) * 6
            } else { 20 },
            _ => 0
        };

        let cross_bonus = if row == center_row || col == center_col {
            500
        } else {
            0
        };

        base_cost as i64 + quadrant_bonus as i64 + cross_bonus
    }

    // Apply additional bonuses to cells that effectively block the opponent
    fn apply_blocking_strategy(&mut self) {
        let mut opponent_positions = Vec::new();

        for i in 0..self.height {
            for j in 0..self.width {
                if self.is_opponent_territory(i, j) {
                    opponent_positions.push((i, j));
                }
            }
        }

        for &(opp_row, opp_col) in &opponent_positions {
            for di in -2..=2 {
                for dj in -2..=2 {
                    let new_row = opp_row as i32 + di;
                    let new_col = opp_col as i32 + dj;

                    if new_row >= 0 && new_row < self.height as i32 &&
                       new_col >= 0 && new_col < self.width as i32 {
                        let nr = new_row as usize;
                        let nc = new_col as usize;

                        if self.heat_map[nr][nc] != HEAT_BOUNDARY &&
                           !self.is_opponent_territory(nr, nc) {
                            let distance = di.abs() + dj.abs();
                            let blocking_bonus = match distance {
                                1 => 300,
                                2 => 150,
                                _ => 50
                            };

                            self.heat_map[nr][nc] += blocking_bonus;
                        }
                    }
                }
            }
        }
    }

    // --- Territory predicates ----------------------------------------------
    pub fn is_my_territory(&self, row: usize, col: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        let ch = self.board[row][col];
        ch == self.player_char || ch == self.initial_territory_char
    }

    pub fn is_opponent_territory(&self, row: usize, col: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        let ch = self.board[row][col];
        ch == self.opponent_char || ch == self.opponent_initial_territory_char
    }

    // --- Placement validation ----------------------------------------------
    pub fn can_place_piece(&self, piece: &Piece, start_row: usize, start_col: usize) -> bool {
        let mut territory_touches = 0;

        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' {
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;

                    if board_row >= self.height || board_col >= self.width {
                        return false;
                    }

                    if self.is_opponent_territory(board_row, board_col) {
                        return false;
                    }

                    if self.is_my_territory(board_row, board_col) {
                        territory_touches += 1;
                    }
                }
            }
        }

        territory_touches == 1
    }

    // --- Move scoring -------------------------------------------------------
    pub fn calculate_move_score(&self, piece: &Piece, start_row: usize, start_col: usize) -> i64 {
        if !self.can_place_piece(piece, start_row, start_col) {
            return HEAT_BOUNDARY;
        }

        let mut total_score = 0i64;
        let mut piece_cells = 0;
        let mut cross_cells = 0;
        let mut blocking_cells = 0;
        let mut expansion_cells = 0;

        let center_row = self.height / 2;
        let center_col = self.width / 2;

        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' {
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;

                    if board_row < self.height && board_col < self.width {
                        total_score += self.heat_map[board_row][board_col];
                        piece_cells += 1;

                        if board_row == center_row || board_col == center_col {
                            cross_cells += 1;
                        }

                        if self.is_blocking_opponent(board_row, board_col) {
                            blocking_cells += 1;
                        }

                        if self.is_expanding_territory(board_row, board_col) {
                            expansion_cells += 1;
                        }
                    }
                }
            }
        }

        total_score += cross_cells * 1000;
        total_score += blocking_cells * 500;
        total_score += expansion_cells * 300;
        total_score += piece_cells * 100;

        let center_distance = ((start_row as i32 - center_row as i32).abs() +
                              (start_col as i32 - center_col as i32).abs()) as i64;
        total_score += 800 - center_distance * 20;

        if self.is_early_game() {
            total_score += 1500 - center_distance * 50;
        }

        let connectivity_bonus = self.calculate_connectivity_bonus(piece, start_row, start_col);
        total_score += connectivity_bonus;

        if self.is_near_edge(start_row, start_col) && !self.is_strategic_edge_move(start_row, start_col) {
            total_score -= 200;
        }

        total_score
    }

    // Does a given cell contribute to blocking the opponent's expansion?
    fn is_blocking_opponent(&self, row: usize, col: usize) -> bool {
        for di in -1..=1 {
            for dj in -1..=1 {
                if di == 0 && dj == 0 { continue; }

                let new_row = row as i32 + di;
                let new_col = col as i32 + dj;

                if new_row >= 0 && new_row < self.height as i32 &&
                   new_col >= 0 && new_col < self.width as i32 {
                    let nr = new_row as usize;
                    let nc = new_col as usize;

                    if self.is_opponent_territory(nr, nc) {
                        return true;
                    }
                }
            }
        }
        false
    }

    // Does a given cell promote efficient expansion for our territory?
    fn is_expanding_territory(&self, row: usize, col: usize) -> bool {
        let mut adjacent_empty = 0;
        let mut adjacent_our_territory = 0;

        for di in -1..=1 {
            for dj in -1..=1 {
                if di == 0 && dj == 0 { continue; }

                let new_row = row as i32 + di;
                let new_col = col as i32 + dj;

                if new_row >= 0 && new_row < self.height as i32 &&
                   new_col >= 0 && new_col < self.width as i32 {
                    let nr = new_row as usize;
                    let nc = new_col as usize;

                    if self.board[nr][nc] == '.' {
                        adjacent_empty += 1;
                    } else if self.is_my_territory(nr, nc) {
                        adjacent_our_territory += 1;
                    }
                }
            }
        }

        adjacent_empty >= 2 && adjacent_our_territory >= 1
    }

    // Heuristic for determining the early-game phase based on occupancy
    fn is_early_game(&self) -> bool {
        let mut occupied_cells = 0;
        for i in 0..self.height {
            for j in 0..self.width {
                if self.board[i][j] != '.' {
                    occupied_cells += 1;
                }
            }
        }

        let total_cells = self.height * self.width;
        occupied_cells < total_cells / 10
    }

    // Bonus for moves that connect to existing territory via cardinal adjacency
    fn calculate_connectivity_bonus(&self, piece: &Piece, start_row: usize, start_col: usize) -> i64 {
        let mut connected_sides = 0;

        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' {
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;

                    if board_row < self.height && board_col < self.width {
                        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            let nr = board_row as i32 + dr;
                            let nc = board_col as i32 + dc;

                            if nr >= 0 && nr < self.height as i32 &&
                               nc >= 0 && nc < self.width as i32 {
                                let nr = nr as usize;
                                let nc = nc as usize;

                                if self.is_my_territory(nr, nc) {
                                    connected_sides += 1;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        connected_sides * 150
    }

    // Helper: check if a given origin is near the board's edge
    fn is_near_edge(&self, row: usize, col: usize) -> bool {
        row <= 2 || row >= self.height - 3 || col <= 2 || col >= self.width - 3
    }

    // Helper: an edge origin is strategic if it blocks opponent or aligns with cross
    fn is_strategic_edge_move(&self, row: usize, col: usize) -> bool {
        self.is_blocking_opponent(row, col) || 
        (row == self.height / 2 || col == self.width / 2)
    }

    // Entry point: iterate placements, evaluate, and return the best move.
    pub fn find_best_move(&self, piece: &Piece) -> Option<(usize, usize)> {
        let mut best_score = HEAT_BOUNDARY;
        let mut best_move = None;
        let mut valid_moves = 0;

        for row in 0..self.height {
            for col in 0..self.width {
                if row + piece.height <= self.height && col + piece.width <= self.width {
                    if self.can_place_piece(piece, row, col) {
                        valid_moves += 1;
                        let score = self.calculate_move_score(piece, row, col);
                        if score > best_score {
                            best_score = score;
                            best_move = Some((row, col));
                        }
                    }
                }
            }
        }

        crate::log_debug(&format!("Found {} valid moves, best score: {}", valid_moves, best_score));
        best_move
    }
}
