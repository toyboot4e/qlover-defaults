//! Compares the systems with their plugins in Plover, which `plover_oracle.py` runs.
//!
//! The tests need a Python with `plover_stroke` in `PLOVER_STROKE_PYTHON`, and the sources of
//! `plugin.toml`, also the optional ones.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use proptest::{
    prelude::*,
    test_runner::{Config, FileFailurePersistence, TestRunner},
};
use qlover::{
    Engine,
    input::{Machine, chord::ChordMode},
    model::{
        dictionary::{Dictionaries, Outline, Output, PLOVER_ENGLISH_DIGITS, StenoDictionary},
        formatting::OutputCommand,
        keys::{LetterWithSide, StenoKeyboardLayout, Stroke},
        systems::{StenoSystem, data::DataSystem},
    },
};
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Metas and commands that qlover or Plover without other plugins lacks.
const UNSUPPORTED: &[&str] = &["{:emoji}", "{:endelse:", "{:pluralize}", "{:time:"];

/// Plover with the plugin of a system.
struct Plover {
    /// Lines of strokes.
    stdin: ChildStdin,
    /// First line of the script, then an answer for each line.
    stdout: BufReader<ChildStdout>,
    /// The script, which ends with its input.
    _child: Child,
}

impl Plover {
    fn spawn(name: &str) -> Option<Self> {
        let Some(python) = std::env::var_os("PLOVER_STROKE_PYTHON") else {
            eprintln!("PLOVER_STROKE_PYTHON is unset: skipping the comparison with Plover");
            return None;
        };
        let mut child = Command::new(python)
            .arg(root().join("tests/plover_oracle.py"))
            .arg(name)
            .env_remove("PLOVER_SRC")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("PLOVER_STROKE_PYTHON should run");
        Some(Self {
            stdin: child.stdin.take().unwrap(),
            stdout: BufReader::new(child.stdout.take().unwrap()),
            _child: child,
        })
    }

    fn read(&mut self) -> Value {
        let mut line = String::new();
        let read = self.stdout.read_line(&mut line).unwrap();
        assert_ne!(read, 0, "the script exited");
        serde_json::from_str(&line).unwrap()
    }

    /// Returns the output of each stroke, or `None` if Plover raises an error.
    fn type_strokes(&mut self, strokes: &[u64]) -> Option<Vec<Value>> {
        writeln!(self.stdin, "{}", json!(strokes)).unwrap();
        match self.read() {
            Value::Array(steps) => Some(steps),
            _ => None,
        }
    }
}

/// Reads a system and its default dictionaries as qlover does, with Plover's word list for English.
fn read_system(name: &str) -> (DataSystem, Vec<(String, StenoDictionary)>) {
    let root = root();
    let read = |path: PathBuf| {
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let plugin: toml::Value = toml::from_str(&read(root.join("plugin.toml"))).unwrap();
    let file = root.join(plugin["systems"][name].as_str().unwrap());
    let mut system = DataSystem::from_toml(&read(file.clone())).unwrap();
    let named = |file_name: &str| match file_name.split_once(':') {
        Some((source, path)) => root.join("sources").join(source).join(path),
        None => file.with_file_name(file_name),
    };
    if let Some(words) = system.word_list().map(str::to_owned) {
        let mut words = named(&words);
        if !words.exists() {
            let assets = root.join("sources/plover/plover/assets");
            words = assets.join(words.file_name().unwrap());
        }
        system.load_word_list(&read(words)).unwrap();
    }
    let dictionaries = system.default_dictionaries().iter().map(|file_name| {
        let layout = system.keyboard();
        let dictionary = if file_name == "builtin:numbers" {
            StenoDictionary::numbers(layout, &PLOVER_ENGLISH_DIGITS)
        } else {
            StenoDictionary::from_plover_json(&read(named(file_name)), layout).unwrap()
        };
        (file_name.clone(), dictionary)
    });
    let dictionaries = dictionaries.collect();
    (system, dictionaries)
}

/// Returns the bit of the number key.
fn number_key(system: &DataSystem) -> u64 {
    system.keyboard().parse_stroke("#").map_or(0, Stroke::bits)
}

/// Returns the strokes of an outline as bits.
fn bits_of(outline: &Outline, layout: &StenoKeyboardLayout) -> Vec<u64> {
    let strokes = outline.0.iter();
    strokes
        .map(|s| layout.parse_stroke(s).unwrap().bits())
        .collect()
}

/// Checks that the dictionaries have the entries that Plover reads, those with digits in
/// `digits.json` if the digits of the system are not on the keys of English.
///
/// Returns the outlines with digits that qlover reads as those of English instead.
fn check_entries(
    name: &str,
    system: &DataSystem,
    dictionaries: &[(String, StenoDictionary)],
    plover: &Value,
) -> Vec<Vec<u64>> {
    let mut misread = Vec::new();
    let digits = dictionaries.iter().find(|(file, _)| file == "digits.json");
    for (file, theirs) in plover.as_object().unwrap() {
        let (_, dictionary) = dictionaries.iter().find(|(f, _)| f == file).unwrap();
        let entries = |dictionary: &StenoDictionary| {
            let entries = dictionary.iter().map(|(outline, Output::String(text))| {
                (bits_of(outline, system.keyboard()), text.clone())
            });
            entries.collect::<BTreeMap<_, _>>()
        };
        let mut ours = entries(dictionary);
        let theirs = theirs.as_array().unwrap().iter().map(|entry| {
            let strokes = entry[0].as_array().unwrap().iter();
            let strokes = strokes.map(|bits| bits.as_u64().unwrap()).collect();
            (strokes, entry[1].as_str().unwrap().to_owned())
        });
        let theirs = theirs.collect::<BTreeMap<Vec<u64>, String>>();
        if let Some((_, digits)) = digits {
            let number = number_key(system);
            let extra = ours.extract_if(.., |strokes, text| {
                theirs.get(strokes) != Some(text) && strokes.iter().any(|bits| bits & number != 0)
            });
            misread.extend(extra.map(|(strokes, _)| strokes));
            let digits = entries(digits).into_iter();
            ours.extend(digits.filter(|(strokes, text)| theirs.get(strokes) == Some(text)));
        }
        let differ = |a: &BTreeMap<Vec<u64>, String>, b: &BTreeMap<Vec<u64>, String>| {
            let only = a.iter().filter(|(k, v)| b.get(*k) != Some(v));
            only.take(5)
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (differ(&ours, &theirs), differ(&theirs, &ours)),
            (vec![], vec![]),
            "{name}: {file}"
        );
    }
    misread
}

/// Checks that the keys of the keyboard are those of the plugin.
fn check_keyboard(name: &str, system: &DataSystem, plover: &Value) {
    let keys = system.system_keys(Machine::Keyboard);
    let mut ours = BTreeMap::<String, BTreeSet<String>>::new();
    for bit in 0..64 {
        if let (Some(key), Some(device_key)) = (keys.get(bit), Machine::Keyboard.key_name(bit)) {
            ours.entry(key.to_string()).or_default().insert(device_key);
        }
    }
    let theirs: BTreeMap<String, BTreeSet<String>> =
        serde_json::from_value(plover.clone()).unwrap();
    // Midi4Text has a MIDI keyboard only.
    if !theirs.is_empty() {
        assert_eq!(ours, theirs, "{name}");
    }
}

/// Any strokes: outlines of the dictionaries, some with a key more, and a few keys at random.
///
/// None has the number key with a suffix key. That is a number with the suffix in qlover, where
/// numbers are a dictionary, and an unknown stroke in Plover. Nor has any only the digit keys of
/// Russian Trillo, which no outline can name in qlover, and which Plover joins to other digits.
fn strokes(
    system: &DataSystem,
    outlines: Vec<Vec<u64>>,
) -> impl Strategy<Value = Vec<u64>> + use<> {
    let keys = system.keyboard().keys.len();
    let random = prop::collection::btree_set(0..keys, 1..=4)
        .prop_map(|keys| vec![keys.into_iter().collect::<Stroke>().bits()]);
    let mut extra = system.suffix_keys().to_vec();
    extra.push(Stroke::EMPTY);
    let undo = system.undo_stroke().map_or(1, Stroke::bits);
    let known = if outlines.is_empty() {
        random.clone().boxed()
    } else {
        prop::sample::select(outlines).boxed()
    };
    let suffixed = (known.clone(), prop::sample::select(extra)).prop_map(|(mut outline, key)| {
        *outline.last_mut().unwrap() |= key.bits();
        outline
    });
    let part = prop_oneof![
        6 => known,
        2 => suffixed,
        2 => random,
        1 => Just(vec![undo]),
    ];
    let number = number_key(system);
    let suffixes = system.suffix_keys().to_vec();
    let is_digit = |(_, key): &(usize, &LetterWithSide)| key.letter.is_ascii_digit();
    let digits = system.keyboard().keys.iter().enumerate().filter(is_digit);
    let digits = digits.map(|(i, _)| i).collect::<Stroke>().bits();
    prop::collection::vec(part, 1..=8).prop_map(move |parts| {
        let mut strokes = parts.concat();
        for bits in &mut strokes {
            let mut suffixes = suffixes.iter().map(|key| key.bits());
            if suffixes.any(|key| *bits & key == key) {
                *bits &= !number;
            }
        }
        strokes.retain(|&bits| bits & !digits != 0);
        strokes
    })
}

/// Returns an edit as the script writes it.
fn instruction(command: &OutputCommand) -> Value {
    match command {
        OutputCommand::Backspace(count) => json!(["b", count]),
        OutputCommand::Text(text) | OutputCommand::Type(text) => json!(["s", text]),
        OutputCommand::KeyCombo(combo) => json!(["c", combo]),
        OutputCommand::Command(command) => json!(["e", command]),
    }
}

/// Compares a system with its plugin.
fn compare(name: &str) {
    let Some(mut plover) = Plover::spawn(name) else {
        return;
    };
    let (system, dictionaries) = read_system(name);
    let first = plover.read();
    let misread = check_entries(name, &system, &dictionaries, &first["entries"]);
    check_keyboard(name, &system, &first["keyboard"]);

    let mut outlines = Vec::new();
    for (_, dictionary) in &dictionaries {
        let supported = dictionary.iter().filter(|(_, Output::String(text))| {
            !UNSUPPORTED.iter().any(|part| text.contains(part))
        });
        outlines.extend(supported.map(|(outline, _)| bits_of(outline, system.keyboard())));
    }
    outlines.sort_unstable();
    let strategy = strokes(&system, outlines);

    let stack = dictionaries.into_iter().map(|(_, dictionary)| dictionary);
    let dicts = Dictionaries {
        stack: stack.collect(),
    };
    // Each run moves these into an engine without a history, as they are too large to copy.
    let parts = RefCell::new(Some((
        Box::new(system.clone()) as Box<dyn StenoSystem>,
        dicts,
    )));
    let plover = RefCell::new(plover);
    let config = Config {
        // Where the seeds of failures are saved is not found from an integration test.
        failure_persistence: Some(Box::new(FileFailurePersistence::Off)),
        ..Config::default()
    };
    let result = TestRunner::new(config).run(&strategy, |strokes| {
        prop_assume!(!misread.iter().any(|outline| {
            let (last, first) = outline.split_last().unwrap();
            let mut windows = strokes.windows(outline.len());
            // The last stroke can have suffix keys too.
            windows
                .any(|strokes| strokes.starts_with(first) && strokes[first.len()] & last == *last)
        }));
        let Some(expected) = plover.borrow_mut().type_strokes(&strokes) else {
            return Err(TestCaseError::reject("Plover raises an error"));
        };
        let (engine_system, dicts) = parts.borrow_mut().take().unwrap();
        let mut engine = Engine::new(engine_system, ChordMode::FirstUp);
        engine.dicts = dicts;
        let outputs = strokes.iter().map(|&bits| {
            let (_, output) = engine.translate(Stroke::from_bits(bits));
            output.iter().map(instruction).collect::<Value>()
        });
        let outputs = outputs.collect::<Vec<_>>();
        *parts.borrow_mut() = Some((engine.system, engine.dicts));
        for (i, (output, expected)) in outputs.into_iter().zip(expected).enumerate() {
            let typed = strokes[..=i].iter().map(|&bits| {
                let layout = system.keyboard();
                layout.canoncial_from_stroke(Stroke::from_bits(bits))
            });
            let typed = typed.collect::<Vec<_>>().join("/");
            prop_assert_eq!(output, expected, "{}", typed);
        }
        Ok(())
    });
    if let Err(e) = result {
        panic!("{name}: {e}");
    }
}

macro_rules! systems {
    ($($test:ident: $name:literal,)*) => {
        $(#[test]
        fn $test() {
            compare($name);
        })*

        /// Checks that every system written from a plugin is compared.
        #[test]
        fn all_are_compared() {
            let text = fs::read_to_string(root().join("plugin.toml")).unwrap();
            let plugin: toml::Value = toml::from_str(&text).unwrap();
            let others = ["english", "lapwing", "pinchord", "mejiro", "mejiro-jis", "mejiro-kana"];
            let names = plugin["systems"].as_table().unwrap().keys();
            let names = names.map(String::as_str).filter(|name| !others.contains(name));
            assert_eq!(names.collect::<BTreeSet<_>>(), BTreeSet::from([$($name),*]));
        }
    };
}

systems! {
    maajik: "maajik",
    michela: "michela",
    midi4text: "midi4text",
    palantype: "palantype",
    palantype_german: "palantype-german",
    phenrsteno: "phenrsteno",
    polish_pss: "polish-pss",
    regenpfeifer: "regenpfeifer",
    russian_trillo: "russian-trillo",
    spanish_eo: "spanish-eo",
    stenobee: "stenobee",
    vipe: "vipe",
}
