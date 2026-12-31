# Lapwing

The `lapwing-*` dictionaries are those of [plover-lapwing-aio](https://github.com/aerickt/plover-lapwing-aio), the source
`lapwing-aio` in [plugin.toml](../../plugin.toml), under the MIT license in [LICENSE.txt](LICENSE.txt). `system.toml`
follows `plover_lapwing/system.py` of the same commit. Its orthography rules are those of Plover, under the GPL,
version 2 or later, in [../english/LICENSE.txt](../english/LICENSE.txt).

`jeff-phrasing.json`, `emily-symbols.json`, `emily-modifiers.json` and `abby-left-hand-modifiers.json` are tables that
[tabulate.py](tabulate.py) writes from the Python dictionaries of the same commit, by looking up every outline that
they take. Write them again when the commit changes.
