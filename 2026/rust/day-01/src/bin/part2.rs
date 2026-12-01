use day_01::{input, part2::process};
use miette::Context;

fn main() -> miette::Result<()> {
    let input = input()?;
    let result = process(&input).wrap_err("day 01 part 2")?;
    println!("{result}");
    Ok(())
}
