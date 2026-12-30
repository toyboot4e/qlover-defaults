# Mejiro

[Mejiro](https://github.com/JEEBIS27/Mejiro_Engine), a system for Japanese by JEEBIS27, under the GPL, version 3 or
later, in [LICENSE.txt](LICENSE.txt). The keymap is that of [Plover_Mejiro](https://github.com/JEEBIS27/Plover_Mejiro).

There are no dictionaries: [qlover-mejiro](https://github.com/toyboot4e/qlover-mejiro), the source `mejiro` in
[plugin.toml](../plugin.toml), is a WebAssembly module with the engine. It needs a qlover that reads format 2 of system
files.

| System        | Types                                                 |
|---------------|-------------------------------------------------------|
| `mejiro`      | Romaji, for an input method that is on                |
| `mejiro-jis`  | The kana keys of a JIS keyboard, for an input method  |
| `mejiro-kana` | Kana as text, without an input method and so no kanji |

`#-*` switches between kana as text and the keys of the system. On a keyboard, `n-` is `3` and `-n` is `4`, as qlover
reads no space bar or return key.
