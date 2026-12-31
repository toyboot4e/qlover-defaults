"""Compares plugins/english/system.toml with Plover's English Stenotype system.

It reads the source `plover` that `qlover plugin fetch` gets, or another checkout in `PLOVER_SRC`. The module of the
system is read on its own, without importing Plover.
"""

import os
import pathlib
import re
import runpy
import tomllib

root = pathlib.Path(__file__).parent.parent
source = os.environ.get("PLOVER_SRC", root / "sources" / "plover")
path = pathlib.Path(source, "plover", "system", "english_stenotype.py")
plover = runpy.run_path(str(path))
systems = {
    name: tomllib.loads((root / "plugins" / name / "system.toml").read_text(encoding="utf-8"))
    for name in ["english", "lapwing", "pinchord"]
}
english = systems["english"]


def keymap(entries):
    names = lambda keys: {keys} if isinstance(keys, str) else set(keys)
    return {key: names(keys) for key, keys in entries.items() if key != "no-op" and names(keys)}


def check(what, ours, theirs):
    assert ours == theirs, f"{what}: {ours!r} is {theirs!r} in Plover"


check("keys", english["keys"].split(), list(plover["KEYS"]))
check("implicit hyphen keys", set(english["implicit_hyphen_keys"].split()), set(plover["IMPLICIT_HYPHEN_KEYS"]))
check("suffix keys", english["suffix_keys"], list(plover["SUFFIX_KEYS"]))
check("undo stroke", english["undo_stroke"], plover["UNDO_STROKE_STENO"])
check("keymap", keymap(english["keymaps"]["plover_hid"]), keymap(plover["KEYMAPS"]["Plover HID"]))

orthography = english["orthography"]
check("aliases", orthography["aliases"], dict(plover["ORTHOGRAPHY_RULES_ALIASES"]))
check("word list", orthography["word_list"], plover["ORTHOGRAPHY_WORDLIST"])
check("number of rules", len(orthography["rules"]), len(plover["ORTHOGRAPHY_RULES"]))
rewritten = []
for (pattern, replacement), (their_pattern, theirs) in zip(orthography["rules"], plover["ORTHOGRAPHY_RULES"]):
    check(f"replacement of {their_pattern}", replacement, re.sub(r"\\(\d)", r"${\1}", theirs))
    if pattern != their_pattern:
        rewritten.append(their_pattern)
# The `regex` crate has no lookbehind, so the one rule with it is spelled out.
assert len(rewritten) == 1 and "(?<" in rewritten[0], rewritten

for name in ["lapwing", "pinchord"]:
    assert systems[name]["orthography"] == orthography, f"{name} spells unlike English"
print("english matches Plover")
