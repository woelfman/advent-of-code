pub fn start_day(day: &str) {
    println!("Advent of Code __YEAR__ - Day {:0>2}", day);
}

// Additional common functions

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        start_day("01");
    }
}
