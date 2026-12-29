//! Reading a file line by line: which lines are markers, and what they say (RV1, RV2, RV3).

use crate::model::{
    AnswerForm, Review, ReviewAnswer, ReviewBlock, ReviewProblem, ReviewText, ReviewVoice,
    VoiceFlag,
};
use crate::styles::Style;
use std::borrow::Cow;

/// What a line is to `strip` and `check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// Code, or a comment that is not a marker: kept.
    Code,
    /// A marker line (a well-formed one or not).
    Marker,
    /// A comment line that continues the `@@voice` above it.
    Continuation,
}

/// What a file's lines turned out to be.
pub(crate) struct Scan {
    pub review: Review,
    /// One for each line of the file.
    pub roles: Vec<Role>,
}

/// The lines of a file, each with its terminator (`\n` or `\r\n`; the last may have none). No line is empty,
/// and a file ending in a newline has no extra empty line after it.
pub(crate) fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|b| *b == b'\n').collect()
}

fn content(line: &[u8]) -> &[u8] {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}

/// The text of a comment that fills the whole line (only spaces before it), trimmed; `None` when the line is
/// not such a comment. After the opener, repeats of its last character are skipped (`///`, `##`, `;;`, `/**`).
pub(crate) fn comment_text(line: &str, style: Style) -> Option<&str> {
    let t = line.trim_start();
    match style {
        Style::Line(open) => {
            let rest = t.strip_prefix(open)?;
            let last = open.chars().last()?;
            Some(rest.trim_start_matches(last).trim())
        }
        Style::Block(open, close) => {
            let rest = t.strip_prefix(open)?;
            let last = open.chars().last()?;
            let rest = rest
                .trim_start_matches(last)
                .trim_end()
                .strip_suffix(close)?;
            Some(rest.trim())
        }
    }
}

/// The text of a comment line that may continue a voice (RV2): a comment of the style whose opener is followed by
/// a space or by the line's end, so `///`, `//!`, `/** */` and `#!` are not one. Never empty: an empty
/// comment line ends the voice.
fn continuation_text(line: &str, style: Style) -> Option<&str> {
    let t = line.trim_start();
    let open = match style {
        Style::Line(open) | Style::Block(open, _) => open,
    };
    let rest = t.strip_prefix(open)?;
    if !(rest.is_empty() || rest.starts_with(char::is_whitespace)) {
        return None;
    }
    comment_text(line, style).filter(|c| !c.is_empty())
}

enum Marker<'a> {
    /// A block's start: its title, its id, and what is wrong with the id.
    Start(&'a str, Option<&'a str>, Option<String>),
    End,
    Voice(&'a str),
    Proof(&'a str),
    Answers(&'a str),
    Bad(String),
}

/// `text` begins with `word` as a whole word.
fn after<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    text.strip_prefix(word)
        .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
}

/// An id (RV6) is letters, digits and `-`.
pub(crate) fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn marker(text: &str) -> Option<Marker<'_>> {
    if let Some(rest) = after(text, "@@voice") {
        return Some(Marker::Voice(rest.trim()));
    }
    if let Some(rest) = after(text, "@@proof") {
        return Some(Marker::Proof(rest.trim()));
    }
    if let Some(rest) = after(text, "@@answers") {
        return Some(Marker::Answers(rest.trim()));
    }
    let rest = after(text, "@@review")?.trim();
    if rest == "end" {
        return Some(Marker::End);
    }
    if let Some(tail) = rest.strip_prefix("start")
        && (tail.is_empty()
            || tail.starts_with(char::is_whitespace)
            || tail.starts_with([':', '#']))
    {
        let tail = tail.trim_start();
        let (id, tail) = match tail.strip_prefix('#') {
            Some(r) => match r.split_once(':') {
                Some((id, _)) => (Some(id.trim()), &r[id.len()..]),
                None => (Some(r.trim()), r),
            },
            None => (None, tail),
        };
        let bad_id = id
            .filter(|i| !id_ok(i))
            .map(|i| format!("`{i}` is not an id: use letters, digits and `-`, as in `@@review start #load: <title>`"));
        return Some(match tail.strip_prefix(':') {
            Some(title) => Marker::Start(title.trim(), id.filter(|i| id_ok(i)), bad_id),
            None if id.is_some() => Marker::Bad(
                "`@@review start #id` needs a colon before the title: `@@review start #id: <title>`"
                    .to_owned(),
            ),
            None => Marker::Bad(
                "`@@review start` needs a colon before the title: `@@review start: <title>`"
                    .to_owned(),
            ),
        });
    }
    Some(Marker::Bad(format!(
        "`@@review {rest}` is not a marker: use `@@review start: <title>` or `@@review end`"
    )))
}

/// The flags in brackets at the start of a voice's text (RV7), the text after them, and what is wrong. A
/// bracket group is flags only when every entry is one lowercase word (so `(see below) …` is text).
fn split_flags(rest: &str) -> (Vec<VoiceFlag>, &str, Vec<String>) {
    let none = (Vec::new(), rest, Vec::new());
    let Some(inner) = rest.strip_prefix('(') else {
        return none;
    };
    let Some((inner, tail)) = inner.split_once(')') else {
        return none;
    };
    let entries: Vec<&str> = inner.split(',').map(str::trim).collect();
    if !entries
        .iter()
        .all(|e| !e.is_empty() && e.chars().all(|c| c.is_ascii_lowercase()))
    {
        return none;
    }
    let (mut flags, mut problems) = (Vec::new(), Vec::new());
    for e in entries {
        let flag = match e {
            "unsure" => VoiceFlag::Unsure,
            "choice" => VoiceFlag::Choice,
            other => {
                problems.push(format!(
                    "`{other}` is not a voice flag: use `unsure` or `choice`"
                ));
                continue;
            }
        };
        if !flags.contains(&flag) {
            flags.push(flag);
        }
    }
    (flags, tail.trim_start(), problems)
}

/// `3 changed: text` of `@@answers`.
fn split_answer(rest: &str) -> Result<(u32, AnswerForm, &str), String> {
    let wrong =
        || "`@@answers` is `@@answers <note number> changed|kept|answered: <text>`".to_owned();
    let (head, text) = rest.split_once(':').ok_or_else(wrong)?;
    let mut words = head.split_whitespace();
    let (Some(n), Some(form), None) = (words.next(), words.next(), words.next()) else {
        return Err(wrong());
    };
    let note: u32 = n.parse().map_err(|_| wrong())?;
    if note == 0 {
        return Err("a note number starts at 1".to_owned());
    }
    let form = match form {
        "changed" => AnswerForm::Changed,
        "kept" => AnswerForm::Kept,
        "answered" => AnswerForm::Answered,
        other => {
            return Err(format!(
                "`{other}` is not a form of answer: use `changed`, `kept` or `answered`"
            ));
        }
    };
    Ok((note, form, text.trim()))
}

/// What the text being read is: a voice, or an answer to a note (`None`: an answer that sits outside a block,
/// whose text is read and dropped).
enum Kind {
    Voice(Vec<VoiceFlag>),
    Answer(Option<(u32, AnswerForm)>),
}

struct Voice {
    kind: Kind,
    line_start: u32,
    line_end: u32,
    text: String,
    texts: Vec<ReviewText>,
}

/// Where `part`, a slice of `base`, is in `base`.
fn offset_in(base: &str, part: &str) -> usize {
    (part.as_ptr() as usize).saturating_sub(base.as_ptr() as usize)
}

/// The byte of `raw` (a line's content) that character offset `at` of its lossy text stands for.
fn byte_at(raw: &[u8], at: usize) -> usize {
    if std::str::from_utf8(raw).is_ok() {
        return at.min(raw.len());
    }
    let mut text = 0usize;
    let mut byte = 0usize;
    for chunk in raw.utf8_chunks() {
        let valid = chunk.valid().len();
        if at <= text + valid {
            return byte + (at - text);
        }
        text += valid;
        byte += valid;
        let bad = chunk.invalid().len();
        if bad > 0 {
            // One replacement character (3 bytes) stands for the bad bytes.
            if at < text + '\u{FFFD}'.len_utf8() {
                return byte;
            }
            text += '\u{FFFD}'.len_utf8();
            byte += bad;
        }
    }
    byte
}

struct Reading {
    review: Review,
    open: Option<ReviewBlock>,
    voice: Option<Voice>,
    ids: Vec<String>,
}

impl Reading {
    fn problem(&mut self, line: u32, message: String) {
        self.review.problems.push(ReviewProblem { line, message });
    }

    /// The voice being read is finished: it belongs to the open block, or to none.
    fn end_voice(&mut self) {
        let Some(v) = self.voice.take() else {
            return;
        };
        match v.kind {
            Kind::Voice(flags) => {
                let voice = ReviewVoice {
                    line_start: v.line_start,
                    line_end: v.line_end,
                    flags,
                    text: v.text,
                    texts: v.texts,
                };
                match &mut self.open {
                    Some(block) => block.voices.push(voice),
                    None => self.review.loose_voices.push(voice),
                }
            }
            Kind::Answer(Some((note, form))) => {
                if let Some(block) = &mut self.open {
                    block.answers.push(ReviewAnswer {
                        note,
                        form,
                        line_start: v.line_start,
                        line_end: v.line_end,
                        text: v.text,
                        texts: v.texts,
                    });
                }
            }
            Kind::Answer(None) => {}
        }
    }

    fn close(&mut self, end_line: u32) {
        if let Some(mut block) = self.open.take() {
            block.end_line = end_line.max(block.start_line);
            self.review.blocks.push(block);
        }
    }
}

pub(crate) fn scan(bytes: &[u8], style: Style) -> Scan {
    let all = lines(bytes);
    let mut roles = Vec::with_capacity(all.len());
    let mut r = Reading {
        review: Review::default(),
        open: None,
        voice: None,
        ids: Vec::new(),
    };
    let mut line_at = 0usize;
    for (i, raw) in all.iter().enumerate() {
        let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let raw_content = content(raw);
        let full: Cow<str> = String::from_utf8_lossy(raw_content);
        let text = if i == 0 {
            full.trim_start_matches('\u{feff}')
        } else {
            &full
        };
        let comment = comment_text(text, style);
        // Where a part of the comment's text is in the file: its bytes, `None` when it is empty.
        let place = |part: &str| -> Option<ReviewText> {
            if part.is_empty() {
                return None;
            }
            let from = offset_in(&full, part);
            let to = from + part.len();
            Some(ReviewText {
                line: n,
                start: line_at + byte_at(raw_content, from),
                end: line_at + byte_at(raw_content, to),
            })
        };
        match comment.and_then(marker) {
            Some(m) => {
                r.end_voice();
                roles.push(Role::Marker);
                match m {
                    Marker::Start(title, id, bad_id) => {
                        if let Some(open) = &r.open {
                            let message = format!(
                                "`@@review start` while the block \"{}\" (line {}) is not closed: that block ends before this line",
                                open.title, open.start_line
                            );
                            r.problem(n, message);
                            r.close(n.saturating_sub(1));
                        }
                        if let Some(message) = bad_id {
                            r.problem(n, message);
                        }
                        let id = id.and_then(|id| {
                            if r.ids.iter().any(|i| i == id) {
                                r.problem(n, format!("the id `{id}` is already used in this file"));
                                None
                            } else {
                                r.ids.push(id.to_owned());
                                Some(id.to_owned())
                            }
                        });
                        r.open = Some(ReviewBlock {
                            id,
                            title: title.to_owned(),
                            title_at: place(title),
                            start_line: n,
                            end_line: n,
                            voices: Vec::new(),
                            proof: None,
                            proof_line: None,
                            answers: Vec::new(),
                        });
                    }
                    Marker::End => {
                        if r.open.is_some() {
                            r.close(n);
                        } else {
                            r.problem(n, "`@@review end` with no block open".to_owned());
                        }
                    }
                    Marker::Voice(rest) => {
                        let (flags, text, problems) = split_flags(rest);
                        for p in problems {
                            r.problem(n, p);
                        }
                        r.voice = Some(Voice {
                            kind: Kind::Voice(flags),
                            line_start: n,
                            line_end: n,
                            text: text.to_owned(),
                            texts: place(text).into_iter().collect(),
                        });
                    }
                    Marker::Proof(name) => {
                        if name.is_empty() || name.contains(char::is_whitespace) {
                            r.problem(n, "`@@proof` is `@@proof <name>`, one word".to_owned());
                        } else if let Some(block) = &mut r.open {
                            if block.proof.is_some() {
                                r.problem(
                                    n,
                                    "a block has one `@@proof`: this one is left out".to_owned(),
                                );
                            } else {
                                block.proof = Some(name.to_owned());
                                block.proof_line = Some(n);
                            }
                        } else {
                            r.problem(
                                n,
                                "`@@proof` outside a block: it belongs inside the block it backs"
                                    .to_owned(),
                            );
                        }
                    }
                    Marker::Answers(rest) => {
                        // A wrong one has no text to continue: the comment lines under it are left alone.
                        let kind_text = match split_answer(rest) {
                            Ok((note, form, text)) if r.open.is_some() => {
                                Some((Kind::Answer(Some((note, form))), text))
                            }
                            Ok((.., text)) => {
                                r.problem(n, "`@@answers` outside a block: it belongs inside the block whose code makes the change".to_owned());
                                Some((Kind::Answer(None), text))
                            }
                            Err(message) => {
                                r.problem(n, message);
                                None
                            }
                        };
                        if let Some((kind, text)) = kind_text {
                            r.voice = Some(Voice {
                                kind,
                                line_start: n,
                                line_end: n,
                                text: text.to_owned(),
                                texts: place(text).into_iter().collect(),
                            });
                        }
                    }
                    Marker::Bad(message) => r.problem(n, message),
                }
            }
            None => match (&mut r.voice, continuation_text(text, style)) {
                (Some(v), Some(c)) => {
                    if !v.text.is_empty() {
                        v.text.push(' ');
                    }
                    v.text.push_str(c);
                    v.texts.extend(place(c));
                    v.line_end = n;
                    roles.push(Role::Continuation);
                }
                _ => {
                    r.end_voice();
                    roles.push(Role::Code);
                }
            },
        }
        line_at += raw.len();
    }
    r.end_voice();
    if let Some(open) = &r.open {
        let message = format!("the block \"{}\" is never closed", open.title);
        let line = open.start_line;
        r.problem(line, message);
        r.close(u32::try_from(all.len()).unwrap_or(u32::MAX));
    }
    Scan {
        review: r.review,
        roles,
    }
}
