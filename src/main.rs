use std::{fs, path::PathBuf};

use anyhow::bail;
use clap::Parser;

mod d1;
mod d2;

#[derive(Parser)]
#[command(about)]
struct Args {
    #[arg(short)]
    day: usize,
    #[arg(short)]
    input_path: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let Args { day, input_path } = Args::parse();
    let days = [d1::run, d2::run];

    if day < 1 || day > days.len() {
        bail!("Day must be between 1 and {}", days.len());
    }

    let day_fn = days.get(day - 1).unwrap();
    println!("Running day {day} with input file {input_path:?}");
    let input = fs::read_to_string(input_path)?;

    let output = day_fn(&input)?;
    println!("Outputs: {output:?}");

    Ok(())
}
