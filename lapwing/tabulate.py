"""Writes the entries of the Python dictionaries of plover-lapwing-aio as Plover JSON.

Usage: python3 -I tabulate.py <plover_lapwing/dictionaries> <output directory>
"""

import importlib.util
import json
import pathlib
import sys

LEFT, MIDDLE, RIGHT = "#STKPWHR", "AO*EU", "FRPBLGTSDZ"


def load(source, name):
    spec = importlib.util.spec_from_file_location(
        name.replace("-", "_"), source / f"{name}.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def subsets(keys):
    return [
        "".join(k for i, k in enumerate(keys) if bits >> i & 1)
        for bits in range(1 << len(keys))
    ]


def strokes():
    for left in subsets(LEFT):
        for middle in subsets(MIDDLE):
            for right in subsets(RIGHT):
                hyphen = "-" if right and not middle else ""
                if stroke := left + middle + hyphen + right:
                    yield stroke


def lookup(module, outline):
    # Some dictionaries raise errors other than `KeyError` for strokes that they lack.
    try:
        return module.lookup(outline)
    except Exception:
        return None


def tables(source):
    for name in ["jeff-phrasing", "emily-symbols", "emily-modifiers"]:
        module = load(source, name)
        yield name, ((stroke, lookup(module, (stroke,))) for stroke in strokes())
    name = "abby-left-hand-modifiers"
    module = load(source, name)
    seconds = [*module.keys, "SKPH"]
    outlines = [
        outline
        for first in module.modifiers
        for outline in [(first,), *((first, second) for second in seconds)]
    ]
    yield name, (("/".join(o), lookup(module, o)) for o in outlines)


if __name__ == "__main__":
    source, target = map(pathlib.Path, sys.argv[1:])
    for name, entries in tables(source):
        table = {outline: text for outline, text in entries if text is not None}
        text = json.dumps(table, ensure_ascii=False, indent=0) + "\n"
        (target / f"{name}.json").write_text(text)
        print(name, len(table))
