use day_06::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

#[rstest]
#[case::example(EXAMPLE, "6")]
#[case::single_light("42-", "42")]
// 1-2-3 / 4-5-6 / 7-8-9, listed redundantly in both directions
#[case::both_directions(
    "1-2,4\n2-1,3,5\n3-2,6\n4-1,5,7\n5-2,4,6,8\n6-3,5,9\n7-4,8\n8-5,7,9\n9-6,8\n",
    "5"
)]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::even_side("1-2,3\n4-2,3\n")]
#[case::not_square("1-2\n2-3\n")]
#[case::not_a_grid("1-2,3,4,5,6,7,8,9\n")]
// 9 lights, 4 two-wire corners, but 6-9 are a separate cluster
#[case::disconnected("6-7,8,9\n7-8,9\n8-9\n1-2,5\n3-4,5\n5-2,4\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}

#[rstest]
#[case::bad_id("7-8\n6-x,8\n", (6, 1))]
#[case::padded_id("5-7,  x\n", (6, 1))]
// the empty field is at the very end, so the label falls back to the comma
#[case::empty_last_field("5-7,", (3, 1))]
#[test_log::test]
fn bad_id_is_labelled(#[case] input: &str, #[case] span: (usize, usize)) {
    let err = process(input).unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), span);
}
