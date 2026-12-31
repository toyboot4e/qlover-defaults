"""Answers with what Plover does in a system of `scripts/systems.py`, for the differential tests.

Usage: python3 plover_oracle.py <system>

It runs Plover from the source `plover` with the plugin of the system. The first line of the output is a JSON object:

- `entries` has each default dictionary by its name, as a list of the strokes of each outline, as bits in steno order,
  and the text. Outlines that are not steno are left out.
- `keyboard` has the keys of the keyboard that press each steno key.

Then it answers each line of strokes, as a JSON list of bits, with a list of the output of each stroke: `["b", 3]`,
`["s", "text"]`, `["c", "combo"]` and `["e", "command"]`. The answer is `null` if Plover raises an error.

As in qlover, undo does nothing without a history, and a stroke that nothing translates is written without digits,
unless it is a number.
"""

import configparser
import importlib
import importlib.abc
import importlib.machinery
import json
import pathlib
import sys
import types

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "scripts"))

from systems import PLOVER, SOURCES, SYSTEMS, implicit_hyphen_keys, load, plover_keymap, system_file  # noqa: E402

sys.path.insert(0, str(PLOVER))


class Dummy:
    """Stands in for any value of a module that Plover imports and translation never uses."""

    def __getattr__(self, name):
        if name.startswith("__"):
            raise AttributeError(name)
        return Dummy()

    def __call__(self, *args, **kwargs):
        return Dummy()

    def __iter__(self):
        return iter(())

    def __bool__(self):
        return False

    def __str__(self):
        return ""

    def __fspath__(self):
        return "/nonexistent"


class DummyModule(types.ModuleType):
    def __getattr__(self, name):
        if name.startswith("__"):
            raise AttributeError(name)
        return Dummy()


class DummyFinder(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    """Imports a dummy for any missing module that is not of Plover."""

    def find_spec(self, fullname, path, target=None):
        if fullname.split(".")[0] in ("plover", "plover_stroke"):
            return None
        return importlib.machinery.ModuleSpec(fullname, self)

    def create_module(self, spec):
        return DummyModule(spec.name)

    def exec_module(self, module):
        pass


sys.meta_path.append(DummyFinder())

from plover import formatting, system  # noqa: E402
from plover.registry import registry  # noqa: E402
from plover.steno import Stroke  # noqa: E402
from plover.steno_dictionary import StenoDictionary  # noqa: E402
from plover.translation import Translator  # noqa: E402
from plover_stroke import BaseStroke  # noqa: E402

setup_cfg = configparser.ConfigParser()
setup_cfg.read(PLOVER / "setup.cfg")
for kind in ("meta", "macro"):
    for line in setup_cfg["options.entry_points"][f"plover.{kind}"].strip().splitlines():
        name, target = (part.strip() for part in line.split("=", 1))
        module, _, attribute = target.partition(":")
        registry.register_plugin(kind, name, getattr(importlib.import_module(module), attribute))


def undo(translator, stroke, cmdline):
    for translation in reversed(translator.get_state().translations):
        translator.untranslate_translation(translation)
        if translation.has_undo():
            return


registry.register_plugin("macro", "undo", undo)

name = sys.argv[1]
definition = load(name)
words = {}
if definition.ORTHOGRAPHY_WORDLIST:
    folders = [SYSTEMS[name].path, PLOVER / "plover" / "assets"]
    path = next(path for folder in folders for path in folder.rglob(definition.ORTHOGRAPHY_WORDLIST))
    fields = path.read_text(encoding="utf-8").split()
    words = dict(zip(fields[::2], map(int, fields[1::2])))
definition.ORTHOGRAPHY_WORDLIST = None
definition.IMPLICIT_HYPHEN_KEYS = implicit_hyphen_keys(definition)
registry.register_plugin("system", name, definition)
system.setup(name)
system.ORTHOGRAPHY_WORDS = words


class Plain(BaseStroke):
    """Stroke that is written without digits."""


Plain.setup(definition.KEYS, set(definition.IMPLICIT_HYPHEN_KEYS))
raw_to_actions = formatting._raw_to_actions


def without_digits(stroke, ctx):
    if not stroke.replace("-", "").isdigit():
        stroke = str(Plain.from_integer(int(Stroke.from_steno(stroke))))
    return raw_to_actions(stroke, ctx)


formatting._raw_to_actions = without_digits


def read(dictionary):
    source, _, path = dictionary.rpartition(":")
    folder = SOURCES / source if source else system_file(name).parent
    return json.loads((folder / path).read_text(encoding="utf-8"))


def strokes_of(outline):
    try:
        return tuple(Stroke.from_steno(s) for s in outline.split("/"))
    except ValueError:
        return None


# Plover needs none of the dictionaries that stand for its digits.
files = [d for d in SYSTEMS[name].dictionaries if d not in ("numbers.json", "digits.json")]
entries = {}
stack = []
for file in files:
    parsed = {}
    for outline, text in read(file).items():
        strokes = strokes_of(outline)
        if strokes is not None:
            parsed[strokes] = text
    entries[file] = [[list(map(int, strokes)), text] for strokes, text in parsed.items()]
    dictionary = StenoDictionary()
    dictionary.update((tuple(s.rtfcre for s in strokes), text) for strokes, text in parsed.items())
    stack.append(dictionary)


class Output:
    def __init__(self):
        self.instructions = []

    def send_backspaces(self, count):
        self.instructions.append(["b", count])

    def send_string(self, text):
        self.instructions.append(["s", text])

    def send_key_combination(self, combo):
        self.instructions.append(["c", combo])

    def send_engine_command(self, command):
        self.instructions.append(["e", command])


def answer(strokes):
    output = Output()
    formatter = formatting.Formatter()
    formatter.set_output(output)
    translator = Translator()
    translator.set_min_undo_length(100)
    translator.add_listener(formatter.format)
    translator.get_dictionary().set_dicts(stack)
    steps = []
    for bits in strokes:
        start = len(output.instructions)
        translator.translate(Stroke.from_integer(bits))
        translator.flush()
        steps.append(output.instructions[start:])
    return steps


print(json.dumps({"entries": entries, "keyboard": plover_keymap(definition, "Keyboard")}), flush=True)
for line in sys.stdin:
    try:
        reply = answer(json.loads(line))
    except Exception as e:
        print(f"{name}: {line.strip()}: {e!r}", file=sys.stderr)
        reply = None
    print(json.dumps(reply), flush=True)
