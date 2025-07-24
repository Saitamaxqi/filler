use std::io::{BufRead, BufReader, stdin, Write};
use std::fs::OpenOptions;

const HEAT_BOUNDARY: i64 = -200000000000;

#[derive(Clone)]
struct GameState {
    board: Vec<Vec<char>>,
    heat_map: Vec<Vec<i64>>,
    width: usize,
    height: usize,
    player_char: char,
    opponent_char: char,
    territory_char: char,
    opponent_territory_char: char,
    initial_territory_char: char,
    opponent_initial_territory_char: char,
}

#[derive(Clone)]
struct Piece {
    shape: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl GameState {
    fn new(width: usize, height: usize, player_char: char) -> Self {
        let opponent_char = if player_char == 'a' { 's' } else { 'a' };
        let territory_char = player_char;  // Territory char is same as player char
        let opponent_territory_char = opponent_char;  // Opponent territory is opponent char
        let initial_territory_char = if player_char == 'a' { '@' } else { '$' };
        let opponent_initial_territory_char = if player_char == 'a' { '$' } else { '@' };
        
        GameState {
            board: vec![vec!['.'; width]; height],
            heat_map: vec![vec![0; width]; height],
            width,
            height,
            player_char,
            opponent_char,
            territory_char,
            opponent_territory_char,
            initial_territory_char,
            opponent_initial_territory_char,
        }
    }
    
    fn update_board(&mut self, board_lines: Vec<String>) {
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
    
    fn generate_heat_map(&mut self) {
        // Initialize heat map with starting values
        for i in 0..self.height {
            for j in 0..self.width {
                self.heat_map[i][j] = 1; // Start with base value of 1
            }
        }
        
        // Set boundaries with extreme negative values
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
        
        // Apply 10x multiplier to exact middle row and column (cross formation)
        let center_row = self.height / 2;
        let center_col = self.width / 2;
        
        // Middle row gets 10x multiplier
        for j in 1..(self.width - 1) {
            if self.heat_map[center_row][j] != HEAT_BOUNDARY {
                self.heat_map[center_row][j] *= 10;
            }
        }
        
        // Middle column gets 10x multiplier
        for i in 1..(self.height - 1) {
            if self.heat_map[i][center_col] != HEAT_BOUNDARY {
                self.heat_map[i][center_col] *= 10;
            }
        }
        
        // Generate heat values using advanced quadrant approach
        self.calculate_quadrant_heat(1, 1, self.height / 2, self.width / 2, 1);
        self.calculate_quadrant_heat(1, self.width / 2, self.height / 2, self.width - 1, 2);
        self.calculate_quadrant_heat(self.height / 2, 1, self.height - 1, self.width / 2, 3);
        self.calculate_quadrant_heat(self.height / 2, self.width / 2, self.height - 1, self.width - 1, 4);
        
        // Apply opponent blocking bonuses
        self.apply_blocking_strategy();
    }
    
    fn calculate_quadrant_heat(&mut self, start_row: usize, start_col: usize, end_row: usize, end_col: usize, quadrant: i32) {
        // Each quadrant iterates towards the center of the entire board
        let board_center_row = self.height / 2;
        let board_center_col = self.width / 2;
        
        // Determine iteration direction based on quadrant
        let (row_iter, col_iter): (Vec<usize>, Vec<usize>) = match quadrant {
            1 => { // Top-left: iterate towards bottom-right (center)
                let rows: Vec<usize> = (start_row..end_row).collect();
                let cols: Vec<usize> = (start_col..end_col).collect();
                (rows, cols)
            },
            2 => { // Top-right: iterate towards bottom-left (center)
                let rows: Vec<usize> = (start_row..end_row).collect();
                let cols: Vec<usize> = (start_col..end_col).rev().collect();
                (rows, cols)
            },
            3 => { // Bottom-left: iterate towards top-right (center)
                let rows: Vec<usize> = (start_row..end_row).rev().collect();
                let cols: Vec<usize> = (start_col..end_col).collect();
                (rows, cols)
            },
            4 => { // Bottom-right: iterate towards top-left (center)
                let rows: Vec<usize> = (start_row..end_row).rev().collect();
                let cols: Vec<usize> = (start_col..end_col).rev().collect();
                (rows, cols)
            },
            _ => {
                let rows: Vec<usize> = (start_row..end_row).collect();
                let cols: Vec<usize> = (start_col..end_col).collect();
                (rows, cols)
            }
        };
        
        // Apply the advanced cost calculation algorithm
        for &i in &row_iter {
            for &j in &col_iter {
                if i < self.height && j < self.width && self.heat_map[i][j] != HEAT_BOUNDARY {
                    // Calculate cost based on path to center
                    let cost = self.calculate_cell_cost(i, j, board_center_row, board_center_col, quadrant);
                    
                    // Only update if this gives a better (higher) value
                    if cost > self.heat_map[i][j] {
                        self.heat_map[i][j] = cost;
                    }
                }
            }
        }
    }
    
    fn calculate_cell_cost(&self, row: usize, col: usize, center_row: usize, center_col: usize, quadrant: i32) -> i64 {
        // Distance from the center of the board
        let row_dist = (row as i32 - center_row as i32).abs();
        let col_dist = (col as i32 - center_col as i32).abs();
        let manhattan_distance = row_dist + col_dist;
        
        // Base cost calculation - higher values closer to center
        let base_cost = 1000 - (manhattan_distance * 5);
        
        // Add quadrant-specific strategic bonuses
        let quadrant_bonus = match quadrant {
            1 => { // Top-left: bonus for controlling upper territory
                if row < center_row && col < center_col {
                    200 + (center_row - row) * 10 + (center_col - col) * 10
                } else { 50 }
            },
            2 => { // Top-right: bonus for controlling right territory
                if row < center_row && col >= center_col {
                    180 + (center_row - row) * 10 + (col - center_col) * 8
                } else { 40 }
            },
            3 => { // Bottom-left: bonus for controlling left territory
                if row >= center_row && col < center_col {
                    160 + (row - center_row) * 8 + (center_col - col) * 10
                } else { 30 }
            },
            4 => { // Bottom-right: bonus for expansion
                if row >= center_row && col >= center_col {
                    140 + (row - center_row) * 6 + (col - center_col) * 6
                } else { 20 }
            },
            _ => 0
        };
        
        // Cross formation bonus - extra points for middle row/column
        let cross_bonus = if row == center_row || col == center_col {
            500 // High priority for cross formation
        } else {
            0
        };
        
        base_cost as i64 + quadrant_bonus as i64 + cross_bonus
    }
    
    fn apply_blocking_strategy(&mut self) {
        // Find opponent territory and apply blocking bonuses
        let mut opponent_positions = Vec::new();
        
        for i in 0..self.height {
            for j in 0..self.width {
                if self.is_opponent_territory(i, j) {
                    opponent_positions.push((i, j));
                }
            }
        }
        
        // Apply blocking bonuses around opponent territory
        for &(opp_row, opp_col) in &opponent_positions {
            // Check 8 directions around opponent territory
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
                            // Add blocking bonus - closer to opponent = higher bonus
                            let distance = di.abs() + dj.abs();
                            let blocking_bonus = match distance {
                                1 => 300, // Adjacent cells get high priority
                                2 => 150, // Nearby cells get medium priority
                                _ => 50   // Distant cells get small bonus
                            };
                            
                            self.heat_map[nr][nc] += blocking_bonus;
                        }
                    }
                }
            }
        }
    }
    
    fn is_my_territory(&self, row: usize, col: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        let ch = self.board[row][col];
        ch == self.player_char || ch == self.initial_territory_char
    }
    
    fn is_opponent_territory(&self, row: usize, col: usize) -> bool {
        if row >= self.height || col >= self.width {
            return false;
        }
        let ch = self.board[row][col];
        ch == self.opponent_char || ch == self.opponent_initial_territory_char
    }
    
    fn can_place_piece(&self, piece: &Piece, start_row: usize, start_col: usize) -> bool {
        let mut territory_touches = 0;
        
        // Check each cell of the piece
        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' { // Piece cell
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;
                    
                    // Check bounds
                    if board_row >= self.height || board_col >= self.width {
                        return false;
                    }
                    
                    // Check for opponent collision
                    if self.is_opponent_territory(board_row, board_col) {
                        return false;
                    }
                    
                    // Count territory touches
                    if self.is_my_territory(board_row, board_col) {
                        territory_touches += 1;
                    }
                }
            }
        }
        
        // Must have exactly 1 territory touch
        territory_touches == 1
    }
    
    fn calculate_move_score(&self, piece: &Piece, start_row: usize, start_col: usize) -> i64 {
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
        
        // Calculate comprehensive score for this placement
        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' {
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;
                    
                    if board_row < self.height && board_col < self.width {
                        // Base heat map score
                        total_score += self.heat_map[board_row][board_col];
                        piece_cells += 1;
                        
                        // Cross formation bonus (middle row/column)
                        if board_row == center_row || board_col == center_col {
                            cross_cells += 1;
                        }
                        
                        // Count cells that block opponent expansion
                        if self.is_blocking_opponent(board_row, board_col) {
                            blocking_cells += 1;
                        }
                        
                        // Count cells that expand our territory efficiently
                        if self.is_expanding_territory(board_row, board_col) {
                            expansion_cells += 1;
                        }
                    }
                }
            }
        }
        
        // Strategic bonuses
        
        // 1. Cross formation priority (10x multiplier as per strategy)
        total_score += cross_cells * 1000;
        
        // 2. Opponent blocking bonus
        total_score += blocking_cells * 500;
        
        // 3. Territory expansion bonus
        total_score += expansion_cells * 300;
        
        // 4. Piece size bonus (larger pieces are generally better)
        total_score += piece_cells * 100;
        
        // 5. Center control bonus (rush to middle strategy)
        let center_distance = ((start_row as i32 - center_row as i32).abs() + 
                              (start_col as i32 - center_col as i32).abs()) as i64;
        total_score += 800 - center_distance * 20;
        
        // 6. Early game center rush bonus
        if self.is_early_game() {
            total_score += 1500 - center_distance * 50;
        }
        
        // 7. Connectivity bonus - prefer moves that connect to existing territory
        let connectivity_bonus = self.calculate_connectivity_bonus(piece, start_row, start_col);
        total_score += connectivity_bonus;
        
        // 8. Edge avoidance (unless strategic)
        if self.is_near_edge(start_row, start_col) && !self.is_strategic_edge_move(start_row, start_col) {
            total_score -= 200;
        }
        
        total_score
    }
    
    fn is_blocking_opponent(&self, row: usize, col: usize) -> bool {
        // Check if this position blocks opponent expansion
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
    
    fn is_expanding_territory(&self, row: usize, col: usize) -> bool {
        // Check if this position efficiently expands our territory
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
        
        // Good expansion: has empty space to grow into and connects to our territory
        adjacent_empty >= 2 && adjacent_our_territory >= 1
    }
    
    fn is_early_game(&self) -> bool {
        // Count total occupied cells to determine game phase
        let mut occupied_cells = 0;
        for i in 0..self.height {
            for j in 0..self.width {
                if self.board[i][j] != '.' {
                    occupied_cells += 1;
                }
            }
        }
        
        let total_cells = self.height * self.width;
        occupied_cells < total_cells / 10 // Early game if less than 10% occupied
    }
    
    fn calculate_connectivity_bonus(&self, piece: &Piece, start_row: usize, start_col: usize) -> i64 {
        let mut connected_sides = 0;
        
        // Check each side of the piece placement for connectivity
        for (piece_row, row) in piece.shape.iter().enumerate() {
            for (piece_col, &cell) in row.iter().enumerate() {
                if cell == 'O' || cell == '#' {
                    let board_row = start_row + piece_row;
                    let board_col = start_col + piece_col;
                    
                    if board_row < self.height && board_col < self.width {
                        // Check 4 cardinal directions for connectivity
                        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            let nr = board_row as i32 + dr;
                            let nc = board_col as i32 + dc;
                            
                            if nr >= 0 && nr < self.height as i32 && 
                               nc >= 0 && nc < self.width as i32 {
                                let nr = nr as usize;
                                let nc = nc as usize;
                                
                                if self.is_my_territory(nr, nc) {
                                    connected_sides += 1;
                                    break; // Only count once per piece cell
                                }
                            }
                        }
                    }
                }
            }
        }
        
        connected_sides * 150 // Bonus for each connected side
    }
    
    fn is_near_edge(&self, row: usize, col: usize) -> bool {
        row <= 2 || row >= self.height - 3 || col <= 2 || col >= self.width - 3
    }
    
    fn is_strategic_edge_move(&self, row: usize, col: usize) -> bool {
        // Edge moves are strategic if they block opponent or secure territory
        self.is_blocking_opponent(row, col) || 
        (row == self.height / 2 || col == self.width / 2) // Cross formation
    }
    
    fn find_best_move(&self, piece: &Piece) -> Option<(usize, usize)> {
        let mut best_score = HEAT_BOUNDARY;
        let mut best_move = None;
        let mut valid_moves = 0;
        
        // Try all possible positions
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
        
        log_debug(&format!("Found {} valid moves, best score: {}", valid_moves, best_score));
        best_move
    }
}

fn parse_input() -> Result<(GameState, Piece), Box<dyn std::error::Error>> {
    let stdin = stdin();
    let mut reader = BufReader::new(stdin);
    let mut line = String::new();
    
    // Read player info
    reader.read_line(&mut line)?;
    let player_num = if line.contains("p1") { 1 } else { 2 };
    let player_char = if player_num == 1 { 'a' } else { 's' };
    
    // Read board header
    line.clear();
    reader.read_line(&mut line)?;
    let parts: Vec<&str> = line.trim().split_whitespace().collect();
    if parts.len() < 3 {
        return Err("Invalid board header".into());
    }
    
    let width: usize = parts[1].parse()?;
    let height: usize = parts[2].trim_end_matches(':').parse()?;
    
    let mut game_state = GameState::new(width, height, player_char);
    
    // Read board lines
    let mut board_lines = Vec::new();
    for _ in 0..height {
        line.clear();
        reader.read_line(&mut line)?;
        board_lines.push(line.trim().to_string());
    }
    
    // Skip coordinate header if present
    line.clear();
    reader.read_line(&mut line)?;
    if !line.trim().starts_with("Piece") {
        // This was coordinate header, read piece header
        line.clear();
        reader.read_line(&mut line)?;
    }
    
    // Parse piece header
    let parts: Vec<&str> = line.trim().split_whitespace().collect();
    if parts.len() < 3 {
        return Err("Invalid piece header".into());
    }
    
    let piece_height: usize = parts[1].parse()?;
    let piece_width: usize = parts[2].trim_end_matches(':').parse()?;
    
    // Read piece lines
    let mut piece_shape = Vec::new();
    for _ in 0..piece_height {
        line.clear();
        reader.read_line(&mut line)?;
        let piece_line: Vec<char> = line.trim().chars().take(piece_width).collect();
        piece_shape.push(piece_line);
    }
    
    let piece = Piece {
        shape: piece_shape,
        width: piece_width,
        height: piece_height,
    };
    
    game_state.update_board(board_lines);
    
    Ok((game_state, piece))
}

fn log_debug(message: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/home/ahmmohammed/filler/mycalls.txt") {
        writeln!(file, "{}", message).ok();
    }
}

fn main() {
    // Read and log all input
    let stdin = stdin();
    let mut reader = BufReader::new(stdin);
    
    let mut is_first_turn = true;
    let mut player_char = 'a';  // Default, will be set on first turn
    
    loop {
        log_debug("=== BOT CALLED ===");
        let mut all_input = Vec::new();
        let mut line = String::new();
    
        if is_first_turn {
            // Read player info (only on first turn)
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Player info: {}", line.trim()));
                all_input.push(line.clone());
                
                // Determine player character
                let player_num = if line.contains("p1") { 1 } else { 2 };
                player_char = if player_num == 1 { 'a' } else { 's' };
                log_debug(&format!("Player: {} ({})", player_num, player_char));
            }
            
            // Read board header
            line.clear();
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Board header: {}", line.trim()));
                all_input.push(line.clone());
            }
            
            is_first_turn = false;
        } else {
            // On subsequent turns, first line is board header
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
    
    // Skip coordinate header line
    line.clear();
    if reader.read_line(&mut line).is_ok() {
        log_debug(&format!("Coordinate header: {}", line.trim()));
    }
    
    // Read board lines
    let mut board_lines = Vec::new();
    for i in 0..height {
        line.clear();
        if reader.read_line(&mut line).is_ok() {
            log_debug(&format!("Board[{}]: {}", i, line.trim()));
            board_lines.push(line.trim().to_string());
        }
    }
    
    // Skip coordinate header if present
    line.clear();
    if reader.read_line(&mut line).is_ok() {
        log_debug(&format!("Next line: {}", line.trim()));
        if !line.trim().starts_with("Piece") {
            // This was coordinate header, read piece header
            line.clear();
            if reader.read_line(&mut line).is_ok() {
                log_debug(&format!("Piece header: {}", line.trim()));
            }
        }
    }
    
    // Parse piece header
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
    
    // Read piece lines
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
    
    // Debug: Show our territory
    let mut territory_cells = Vec::new();
    for row in 0..game_state.height {
        for col in 0..game_state.width {
            if game_state.is_my_territory(row, col) {
                territory_cells.push((row, col));
            }
        }
    }
    log_debug(&format!("Our territory cells: {:?}", territory_cells));
    
    // Find and log the move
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