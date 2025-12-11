use std::{cmp::Ordering, ops::RangeInclusive};

use anyhow::Context;

type IdRange = RangeInclusive<u64>;

pub fn run(input: &str) -> anyhow::Result<Vec<u64>> {
    let range_lines_iter = input.lines().take_while(|l| !l.is_empty());

    let ranges: Vec<IdRange> =
        range_lines_iter
            .map(parse_range)
            .try_fold(vec![], |mut v, range| {
                insert_range(&mut v, range?);
                Ok::<_, anyhow::Error>(v)
            })?;

    // figure out how many ingredients are fresh
    let count_fresh_part1 = input
        .lines()
        .skip_while(|l| !l.is_empty())
        .skip(1)
        .map(parse_id) // TODO: Check parsing errors
        .map(|id| id.map(|id| ranges.binary_search_by(|r| cmp_range_val(r, id)).is_ok()))
        // .map(|id| id.map(|id| ranges.iter().any(|range| range.contains(&id))))
        .try_fold(0u64, |acc, is_in| {
            Ok::<_, anyhow::Error>(acc + is_in? as u64)
        })?;

    let count_valid_total_part2 = ranges.iter().map(|r| *r.end() + 1 - *r.start()).sum();

    Ok(vec![count_fresh_part1, count_valid_total_part2])
}

/// inserts the given ID range in the sorted list `v`, merging it with neighbors when appropriate.
fn insert_range(list: &mut Vec<IdRange>, range: IdRange) {
    match list.binary_search_by(|r| is_overlapping(r, &range)) {
        Ok(overlapping_idx) => {
            // std impl of binary search given no guarantees as to which element is returned.
            // For that reason, scan the left and right sides to find all of the ranges
            // to-be-merged.
            // I don't think that there's too many mergeable ranges at any step, so this should be
            // cheap to do.
            let first_overlap = list[..overlapping_idx]
                .iter()
                .rposition(|r| is_overlapping(&range, r).is_ne())
                .map(|i| i + 1)
                .unwrap_or(0);
            let last_overlap = list[overlapping_idx + 1..]
                .iter()
                .position(|r| is_overlapping(&range, r).is_ne())
                .map(|i| overlapping_idx + i)
                .unwrap_or(list.len() - 1);
            let start_bound = *list[first_overlap].start().min(range.start());
            let end_bound = *list[last_overlap].end().max(range.end());
            list[first_overlap] = start_bound..=end_bound;
            list.drain(first_overlap + 1..=last_overlap);
        }
        Err(insert_idx) => {
            list.insert(insert_idx, range);
        }
    }
}

fn parse_range(l: &str) -> anyhow::Result<IdRange> {
    let (a, b) = l
        .split_once('-')
        .with_context(|| format!("product id range does not contain the separator '-': {l:?}"))?;

    Ok(a.parse()?..=b.parse()?)
}

fn cmp_range_val(a: &RangeInclusive<u64>, v: u64) -> Ordering {
    if *a.start() > v {
        Ordering::Greater
    } else if *a.end() < v {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

fn is_overlapping(a: &RangeInclusive<u64>, b: &RangeInclusive<u64>) -> Ordering {
    if a.start() <= b.end() && b.start() <= a.end() {
        Ordering::Equal
    } else if a.start() < b.start() {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

fn parse_id(l: &str) -> anyhow::Result<u64> {
    l.parse()
        .with_context(|| format!("Invalid product id {l:?}"))
}
