use anyhow::Context;
use ascii::{AsAsciiStr, ToAsciiChar};

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    let input = input.as_ascii_str().context("input is not valid ascii")?;
    let start = input
        .lines()
        .next()
        .context("input must have at least one line")?
        .chars()
        .position(|ch| ch == 'S')
        .context("first line of input must contain source of beam")?;
    // unwrap is safe; error is returned in previous line if no line is present.
    let line_width = input.lines().next().unwrap().len();
    let lines = input.lines().count();
    let n = lines * line_width;

    // DP impl,
    let mut dp = vec![0u64; n];
    dp[start] = 1;

    println!("Line width: {line_width}, lines: {lines}");
    let mut nl = line_width;
    let mut nsplit = 0;
    for line in input.lines().skip(1) {
        for (pos, ch) in line.chars().enumerate() {
            let prev = dp[nl - line_width + pos];
            if ch == '^' {
                if prev > 0 {
                    nsplit += 1;
                }
                dp[nl + pos + 1] += prev;
                dp[nl + pos - 1] += prev;
            } else {
                dp[nl + pos] += prev;
            }
        }
        let mut line = line.to_ascii_string();
        dp[nl..nl + line_width]
            .iter()
            .enumerate()
            .for_each(|(p, v)| {
                if *v > 0 {
                    line[p] = b'|'.to_ascii_char().unwrap();
                }
            });
        println!("{line}");
        nl += line_width;
    }

    let ntime = dp[dp.len() - line_width..].iter().sum();

    Ok(vec![nsplit, ntime])
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample() {
        let input = include_str!("../inputs/d7.test.txt");
        let out = super::run(input).unwrap();
        assert_eq!(out, vec![21, 40]);
    }
}
