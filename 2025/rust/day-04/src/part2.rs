use anyhow::Result;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part2(BufReader::new(input.as_bytes()))?.to_string())
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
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

    // Counter the number of "@" positions that have fewer than 4 adjacent "@" positions. If the position is counted then remove it from the list. Iterate over the list until no more positions can be removed.
    let mut rolls = 0;
    loop {
        let mut to_remove = vec![];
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
                to_remove.push((x, y));
            }
        }

        if to_remove.is_empty() {
            break;
        }

        rolls += to_remove.len() as u64;
        at_positions.retain(|pos| !to_remove.contains(pos));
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
    fn test_part2() -> Result<()> {
        assert_eq!(43, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
