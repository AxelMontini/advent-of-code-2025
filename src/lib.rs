mod d1;
mod d2;
mod d3;

pub type DayFn = fn(&str) -> anyhow::Result<Vec<u64>>;

pub const DAYS: [DayFn; 3] = [d1::run, d2::run, d3::run];
