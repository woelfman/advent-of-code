use day_01::{input, part1::process};
use miette::Context;

fn main() -> miette::Result<()> {
    let input = input::read()?;
    let result = process(&input).wrap_err("day 01 part 1")?;
    println!("{result}");
    Ok(())
}
