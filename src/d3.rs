use anyhow::Context;

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    // each line is a battery bank, each number from 1 to 9 is the joltage (???)
    let banks: Vec<Vec<u8>> = input.lines().map(parse_bank).collect::<Result<_, _>>()?;

    let part1: u64 = banks.iter().map(|b| max_joltage_of_bank_part1(&b)).sum();
    let part2: u64 = banks
        .iter()
        .map(|b| max_joltage_of_bank_part2(&b))
        .inspect(|b| println!("Bank: {b}"))
        .sum();
    Ok(vec![part1, part2])
}

fn parse_bank(l: &str) -> anyhow::Result<Vec<u8>> {
    l.chars()
        .map(|c| {
            c.to_digit(10)
                .map(|d| d as _)
                .context("invalid digit in line")
        })
        .collect()
}

fn max_joltage_of_bank_part1(bank: &[u8]) -> u64 {
    let mut max_joltage = 0;
    let mut max_encountered_digit = 0;

    for &d in bank {
        max_joltage = max_joltage.max((max_encountered_digit * 10 + d) as _);
        max_encountered_digit = max_encountered_digit.max(d);
    }

    max_joltage
}

fn max_joltage_of_bank_part2(bank: &[u8]) -> u64 {
    let mut max_joltage = 0u64;
    // Max 11-digit joltage so far
    let mut max_digits_prefix = [0u8; 11];
    // Sum of above
    let mut max_digits_prefix_sum = 0u64;

    // Step:
    // - change max joltage if new one is higher.
    // - If max prefix can be incremented by removing a digit and
    //   appending `d`, do so. Then recompute the sum.
    for &d in bank {
        max_joltage = max_joltage.max(max_digits_prefix_sum * 10 + d as u64);
        // Try shrinking the prefix by left-shifting: find the left-most increasing
        // pair of digits, and remove the first --> guaranteed to increase the prefix the most.
        // Otherwise, may replace last digit with the current one, if greater.
        if let Some(min_idx) = max_digits_prefix
            .windows(2)
            .enumerate()
            .find_map(|(min_idx, w)| (w[0] < w[1]).then_some(min_idx))
            .or_else(|| (max_digits_prefix[10] < d).then_some(10))
        {
            max_digits_prefix[min_idx..].rotate_left(1);
            max_digits_prefix[10] = d;
            let sum_digits = max_digits_prefix
                .iter()
                .fold(0u64, |acc, &v| acc * 10 + v as u64);
            max_digits_prefix_sum = max_digits_prefix_sum.max(sum_digits);
        }
    }

    max_joltage
}
