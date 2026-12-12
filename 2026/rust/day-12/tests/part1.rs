use day_12::Schematic;
use day_12::part1::{WORKSHOP, process};
use miette::Result;
use rstest::rstest;
use std::collections::VecDeque;

const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

// one #[case] per example; add more as the puzzle gives them.
// #[test_log::test] must stay after the cases or rstest drops all but the first
// the puzzle's answer. The example fails the exactness check (see example_small), but the
// middle-door answer still matches it.
#[rstest]
#[case::example(EXAMPLE, "19472200")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[rstest]
#[case::no_expansion(0, Some(40))]
#[case::one(1, None)]
#[case::two(2, None)]
#[test_log::test]
fn example_small(#[case] expansions: usize, #[case] expected: Option<u64>) -> Result<()> {
    let schematic = Schematic::parse(EXAMPLE)?;
    let map = schematic.render(WORKSHOP, expansions)?;
    let brute = brute_crossing(&map);
    if let Some(expected) = expected {
        assert_eq!(Some(expected), brute);
    }
    let crossing = schematic.crossing(WORKSHOP, expansions)?;
    // the example's off-middle doors are usable, yet middle doors still find the shortest path
    assert!(!crossing.exact);
    assert_eq!(brute, crossing.steps);
    Ok(())
}

/// Multi-source BFS over the rendered map, leftmost column to rightmost.
pub fn brute_crossing(map: &[Vec<bool>]) -> Option<u64> {
    let n = map.len();
    let mut dist = vec![vec![None; n]; n];
    let mut queue = VecDeque::new();
    for (r, row) in map.iter().enumerate() {
        if row[0] {
            dist[r][0] = Some(0);
            queue.push_back((r, 0));
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c]?;
        if c == n - 1 {
            return Some(d);
        }
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            if nr < n && nc < n && map[nr][nc] && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    None
}

#[rstest]
#[case::empty("")]
#[case::undefined_room("Room \"T\":\n\nTx\nxT\n\n#.#\n...\n#.#\n")]
#[case::bad_tile("Room \"T\":\n\nT\n\n#.#\n.x.\n#.#\n")]
#[case::off_center_door("Room \"T\":\n\nT\n\n##.\n...\n#.#\n")]
#[case::two_doors("Room \"T\":\n\nT\n\n#..\n...\n#.#\n")]
#[case::not_square("Room \"T\":\n\nT\n\n#.#\n...\n")]
#[case::blank_name("Room \" \":\n\nT\n\n#.#\n...\n#.#\n")]
#[case::no_blank_line("Room \"T\":\n\nT\n#.#\n...\n#.#\n")]
#[test_log::test]
fn rejects(#[case] input: &str) {
    assert!(process(input).is_err());
}
