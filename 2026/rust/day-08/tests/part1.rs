use day_08::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "dceacbed")]
#[case::inside_seed("Seed: abcde\nPassword start: 2\nPassword length: 3\n", "bcd")]
#[case::no_trailing_newline("Seed: abcde\nPassword start: 6\nPassword length: 3", "acb")]
// far past anything worth materializing
#[case::huge_start("Seed: ab\nPassword start: 1000000000000000\nPassword length: 0\n", "")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::zero_start("Seed: abcde\nPassword start: 0\nPassword length: 1\n")]
#[case::seed_too_short("Seed: a\nPassword start: 3\nPassword length: 1\n")]
#[case::malformed("Seed: abc1\nPassword start: 1\nPassword length: 1\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
