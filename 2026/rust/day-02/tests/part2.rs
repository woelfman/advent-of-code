use day_02::part2::process;
use miette::Result;

const EXAMPLE: &str = "\
";

#[test]
fn example() -> Result<()> {
    assert_eq!("", process(EXAMPLE)?);
    Ok(())
}
