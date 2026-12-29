# qlover-systems

Plugin of [qlover](https://github.com/toyboot4e/qlover) with stenography systems, each a folder with a `system.toml` and
its tables. `plugin.toml` lists them, and the projects that qlover fetches the other dictionaries from.

| Folder | System | License |
|--------|--------|---------|
| [english](english) | English Stenotype, from Plover | GPL-2.0-or-later |
| [lapwing](lapwing) | Lapwing, from plover-lapwing-aio | MIT, and GPL-2.0-or-later for the orthography rules of Plover in its `system.toml` |
| [pinchord](pinchord) | Pinchord Beta 31 | GPL-2.0, with the orthography rules of Plover |

The README of each folder tells where the files come from. To update them, change the commit in `plugin.toml`.

## Usage

```sh
qlover plugin install https://github.com/toyboot4e/qlover-systems
qlover plugin update # later
```

A profile then picks a system by name:

```toml
[profiles.default]
system = "qlover-systems/lapwing" # or "lapwing" if no other plugin has one
```

With Nix, qlover comes with these systems:

```sh
nix run github:toyboot4e/qlover-systems # GUI
nix run github:toyboot4e/qlover-systems -- tui # TUI
nix run github:toyboot4e/qlover-systems#qlover-tui # TUI, built without the GUI
```

## Checks

```sh
qlover plugin fetch . # the dictionaries of the other projects, into sources/
cargo test --manifest-path tests/Cargo.toml # with qlover
python3 scripts/check_plover.py
```
