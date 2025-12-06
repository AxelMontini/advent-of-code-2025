use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short)]
    day: u8,
    #[arg(short)]
    input: PathBuf
}

fn main() {
    let Args {day, input} = Args::parse();
    println!("Running day {day} with input {input}");
    
}
