# Harri numbers

`harri-numbers.json` types two digits a stroke, with up to three zeros, like
[Harri_numbers](https://github.com/StenoHarri/Harri_numbers) by StenoHarri. It has every stroke that the Python dictionary
of commit `5a890fc2877dba3fd2a0e690ceed7492dcc93388` translates, and [generate.py](generate.py) writes it. The original has
no license.

It is for systems with the keys of English Stenotype, such as `english` and `lapwing`. A profile names it before the
dictionaries of the system:

```toml
[profiles.default]
system = "lapwing"
dictionaries = ["plugin:harri-numbers"] # and those of the system
```
