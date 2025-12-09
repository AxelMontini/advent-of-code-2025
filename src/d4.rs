use anyhow::Context;

use crate::utils::AdjacentIdxIter;

pub fn run(input_str: &str) -> anyhow::Result<Vec<u64>> {
    let mut input: Vec<u8> = input_str
        .lines()
        .map(|c| c.as_bytes())
        .flatten()
        .copied()
        .collect();

    // string is ascii-only, store in contiguous array
    let width = input_str
        .lines()
        .next()
        .context("no lines in input file")?
        .len();
    let rows = input.len() / width;

    let mut accessible_part1 = 0;

    for row in 0..rows {
        let row_start = row * width;
        for col in 0..width {
            let i = col + row_start;

            if input[i] != b'@' {
                continue;
            }

            let count = AdjacentIdxIter::new(width, rows, col, row)
                .map(|idx| (input[idx] != b'.') as u8)
                .sum();

            input[i] = count;
            accessible_part1 += (count < 4) as u64;
        }
    }

    let mut accessible_part2 = 0;

    // Remove accessible rolls. Stop once no more rolls are accessible.
    // Removing one might make others accessible.
    'outer: loop {
        for y in 0..rows {
            let row_start = width * y;
            for x in 0..width {
                let i = row_start + x;
                assert!(
                    input[i] <= 8 || input[i] == b'.',
                    "invalid cell value {} (or {:?})",
                    input[i],
                    input[i] as char
                );
                if input[i] == b'.' {
                    continue;
                }
                if input[i] < 4 {
                    // remove and update
                    input[i] = b'.';
                    AdjacentIdxIter::new(width, rows, x, y).for_each(|idx| {
                        if input[idx] <= 8 {
                            input[idx] -= 1
                        }
                    });
                    accessible_part2 += 1;
                    continue 'outer;
                }
            }
        }
        break;
    }

    Ok(vec![accessible_part1, accessible_part2])
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample() {
        let input = include_str!("../inputs/d4.test.txt");

        let out = super::run(input).unwrap();
        assert_eq!(out, vec![13]);
    }
}
