use anyhow::Result;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    // Get the input
    let mut tachyon_manifold: Vec<Vec<u8>> = vec![];
    for line in reader.lines() {
        let line = line?;
        tachyon_manifold.push(line.into_bytes());
    }

    // Extend the tachyon beam from 'S'
    let i = tachyon_manifold[0].iter().position(|&c| c == b'S').unwrap();
    tachyon_manifold[1][i] = b'|';

    // Populate the tachyon manifold
    for i in 1..tachyon_manifold.len() - 1 {
        let mut beams = vec![];
        for (j, &c) in tachyon_manifold[i].iter().enumerate() {
            if c == b'|' {
                beams.push(j);
            }
        }
        for j in beams {
            if j == 0 || j == tachyon_manifold[i].len() - 1 {
                if tachyon_manifold[i][j] == b'|' {
                    tachyon_manifold[i + 1][j] = b'|';
                }
                continue;
            }
            if tachyon_manifold[i + 1][j] == b'^' {
                if tachyon_manifold[i + 1][j - 1] != b'|' {
                    tachyon_manifold[i + 1][j - 1] = b'|';
                }
                if tachyon_manifold[i + 1][j + 1] != b'|' {
                    tachyon_manifold[i + 1][j + 1] = b'|';
                }
            } else {
                tachyon_manifold[i + 1][j] = b'|';
            }
        }
    }

    // Count the splits
    let mut total_splits = 0;
    for i in (1..tachyon_manifold.len() - 1).step_by(2) {
        for (&beam, &splitter) in tachyon_manifold[i]
            .iter()
            .zip(tachyon_manifold[i + 1].iter())
        {
            if beam == b'|' && splitter == b'^' {
                total_splits += 1;
            }
        }
    }

    Ok(total_splits)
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
    fn test_part1() -> Result<()> {
        assert_eq!(21, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
