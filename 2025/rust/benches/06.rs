//! `just bench 06` (or `cargo bench --bench 06`)

#[allow(dead_code, unused_imports)]
#[path = "../src/bin/06.rs"]
mod day;

use divan::{Bencher, black_box};
use std::io::BufReader;

// Read at runtime so the bench still compiles when the input is missing.
const INPUT_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../input/06.txt");

fn input() -> String {
    std::fs::read_to_string(INPUT_FILE)
        .unwrap_or_else(|e| panic!("{INPUT_FILE}: {e} (run `just get-input 06`)"))
}

fn main() {
    divan::main();
}

#[divan::bench]
fn part1(b: Bencher) {
    let input = input();
    b.bench(|| day::part1(BufReader::new(black_box(input.as_bytes()))).unwrap());
}

#[divan::bench]
fn part2(b: Bencher) {
    let input = input();
    b.bench(|| day::part2(BufReader::new(black_box(input.as_bytes()))).unwrap());
}
