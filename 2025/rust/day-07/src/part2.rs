use anyhow::Result;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part2(BufReader::new(input.as_bytes()))?.to_string())
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
    // Get the input
    let mut line_iter = reader.lines().enumerate();
    let i = line_iter.next().unwrap().1?.chars().position(|c| c == 'S').unwrap();

    // Create timelines
    let map = line_iter.fold(
        {
            let mut m = HashMap::<usize, u64>::new();
            m.insert(i, 1);
            m
        },
        |positions, (_index, line)| {
            let mut new_positions = HashMap::<usize, u64>::new();

            for (index, count) in positions {
                if line.as_ref().unwrap().chars().nth(index).unwrap() == '^' {
                    new_positions
                        .entry(index - 1)
                        .and_modify(|v| *v += count)
                        .or_insert(count);
                    new_positions
                        .entry(index + 1)
                        .and_modify(|v| *v += count)
                        .or_insert(count);
                } else {
                    new_positions
                        .entry(index)
                        .and_modify(|v| *v += count)
                        .or_insert(count);
                }
            }

            new_positions
        },
    );
    Ok(map.values().sum::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(40, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
