use std::{fs, path::PathBuf};

use anyhow::{Context, bail};
use clap::{Args, Parser};

mod d1;
mod d2;
mod d3;

#[derive(Parser)]
#[command(about)]
struct Cli {
    #[arg(short)]
    day: usize,
    #[command(flatten)]
    input_args: InputArgs,
}
#[derive(Args)]
#[group(required = true, multiple = false)]
struct InputArgs {
    /// Read input from a file.
    #[arg(short)]
    input_path: Option<PathBuf>,
    /// Read input from [adventofcode.com] using the given session cookie.
    #[arg(short, env = "ADV_SESSION")]
    session_cookie: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let Cli { day, input_args } = Cli::parse();

    let days = [d1::run, d2::run, d3::run];

    if day < 1 || day > days.len() {
        bail!("Day must be between 1 and {}", days.len());
    }

    let input = match (input_args.input_path, input_args.session_cookie) {
        (Some(input_path), None) => {
            println!("Chosen day {day} with input file {input_path:?}");
            fs::read_to_string(input_path)?
        }
        (None, Some(session_cookie)) => {
            let url = format!("https://adventofcode.com/2025/day/{day}/input");
            println!("Chosen day {day} with input from URL {url:?}");
            let client = reqwest::blocking::Client::new();
            client
                .get(url)
                .header(reqwest::header::COOKIE, format!("session={session_cookie}"))
                .send()
                .context("Could not request input")?
                .text()
                .context("No text content in response")?
        }
        (_, _) => unreachable!("input args are mutually exclusive"),
    };

    let day_fn = days.get(day - 1).unwrap();

    println!("Running...");

    let output = day_fn(&input)?;
    println!("Outputs: {output:?}");

    Ok(())
}
