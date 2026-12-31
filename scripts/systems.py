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
    # Keymap of Plover that the one of Plover HID follows. That of `Keyboard` goes by the places of the keys.
    machine: str = "Gemini PR"


def under(source, folder, *names):
    return tuple(f"{source}:{folder}/{name}" for name in names)


SYSTEMS = {
    "maajik": System(
        "MaaJik",
        "1.0.0",
        "maajik.system",
        SOURCES / "maajik",
        under(
            "maajik",
            "maajik/dictionaries",
            "commands.json",
            "punctuation.json",
            "briefs.json",
            "cangjie.json",
            "base.json",
        )
        + ("numbers.json",),
    ),
    "michela": System(
        "Michela",
        "2.0.0",
        "plover_michela.system",
        SOURCES / "michela",
        under(
            "michela",
            "plover_michela/assets",
            "michela_punteggiaturacomandi.json",
            "michela_numeri.json",
            "michela_sillabico.json",
            "michela_principale.json",
        ),
        word_list="italian_words.txt",
        machine="Keyboard",
    ),
    "midi4text": System(
        "Midi4Text",
        "0.0.5",
        "plover_midi4text.system",
        SOURCES / "midi4text",
        under(
            "midi4text", "plover_midi4text/dictionaries", "midi4text_briefs.json", "midi4text_main.json"
        ),
        machine="Michela",
    ),
    "palantype": System(
        "Possum Palantype",
        "0.7.0",
        "plover_palantype.system",
        SOURCES / "palantype",
        under("palantype", "plover_palantype/dictionaries", "palan_sample.json"),
    ),
    "palantype-german": System(
        "Possum Palantype German",
        "0.0.25",
        "plover_palantype_german.system",
        SOURCES / "palantype-german",
        under(
            "palantype-german",
            "plover_palantype_german/dictionaries",
            "palan_de_user.json",
            "palan_spelling.json",
            "palan_numbers.json",
            "palantype_de.json",
        ),
    ),
    "phenrsteno": System(
        "Phenrsteno",
        "0.2.3",
        "plover_phenrsteno",
        SOURCES / "phenrsteno" / "plugin",
        under(
            "phenrsteno", "json", "commands.json", "punctuation.json", "verbatim.json", "vocabulary.json"
        )
        + ("digits.json", "numbers.json"),
        word_list="american_english_words.txt",
        machine="Keyboard",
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
    "russian-trillo": System(
        "Russian Trillo",
        "0.0.2",
        "plover_russian_trillo.system",
        SOURCES / "russian-trillo",
        under(
            "russian-trillo",
            "plover_russian_trillo/dictionaries",
            "trillo_suffixes.json",
            "trillo_prefixes.json",
            "trillo_roots.json",
        ),
        machine="Treal",
    ),
    "spanish-eo": System(
        "Spanish System (eo variant)",
        "0.3.0",
        "plover_spanish_system_eo_variant.system",
        SOURCES / "spanish-eo",
        under(
            "spanish-eo",
            "plover_spanish_system_eo_variant/dictionaries",
            "spanish_eo_10_articles.json",
            "spanish_eo_20_main.json",
        ),
    ),
    "stenobee": System(
        "StenoBee",
        "0.8.24",
        "stenobee",
        SOURCES / "stenobee",
        under(
            "stenobee",
            "stenobee/assets",
            "StenoBee-Core.json",
            "StenoBee-Common.json",
            "StenoBee-Proper-Nouns.json",
            "StenoBee-Alt_Ergo_Numbers.json",
            "StenoBee-Symbols&Spelling.json",
            "StenoBee-Modifiers.json",
            "StenoBeeNiche-Mathematics-[MSHTC].json",
            "StenoBeeNiche-Pokemon-[KPMN].json",
            "StenoBeeNiche-Emoji-[MJ].json",
            "StenoBeeNiche-Minecraft-[MTCNRF].json",
            "StenoBeeNiche-Mineral-[MLNR].json",
            "StenoBeeNiche-Chemistry-[MSHTCR].json",
            "StenoBeeNiche-Music&Instruments-[MSTCNRD].json",
            "StenoBeeNiche-ModeSetSpace-[PMSTCD].json",
        ),
        machine="Keyboard",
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
    return ROOT / "plugins" / name / "system.toml"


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


def implicit_hyphen_keys(module):
    """Returns the keys that need no hyphen, in steno order.

    Plover refuses some plugins today, which list digits too, or keys that are not in a row. Of these, the longest row
    is taken.
    """
    rows = [[]]
    for key in module.KEYS:
        if key in module.IMPLICIT_HYPHEN_KEYS:
            rows[-1].append(key)
        elif rows[-1]:
            rows.append([])
    return max(rows, key=len)


# Plover HID key that each key of the keyboard stands for in qlover.
PLACES = dict(
    zip(
        "1234567890-=qwertyuiop[asdfghjkl;'cvnm",
        "#1 #2 #3 #4 #5 #6 #7 #8 #9 #A #B #C S1- T- P- H- *1 *3 -F -P -L -T -D "
        "S2- K- W- R- *2 *4 -R -B -G -S -Z A- O- -E -U".split(),
    )
)
HID = {*PLACES.values(), *(f"X{i}" for i in range(1, 27))}

# Keys of a Treal machine that Plover HID has under other names.
RENAMED = {
    "Treal": {"X1-": ("X1",), "X2-": ("X2",)},
}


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
    machine = SYSTEMS[name].machine
    if machine == "Michela":
        # The keys of the MIDI keyboard have no place on other machines, but the letters are those of Michela.
        michela = plover_keymap(load("michela"), "Keyboard")
        keys = {key: michela[key] for key in module.KEYS if key in michela}
        machine = "Keyboard"
    else:
        keys = plover_keymap(module, machine)
    if machine == "Keyboard":
        spare = (f"X{i}" for i in range(1, 27))
        return {key: tuple(PLACES.get(k) or next(spare) for k in ks) for key, ks in keys.items()}
    renamed = RENAMED.get(machine, {})
    hid = {key: tuple(h for k in ks for h in renamed.get(k, (k,)) if h in HID) for key, ks in keys.items()}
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
