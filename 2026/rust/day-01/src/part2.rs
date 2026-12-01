use crate::{counts_by_frequency, product_of_first_three};
use miette::Result;

/// Multiply together the three IDs that appear least often.
pub fn process(input: &str) -> Result<String> {
    let by_count = counts_by_frequency(input)?;
    Ok(product_of_first_three(by_count.iter().rev()).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_process() -> Result<()> {
        assert_eq!("193050", process(TEST)?);
        Ok(())
    }
}
