# Mejiro

[Mejiro](https://github.com/JEEBIS27/Mejiro_Engine), a system for Japanese by JEEBIS27, under the GPL, version 3 or
later, in [LICENSE.txt](LICENSE.txt). The keymap is that of [Plover_Mejiro](https://github.com/JEEBIS27/Plover_Mejiro).

There are no dictionaries. `mejiro.wasm` is a WebAssembly module with the engine, built from `src`. It needs a qlover that
reads format 2 of system files.

| System        | Types                                                 |
|---------------|-------------------------------------------------------|
| `mejiro`      | Romaji, for an input method that is on                |
| `mejiro-jis`  | The kana keys of a JIS keyboard, for an input method  |
| `mejiro-kana` | Kana as text, without an input method and so no kanji |

`#-*` switches between kana as text and the keys of the system. On a keyboard, `n-` is `3` and `-n` is `4`, as qlover
reads no space bar or return key.

## Differences from the Plover plugin

- Undo (`-U`) goes on to the last stroke that changed the text.
- There is no stroke delay, and nothing to select an alternate system.
- Looking up the strokes of a text is missing, as the search of the engine takes seconds for each text.

## Building

In this folder, `just build` writes `mejiro.wasm` again, with Rust and its target `wasm32-unknown-unknown`. `just test`
checks the program against the engine.
