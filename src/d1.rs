use std::str::FromStr;

use anyhow::{Context, bail};

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    // Turn dial with 100 numbers (0..=99).
    // Password is number of times the dial reaches zero.
    // Starts at 50.
    let turns: Vec<Turn> = input
        .lines()
        .map(Turn::from_str)
        .collect::<anyhow::Result<_>>()?;

    let (_, count1, count2) =
        turns
            .into_iter()
            .fold((50, 0, 0), |(curr_dial, count1, count2), v| {
                let next_dial = (curr_dial + v.0).rem_euclid(100);
                let add1 = (next_dial == 0) as i32;
                let add2 = if v.0 >= 0 {
                    (curr_dial + v.0) / 100
                } else {
                    (-v.0 - curr_dial + 100) / 100 - (curr_dial == 0) as i32
                };

                println!(
                    "Dial {}\tMove {}{}:\t{} times",
                    curr_dial,
                    if v.0 >= 0 { "R" } else { "L" },
                    v.0.abs(),
                    add2
                );

                let count1 = count1 + add1;
                let count2 = count2 + add2;
                (next_dial, count1, count2)
            });
    Ok(vec![count1 as _, count2 as _])
}

struct Turn(i32);

impl FromStr for Turn {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (m, c) = s.split_at(1);
        let amount_unsigned =
            i32::from_str(c).context("Line contains invalid number after the first character")?;
        let amount = match m {
            "L" => -amount_unsigned,
            "R" => amount_unsigned,
            _ => bail!("Line does not contain a valid direction"),
        };

        Ok(Turn(amount))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn sample() {
        let content = include_str!("../inputs/d1.test.txt");
        assert_eq!(super::run(content).unwrap(), &[3, 6]);
    }
}
