use day_07::part2::process;
use miette::Result;
use rstest::rstest;

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::forward("A is at 5,5\nX is -1,+2 from A\n", "4,7")]
// X is only reachable by running an offset backwards
#[case::reverse_offset("A is at 5,5\nA is +1,+1 from X\n", "4,4")]
// the midpoint and one end give the other end
#[case::reverse_between("M is at 3,3\nA is at 1,0\nM is between A and X\n", "5,6")]
// chains both: B from M and A, then X from B
#[case::chained(
    "M is at 0,0\nA is at -2,-2\nM is between B and A\nB is +3,+0 from X\n",
    "-1,2"
)]
// no single instruction has only one unknown: X + Y = 0 and Y - X = (2,4)
#[case::simultaneous("A is at 0,0\nA is between X and Y\nY is +2,+4 from X\n", "-1,-2")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::unreachable("A is at 0,0\nX is between B and C\n")]
// X is tied to Y, but nothing fixes Y
#[case::underdetermined("A is at 0,0\nX is +1,+1 from Y\n")]
#[case::contradiction("A is at 0,0\nX is at 1,1\nA is +0,+0 from X\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
