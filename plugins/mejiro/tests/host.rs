//! Checks the program in a small host against the sessions of the engine.

use mejiro_engine::{EventKind, Mode, Session, State, render as to_keys};
use proptest::prelude::*;
use qlover_mejiro::logic::{
    Grammar, Keys, Modes, Options, RenderRequest, StrokeRequest, Typing, render, translate,
};

/// Host that keeps the text and the state after each stroke, as qlover does.
#[derive(Default)]
struct Host {
    /// Text and state after each stroke, with whether the stroke changed the text.
    history: Vec<(String, Option<Grammar>, bool)>,
    mode: Option<Modes>,
    options: Options,
}

impl Host {
    fn text(&self) -> &str {
        self.history.last().map_or("", |last| &last.0)
    }

    /// Strokes, and returns the number of strokes that it undid, or `None` if Mejiro has no such
    /// stroke.
    fn stroke(&mut self, stroke: &str) -> Option<usize> {
        let request = StrokeRequest {
            stroke: stroke.to_owned(),
            state: self.history.last().and_then(|last| last.1.clone()),
            continues: self.history.last().is_some_and(|last| last.1.is_some()),
            undoable: self.history.iter().any(|entry| entry.2),
            mode: self.mode,
            options: self.options,
        };
        // It goes through JSON in qlover.
        let request = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
        let reply = translate(&request)?;
        let mut undone = 0;
        self.mode = reply.mode.or(self.mode);
        match reply.output.as_deref() {
            None => {}
            // As in qlover, an undo goes on until the text changes.
            Some("=undo") => {
                while let Some(last) = self.history.pop() {
                    undone += 1;
                    if last.2 {
                        break;
                    }
                }
            }
            Some(output) => {
                let text = apply(self.text(), output);
                let changed = text.replace('|', "") != self.text().replace('|', "");
                self.history.push((text, reply.state, changed));
            }
        }
        Some(undone)
    }
}

/// Applies the commands that the program writes, with `|` for a key or an action.
fn apply(text: &str, output: &str) -> String {
    let mut text = text.to_owned();
    for command in output.split_inclusive('}') {
        let inside = command
            .strip_prefix('{')
            .unwrap()
            .strip_suffix('}')
            .unwrap();
        if let Some(count) = inside.strip_prefix(":erase:") {
            for _ in 0..count.parse().unwrap() {
                text.pop().expect("erases only what is there");
            }
        } else if inside == "#" {
            // It does nothing.
        } else if inside.starts_with(['#', '@']) {
            text.push('|');
        } else {
            let inside = inside.strip_prefix('^').unwrap().strip_suffix('^').unwrap();
            text.push_str(inside);
        }
    }
    text
}

/// Session of the engine with the text that it makes.
struct Oracle {
    session: Session<64>,
    text: String,
}

impl Oracle {
    fn new() -> Self {
        let mut session = Session::new();
        session.set_postfix(true);
        Self {
            session,
            text: String::new(),
        }
    }

    /// Strokes, and returns whether undo can take it back, or `None` if there is no such stroke or
    /// it presses a key.
    fn stroke(&mut self, stroke: &str) -> Option<bool> {
        let event = self.session.process(stroke).ok()?;
        if !event.output.operations().is_empty() {
            return None;
        }
        for _ in 0..event.erase_units {
            self.text.pop();
        }
        if matches!(event.kind, EventKind::Emit | EventKind::UndoRewrite) {
            self.text.push_str(event.output.text.as_str());
        }
        if let Some(ticket) = event.ticket.filter(|_| !event.output.is_empty()) {
            let inserted = event.inserted_units.map(u32::from);
            let written = event.output.text.as_str().chars().count() as u32;
            self.session
                .acknowledge(ticket, inserted.unwrap_or(written))
                .unwrap();
        }
        Some(event.ticket.is_some())
    }
}

/// Any stroke of the keys of Mejiro, most often one that conjugates.
fn stroke() -> impl Strategy<Value = String> {
    let hand = || {
        let consonants = [
            "", "K", "S", "T", "N", "TK", "SKN", "ST", "SK", "KN", "NS", "TN", "STN",
        ];
        let vowels = ["", "A", "I", "U", "IA", "AU", "YA", "YU", "YAU", "YI", "IU"];
        let extras = ["", "", "", "n", "t", "k", "nt", "nk", "tk", "ntk"];
        (
            prop::sample::select(consonants.to_vec()),
            prop::sample::select(vowels.to_vec()),
            prop::sample::select(extras.to_vec()),
        )
            .prop_map(|(c, v, e)| format!("{c}{v}{e}"))
    };
    let any = (prop::bool::weighted(0.1), hand(), hand(), any::<bool>()).prop_map(
        |(hash, left, right, star)| {
            let (hash, star) = (if hash { "#" } else { "" }, if star { "*" } else { "" });
            format!("{hash}{left}-{right}{star}")
        },
    );
    let known = [
        "TKA-NA*",
        "n-*",
        "n-n*",
        "nt-t*",
        "ntk-*",
        "-n*",
        "-t*",
        "-k*",
        "-ntk*",
        "-ntk*",
        "nk-*",
        "-SKI",
        "-SY",
        "-STA",
        "YAU-SKNntk*",
        "TKA-NAk*",
        "KA-",
        "-T",
        "-K",
        "-N",
        "AU-*",
    ];
    let controls = [
        "-U",
        "-U",
        "#",
        "#-*",
        "#STKNYIAUntk-",
        "STKNYIAUntk-*",
        "#-",
        "-*",
    ];
    prop_oneof![
        3 => any,
        6 => prop::sample::select(known.to_vec()).prop_map(str::to_owned),
        3 => prop::sample::select(controls.to_vec()).prop_map(str::to_owned),
    ]
    .prop_filter("a stroke has keys", |stroke| stroke != "-")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// Checks that the text is that of a session of the engine, also after undo and repeat.
    #[test]
    fn writes_what_the_engine_does(strokes in prop::collection::vec(stroke(), 1..25)) {
        let mut host = Host { options: Options { output: Typing::Kana }, ..Host::default() };
        let mut oracle = Oracle::new();
        // Whether the engine can undo each stroke in the history of the host.
        let mut entries = Vec::new();
        for (i, stroke) in strokes.iter().enumerate() {
            if stroke == "-U" && !host.history.iter().any(|entry| entry.2) {
                continue;
            }
            let undone = host.stroke(stroke);
            if stroke == "-U" {
                let kept = entries.len() - undone.unwrap();
                for _ in entries.drain(kept..).filter(|&entry| entry) {
                    prop_assert!(oracle.stroke(stroke).is_some());
                }
            } else if let Some(entry) = oracle.stroke(stroke) {
                prop_assert!(undone.is_some(), "{:?}", stroke);
                entries.resize(host.history.len(), entry);
            } else {
                // It is no stroke of either, or one for keys, where the session forgets its
                // history.
                prop_assert!(undone.is_none() || host.text().contains('|'), "{:?}", stroke);
                return Ok(());
            }
            // The session types other text then, but qlover other keys for the same.
            if oracle.session.state().mode != Mode::Kana {
                return Ok(());
            }
            prop_assert_eq!(host.text(), &oracle.text, "after {:?}", &strokes[..=i]);
        }
    }

    /// Checks that the keys are those of the engine for the text at once, however it is split.
    #[test]
    fn renders_as_the_engine_does(
        parts in prop::collection::vec("[あかきっんしゃをーぱ、。？]{0,4}", 0..8),
        jis: bool,
    ) {
        let typing = if jis { Typing::Jis } else { Typing::Romaji };
        let options = Options { output: typing };
        let keys = |text: &str, end: bool| {
            let text = text.to_owned();
            let reply = render(&RenderRequest { text, mode: None, end, options }).unwrap();
            let keys = reply.keys.into_iter().map(|keys| match keys {
                Keys::Text(s) | Keys::Type(s) => s,
                Keys::Press(s) => format!("<{s}>"),
                Keys::Action(s) => format!("<@{s}>"),
            });
            (keys.collect::<String>(), reply.held)
        };
        let mut held = String::new();
        let mut typed = String::new();
        let mut expected = String::new();
        let mut state = State::default();
        state.mode = if jis { Mode::Jis } else { Mode::Romaji };
        for part in &parts {
            let text = held.clone() + part;
            let (keys, n) = keys(&text, false);
            typed += &keys;
            held = text.chars().skip(text.chars().count() - n).collect();
            prop_assert!(matches!(held.as_str(), "" | "っ"));

            let mut output = mejiro_engine::Output::new();
            output.push_text(part).unwrap();
            to_keys(&mut output, &mut state).unwrap();
            let mut from = 0;
            for operation in output.operations() {
                expected += &output.text.as_str()[from..operation.byte_offset];
                expected += "<shift(0)>";
                from = operation.byte_offset;
            }
            expected += &output.text.as_str()[from..];
        }
        prop_assert_eq!(typed, expected);
        prop_assert_eq!(keys(&held, true).1, 0);
    }
}

#[test]
fn conjugates_across_strokes() {
    for (strokes, expected) in [
        (&["TKA-NA*", "-ntk*", "-t*"][..], "はなしてた"),
        (&["TKA-NAk*", "-n*", "-t*"], "はなしませんでした"),
        (&["TKA-NAk*", "-n*", "-t*", "-U"], "はなしません"),
        (&["TKA-NAk*", "-n*", "-t*", "-U", "-U"], "はなします"),
        (&["KA-", "#"], "かか"),
        // One key apart, the ending is a word of its own.
        (&["TKA-NA*", "-T"], "はなつ"),
    ] {
        let mut host = Host::default();
        for stroke in strokes {
            assert!(host.stroke(stroke).is_some(), "{stroke}");
        }
        assert_eq!(host.text(), expected, "{strokes:?}");
    }
}

#[test]
fn the_input_method_switches_by_the_actions_of_the_plugin() {
    let output = |stroke: &str| {
        let request = StrokeRequest {
            stroke: stroke.to_owned(),
            state: None,
            continues: false,
            undoable: false,
            mode: None,
            options: Options::default(),
        };
        translate(&request).and_then(|reply| reply.output)
    };
    assert_eq!(output("#-t*").as_deref(), Some("{@ime_on}"));
    assert_eq!(output("#-k*").as_deref(), Some("{@ime_off}"));
}

#[test]
fn undo_without_history_presses_backspace() {
    let mut host = Host::default();
    assert_eq!(host.stroke("-U"), Some(0));
    assert_eq!(host.stroke("-U"), Some(0));
    assert_eq!(host.text(), "||");
}

#[test]
fn letters_of_dictionaries_stay_as_they_are() {
    let request = |text: &str| RenderRequest {
        text: text.to_owned(),
        mode: None,
        end: false,
        options: Options::default(),
    };
    let reply = render(&request("かっNaQ漢っか")).unwrap();
    let expected = [
        Keys::Type("ka".into()),
        Keys::Type("ltsu".into()),
        Keys::Text("NaQ".into()),
        Keys::Text("漢".into()),
        Keys::Type("kka".into()),
    ];
    assert_eq!(reply.keys, expected);
}
