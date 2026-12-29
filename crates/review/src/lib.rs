//! `review`
//!
//! Owns: Review blocks in code: the markers an agent writes in a file's comments, what they say, and taking them out again.
//!
//! Must not know: Files, networks, markdown.
//!
//! Requirements: RV1 to RV5 in `requirement/backend.md`. How they are met is in `README.md`.

mod model;
mod scan;
mod styles;
pub mod tour;

pub use model::{
    AnswerForm, Review, ReviewAnswer, ReviewBlock, ReviewProblem, ReviewText, ReviewVoice,
    VoiceFlag,
};
pub use styles::{Entry, Style, TABLE, style_of};

use scan::Role;

/// A marker line that is still in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    /// The line, from 1.
    pub line: u32,
    /// The line's text, trimmed.
    pub text: String,
}

/// What `strip` gives back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stripped {
    /// The file without its marker lines; the file as it was when there were none.
    pub bytes: Vec<u8>,
    /// How many lines were taken out: markers and the continuation lines of each `@@voice` and `@@answers`.
    pub removed: u32,
}

/// The review blocks of a file, read from its comments in the style its `name` says (RV1, RV2). A name with no
/// known style (see [`TABLE`]) gives an empty [`Review`]. Never fails: what is wrong with a marker is in
/// `problems` and the rest is read (RV3).
pub fn parse(name: &str, bytes: &[u8]) -> Review {
    style_of(name).map_or_else(Review::default, |s| scan::scan(bytes, s).review)
}

/// The marker lines of a file, in order: every `@@review`, `@@voice`, `@@proof` and `@@answers` comment line (a continuation line is
/// not one, and goes with its voice or answer).
pub fn markers(name: &str, bytes: &[u8]) -> Vec<Marker> {
    let Some(style) = style_of(name) else {
        return Vec::new();
    };
    let found = scan::scan(bytes, style);
    scan::lines(bytes)
        .iter()
        .zip(&found.roles)
        .enumerate()
        .filter(|(_, (_, role))| **role == Role::Marker)
        .map(|(i, (line, _))| Marker {
            line: u32::try_from(i + 1).unwrap_or(u32::MAX),
            text: String::from_utf8_lossy(line).trim().to_owned(),
        })
        .collect()
}

/// For each line of the file, in order, whether `strip` keeps it (`true`) or takes it out (a marker line, or a
/// `@@voice` or `@@answers` continuation). A name with no known style keeps every line. The count of `true`
/// before a line is how the file's lines are numbered once the markers are out (RV11).
pub fn kept_lines(name: &str, bytes: &[u8]) -> Vec<bool> {
    let all = scan::lines(bytes);
    match style_of(name) {
        None => vec![true; all.len()],
        Some(style) => scan::scan(bytes, style)
            .roles
            .iter()
            .map(|r| *r == Role::Code)
            .collect(),
    }
}

/// The file with every marker line taken out, and each `@@voice`'s continuation lines (RV4). Every other byte is
/// as it was. A file with no markers, or whose name has no known style, comes back unchanged. When the last
/// line has no newline and is taken out, the line before loses its newline too, so the file still ends as it
/// did.
pub fn strip(name: &str, bytes: &[u8]) -> Stripped {
    let unchanged = || Stripped {
        bytes: bytes.to_vec(),
        removed: 0,
    };
    let Some(style) = style_of(name) else {
        return unchanged();
    };
    let found = scan::scan(bytes, style);
    let all = scan::lines(bytes);
    let removed = found.roles.iter().filter(|r| **r != Role::Code).count();
    if removed == 0 {
        return unchanged();
    }
    let mut out = Vec::with_capacity(bytes.len());
    for (line, role) in all.iter().zip(&found.roles) {
        if *role == Role::Code {
            out.extend_from_slice(line);
        }
    }
    let last_cut =
        all.last().is_some_and(|l| !l.ends_with(b"\n")) && found.roles.last() != Some(&Role::Code);
    if last_cut {
        if out.ends_with(b"\r\n") {
            out.truncate(out.len() - 2);
        } else if out.ends_with(b"\n") {
            out.truncate(out.len() - 1);
        }
    }
    const BOM: &[u8] = b"\xef\xbb\xbf";
    if bytes.starts_with(BOM) && !out.starts_with(BOM) {
        out.splice(0..0, BOM.iter().copied());
    }
    Stripped {
        bytes: out,
        removed: u32::try_from(removed).unwrap_or(u32::MAX),
    }
}
