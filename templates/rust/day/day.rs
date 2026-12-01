use adv_code___YEAR__::*;
use anyhow::Result;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "__DAY__";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/../input/", DAY, ".txt");

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);

    //region Part 2
    println!("\n=== Part 2 ===");

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);

    Ok(())
}

// `pub` so benches/__DAY__.rs can call these.
pub fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let _ = reader;
    todo!("day __DAY__ part 1")
}

pub fn part2<R: BufRead>(reader: R) -> Result<u64> {
    let _ = reader;
    todo!("day __DAY__ part 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(0, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        assert_eq!(0, part2(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
