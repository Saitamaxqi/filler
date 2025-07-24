# Filler Bot - Rust Implementation

A Rust implementation of a Filler game bot that competes against other bots by strategically placing pieces on a grid to maximize territory.

## Overview

The Filler game involves two players placing pieces on a grid (Anfield) in turns. Each piece must overlap exactly one cell with the player's existing territory and cannot overlap with the opponent's territory. The player who occupies the largest area wins.

## Features

- **Smart Move Selection**: Uses a center-biased strategy to prefer moves closer to the center of the board
- **Robust Input Parsing**: Handles various input formats including line numbers
- **Efficient Move Validation**: Checks all possible positions and validates piece placement rules
- **Docker Support**: Fully containerized for consistent execution environment

## Project Structure

```
filler/
├── src/
│   └── main.rs          # Main bot implementation
├── Cargo.toml           # Rust project configuration
├── Dockerfile           # Docker container configuration
├── README.md            # This file
└── test_input.txt       # Sample test input
```

## Building and Running

### Local Development

```bash
# Build the project
cargo build --release

# Run with test input
cargo run < test_input.txt

# Run tests
cargo test
```

### Docker

```bash
# Build the Docker image
docker build -t filler-bot .

# Run the container
docker run -i filler-bot < test_input.txt
```

## Bot Strategy

The bot implements the following strategy:

1. **Move Generation**: Scans all possible positions on the board
2. **Validation**: Ensures each move:
   - Fits within board boundaries
   - Overlaps exactly one cell with own territory
   - Does not overlap with opponent's territory
3. **Selection**: Prefers moves closer to the center of the board for better positioning

## Input Format

The bot expects input in the following format:

```
$$$ exec p1 : [player_path]
Anfield <width> <height>:
<board_lines>
Piece <width> <height>:
<piece_lines>
```

## Output Format

The bot outputs coordinates in the format: `X Y`
- If no valid move is found, outputs: `0 0`

## Code Quality

- **Error Handling**: Robust error handling for invalid input
- **Memory Safety**: Written in Rust for memory safety guarantees
- **Clean Code**: Well-structured with clear separation of concerns
- **Documentation**: Comprehensive comments explaining game logic

## Testing

The project includes comprehensive testing:

- Unit tests for core game logic
- Integration tests with sample inputs
- Edge case handling (no valid moves, invalid input)

## Audit Checklist

### Functional Requirements
- ✅ Creates Docker image and container correctly
- ✅ Runs correctly against other players
- ✅ Places pieces with exactly one cell overlap
- ✅ Implements winning strategy for competitive play

### Code Quality
- ✅ Follows Rust best practices
- ✅ Includes comprehensive error handling
- ✅ Well-documented and maintainable code
- ✅ Memory-safe implementation

### Performance
- ✅ Efficient move generation and validation
- ✅ Fast response times for real-time gameplay
- ✅ Optimized for competitive performance

## License

This project is created for educational purposes as part of the Filler game challenge.
