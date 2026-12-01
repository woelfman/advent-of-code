"""Advent of Code __YEAR__ - Day __DAY__"""

import sys
import time
from pathlib import Path

INPUT_FILE = Path(__file__).resolve().parent.parent / "input" / "__DAY__.txt"


def part1(text: str) -> int:
    raise NotImplementedError("day __DAY__ part 1")


def part2(text: str) -> int:
    raise NotImplementedError("day __DAY__ part 2")


TEST = """\
"""


def test_part1():
    assert part1(TEST) == 0


def test_part2():
    assert part2(TEST) == 0


if __name__ == "__main__":
    text = INPUT_FILE.read_text()
    print("Advent of Code __YEAR__ - Day __DAY__")
    for name, fn in (("Part 1", part1), ("Part 2", part2)):
        start = time.perf_counter()
        result = fn(text)
        ms = (time.perf_counter() - start) * 1000
        print(f"=== {name} ===\nResult = {result}  ({ms:.2f} ms)", file=sys.stdout)
