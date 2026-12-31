"""Writes `harri-numbers.json`, with an entry for each stroke of Harri numbers.

Usage: python3 plugins/harri-numbers/generate.py
"""

import itertools
import json
import pathlib

# Text before and after the number, by the keys of the left hand.
STARTERS = {
    "#": (" ", " "),
    "#KWR": ("{^", "}"),
    "#KHR": ("{^:", "}"),
    "#TWO": ("20", " "),
    "#TPHO": ("19", " "),
    "#PO": ("£", ""),
    "#TKHRA": ("$", ""),
    "#P": ("{^.", " }"),
}
ZEROS = {"": "", "E": "0", "U": "00", "EU": ",000"}
# Chords of the digits 1 to 9 on each half of the right hand. Any other chord is 0.
TENS = ["R", "RB", "B", "FR", "FRPB", "PB", "F", "FP", "P"]
ONES = ["G", "GS", "S", "LG", "LGTS", "TS", "L", "LT", "T"]


def digits(keys, chords):
    """Returns the digit of each chord of four keys, and no digit for none."""
    every = ("".join(c) for count in range(1, 5) for c in itertools.combinations(keys, count))
    return {"": ""} | {c: str(chords.index(c) + 1) if c in chords else "0" for c in every}


entries = {}
for (starter, (before, after)), (thumbs, zeros), (tens, ten), (ones, one) in itertools.product(
    STARTERS.items(), ZEROS.items(), digits("FRPB", TENS).items(), digits("LGTS", ONES).items()
):
    if thumbs or tens or ones:
        hyphen = "" if thumbs or starter[-1] in "AO" else "-"
        entries[starter + hyphen + thumbs + tens + ones] = before + ten + one + zeros + after

path = pathlib.Path(__file__).with_name("harri-numbers.json")
path.write_text(json.dumps(entries, ensure_ascii=False, indent=0) + "\n", encoding="utf-8")
