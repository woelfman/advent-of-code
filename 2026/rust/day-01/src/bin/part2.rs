use day_01::{input, part2::process};

fn main() -> anyhow::Result<()> {
    let input = input()?;
    println!("{}", process(&input)?);
    Ok(())
}
