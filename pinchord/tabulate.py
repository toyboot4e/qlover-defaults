"""Writes the tables of Pinchord's Python dictionary, and what Pinchord's code looks up, as JSON.

Usage: python3 -I tabulate.py <checkout of pinchord> <pinchord.banks> <lookups.json> [<number of lookups>]
"""

import importlib.util
import json
import pathlib
import random
import sys
import types

KEYS = "#+TSPWHR&AOIU^LRPKFST*es"
LEFT, VOWELS = 9, 14


class Stroke(int):
    """Stand-in for `plover.steno.Stroke` with the keys of Pinchord Beta 31."""

    def __new__(cls, keys=0):
        return super().__new__(cls, parse(keys) if isinstance(keys, str) else keys)

    from_steno = classmethod(lambda cls, steno: cls(steno))
    __and__ = lambda self, other: Stroke(int(self) & int(other))
    __or__ = lambda self, other: Stroke(int(self) | int(other))
    __sub__ = lambda self, other: Stroke(int(self) & ~int(other))

    def indices(self):
        return [i for i in range(len(KEYS)) if self >> i & 1]

    def keys(self):
        return tuple(
            KEYS[i] + "-" if i < LEFT else KEYS[i] if i < VOWELS else "-" + KEYS[i]
            for i in self.indices()
        )

    @property
    def rtfcre(self):
        indices = self.indices()
        right = [i for i in indices if i >= VOWELS]
        vowels = [i for i in indices if LEFT <= i < VOWELS]
        text = "".join(KEYS[i] for i in indices if i < VOWELS)
        hyphen = "-" if right and not vowels else ""
        return text + hyphen + "".join(KEYS[i] for i in right)


def parse(steno):
    mask = at = 0
    for key in steno:
        if key == "-":
            at = max(at, VOWELS)
            continue
        at = KEYS.index(key, at) + 1
        mask |= 1 << (at - 1)
    return mask


def load(path):
    spec = importlib.util.spec_from_file_location("module", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main(checkout, banks_path, lookups_path, count="400"):
    package = pathlib.Path(checkout) / "plover_pinchord_31"
    sys.modules["plover"] = types.ModuleType("plover")
    sys.modules["plover.steno"] = types.ModuleType("plover.steno")
    sys.modules["plover.steno"].Stroke = Stroke
    hooks = load(package / "hooks.py")
    speller = load(package / "dictionaries" / "pinchord-31-v6.py")
    files = [
        json.loads((package / "dictionaries" / name).read_text())
        for name in ["pinchord-31-v6.json", "pinchord-mods-31-v6.json"]
    ]

    keys = {
        "initials": "T- S- P- W- H- R- &-",
        "vowels": "A O I U ^",
        "finals": "-L -R -P -K -F -S -T -*",
    }
    banks = [
        {
            "keys": keys[bank],
            "outputs": {
                ("-" if bank == "finals" else "") + chord: text
                for chord, text in speller.DICT[bank].items()
                if chord != "-"
            },
        }
        for bank in speller.BANKS
    ]
    write(banks_path, banks)

    def original(outline):
        for file in files:
            if outline[0] in file:
                return file[outline[0]]
        try:
            return speller.lookup(outline)
        except KeyError:
            return None

    rng = random.Random(0)
    listed = [Stroke(steno) for steno in rng.sample(sorted(files[1]), int(count) // 4)]
    strokes = [Stroke(rng.randrange(1, 1 << len(KEYS))) for _ in range(int(count) // 2)]
    # Chords with few keys, and entries with other affix keys.
    strokes += [Stroke(rng.choice(strokes) & rng.randrange(1 << 24)) for _ in listed]
    strokes += [Stroke(s ^ rng.choice([0, 0, 1, 2, 1 << 22, 1 << 23])) for s in listed]
    strokes += [Stroke(k) for k in ["#", "+", "#+", "-e", "-s", "-es", "#-s", "+-es"]]
    found = {s.rtfcre: hooks.lookup(original, (s.rtfcre,)) for s in strokes if s}
    write(
        lookups_path,
        {s: t for s, t in found.items() if t is not None and not t.startswith("=")},
    )


def write(path, value):
    text = json.dumps(value, ensure_ascii=False, indent=1)
    pathlib.Path(path).write_text(text + "\n")


main(*sys.argv[1:])
