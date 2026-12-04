use day_02::part1::process;
use miette::Context;

mod input;

fn main() -> miette::Result<()> {
    input::init_tracing();
    let input = input::read()?;
    let result = process(&input).wrap_err("day 02 part 1")?;
    println!("{result}");
    Ok(())
}
