use day_05::part2::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

#[rstest]
#[case::example(EXAMPLE, "35332647")]
#[case::append_stops_at_four_digits("[3]", "3702")] // 3 + 33 + 333 + 3333
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}
