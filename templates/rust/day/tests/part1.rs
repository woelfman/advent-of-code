use day___DAY__::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
";

// one #[case] per example; add more as the puzzle gives them.
// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}
