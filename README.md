# FEN-Generator

Rust CLI for generating and validating legal chess FEN positions with [Pleco](https://crates.io/crates/pleco).

## Generate positions

Each position starts from the standard board and receives **5 to 25 random legal half-moves**.

```bash
cargo run --release -- --count 100 --output fens.txt
cargo run --release -- 10
```

Without `--output`, one FEN is printed per line to stdout.

## Validate FEN

```bash
cargo run --release -- validate "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
cargo run --release -- validate-file fens.txt
```

Validation rejects malformed or inconsistent positions, including:

- missing or duplicate kings;
- pawns on the first/eighth rank or more than eight pawns per side;
- invalid side-to-move, counters and rank widths;
- castling rights without the required king and rook;
- inconsistent en-passant targets;
- positions rejected by Pleco's legality checks;
- non-canonical FEN text.

A valid single position prints `valid`. File validation prints `valid: N`; any invalid line makes the process exit with code 1.

## Releases

Linux x86-64 binaries are attached to GitHub Releases. Create one manually from Actions → **Release**, or push a tag such as `v0.2.0`.

The `image2fen` training pipeline downloads this release binary and uses it to create legal labels for synthetic chessboard images.
