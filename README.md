# FEN-Generator

Rust CLI tool that generates random legal chess FEN positions.

The generator starts from the standard chess starting position, then plays a random number of legal half-moves from **5 to 25** using [`pleco`](https://crates.io/crates/pleco). Every printed line is one generated FEN.

## Install

```bash
cargo build --release
```

## Usage

Generate one FEN to stdout:

```bash
cargo run --release
```

Generate 10 FEN positions to stdout:

```bash
cargo run --release -- 10
```

Same thing with a named flag:

```bash
cargo run --release -- --count 10
```

Generate 100 FEN positions and write them to a file:

```bash
cargo run --release -- --count 100 --output fens.txt
```

Short flags also work:

```bash
cargo run --release -- -n 100 -o fens.txt
```

## Output format

One FEN per line:

```text
rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1
```

## How it works

For each FEN:

1. Create the standard starting board.
2. Pick a random number from 5 to 25.
3. Generate all legal moves for the current position.
4. Pick one random legal move.
5. Play it on the board.
6. Repeat until the selected move count is reached or the game has no legal moves.
7. Print the final position as FEN.

The positions are legal because every position is reached by applying legal moves from the starting chess position.
