use day___DAY__::{input, part1::process};

fn main() -> anyhow::Result<()> {
    let input = input()?;
    println!("{}", process(&input)?);
    Ok(())
}
