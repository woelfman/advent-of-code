use day_08::part2::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "edebcaac")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::overflow("Seed: abcde\nPassword start: 18446744073709551615\nPassword length: 1\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
