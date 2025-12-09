use advent_of_code_2025::DAYS;
use criterion::{Criterion, criterion_group, criterion_main};
use std::fs;

fn criterion_benchmark(c: &mut Criterion) {
    for (i, dayfn) in DAYS.iter().enumerate() {
        let day = i + 1;
        match fs::read_to_string(format!("inputs/d{}.txt", day)) {
            Ok(input) => {
                c.bench_function(&format!("day {}", day), |b| b.iter(|| dayfn(&input)));
            }
            Err(e) => eprintln!("Cannot read input for day {}, skipping. {e}", day),
        }
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
