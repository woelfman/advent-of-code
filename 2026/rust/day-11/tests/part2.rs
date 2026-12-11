use day_11::part2::process;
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
#[case::example(EXAMPLE, "40")]
#[case::bijection("acc = 5 - acc\n", "1")]
#[case::two_ways("acc = 4053 - acc if acc > 2026\n", "2")]
#[case::unreachable("acc = 0 - acc if acc > 0\n", "0")]
#[case::empty("", "1")]
#[case::beyond_i64(
    "acc = acc + 9223372036854775807\nacc = acc + 9223372036854775807\n",
    "1"
)]
#[case::crosses_i64(
    "acc = acc + 9223372036854775807\nacc = acc + -9223372036854775808\n",
    "1"
)]
#[case::guard_never_holds(
    "acc = 0 - acc if acc < -170141183460469231731687303715884105728\n",
    "1"
)]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::i128_overflow(
    "acc = acc + 170141183460469231731687303715884105727\nacc = acc + 170141183460469231731687303715884105727\n"
)]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
