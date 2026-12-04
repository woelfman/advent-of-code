use day___DAY__::part1::process;
use miette::Context;

mod input;

fn main() -> miette::Result<()> {
    input::init_tracing();
    let input = input::read()?;
    let result = process(&input).wrap_err("day __DAY__ part 1")?;
    println!("{result}");
    Ok(())
}
