use anyhow::Result;
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::ops::Range;

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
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

    let mut available_fresh_ids = 0;

    for line in iter {
        let id: u64 = line?.parse()?;

        for range in &fresh_ids {
            if range.contains(&id) {
                available_fresh_ids += 1;
                break;
            }
        }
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
    fn test_part1() -> Result<()> {
        assert_eq!(3, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
