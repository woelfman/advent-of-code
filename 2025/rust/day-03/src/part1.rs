use anyhow::{Result, anyhow};
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let mut joltage = 0;

    for line in reader.lines() {
        let bank = line?;
        if bank.is_empty() {
            break;
        }
        // Find the largest character excluding the last character
        let (first_pos, left_battery) = bank
            .chars()
            .enumerate()
            .take(bank.len() - 1)
            .max_by(|a, b| {
                let ord = a.1.cmp(&b.1);
                match ord {
                    std::cmp::Ordering::Equal => std::cmp::Ordering::Greater, // Prefer first occurrence
                    _ => ord,
                }
            })
            .ok_or_else(|| anyhow!("Empty line"))?;
        // Find the next largest character after the largest character
        let right_battery = bank
            .chars()
            .enumerate()
            .skip(first_pos + 1)
            .max_by_key(|&(_i, c)| c)
            .ok_or_else(|| anyhow!("No second largest"))?
            .1;
        joltage += (left_battery
            .to_digit(10)
            .ok_or_else(|| anyhow!("Invalid digit"))?
            * 10
            + right_battery
                .to_digit(10)
                .ok_or_else(|| anyhow!("Invalid digit"))?) as u64;
    }

    Ok(joltage)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(357, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
