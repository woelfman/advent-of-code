use day___DAY__::part2::process;
use miette::Result;

const EXAMPLE: &str = "\
";

#[test]
fn example() -> Result<()> {
    assert_eq!("", process(EXAMPLE)?);
    Ok(())
}
