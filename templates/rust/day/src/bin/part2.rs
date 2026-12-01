use day___DAY__::{input, part2::process};
use miette::Context;

fn main() -> miette::Result<()> {
    let input = input()?;
    let result = process(&input).wrap_err("day __DAY__ part 2")?;
    println!("{result}");
    Ok(())
}
