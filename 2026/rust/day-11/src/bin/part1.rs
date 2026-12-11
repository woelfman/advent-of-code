use day_11::part1::process;
use miette::Context;

mod input;

fn main() -> miette::Result<()> {
    input::init_tracing();
    let input = input::read()?;
    let result = process(&input).wrap_err("day 11 part 1")?;
    println!("{result}");
    Ok(())
}
