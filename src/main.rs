use pleco::Board;
use rand::Rng;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process;

const MIN_RANDOM_MOVES: u32 = 5;
const MAX_RANDOM_MOVES: u32 = 25;
const MAX_GENERATION_ATTEMPTS: usize = 10_000;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Generate { count: usize, output: Option<String> },
    Validate { fen: String },
    ValidateFile { path: String },
}

fn main() {
    let command = match parse_args(env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("Error: {message}\n");
            print_usage_to_stderr();
            process::exit(2);
        }
    };

    if let Err(error) = run(command) {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Generate { count, output } => generate(count, output).map_err(|e| e.to_string()),
        Command::Validate { fen } => {
            validate_fen(&fen)?;
            println!("valid");
            Ok(())
        }
        Command::ValidateFile { path } => validate_file(&path),
    }
}

fn generate(count: usize, output: Option<String>) -> io::Result<()> {
    let mut rng = rand::thread_rng();
    let mut writer: Box<dyn Write> = match output {
        Some(path) => Box::new(BufWriter::new(File::create(path)?)),
        None => Box::new(BufWriter::new(io::stdout())),
    };

    for _ in 0..count {
        writeln!(writer, "{}", generate_random_fen(&mut rng))?;
    }
    writer.flush()
}

fn generate_random_fen<R: Rng + ?Sized>(rng: &mut R) -> String {
    for _ in 0..MAX_GENERATION_ATTEMPTS {
        let mut board = Board::start_pos();
        let move_count = rng.gen_range(MIN_RANDOM_MOVES..=MAX_RANDOM_MOVES);

        for _ in 0..move_count {
            let legal_moves = board.generate_moves();
            if legal_moves.is_empty() {
                break;
            }
            board.apply_move(legal_moves[rng.gen_range(0..legal_moves.len())]);
        }

        let fen = board.fen();
        if validate_fen(&fen).is_ok() {
            return fen;
        }
    }

    panic!("failed to generate a valid FEN after {MAX_GENERATION_ATTEMPTS} attempts");
}

fn validate_file(path: &str) -> Result<(), String> {
    let file = File::open(path).map_err(|e| format!("cannot open {path}: {e}"))?;
    let mut invalid = 0usize;
    let mut total = 0usize;

    for (index, line) in BufReader::new(file).lines().enumerate() {
        let fen = line.map_err(|e| format!("cannot read {path}: {e}"))?;
        if fen.trim().is_empty() {
            continue;
        }
        total += 1;
        if let Err(error) = validate_fen(fen.trim()) {
            invalid += 1;
            eprintln!("line {}: {error}", index + 1);
        }
    }

    if total == 0 {
        return Err("the file contains no FEN positions".into());
    }
    if invalid > 0 {
        return Err(format!("{invalid} of {total} FEN positions are invalid"));
    }
    println!("valid: {total}");
    Ok(())
}

fn validate_fen(fen: &str) -> Result<(), String> {
    let fields: Vec<&str> = fen.split_whitespace().collect();
    if fields.len() != 6 {
        return Err(format!(
            "FEN must contain exactly 6 fields, got {}",
            fields.len()
        ));
    }

    let ranks: Vec<&str> = fields[0].split('/').collect();
    if ranks.len() != 8 {
        return Err("piece placement must contain exactly 8 ranks".into());
    }

    let mut white_king = 0;
    let mut black_king = 0;
    let mut white_pawns = 0;
    let mut black_pawns = 0;
    let mut white_pieces = 0;
    let mut black_pieces = 0;
    let mut squares = [[' '; 8]; 8];

    for (rank_index, rank) in ranks.iter().enumerate() {
        let mut file = 0usize;
        for ch in rank.chars() {
            if let Some(empty) = ch.to_digit(10) {
                if empty == 0 || empty > 8 {
                    return Err(format!(
                        "rank {} contains an invalid digit",
                        8 - rank_index
                    ));
                }
                file += empty as usize;
            } else {
                if !"prnbqkPRNBQK".contains(ch) {
                    return Err(format!("unrecognised piece: {ch}"));
                }
                if file >= 8 {
                    return Err(format!(
                        "rank {} contains more than 8 squares",
                        8 - rank_index
                    ));
                }
                squares[rank_index][file] = ch;
                file += 1;
                if ch.is_ascii_uppercase() {
                    white_pieces += 1;
                } else {
                    black_pieces += 1;
                }
                match ch {
                    'K' => white_king += 1,
                    'k' => black_king += 1,
                    'P' => white_pawns += 1,
                    'p' => black_pawns += 1,
                    _ => {}
                }
                if (rank_index == 0 || rank_index == 7) && matches!(ch, 'P' | 'p') {
                    return Err("a pawn cannot be on rank 1 or 8".into());
                }
            }
        }
        if file != 8 {
            return Err(format!(
                "rank {} describes {file} squares instead of 8",
                8 - rank_index
            ));
        }
    }

    if white_king != 1 || black_king != 1 {
        return Err("the position must contain exactly one king of each colour".into());
    }
    if white_pawns > 8 || black_pawns > 8 {
        return Err("a side cannot have more than 8 pawns".into());
    }
    if white_pieces > 16 || black_pieces > 16 {
        return Err("a side cannot have more than 16 pieces".into());
    }
    if fields[1] != "w" && fields[1] != "b" {
        return Err("active colour must be w or b".into());
    }

    validate_castling(fields[2], &squares)?;
    validate_en_passant(fields[3], fields[1], &squares)?;
    fields[4]
        .parse::<u32>()
        .map_err(|_| "halfmove clock must be a non-negative integer".to_string())?;
    let fullmove = fields[5]
        .parse::<u32>()
        .map_err(|_| "fullmove number must be a positive integer".to_string())?;
    if fullmove == 0 {
        return Err("fullmove number must be at least 1".into());
    }

    let board = Board::from_fen(fen).map_err(|e| format!("illegal chess position: {e:?}"))?;
    if board.fen() != fen {
        return Err(format!(
            "FEN is not canonical; canonical form: {}",
            board.fen()
        ));
    }
    Ok(())
}

fn validate_castling(value: &str, board: &[[char; 8]; 8]) -> Result<(), String> {
    if value == "-" {
        return Ok(());
    }
    let mut seen = String::new();
    for right in value.chars() {
        if !"KQkq".contains(right) || seen.contains(right) {
            return Err("castling rights must be '-' or unique characters from KQkq".into());
        }
        seen.push(right);
        let valid = match right {
            'K' => board[7][4] == 'K' && board[7][7] == 'R',
            'Q' => board[7][4] == 'K' && board[7][0] == 'R',
            'k' => board[0][4] == 'k' && board[0][7] == 'r',
            'q' => board[0][4] == 'k' && board[0][0] == 'r',
            _ => false,
        };
        if !valid {
            return Err(format!(
                "castling right {right} is inconsistent with king/rook placement"
            ));
        }
    }
    Ok(())
}

fn validate_en_passant(
    value: &str,
    side: &str,
    board: &[[char; 8]; 8],
) -> Result<(), String> {
    if value == "-" {
        return Ok(());
    }
    let bytes = value.as_bytes();
    if bytes.len() != 2
        || !(b'a'..=b'h').contains(&bytes[0])
        || !matches!(bytes[1], b'3' | b'6')
    {
        return Err("en-passant target must be '-' or a square on rank 3/6".into());
    }
    let file = (bytes[0] - b'a') as usize;
    match (side, bytes[1]) {
        ("w", b'6') if board[3][file] == 'p' => Ok(()),
        ("b", b'3') if board[4][file] == 'P' => Ok(()),
        _ => Err("en-passant target is inconsistent with side to move or pawn placement".into()),
    }
}

fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let args: Vec<String> = args.into_iter().collect();
    if args.first().map(String::as_str) == Some("validate") {
        if args.len() != 2 {
            return Err("validate requires one quoted FEN".into());
        }
        return Ok(Command::Validate {
            fen: args[1].clone(),
        });
    }
    if args.first().map(String::as_str) == Some("validate-file") {
        if args.len() != 2 {
            return Err("validate-file requires one path".into());
        }
        return Ok(Command::ValidateFile {
            path: args[1].clone(),
        });
    }

    let mut count = None;
    let mut output = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{}", usage());
                process::exit(0);
            }
            "-n" | "--count" => {
                count = Some(parse_count(
                    &iter
                        .next()
                        .ok_or_else(|| format!("{arg} requires a value"))?,
                )?)
            }
            "-o" | "--output" => {
                output = Some(
                    iter.next()
                        .ok_or_else(|| format!("{arg} requires a path"))?,
                )
            }
            value if value.starts_with('-') => return Err(format!("unknown option: {value}")),
            value => {
                if count.is_some() {
                    return Err("count was provided more than once".into());
                }
                count = Some(parse_count(value)?);
            }
        }
    }
    Ok(Command::Generate {
        count: count.unwrap_or(1),
        output,
    })
}

fn parse_count(value: &str) -> Result<usize, String> {
    let count = value
        .parse::<usize>()
        .map_err(|_| format!("count must be a positive integer, got: {value}"))?;
    if count == 0 {
        return Err("count must be greater than 0".into());
    }
    Ok(count)
}

fn print_usage_to_stderr() {
    eprintln!("{}", usage());
}
fn usage() -> &'static str {
    "Usage:\n  fen-generator [count] [-o FILE]\n  fen-generator --count NUMBER [--output FILE]\n  fen-generator validate \"FEN\"\n  fen-generator validate-file FILE\n\nGeneration starts from the standard position and plays 5 to 25 legal half-moves.\nValidation checks syntax, piece constraints, castling/en-passant consistency and Pleco legality."
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn accepts_start_position() {
        assert!(validate_fen(START).is_ok());
    }

    #[test]
    fn rejects_missing_king() {
        assert!(
            validate_fen("rnbq1bnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQ - 0 1")
                .is_err()
        );
    }

    #[test]
    fn rejects_bad_castling_rights() {
        assert!(validate_fen("4k3/8/8/8/8/8/8/4K3 w K - 0 1").is_err());
    }

    #[test]
    fn generated_positions_validate() {
        let mut rng = rand::thread_rng();
        for _ in 0..1_000 {
            assert!(validate_fen(&generate_random_fen(&mut rng)).is_ok());
        }
    }

    #[test]
    fn parses_generation_flags() {
        assert_eq!(
            parse_args(vec![
                "-n".into(),
                "3".into(),
                "-o".into(),
                "out.txt".into()
            ])
            .unwrap(),
            Command::Generate {
                count: 3,
                output: Some("out.txt".into())
            }
        );
    }
}
