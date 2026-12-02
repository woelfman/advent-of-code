use day_02::{input, part2::process};
use miette::Context;

fn main() -> miette::Result<()> {
    let input = input::read()?;
    let result = process(&input).wrap_err("day 02 part 2")?;
    println!("{result}");
    Ok(())
}
