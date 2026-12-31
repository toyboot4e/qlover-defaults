"""Writes the system files of `systems.py`, and the dictionaries with digits that qlover reads only for English.

Usage: python3 scripts/write_systems.py [--check]

`--check` writes nothing, and fails if a file differs.

It needs the module `plover_stroke`, and every source of `plugin.toml`, also the optional ones.
"""

import itertools
import json
import re
import sys
import tomllib

from plover_stroke import BaseStroke

import systems
from systems import ROOT, SYSTEMS, system_file

ENGLISH_DIGITS = dict(
    zip("S- T- P- H- A- O- -F -P -L -T".split(), "1- 2- 3- 4- 5- 0- -6 -7 -8 -9".split())
)
SCHEMA = "https://raw.githubusercontent.com/toyboot4e/qlover/main/schema/system-1.json"
CONSONANTS = re.compile(r"\(\[([a-z]+)\]\)\\2")


def quote(text):
    return f"'{text}'" if "'" not in text else json.dumps(text, ensure_ascii=False)


def table_key(key):
    return key if re.fullmatch(r"[A-Za-z0-9_-]+", key) else json.dumps(key, ensure_ascii=False)


def array(items):
    return "[" + ", ".join(json.dumps(i, ensure_ascii=False) for i in items) + "]"


def rules_of(module):
    """Yields the orthography rules in the syntax of the `regex` crate, without lookbehinds and backreferences."""
    for pattern, replacement in module.ORTHOGRAPHY_RULES:
        replacement = re.sub(r"\\(\d)", r"${\1}", replacement)
        pattern = pattern.replace(
            "(.*(?:oa|ea|i|ee|oo|au|ou|l|n|(?<![gin]a)r|t)ch)",
            "((?:.*(?:oa|ea|i|ee|oo|au|ou|l|n|t)|(?:.*[^a])?r|(?:.*[^gin])?ar)ch)",
        )
        # A doubled consonant is a rule for each one.
        doubled = CONSONANTS.search(pattern)
        for c in doubled[1] if doubled else [None]:
            yield (CONSONANTS.sub(f"({c}){c}", pattern) if c else pattern), replacement


def english_orthography():
    text = (ROOT / "english" / "system.toml").read_text(encoding="utf-8")
    return re.search(r"^\[orthography\]\n.*?^\]\n", text, re.M | re.S)[0]


def orthography(name, module):
    from plover.system import english_stenotype

    lines = []
    if module.ORTHOGRAPHY_RULES == english_stenotype.ORTHOGRAPHY_RULES:
        lines.append(english_orthography().rstrip("\n"))
    elif module.ORTHOGRAPHY_RULES:
        lines += ["[orthography]", "rules = ["]
        lines += [f"  [{quote(p)}, {quote(r)}]," for p, r in rules_of(module)]
        lines.append("]")
    if module.ORTHOGRAPHY_RULES and module.ORTHOGRAPHY_RULES_ALIASES:
        aliases = module.ORTHOGRAPHY_RULES_ALIASES.items()
        lines.append("aliases = { " + ", ".join(f"{k} = {json.dumps(v)}" for k, v in aliases) + " }")
    if SYSTEMS[name].word_list:
        lines.append(f"word_list = {json.dumps(SYSTEMS[name].word_list)}")
    return "\n".join(lines)


def system_toml(name, module):
    system = SYSTEMS[name]
    implicit = systems.implicit_hyphen_keys(module)
    lines = [
        f"#:schema {SCHEMA}",
        "# Written by `scripts/write_systems.py` from the Plover plugin.",
        "",
        "format = 1",
        f"name = {json.dumps(system.title)}",
        f"version = {json.dumps(system.version)}",
        "",
        f'keys = {json.dumps(" ".join(module.KEYS), ensure_ascii=False)}',
    ]
    if implicit:
        lines.append(f'implicit_hyphen_keys = {json.dumps(" ".join(implicit), ensure_ascii=False)}')
    if module.UNDO_STROKE_STENO:
        lines.append(f"undo_stroke = {json.dumps(module.UNDO_STROKE_STENO, ensure_ascii=False)}")
    if module.SUFFIX_KEYS:
        lines.append(f"suffix_keys = {array(module.SUFFIX_KEYS)}")
    lines += ["", "[keymaps.plover_hid]"]
    lines += [f"{table_key(k)} = {array(v)}" for k, v in systems.hid_keymap(name, module).items()]
    if changes := systems.keyboard_changes(name, module):
        lines += ["", "[keymaps.keyboard]"]
        lines += [f"{table_key(k)} = {array(v)}" for k, v in changes.items()]
    if spelling := orthography(name, module):
        lines += ["", spelling]
    dictionaries = list(system.dictionaries)
    if module.NUMBERS == ENGLISH_DIGITS:
        dictionaries.append("builtin:numbers")
    if dictionaries:
        lines += ["", "[dictionaries]", "default = ["]
        lines += [f"  {json.dumps(d, ensure_ascii=False)}," for d in dictionaries]
        lines.append("]")
    return "\n".join(lines) + "\n"


def number_entries(module, plain):
    """Yields the strokes of digits, as Plover writes them when no dictionary has them."""
    keys = list(module.NUMBERS)
    for count in range(1, len(keys) + 1):
        for chord in itertools.combinations(keys, count):
            stroke = BaseStroke([module.NUMBER_KEY, *chord])
            yield str(plain([module.NUMBER_KEY, *chord])), str(stroke).replace("-", "")


def dictionary_json(entries):
    return json.dumps(dict(sorted(entries)), ensure_ascii=False, indent=0, separators=(",", ": ")) + "\n"


def digit_entries(name, plain):
    """Yields the entries with digits of the dictionaries, with the keys in place of the digits."""
    for dictionary in SYSTEMS[name].dictionaries:
        source, _, path = dictionary.rpartition(":")
        if not source:
            continue
        text = (systems.SOURCES / source / path).read_text(encoding="utf-8")
        for outline, translation in json.loads(text).items():
            if any(c.isdigit() for c in outline):
                try:
                    strokes = [BaseStroke.from_steno(s) for s in outline.split("/")]
                except ValueError:
                    # Plover never finds an outline that is not steno either.
                    continue
                yield "/".join(str(plain.from_integer(int(s))) for s in strokes), translation


def michela_words():
    """Returns the word list with ranks from 0 up, as qlover reads none below."""
    path = systems.SOURCES / "michela" / "plover_michela" / "assets" / "italian_words.txt"
    words = [line.split() for line in path.read_text(encoding="utf-8").splitlines()]
    ranks = {rank: i for i, rank in enumerate(sorted({int(rank) for _, rank in words}))}
    return "".join(f"{word} {ranks[int(rank)]}\n" for word, rank in words)


def files_of(name):
    """Yields the path and the text of each file of a system."""
    module = systems.load(name)
    path = system_file(name)
    yield path, system_toml(name, module)
    if name == "michela":
        yield path.parent / "italian_words.txt", michela_words()

    # The same keys without numbers write `#S` and not `1`.
    class Plain(BaseStroke):
        pass

    implicit = set(systems.implicit_hyphen_keys(module))
    if "numbers.json" in SYSTEMS[name].dictionaries or "digits.json" in SYSTEMS[name].dictionaries:
        Plain.setup(module.KEYS, implicit)
        BaseStroke.setup(module.KEYS, implicit, module.NUMBER_KEY, module.NUMBERS)
    if "numbers.json" in SYSTEMS[name].dictionaries:
        yield path.parent / "numbers.json", dictionary_json(number_entries(module, Plain))
    if "digits.json" in SYSTEMS[name].dictionaries:
        yield path.parent / "digits.json", dictionary_json(digit_entries(name, Plain))


def parsed(path, text):
    """Returns what a file has, whatever its format."""
    return {".toml": tomllib.loads, ".json": json.loads}.get(path.suffix, str)(text)


if __name__ == "__main__":
    files = [file for name in SYSTEMS for file in files_of(name)]
    for path, text in files:
        if sys.argv[1:] == ["--check"]:
            current = parsed(path, path.read_text(encoding="utf-8"))
            assert current == parsed(path, text), f"{path} differs from the Plover plugin"
        else:
            path.parent.mkdir(exist_ok=True)
            path.write_text(text, encoding="utf-8")
