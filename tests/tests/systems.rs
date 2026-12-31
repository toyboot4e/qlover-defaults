//! Loads the systems with qlover, given the sources that `qlover plugin fetch` gets.

use std::{collections::BTreeMap, fs, path::Path};

use qlover::model::{
    dictionary::{Dictionaries, Outline, Output, StenoDictionary},
    systems::{StenoSystem, data::DataSystem},
    translation::Translator,
};

/// Reads a file of this repository.
fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(path)).unwrap()
}

/// Reads the system of a folder.
fn system(name: &str) -> DataSystem {
    DataSystem::from_toml(&read(&format!("plugins/{name}/system.toml"))).unwrap()
}

/// Reads a file that the system of a folder names, in its folder or in a fetched source.
fn read_named(folder: &str, name: &str) -> String {
    match name.split_once(':') {
        Some((source, path)) => read(&format!("sources/{source}/{path}")),
        None => read(&format!("plugins/{folder}/{name}")),
    }
}

/// Reads a dictionary of Pinchord.
fn pinchord(name: &str, system: &DataSystem) -> StenoDictionary {
    let text = read_named("pinchord", name);
    let layout = system.keyboard();
    if name.ends_with(".banks") {
        StenoDictionary::from_banks_json(&text, layout).unwrap()
    } else {
        StenoDictionary::from_plover_json(&text, layout).unwrap()
    }
}

#[test]
fn default_dictionaries_lose_no_entries() {
    for name in ["english", "lapwing", "pinchord"] {
        let system = system(name);
        for file in system.default_dictionaries() {
            if !file.ends_with(".json") {
                continue;
            }
            let text = read_named(name, file);
            let entries: BTreeMap<String, String> = serde_json::from_str(&text).unwrap();
            let dict = StenoDictionary::from_plover_json(&text, system.keyboard()).unwrap();
            assert_eq!(dict.len(), entries.len(), "{name}/{file}");
        }
    }
}

#[test]
fn harri_numbers_loses_no_entries() {
    let text = read("plugins/harri-numbers/harri-numbers.json");
    let entries: BTreeMap<String, String> = serde_json::from_str(&text).unwrap();
    for name in ["english", "lapwing"] {
        let dict = StenoDictionary::from_plover_json(&text, system(name).keyboard()).unwrap();
        assert_eq!(dict.len(), entries.len(), "{name}");
        // Two digits, two zeros and a pound sign.
        let outline = Outline(vec!["#POUFRLG".to_owned()]);
        let output = Output::String("£4400".to_owned());
        assert_eq!(dict.get(&outline), Some(&output), "{name}");
    }
}

/// Checks that the systems of Mejiro load its program, which conjugates a verb across strokes.
#[test]
fn mejiro_conjugates_across_strokes() {
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugins/mejiro/mejiro.wasm");
    let module = fs::read(module).unwrap();
    for file in ["system", "jis", "kana"] {
        let mut system =
            DataSystem::from_toml(&read(&format!("plugins/mejiro/{file}.toml"))).unwrap();
        assert_eq!(system.program_file(), Some("mejiro.wasm"));
        system.load_program(&module).unwrap();
        let mut translator = Translator::new();
        for (steno, output) in [
            ("TKA-NAk*", "{^はなします^}"),
            ("-n*", "{:erase:1}{^せん^}"),
            ("-t*", "{^でした^}"),
        ] {
            let stroke = system.keyboard().parse_stroke(steno).unwrap();
            let done = translator
                .translate(stroke, &system, &Dictionaries::default())
                .done;
            assert_eq!(
                done[0].output,
                Some(Output::String(output.to_owned())),
                "{steno}"
            );
        }
    }
}

/// Checks the banks and the affix keys against what the code of Pinchord looks up.
#[test]
fn pinchord_translates_as_its_code_does() {
    let system = system("pinchord");
    let stack = system.default_dictionaries().iter();
    let dicts = Dictionaries {
        stack: stack.map(|name| pinchord(name, &system)).collect(),
    };
    let lookups: BTreeMap<String, String> =
        serde_json::from_str(&read("tests/pinchord_lookups.json")).unwrap();
    assert!(lookups.len() > 300);
    for (steno, text) in lookups {
        let stroke = system.keyboard().parse_stroke(&steno).unwrap();
        let done = Translator::new().translate(stroke, &system, &dicts).done;
        assert_eq!(done[0].outline.to_string(), steno);
        assert_eq!(done[0].output, Some(Output::String(text)), "{steno}");
    }
}

#[test]
fn pinchord_undoes_and_takes_affixes_on_new_entries() {
    let system = system("pinchord");
    let mut stack = vec![
        pinchord(&system.default_dictionaries()[0], &system),
        pinchord("pinchord.banks", &system),
    ];
    let word = |text: &str| Output::String(text.to_owned());
    stack[0].insert(Outline(vec!["TOPT".to_owned()]), word("topic"));
    let dicts = Dictionaries { stack };
    let mut translator = Translator::new();
    let mut translate = |steno: &str| {
        let stroke = system.keyboard().parse_stroke(steno).unwrap();
        translator.translate(stroke, &system, &dicts)
    };
    let done = translate("+TOPTs").done;
    assert_eq!(done[0].output, Some(word("{^}topic{^~|^}s")));
    assert_eq!(translate("-LR").undone, done);
}
