use day_06::part2::process_with;
use glam::I64Vec2;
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

const EXAMPLE_ANCHORS: [(u64, I64Vec2); 3] = [
    (1, I64Vec2::new(11, 20)),
    (2, I64Vec2::new(10, 22)),
    (3, I64Vec2::new(12, 20)),
];

#[rstest]
#[case::example(7, "12,22")]
#[case::anchor_stays_put(2, "10,22")]
#[case::center(6, "11,21")]
#[test_log::test]
fn example(#[case] target: u64, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process_with(EXAMPLE, &EXAMPLE_ANCHORS, target)?);
    Ok(())
}

#[rstest]
// 1 and 3 are only one wire apart, not two
#[case::anchors_too_far([(1, (0, 0)), (3, (2, 0))])]
// two anchors in a line leave a mirror image unresolved
#[case::ambiguous([(1, (0, 0)), (3, (1, 0))])]
#[test_log::test]
fn rejects(#[case] anchors: [(u64, (i64, i64)); 2]) {
    let anchors = anchors.map(|(id, at)| (id, I64Vec2::from(at)));
    assert!(process_with(EXAMPLE, &anchors, 7).is_err());
}

#[test_log::test]
fn unknown_light() {
    assert!(process_with(EXAMPLE, &EXAMPLE_ANCHORS, 2026).is_err());
}
