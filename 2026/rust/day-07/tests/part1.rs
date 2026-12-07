use day_07::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

// #[test_log::test] must stay after the cases or rstest drops all but the first
#[rstest]
#[case::example(EXAMPLE, "10185,13797")]
#[case::direct("SHOVEL is at -3,7", "-3,7")]
#[case::shared_dependency("A is at 0,0\nB is +4,+2 from A\nSHOVEL is between A and B\n", "2,1")]
#[case::redundant_but_consistent("A is at 2,2\nSHOVEL is +1,+0 from A\nSHOVEL is at 3,2\n", "3,2")]
// one description loops back on itself, the other gets there
#[case::one_route_loops("SHOVEL is +1,+1 from B\nB is -1,-1 from SHOVEL\nB is at 0,0\n", "1,1")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::no_shovel("A is at 1,2\n")]
#[case::missing_dependency("SHOVEL is +1,+1 from X\n")]
#[case::cycle("SHOVEL is between A and B\nA is at 0,0\nB is +1,+1 from C\nC is -1,-1 from B\n")]
#[case::half_coordinate("A is at 0,0\nB is at 1,0\nSHOVEL is between A and B\n")]
#[case::contradiction("SHOVEL is at 1,1\nA is at 0,0\nSHOVEL is +2,+2 from A\n")]
#[case::malformed("SHOVEL is near A\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}

#[rstest]
// B's x is past i64::MAX
#[case::huge_coordinate(
    "A is at 9000000000000000000,0\nB is +9000000000000000000,+0 from A\nSHOVEL is between A and B\n"
)]
// each midpoint read before its ends halves the step: 2^-70 doesn't fit
#[case::deep_midpoints(&deep_midpoints(70))]
#[test_log::test]
fn overflow_is_an_error(#[case] input: &str) {
    let err = process(input).unwrap_err();
    assert!(err.to_string().contains("too large"), "{err}");
}

/// `V0 is between A and V1`, `V1 is between A and V2`, …, with the ends
/// `A` and `Vn` fixed last, so the solver carries fractions down to 2^-n.
fn deep_midpoints(n: usize) -> String {
    let mut input: String = (0..n)
        .map(|i| format!("V{} is between A and V{}\n", letters(i), letters(i + 1)))
        .collect();
    input += &format!(
        "A is at 0,0\nV{} is at 1,0\nSHOVEL is +0,+0 from V\n",
        letters(n)
    );
    input
}

/// Location names may only use capitals, so spell indices as A, B, …, BA, …
fn letters(mut i: usize) -> String {
    let mut s = vec![b'A' + (i % 26) as u8];
    while i >= 26 {
        i /= 26;
        s.push(b'A' + (i % 26) as u8);
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

#[rstest]
// all three lines are needed to see the conflict, and all three are labelled
#[case::chain("A is at 0,0\nB is +1,+1 from A\nB is at 5,5\n", &[0, 1, 2])]
// a self-contradicting loop away from the shovel still fails, and only the
// loop's lines are blamed
#[case::unrelated_loop(
    "SHOVEL is at 1,1\nC is +1,+1 from D\nD is +1,+1 from C\n",
    &[1, 2]
)]
#[test_log::test]
fn contradiction_labels_the_lines_involved(#[case] input: &str, #[case] lines: &[usize]) {
    let err = process(input).unwrap_err();
    let starts: Vec<usize> = input
        .lines()
        .scan(0, |at, l| {
            let start = *at;
            *at += l.len() + 1;
            Some(start)
        })
        .collect();
    let labelled: Vec<usize> = err
        .labels()
        .expect("labelled")
        .map(|l| starts.iter().position(|&s| s == l.offset()).unwrap())
        .collect();
    assert_eq!(labelled, lines);
}
