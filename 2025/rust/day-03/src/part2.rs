use anyhow::{Result, anyhow};
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part2(BufReader::new(input.as_bytes()))?.to_string())
}

fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let mut joltage = 0;

    for line in reader.lines() {
        let bank = line?;
        if bank.is_empty() {
            break;
        }
        let mut banks: Vec<(usize, u8)> = vec![];
        for i in (0..12).rev() {
            // Find the largest character excluding the last character
            let (first_pos, left_battery) = bank
                .chars()
                .enumerate()
                .take(bank.len() - i)
                .skip(banks.last().map_or(0, |b| b.0 + 1))
                .max_by(|a, b| {
                    let ord = a.1.cmp(&b.1);
                    match ord {
                        std::cmp::Ordering::Equal => std::cmp::Ordering::Greater, // Prefer first occurrence
                        _ => ord,
                    }
                })
                .ok_or_else(|| anyhow!("Empty line"))?;
            banks.push((
                first_pos,
                left_battery
                    .to_digit(10)
                    .ok_or_else(|| anyhow!("Invalid digit"))? as u8,
            ));
        }
        // Calculate the total for this bank by summing the values shifted by their position
        let bank_joltage = banks
            .iter()
            .rev()
            .enumerate()
            .map(|(i, &(_pos, val))| val as u64 * 10u64.pow(i as u32))
            .sum::<u64>();
        joltage += bank_joltage;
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
    fn test_part2() -> Result<()> {
        assert_eq!(3121910778619, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
