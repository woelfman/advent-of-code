use anyhow::Result;
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::ops::Range;

pub fn process(input: &str) -> Result<String> {
    Ok(part2(BufReader::new(input.as_bytes()))?.to_string())
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let mut fresh_ids: HashSet<Range<u64>> = HashSet::new();
    let mut iter = reader.lines();

    for line in iter.by_ref() {
        let line = line?;
        if line.is_empty() {
            break;
        }

        let parts: Vec<&str> = line.split('-').collect();
        let start: u64 = parts[0].parse()?;
        let end: u64 = parts[1].parse()?;
        fresh_ids.insert(start..end + 1);
    }

    // Merge overlapping ranges, such that 16-20 and 12-18 become 12-20
    let mut merged_ranges: Vec<Range<u64>> = Vec::new();
    let mut sorted_ranges: Vec<Range<u64>> = fresh_ids.into_iter().collect();
    sorted_ranges.sort_by_key(|r| r.start);

    for range in sorted_ranges {
        if let Some(last) = merged_ranges.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
            continue;
        }
        merged_ranges.push(range);
    }

    // Count the number of available fresh IDs
    let mut available_fresh_ids = 0;
    for range in merged_ranges {
        available_fresh_ids += range.end - range.start;
    }

    Ok(available_fresh_ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32";

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(14, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
