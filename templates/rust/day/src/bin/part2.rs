use code_timing_macros::time_snippet;
use day___DAY__::{input, part2::process};

fn main() -> anyhow::Result<()> {
    let input = input()?;
    let result = time_snippet!(process(&input)?);
    println!("{result}");
    Ok(())
}
