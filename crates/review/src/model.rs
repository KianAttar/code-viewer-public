//! The shape of what is read from a file. Every type is plain data: `serde` writes it as JSON with
//! snake_case names. Lines are numbered from 1, in file order.

use serde::{Deserialize, Serialize};

/// The review blocks of one code file: what an agent wrote in comments to explain it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Review {
    /// The blocks, in file order.
    pub blocks: Vec<ReviewBlock>,
    /// The explanations that sit outside every block, in file order. They belong to no section.
    pub loose_voices: Vec<ReviewVoice>,
    /// What is wrong with the markers, in file order. A problem never stops the reading: the rest of the
    /// file is read as well as it can be.
    pub problems: Vec<ReviewProblem>,
}

/// A stretch of code and the explanations about it, like a section of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReviewBlock {
    /// The id of `@@review start #id: title` (RV6): letters, digits and `-`. `None` for a block with none, or
    /// with an id that is wrong or already used in the file (each a problem).
    pub id: Option<String>,
    /// The text after `@@review start:`, trimmed. It may be empty.
    pub title: String,
    /// Where the title is in the file; `None` when it is empty.
    pub title_at: Option<ReviewText>,
    /// The line of the `start` marker.
    pub start_line: u32,
    /// The line of the `end` marker. A block that was never closed (a problem) ends at the line before the
    /// next `start`, or at the file's last line.
    pub end_line: u32,
    /// The explanations inside the block, in file order.
    pub voices: Vec<ReviewVoice>,
    /// The name in the block's `@@proof` marker (RV8): the proof that backs it. The first one only.
    pub proof: Option<String>,
    /// The line of that marker.
    pub proof_line: Option<u32>,
    /// The `@@answers` markers inside the block (RV9), in file order.
    pub answers: Vec<ReviewAnswer>,
}

/// One explanation to be voiced: the text of an `@@voice` comment and of the comment lines that continue it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReviewVoice {
    /// The line of the `@@voice` marker.
    pub line_start: u32,
    /// The last line of the explanation: the marker's own line when nothing continues it.
    pub line_end: u32,
    /// The flags given in brackets after `@@voice` (RV7), in the order written, each once. The flag words are
    /// not in `text`.
    pub flags: Vec<VoiceFlag>,
    /// What is said: the text after the marker (and its flags) and the continuation lines' text, each trimmed,
    /// joined with one space.
    pub text: String,
    /// Where each line's text is in the file: the text after `@@voice` (left out when empty), then each
    /// continuation line's. `text` is these joined with one space.
    pub texts: Vec<ReviewText>,
}

/// A flag on a voice (RV7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum VoiceFlag {
    /// The agent is not sure, or did not test it.
    Unsure,
    /// A choice the agent made for the reader, which the reader may overrule.
    Choice,
}

/// What an answer to a reader's note did (RV9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum AnswerForm {
    /// The code was changed because of the note.
    Changed,
    /// The code stays as it is, and why.
    Kept,
    /// The note was a question, and this answers it.
    Answered,
}

/// An answer to one of the reader's notes: `@@answers 3 changed: text`, and the comment lines that continue
/// it (RV9). Voiced like a voice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReviewAnswer {
    /// The reader's note number.
    pub note: u32,
    /// What was done.
    pub form: AnswerForm,
    /// The line of the `@@answers` marker.
    pub line_start: u32,
    /// The last line of the text.
    pub line_end: u32,
    /// What is said, as a voice's `text`.
    pub text: String,
    /// Where each line's text is in the file, as a voice's `texts`.
    pub texts: Vec<ReviewText>,
}

/// A stretch of one line's comment text, in bytes of the file as it was given (end not included).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReviewText {
    /// The line, from 1.
    pub line: u32,
    /// The first byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

/// Something wrong with a marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReviewProblem {
    /// The line it is about.
    pub line: u32,
    /// What is wrong, in plain words.
    pub message: String,
}
