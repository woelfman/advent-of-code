use anyhow::*;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part2(BufReader::new(input.as_bytes()))?.to_string())
}

fn part2<R: BufRead>(reader: R) -> Result<usize> {
    let mut dial: i32 = 50;
    let mut answer = 0;

    for line in reader.lines().map_while(Result::ok) {
        let mut iter = line.chars();
        let direction = iter.next().unwrap();
        let mut distance: i32 = iter.collect::<String>().parse()?;

        if direction == 'L' {
            distance *= -1;
        }

        let full_wraps = distance.abs() / 100;
        let remainder = distance.abs() % 100;

        let partial_cross = if distance > 0 {
            let end = (dial + remainder).rem_euclid(100);
            if end < dial && dial != 0 { 1 } else { 0 }
        } else if distance < 0 {
            let end = (dial - remainder).rem_euclid(100);
            if end > dial && dial != 0 { 1 } else { 0 }
        } else {
            0
        };

        answer += full_wraps as usize + partial_cross;

        dial = (dial + distance).rem_euclid(100);

        if partial_cross == 0 && dial == 0 {
            // Special case: stopping at 0 and not wrapping still counts as crossing
            answer += 1;
        }
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(6, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
