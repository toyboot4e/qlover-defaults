//! Answers to the requests of qlover, with the grammar of the Mejiro engine.

use mejiro_engine::{
    Key, Mode, Output, Request, RuleStore, State, ffi::CState, postfix, render as to_keys,
    translate_with_rules,
};
use serde::{Deserialize, Serialize};

/// Grammar without changes by the user, who has dictionaries for that.
static RULES: RuleStore = RuleStore::new();

/// What to type for kana.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Typing {
    /// Kana as text.
    Kana,
    /// Romaji.
    #[default]
    Romaji,
    /// Kana keys of a JIS keyboard.
    Jis,
}

/// `program_options` of the system file.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// What to type at first, and after `#-*` turned it off and on again.
    #[serde(default)]
    pub output: Typing,
}

/// What strokes set and undo leaves alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modes {
    /// What to type for kana.
    pub typing: Typing,
    /// Hand of one-handed input: 0 for both, 1 for the left and 2 for the right.
    pub hand: u8,
}

impl Modes {
    /// Returns the modes before any stroke.
    fn initial(options: Options) -> Self {
        Self {
            typing: options.output,
            hand: 0,
        }
    }
}

/// Stroke with the vowel, the context and the hand before it, as [`CState`] has them.
type Step = (String, u8, u8, u8);

/// Grammar after a stroke.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grammar {
    /// Last vowel.
    vowel: u8,
    /// Kind of the last word.
    context: u8,
    /// Last strokes that the next one may rewrite.
    ///
    /// The engine cannot store what it knows of them, but gets there again from the strokes.
    steps: Vec<Step>,
    /// Output of the stroke without what it erased, to repeat it.
    repeat: String,
}

/// Stroke to translate.
#[derive(Debug, Serialize, Deserialize)]
pub struct StrokeRequest {
    /// Stroke in notation.
    pub stroke: String,
    /// Grammar after the last stroke of Mejiro.
    pub state: Option<Grammar>,
    /// Whether that was the last stroke.
    pub continues: bool,
    /// Whether there is a stroke to undo.
    pub undoable: bool,
    /// Modes, once a stroke set them.
    pub mode: Option<Modes>,
    /// Options of the system.
    #[serde(default)]
    pub options: Options,
}

/// Translation of a stroke.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrokeReply {
    /// Output in the syntax of dictionaries.
    pub output: Option<String>,
    /// Grammar after the stroke.
    pub state: Option<Grammar>,
    /// Modes from now on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<Modes>,
}

/// Returns the state of the engine for kana.
fn engine_state(vowel: u8, context: u8, hand: u8) -> Option<State> {
    let state = CState {
        vowel: vowel | (hand << 4),
        context,
        ..CState::default()
    };
    State::try_from(state).ok()
}

/// Returns the word that strokes left open to rewriting.
fn open_word(steps: &[Step]) -> Option<postfix::Pending> {
    steps
        .iter()
        .fold(None, |word, (stroke, vowel, context, hand)| {
            let state = engine_state(*vowel, *context, *hand)?;
            advance(stroke, state, word.as_ref())?.pending
        })
}

/// Rewrites the open word by a stroke.
fn advance(stroke: &str, state: State, word: Option<&postfix::Pending>) -> Option<postfix::Update> {
    postfix::advance(stroke, state, &RULES, word).ok()
}

/// Translates a stroke, or returns `None` if Mejiro has no such stroke.
pub fn translate(request: &StrokeRequest) -> Option<StrokeReply> {
    let stroke = request.stroke.as_str();
    let modes = request.mode.unwrap_or(Modes::initial(request.options));
    let before = request.state.clone().unwrap_or_default();
    let context = if request.continues { before.context } else { 0 };
    let state = engine_state(before.vowel, context, modes.hand)?;
    let steps = if request.continues {
        before.steps.as_slice()
    } else {
        &[]
    };
    let word = open_word(steps);
    let commands = word.as_ref().is_none_or(|word| word.uses_commands(stroke));
    let translated = translate_with_rules(stroke, state, commands, &RULES).ok()?;
    let after = Modes {
        hand: translated.next.input_mode as u8,
        ..modes
    };
    let command = |output: Option<&str>, mode| {
        Some(StrokeReply {
            output: output.map(str::to_owned),
            state: None,
            mode: Some(mode),
        })
    };
    // What the engine calls a break: the next stroke does not rewrite the text before, but undoing
    // the last word opens the one before it again. So it is a translation, without text.
    let switch = |mode| {
        Some(StrokeReply {
            output: request.continues.then(|| "{#}".to_owned()),
            state: request.continues.then(|| Grammar {
                steps: Vec::new(),
                ..before.clone()
            }),
            mode: Some(mode),
        })
    };
    match translated.request {
        Request::Output => {}
        Request::Undo if request.undoable => return command(Some("=undo"), after),
        // The text may go on before the strokes that qlover knows.
        Request::Undo => return command(Some("{#BackSpace BackSpace}"), after),
        Request::Repeat if request.continues => {
            return Some(StrokeReply {
                output: Some(before.repeat.clone()),
                state: Some(Grammar {
                    steps: Vec::new(),
                    ..before
                }),
                mode: Some(after),
            });
        }
        Request::Repeat if request.undoable => {
            return command(Some("=repeat_last_translation"), after);
        }
        Request::Repeat => return command(None, after),
        Request::ToggleTyping => {
            let typing = match (modes.typing, request.options.output) {
                (Typing::Kana, Typing::Kana) => Typing::Romaji,
                (Typing::Kana, typing) => typing,
                _ => Typing::Kana,
            };
            return switch(Modes { typing, ..after });
        }
        _ => return None,
    }
    if translated.output.is_empty() && after.hand != modes.hand {
        return switch(after);
    }

    let update = advance(stroke, state, word.as_ref())?;
    let (erased, repeat) = match (&word, &update.replacement) {
        (Some(word), Some(new)) => {
            let old = &word.text()[new.common_bytes..];
            (old.chars().count(), attached(new.suffix()))
        }
        _ => (0, in_syntax(&translated.output)),
    };
    let output = match erased {
        0 => repeat.clone(),
        n => format!("{{:erase:{n}}}{repeat}"),
    };
    let next = CState::from(translated.next);
    // As in the engine, a stroke that changes nothing is not the one to repeat.
    let same = (next.vowel & 0x0f, next.context) == (before.vowel, context);
    let repeat = if erased == 0 && repeat == attached("") && same && request.continues {
        before.repeat.clone()
    } else {
        repeat
    };
    Some(StrokeReply {
        output: Some(output),
        state: Some(Grammar {
            vowel: next.vowel & 0x0f,
            context: next.context,
            steps: steps_after(
                steps,
                (stroke.to_owned(), before.vowel, context, modes.hand),
                state,
                &update,
            ),
            repeat,
        }),
        mode: (after != modes).then_some(after),
    })
}

/// Returns the strokes that lead to the open word after a stroke, without those that do not matter
/// any more.
fn steps_after(steps: &[Step], step: Step, state: State, update: &postfix::Update) -> Vec<Step> {
    if update.pending.is_none() {
        return Vec::new();
    }
    let alone = advance(&step.0, state, None).and_then(|alone| alone.pending);
    let kept = if alone == update.pending { &[] } else { steps };
    kept.iter().cloned().chain([step]).collect()
}

/// Writes text attached to its neighbors.
fn attached(text: &str) -> String {
    let text = text.replace('{', "\\{").replace('}', "\\}");
    format!("{{^{text}^}}")
}

/// Writes the output of the engine in the syntax of dictionaries.
fn in_syntax(output: &Output) -> String {
    let text = output.text.as_str();
    let mut written = String::new();
    let mut from = 0;
    let mut write = |to: usize, written: &mut String| {
        if from < to {
            written.push_str(&attached(&text[from..to]));
        }
        from = to;
    };
    for operation in output.operations() {
        write(operation.byte_offset, &mut written);
        match act(operation.key) {
            Some(Act::Press(combo)) => written.push_str(&format!("{{#{combo}}}")),
            Some(Act::Action(name)) => written.push_str(&format!("{{@{name}}}")),
            None => {}
        }
    }
    write(text.len(), &mut written);
    if written.is_empty() {
        written.push_str("{^^}");
    }
    written
}

/// What a key of the engine does in qlover.
enum Act {
    /// Presses a key combination.
    Press(&'static str),
    /// Does an action of the plugin, whose keys depend on the platform and the input method.
    Action(&'static str),
}

/// Returns what a key does, or `None` for one that does nothing.
fn act(key: Key) -> Option<Act> {
    Some(Act::Press(match key {
        Key::Return => "Return",
        Key::Space => "space",
        Key::Tab => "Tab",
        Key::Backspace => "BackSpace",
        Key::Delete => "Delete",
        Key::Left => "Left",
        Key::Down => "Down",
        Key::Right => "Right",
        Key::Up => "Up",
        Key::Home => "Home",
        Key::End => "End",
        Key::ShiftLeft => "shift(Left)",
        Key::ShiftDown => "shift(Down)",
        Key::ShiftRight => "shift(Right)",
        Key::ShiftUp => "shift(Up)",
        Key::ShiftHome => "shift(Home)",
        Key::ShiftEnd => "shift(End)",
        Key::ShiftReturn => "shift(Return)",
        Key::CtrlReturn => "control(Return)",
        Key::Shift0 => "shift(0)",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::ImeOn => return Some(Act::Action("ime_on")),
        Key::ImeOff => return Some(Act::Action("ime_off")),
        // The engine makes no F13 and F14, and there is no other system for Japanese to select.
        Key::None | Key::F13 | Key::F14 | Key::SelectAlternateSystem => return None,
    }))
}

/// Text to turn into keys.
#[derive(Debug, Serialize, Deserialize)]
pub struct RenderRequest {
    /// Text.
    pub text: String,
    /// Modes, once a stroke set them.
    pub mode: Option<Modes>,
    /// Whether nothing can be held back.
    pub end: bool,
    /// Options of the system.
    #[serde(default)]
    pub options: Options,
}

/// Keys for a text.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderReply {
    /// What to type.
    pub keys: Vec<Keys>,
    /// Number of characters held back.
    pub held: usize,
}

/// Piece to type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keys {
    /// Text to type as it is.
    Text(String),
    /// Text to type by its keys.
    Type(String),
    /// Key combination.
    Press(String),
    /// Action of the plugin.
    Action(String),
}

/// Number of characters that the engine renders at a time, whose room is limited.
const CHUNK: usize = 60;

/// Turns kana into romaji or the keys of a JIS keyboard, holding back a small `っ` at the end,
/// whose romaji depends on the next letter. Returns `None` to type kana as text.
pub fn render(request: &RenderRequest) -> Option<RenderReply> {
    let modes = request.mode.unwrap_or(Modes::initial(request.options));
    let mode = match modes.typing {
        Typing::Kana => return None,
        Typing::Romaji => Mode::Romaji,
        Typing::Jis => Mode::Jis,
    };
    let mut state = State::default();
    state.mode = mode;
    let mut reply = RenderReply::default();
    let chars = request.text.chars().collect::<Vec<_>>();
    // Letters and digits are of dictionaries of the user, and mean something else to the engine.
    let is_plain = |c: &char| c.is_ascii_alphanumeric();
    for run in chars.chunk_by(|a, b| is_plain(a) == is_plain(b)) {
        if is_plain(&run[0]) {
            flush(&mut state, &mut reply)?;
            reply.keys.push(Keys::Text(run.iter().collect()));
            continue;
        }
        for chunk in run.chunks(CHUNK) {
            let mut output = Output::new();
            output.push_text(&chunk.iter().collect::<String>()).ok()?;
            to_keys(&mut output, &mut state).ok()?;
            push_keys(&output, &mut reply.keys);
        }
    }
    if state.pending_sokuon() {
        if request.end {
            flush(&mut state, &mut reply)?;
        } else {
            reply.held = 1;
        }
    }
    Some(reply)
}

/// Types a small `っ` that is held back.
fn flush(state: &mut State, reply: &mut RenderReply) -> Option<()> {
    if state.pending_sokuon() {
        // The engine types it before any key.
        let mut output = Output::new();
        output.push_key(Key::None).ok()?;
        to_keys(&mut output, state).ok()?;
        push_keys(&output, &mut reply.keys);
    }
    Some(())
}

/// Adds the output of the engine, where only ASCII has keys.
fn push_keys(output: &Output, keys: &mut Vec<Keys>) {
    let text = output.text.as_str();
    let mut from = 0;
    let mut push_text = |to: usize, keys: &mut Vec<Keys>| {
        let chars = text[from..to].chars().collect::<Vec<_>>();
        for run in chars.chunk_by(|a, b| a.is_ascii() == b.is_ascii()) {
            let text = run.iter().collect();
            keys.push(if run[0].is_ascii() {
                Keys::Type(text)
            } else {
                Keys::Text(text)
            });
        }
        from = to;
    };
    for operation in output.operations() {
        push_text(operation.byte_offset, keys);
        keys.extend(act(operation.key).map(|act| match act {
            Act::Press(combo) => Keys::Press(combo.to_owned()),
            Act::Action(name) => Keys::Action(name.to_owned()),
        }));
    }
    push_text(text.len(), keys);
}
