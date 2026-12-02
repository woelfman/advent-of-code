use day___DAY__::part2::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
";

// one #[case] per example; add more as the puzzle gives them
#[rstest]
#[case::example(EXAMPLE, "")]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}
