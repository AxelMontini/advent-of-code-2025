use anyhow::Context;
use ascii::{AsAsciiStr, AsciiChar};

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    let input = input.as_ascii_str().context("input is not valid ascii")?;
    let start_last_line = input.len()
        - input
            .chars()
            .rev()
            .position(|ch| ch == '\n')
            .context("input is expected to have at least two lines")?;
    assert_eq!(input[start_last_line - 1], '\n');
    // Build list of problems and operations.
    let mut problems: Vec<Problem> = input
        .lines()
        .last()
        .unwrap() // cannot fail if start_last_line was found
        .chars()
        .enumerate()
        .filter(|(_, ch)| *ch != AsciiChar::Space)
        .map(|(i, ch)| Problem::new(i, ch.into()))
        .collect();

    for line in input.lines().take_while(|l| l[0] != '+' && l[0] != '*') {
        let line_chars_iter = line
            .chars()
            .enumerate()
            .scan((0, false), |(pidx, g), c| {
                let newg = c.1 != AsciiChar::Space;
                *pidx += (*g & !newg) as usize;
                *g = newg;
                println!("Char {:?}:{} ({}, {})", c.1, c.0, *g, *pidx);
                Some((*g, *pidx, c))
            })
            .filter_map(|(g, pidx, c)| g.then_some((pidx, c)));

        for (pidx, (cidx, ch)) in line_chars_iter {
            let pr = &mut problems[pidx];
            let num_idx = cidx - pr.cidx;
            if pr.nums.len() <= num_idx {
                pr.nums.resize(num_idx + 1, 0);
            }
            // build vertical number of the current problem
            pr.nums[num_idx] =
                pr.nums[num_idx] * 10 + ch.as_char().to_digit(10).context("invalid digit")? as u64;
        }

        for (pidx, num) in line
            .split(AsciiChar::Space)
            .filter(|s| !s.is_empty())
            .enumerate()
        {
            let num = num
                .as_str()
                .parse()
                .with_context(|| format!("invalid horizontal number {num:?}"))?;
            let pr = &mut problems[pidx];
            pr.partial_horizontal = pr.operator.apply(pr.partial_horizontal, num);
        }
    }

    println!("Problems: {problems:?}");

    let sum_part1 = problems.iter().map(|pr| pr.partial_horizontal).sum();
    let sum_part2 = problems
        .into_iter()
        .map(|pr| {
            pr.nums
                .into_iter()
                .fold(pr.operator.identity(), |acc, n| pr.operator.apply(acc, n))
        })
        .inspect(|p| println!("Partial {p}"))
        .sum();

    Ok(vec![sum_part1, sum_part2])
}

#[derive(Debug)]
struct Problem {
    /// Line character index at which the problem begins. Used for part2, to make out different
    /// columns.
    cidx: usize,
    operator: Operator,
    /// Partial result of part1
    partial_horizontal: u64,
    /// List of column numbers, to be used for part2. Built using [`cidx`]
    nums: Vec<u64>,
}

impl Problem {
    pub fn new(cidx: usize, operator: Operator) -> Self {
        Self {
            cidx,
            operator,
            partial_horizontal: operator.identity(),
            nums: Vec::with_capacity(10), // Just a guess...
        }
    }
}

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
enum Operator {
    Mult,
    Add,
}

impl From<AsciiChar> for Operator {
    fn from(value: AsciiChar) -> Self {
        match value.as_char() {
            '*' => Self::Mult,
            '+' => Self::Add,
            _ => panic!("invalid operator"),
        }
    }
}

impl Operator {
    pub fn identity(self) -> u64 {
        match self {
            Operator::Mult => 1,
            Operator::Add => 0,
        }
    }

    pub fn apply(self, a: u64, b: u64) -> u64 {
        match self {
            Operator::Mult => a * b,
            Operator::Add => a + b,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample() {
        let input = include_str!("../inputs/d6.test.txt");
        assert_eq!(super::run(input).unwrap(), vec![4277556, 3263827]);
    }
}
