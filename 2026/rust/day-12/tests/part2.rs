use day_12::part2::process;
use miette::Result;

#[test_log::test]
fn nothing_to_compute() -> Result<()> {
    assert_eq!("deliver everything else", process("")?);
    Ok(())
}
