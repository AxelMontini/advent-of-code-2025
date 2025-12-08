use std::fmt::Write;
use std::ops::RangeInclusive;

use anyhow::Context;

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    let ranges: Vec<_> = input
        .trim()
        .split(',')
        .map(str_to_range)
        .collect::<Result<_, _>>()?;

    let mut sum_of_bogus_ids_part1 = 0u64;
    let mut sum_of_bogus_ids_part2 = 0u64;

    let mut buf = String::with_capacity((u64::max_value().ilog10() + 1) as _);

    for n in ranges.into_iter().flatten() {
        write!(&mut buf, "{n}").unwrap(); // should never fail, string's capacity is enough too
        let bytes = buf.as_bytes(); // must be valid ascii, number
        sum_of_bogus_ids_part1 += is_bogus_id_chunks(bytes, 2).then_some(n).unwrap_or(0);
        let mut chunk_count_iter = (2..=bytes.len()).into_iter();
        sum_of_bogus_ids_part2 += chunk_count_iter
            .any(|cc| is_bogus_id_chunks(bytes, cc as usize))
            .then_some(n)
            .unwrap_or(0);
        buf.clear();
    }

    let answers = vec![sum_of_bogus_ids_part1, sum_of_bogus_ids_part2];
    Ok(answers)
}

fn str_to_range(s: &str) -> anyhow::Result<RangeInclusive<u64>> {
    let (a, b) = s
        .split_once('-')
        .context("invalid range missing dash '-' separator")?;
    let (a, b) = a
        .parse()
        .and_then(|a| b.parse().map(|b| (a, b)))
        .with_context(|| format!("Invalid range {s:?}"))?;
    Ok(a..=b)
}

fn is_bogus_id_chunks(n: &[u8], chunks: usize) -> bool {
    if n.len() % chunks != 0 {
        return false;
    }

    let mut iter = n.chunks_exact(n.len() / chunks);
    assert_eq!(iter.remainder().len(), 0);
    let first = iter.next().unwrap();
    iter.all(|c| c == first)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample() {
        let content = include_str!("../inputs/d2.test.txt");
        assert_eq!(super::run(content).unwrap(), &[1227775554, 4174379265])
    }

    #[test]
    fn easy() {
        let ds = [("10-20", 11u64, 11u64), ("111-112", 0, 111)];
        for &(input, part1, part2) in ds.iter() {
            let out = super::run(input).unwrap();
            assert_eq!(
                &[part1, part2][..],
                &out,
                "Wrong results for input {input:?}, expected {part1},{part2}, got {},{}",
                out[0],
                out[1]
            );
        }
    }
}
