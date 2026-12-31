# qlover-defaults

Plugin of [qlover](https://github.com/toyboot4e/qlover) with stenography systems, each a folder with a `system.toml` and
its tables. `plugin.toml` lists them, and the projects that qlover fetches the other dictionaries from.

| Folder                                   | System                                          | License                                                                            |
|------------------------------------------|-------------------------------------------------|------------------------------------------------------------------------------------|
| [english](english)                       | English Stenotype, from Plover                  | GPL-2.0-or-later                                                                   |
| [lapwing](lapwing)                       | Lapwing, from plover-lapwing-aio                | MIT, and GPL-2.0-or-later for the orthography rules of Plover in its `system.toml` |
| [pinchord](pinchord)                     | Pinchord Beta 31                                | GPL-2.0, with the orthography rules of Plover                                      |
| [mejiro](mejiro)                         | Mejiro, for Japanese                            | GPL-3.0-or-later                                                                   |
| [polish-pss](polish-pss)                 | PSS, for Polish                                 | GPL-3.0                                                                            |

Qlover downloads the dictionaries of these only when asked to, in the tab of the plugins or with
`qlover plugin fetch qlover-defaults <folder>`:

| Folder                               | System                            | License            |
|--------------------------------------|-----------------------------------|--------------------|
| [maajik](maajik)                     | MaaJik, for Cantonese             | MIT                |
| [michela](michela)                   | Michela, for Italian              | GPL-2.0-or-later   |
| [midi4text](midi4text)               | Midi4Text, for English            | GPL-3.0-or-later   |
| [palantype](palantype)               | Palantype, for English            | GPL-2.0-or-later   |
| [palantype-german](palantype-german) | Palantype by percidae, for German | GPL-2.0-or-later   |
| [phenrsteno](phenrsteno)             | Phenrsteno, for English           | GPL-2.0            |
| [regenpfeifer](regenpfeifer)         | Regenpfeifer, for German          | GPL-3.0-or-later   |
| [russian-trillo](russian-trillo)     | Russian Trillo                    | GPL-2.0-or-later   |
| [spanish-eo](spanish-eo)             | Spanish, EO variant               | GPL-2.0-or-later   |
| [stenobee](stenobee)                 | StenoBee, for English             | none in the plugin |
| [vipe](vipe)                         | Vipe, for Norwegian               | GPL-3.0-or-later   |

[harri-numbers](harri-numbers) is a dictionary of numbers for English Stenotype and Lapwing, after Harri_numbers, which has
no license.

The repository as a whole is under the GPL, version 2 only, in [LICENSE](LICENSE), but for the folders above with a
license of version 3. Files not derived from the projects above, such as the scripts, the tests and `flake.nix`, are
[CC0-1.0](https://creativecommons.org/publicdomain/zero/1.0/). `tests/pinchord_lookups.json` is derived from Pinchord and
under its license, and `tests/polish_pss_system.py` is a file of PSS under that of `polish-pss`.

The README of each folder tells where the files come from. `just bump` moves the sources in `plugin.toml` to their newest
commits, or `just bump <source>` only one. Look at the changes, set the new version in the system file, or in
[systems.py](scripts/systems.py) if that lists the system, and run `just check` before you commit them.

## Usage

```sh
qlover plugin install https://github.com/toyboot4e/qlover-defaults
qlover plugin update # later
```

A profile then picks a system by name:

```toml
[profiles.default]
system = "qlover-defaults/lapwing" # or "lapwing" if no other plugin has one
```

With Nix, the flake of qlover has packages with these systems. See its
[docs/nix.md](https://github.com/toyboot4e/qlover/blob/main/docs/nix.md) to install them.

```sh
nix run github:toyboot4e/qlover#with-defaults
```

## Checks

With [nix-direnv](https://github.com/nix-community/nix-direnv), the development shell loads on entering the folder, once
allowed:

```sh
direnv allow
just check
```

`just check` runs the linters and all tests. `just --list` shows the recipes for each of them. Those that
need the dictionaries of the other projects fetch them into `sources/` first.

The tests compare the systems with Plover, if `PLOVER_STROKE_PYTHON` is a Python with the package `plover_stroke`, as in
the development shell. `write_systems.py` writes the files of the systems listed in [systems.py](scripts/systems.py)
from their plugins.

The development shell also installs the Git hooks of `hk.pkl`, which `just lint` runs on all files.
