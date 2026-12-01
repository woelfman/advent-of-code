use anyhow::Result;
use std::io::{BufRead, BufReader};

pub fn process(input: &str) -> Result<String> {
    Ok(part1(BufReader::new(input.as_bytes()))?.to_string())
}

fn part1<R: BufRead>(reader: R) -> Result<u64> {
    let mut problems: Vec<Vec<String>> = vec![];

    for line in reader.lines() {
        let line = line?;
        for (i, field) in line.split_whitespace().enumerate() {
            if problems.len() <= i {
                problems.push(vec![]);
            }
            problems[i].push(field.to_string());
        }
    }

    let mut sum = 0;
    for problem in &mut problems {
        let operation = problem.pop().unwrap();
        let numbers: Vec<u64> = problem.iter().map(|s| s.parse().unwrap()).collect();
        let result: u64 = match operation.as_str() {
            "*" => numbers.iter().product(),
            "+" => numbers.iter().sum(),
            _ => panic!("Unknown operation: {}", operation),
        };
        sum += result;
    }

    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn test_part1() -> Result<()> {
        assert_eq!(4277556, part1(BufReader::new(TEST.as_bytes()))?);
        Ok(())
    }
}
