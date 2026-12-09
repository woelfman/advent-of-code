use day_09::part2::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

const LARGER: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "662985")]
#[case::larger(LARGER, "2663193")]
#[case::undamaged("F-7\n|#|\nL-J\n", "50104")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
// two separate loops
#[case::two_loops("F7F7\nLJLJ\n")]
// the 2x2 in the middle can't join the outer ring
#[case::odd_cell("...\n...\n...\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
