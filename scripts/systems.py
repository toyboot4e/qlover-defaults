"""Where the Plover plugins of the systems are, and what their system files take from them.

`write_systems.py` writes the system files from this list, and `tests/plover_oracle.py` runs the plugins in Plover.
"""

import dataclasses
import importlib
import pathlib
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCES = ROOT / "sources"
PLOVER = SOURCES / "plover"

@dataclasses.dataclass(frozen=True)
class System:
    """System of a Plover plugin."""

    # Name in Plover.
    title: str
    version: str
    # Module with the definition, and the folder that it is imported from.
    module: str
    path: pathlib.Path
    # Dictionaries in the order of precedence, as the system file names them.
    dictionaries: tuple[str, ...] = ()
    word_list: str | None = None
    # Keymap of Plover that the one of Plover HID follows.
    machine: str = "Gemini PR"


def under(source, folder, *names):
    return tuple(f"{source}:{folder}/{name}" for name in names)


SYSTEMS = {
    "palantype": System(
        "Possum Palantype",
        "0.7.0",
        "plover_palantype.system",
        SOURCES / "palantype",
        under("palantype", "plover_palantype/dictionaries", "palan_sample.json"),
    ),
    "polish-pss": System(
        "PSS",
        "1.0.4",
        "polish_pss_system",
        ROOT / "tests",
        (
            "pss-plover.json",
            "pss-interpunkcja.json",
            "pss-komputer.json",
            "pss-wrostki.json",
            "pss-przedrostki-bazowe.json",
            "pss-przyrostki-bazowe.json",
            "pss-rdzenie-bazowe.json",
        ),
    ),
    "regenpfeifer": System(
        "Regenpfeifer",
        "1.2.0",
        "plover_regenpfeifer.system",
        SOURCES / "regenpfeifer",
        under(
            "regenpfeifer",
            "plover_regenpfeifer/dictionaries",
            "commands.json",
            "punctuation.json",
            "fingerspelling.json",
            "suffixes.json",
            "interjections.json",
            "regenpfeifer_main.json",
        ),
        machine="Plover HID",
    ),
    "vipe": System(
        "Vipe Norwegian steno",
        "1.2.9",
        "plover_vipe.system",
        SOURCES / "vipe",
        under(
            "vipe", "plover_vipe/dictionaries", "vipe_hoved-ordbok.json", "vipe_commands.json"
        ),
        word_list="vipe:plover_vipe/dictionaries/norske_ord.txt",
    ),
}


def system_file(name):
    """Returns the path of a system file."""
    return ROOT / name / "system.toml"


def load(name):
    """Imports the module of a system from its plugin.

    Many import English Stenotype from Plover. Unless Plover is imported already, its packages are empty ones here, as
    the real ones need more modules.
    """
    for package in ["plover", "plover.system"]:
        if package not in sys.modules:
            module = sys.modules[package] = types.ModuleType(package)
            module.__path__ = [str(PLOVER.joinpath(*package.split(".")))]
    path = str(SYSTEMS[name].path)
    if path not in sys.path:
        sys.path.insert(0, path)
    return importlib.import_module(SYSTEMS[name].module)


# Plover HID key that each key of the keyboard stands for in qlover.
PLACES = dict(
    zip(
        "1234567890-=qwertyuiop[asdfghjkl;'cvnm",
        "#1 #2 #3 #4 #5 #6 #7 #8 #9 #A #B #C S1- T- P- H- *1 *3 -F -P -L -T -D "
        "S2- K- W- R- *2 *4 -R -B -G -S -Z A- O- -E -U".split(),
    )
)
HID = {*PLACES.values(), *(f"X{i}" for i in range(1, 27))}

def names(keys):
    return (keys,) if isinstance(keys, str) else tuple(keys)


def plover_keymap(module, machine):
    """Returns the keys of a machine that press each steno key in Plover, where the last of two steno keys wins."""
    keymap = module.KEYMAPS.get(machine, {})
    pressed = {k: key for key in module.KEYS for k in names(keymap.get(key, ()))}
    keys = {key: tuple(k for k in names(keymap.get(key, ())) if pressed[k] == key) for key in module.KEYS}
    return {key: ks for key, ks in keys.items() if ks}


def hid_keymap(name, module):
    """Returns the Plover HID keys that press each steno key, by the keymap of another machine if need be."""
    keys = plover_keymap(module, SYSTEMS[name].machine)
    hid = {key: tuple(k for k in ks if k in HID) for key, ks in keys.items()}
    return {key: ks for key, ks in hid.items() if ks}


def keyboard_changes(name, module):
    """Returns the steno keys that other keys of the keyboard press in Plover than in qlover by default."""
    if "Keyboard" not in module.KEYMAPS:
        return {}
    keys = plover_keymap(module, "Keyboard")
    hid = hid_keymap(name, module)
    place = {h: k for k, h in PLACES.items()}
    default = {key: {place[h] for h in hs if h in place} for key, hs in hid.items()}
    changed = [key for key in module.KEYS if set(keys.get(key, ())) != default.get(key, set())]
    return {key: keys.get(key, ()) for key in changed}
