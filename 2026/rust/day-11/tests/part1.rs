use day_11::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

// one #[case] per example; add more as the puzzle gives them.
// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "3545")]
#[case::trailing_space("acc = acc + 1 \t\nacc = acc + 2 \n", "2029")]
#[case::beyond_i64(
    "acc = acc + 9223372036854775807\nacc = acc + 9223372036854775807\n",
    "18446744073709553640"
)]
#[case::add("acc = acc + -3\n", "2023")]
#[case::guard_skips("acc = 1 - acc if acc < 2026\n", "2026")]
#[case::guard_runs("acc = 1 - acc if acc > 2025\n", "-2025")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::bad_op("acc = acc * 2\n")]
#[case::bad_cond("acc = acc + 1 if acc == 3\n")]
#[case::trailing_junk("acc = acc + 1 junk\n")]
#[case::i128_overflow("acc = acc + 170141183460469231731687303715884105727\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
