use day_04::part1::process;
use miette::Result;
use rstest::rstest;

const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

#[rstest]
#[case::example(EXAMPLE, "16")]
#[case::full_repeat("rgbrgbrgbr", "3")]
#[case::wildcard_shortens("?rv", "2")]
#[case::five("o??v???y", "5")]
#[case::four("??bg?v??", "4")]
#[case::single_known("??b?????", "1")]
#[case::all_illegible("???", "1")]
#[test_log::test]
fn example(#[case] input: &str, #[case] expected: &str) -> Result<()> {
    assert_eq!(expected, process(input)?);
    Ok(())
}

#[test_log::test]
fn bad_color_is_labelled() {
    let err = process("rgb\nrxb\n").unwrap_err();
    let label = err.labels().expect("labelled").next().unwrap();
    assert_eq!((label.offset(), label.len()), (5, 1));
}
