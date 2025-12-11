mod d1;
mod d2;
mod d3;
mod d4;
mod d5;
pub(crate) mod utils;

pub type DayFn = fn(&str) -> anyhow::Result<Vec<u64>>;

pub const DAYS: [DayFn; 5] = [d1::run, d2::run, d3::run, d4::run, d5::run];
