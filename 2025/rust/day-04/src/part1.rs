use anyhow::Result;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let mut at_positions = vec![];

    // Read the grid from input
    // Find all the "@" positions
    for (y, line) in reader.lines().enumerate() {
        let row = line?;
        if row.is_empty() {
            break;
        }

        for (x, ch) in row.chars().enumerate() {
            if ch == '@' {
                at_positions.push((x as isize, y as isize));
            }
        }
    }

    // Count the number of "@" positions that have fewer than 4 adjacent "@" positions
    let mut rolls = 0;
    for &(x, y) in &at_positions {
        let mut adjacent_count = 0;
        for &(dx, dy) in &[
            (-1, 1),
            (0, 1),
            (1, 1),
            (-1, 0),
            (1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ] {
            if at_positions.contains(&(x + dx, y + dy)) {
                adjacent_count += 1;
            }
        }

        if adjacent_count < 4 {
            rolls += 1;
        }
    }

    Ok(rolls)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(13, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
