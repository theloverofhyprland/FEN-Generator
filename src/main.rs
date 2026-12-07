use pleco::Board;
use rand::Rng;
use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process;

const MIN_RANDOM_MOVES: u32 = 5;
const MAX_RANDOM_MOVES: u32 = 25;

#[derive(Debug, PartialEq, Eq)]
struct Config {
    count: usize,
    output: Option<String>,
}

fn main() {
    let config = match parse_args(env::args().skip(1)) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("Error: {message}\n");
            print_usage_to_stderr();
            process::exit(1);
        }
    };

    if let Err(error) = run(config) {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

fn run(config: Config) -> io::Result<()> {
    let mut rng = rand::thread_rng();
    let mut writer: Box<dyn Write> = match config.output {
        Some(path) => Box::new(BufWriter::new(File::create(path)?)),
        None => Box::new(BufWriter::new(io::stdout())),
    };

    for _ in 0..config.count {
        let fen = generate_random_fen(&mut rng);
        writeln!(writer, "{fen}")?;
    }

    writer.flush()
}

fn generate_random_fen<R: Rng + ?Sized>(rng: &mut R) -> String {
    let mut board = Board::start_pos();
    let move_count = rng.gen_range(MIN_RANDOM_MOVES..=MAX_RANDOM_MOVES);

    for _ in 0..move_count {
        let legal_moves = board.generate_moves();

        if legal_moves.is_empty() {
            break;
        }

        let random_index = rng.gen_range(0..legal_moves.len());
        board.apply_move(legal_moves[random_index]);
    }

    board.fen()
}

fn parse_args<I>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = String>,
{
    let mut count: Option<usize> = None;
    let mut output: Option<String> = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage_to_stdout();
                process::exit(0);
            }
            "-n" | "--count" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("{arg} requires a value"))?;
                count = Some(parse_count(&value)?);
            }
            "-o" | "--output" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("{arg} requires a file path"))?;
                output = Some(value);
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if count.is_some() {
                    return Err("count was provided more than once".to_string());
                }
                count = Some(parse_count(value)?);
            }
        }
    }

    Ok(Config {
        count: count.unwrap_or(1),
        output,
    })
}

fn parse_count(value: &str) -> Result<usize, String> {
    let count = value
        .parse::<usize>()
        .map_err(|_| format!("count must be a positive integer, got: {value}"))?;

    if count == 0 {
        return Err("count must be greater than 0".to_string());
    }

    Ok(count)
}

fn print_usage_to_stdout() {
    println!("{}", usage());
}

fn print_usage_to_stderr() {
    eprintln!("{}", usage());
}

fn usage() -> &'static str {
    "Usage:\n  fen-generator [count]\n  fen-generator --count <number> [--output <file>]\n\nOptions:\n  -n, --count <number>   Number of FEN positions to generate. Default: 1\n  -o, --output <file>    Write FEN positions to a file instead of stdout\n  -h, --help             Show this help\n\nEach FEN starts from the standard chess position and is created by playing\na random number of legal half-moves from 5 to 25."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_positional_count() {
        let config = parse_args(vec!["10".to_string()]).unwrap();

        assert_eq!(
            config,
            Config {
                count: 10,
                output: None,
            }
        );
    }

    #[test]
    fn parses_count_and_output_flags() {
        let config = parse_args(vec![
            "--count".to_string(),
            "3".to_string(),
            "--output".to_string(),
            "fens.txt".to_string(),
        ])
        .unwrap();

        assert_eq!(
            config,
            Config {
                count: 3,
                output: Some("fens.txt".to_string()),
            }
        );
    }

    #[test]
    fn rejects_zero_count() {
        let error = parse_args(vec!["0".to_string()]).unwrap_err();

        assert_eq!(error, "count must be greater than 0");
    }
}
