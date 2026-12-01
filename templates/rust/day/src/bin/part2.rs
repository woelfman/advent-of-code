use day___DAY__::{input, part2::process};

fn main() -> anyhow::Result<()> {
    let input = input()?;
    println!("{}", process(&input)?);
    Ok(())
}
