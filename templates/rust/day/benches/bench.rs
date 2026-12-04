//! `just bench __DAY__ [part1|part2]`
use day___DAY__::{part1, part2};

#[path = "../src/bin/input.rs"]
mod input;

fn main() {
    divan::main();
}

#[divan::bench]
fn part1(b: divan::Bencher) {
    let input = input::read().unwrap();
    b.bench(|| part1::process(divan::black_box(&input)).unwrap());
}

#[divan::bench]
fn part2(b: divan::Bencher) {
    let input = input::read().unwrap();
    b.bench(|| part2::process(divan::black_box(&input)).unwrap());
}
