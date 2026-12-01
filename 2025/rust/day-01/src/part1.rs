use anyhow::*;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<usize> {
    let mut dial: i32 = 50;
    let mut answer = 0;
    for line in reader.lines().map_while(Result::ok) {
        let mut iter = line.chars();
        let direction = iter.next().unwrap();
        let distance: i32 = iter.collect::<String>().parse()?;
        if direction == 'L' {
            dial -= distance;
        } else {
            dial += distance;
        }
        dial = dial.rem_euclid(100);
        answer += (dial == 0) as usize;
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
    fn test_part1() -> Result<()> {
        assert_eq!(3, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
