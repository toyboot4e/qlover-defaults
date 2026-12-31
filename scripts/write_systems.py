"""Writes the system files of `systems.py`.

Usage: python3 scripts/write_systems.py [--check]

`--check` writes nothing, and fails if a file differs.

It needs the sources that `qlover plugin fetch .` gets.
"""

import json
import re
import sys
import tomllib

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
    """Yields the orthography rules in the syntax of the `regex` crate, without backreferences."""
    for pattern, replacement in module.ORTHOGRAPHY_RULES:
        replacement = re.sub(r"\\(\d)", r"${\1}", replacement)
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
    implicit = [key for key in module.KEYS if key in module.IMPLICIT_HYPHEN_KEYS]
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


def keyboard_toml():
    lines = [
        "#:schema https://raw.githubusercontent.com/toyboot4e/qlover/main/schema/config.json",
        "# Keymaps of the keyboard as in the Plover plugins, where they differ from what qlover makes of the system files,",
        "# which have no keymap of the keyboard. Copy those of a system into `config.toml`.",
        "#",
        "# Written by `scripts/write_systems.py`.",
    ]
    for name in SYSTEMS:
        if changes := systems.keyboard_changes(name, systems.load(name)):
            lines += ["", f"[keymap.{name}.keyboard]"]
            lines += [f"{table_key(k)} = {array(v)}" for k, v in changes.items()]
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    files = [(system_file(name), system_toml(name, systems.load(name))) for name in SYSTEMS]
    files.append((ROOT / "keyboard.toml", keyboard_toml()))
    for path, text in files:
        if sys.argv[1:] == ["--check"]:
            current = tomllib.loads(path.read_text(encoding="utf-8"))
            assert current == tomllib.loads(text), f"{path} differs from the Plover plugin"
        else:
            path.parent.mkdir(exist_ok=True)
            path.write_text(text, encoding="utf-8")
