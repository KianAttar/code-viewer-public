//! The tour file `.code-viewer-tour.md` (RV10): what the agent writes beside its review blocks, read line by
//! line. It is plain markdown, but only its headings and list items are read here, and the tour file's
//! document (`document`) is made by the ordinary markdown builder: a section's number here is the section's
//! number there.
//!
//! Never fails: what is wrong is a problem line and the rest is read.

use crate::model::{AnswerForm, ReviewProblem};
use crate::scan::id_ok;
use serde::{Deserialize, Serialize};

/// The tour file's name, at the repository's root.
pub const FILE_NAME: &str = ".code-viewer-tour.md";

/// The problem a tour file with no `## Stops` gets. A plan (a notes commit with no code under it) has none to
/// give, so the server leaves this one out of a plan's answer.
pub const NO_STOPS: &str = "the tour file has no `## Stops`";

/// What the tour file says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourFile {
    /// The text of the first heading before `## Stops`: the change's title. `None` when there is none.
    pub title: Option<String>,
    /// How many of the tour file's document sections are the opening: everything before `## Stops` (section 0
    /// is what precedes the first heading). With no `## Stops` it is every section before the first known
    /// `##` section, or all of them.
    pub opening_sections: usize,
    /// The `## Stops` list, in tour order.
    pub stops: Vec<TourStop>,
    /// The `###` sections of `## Removed`.
    pub removed: Vec<TourRemoved>,
    /// The `## To do` items (RV12): the plan's work, with states.
    pub todo: Vec<TourTodo>,
    /// The `## Proofs` items.
    pub proofs: Vec<TourProof>,
    /// The `###` sections of `## Answers`.
    pub answers: Vec<TourAnswer>,
    /// The `## Not toured` items.
    pub not_toured: Vec<TourNotToured>,
    /// What is wrong, in file order. `line` is the tour file's line.
    pub problems: Vec<ReviewProblem>,
}

/// A line range, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourLines {
    /// The first line.
    pub start: u32,
    /// The last line.
    pub end: u32,
}

/// Where a removed stop's code was: in the base commit, which never moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourRemovedAt {
    /// The file's path.
    pub path: String,
    /// The lines of the base's file; `None` for the whole file.
    pub lines: Option<TourLines>,
}

/// Where a marker-free stop's code is: lines of the code commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourLinesAt {
    /// The file's path.
    pub path: String,
    /// The code commit's lines.
    pub lines: TourLines,
}

/// One item of `## Stops`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourStop {
    /// The tour file's line.
    pub line: u32,
    /// The id, without the `#`.
    pub id: String,
    /// Set for `removed <path>[:<a>-<b>] #id`; `None` for a stop that is a review block.
    pub removed: Option<TourRemovedAt>,
    /// Set for `lines <path>:<a>-<b> #id` (RV11): a stop on code with no comment style to hold a marker. Its words
    /// are a `### #id: Title` section under `## Removed`, as a removed stop's are.
    pub at: Option<TourLinesAt>,
}

/// A `### #id: Title` section of `## Removed`: the words of a removed stop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourRemoved {
    /// The heading's line.
    pub line: u32,
    /// The section's number in the tour file's document.
    pub section: usize,
    /// The id, without the `#`.
    pub id: String,
    /// The title after the colon.
    pub title: String,
    /// The text under the heading, its lines trimmed and joined with a space.
    pub text: String,
}

/// The state of a `## To do` item: `- [ ]`, `- [~]` or `- [x]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum TodoState {
    /// `- [ ]`
    Open,
    /// `- [~]`
    Doing,
    /// `- [x]`
    Done,
}

/// One item of `## To do`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourTodo {
    /// The item's first line.
    pub line: u32,
    /// Its state.
    pub state: TodoState,
    /// The rest of the item, lines joined with a space.
    pub text: String,
}

/// What an item of `## Proofs` says its state is. The agent's word, not a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ProofState {
    /// `(passing)`
    Passing,
    /// `(failing)`
    Failing,
    /// `(not run)`
    NotRun,
}

/// One item of `## Proofs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourProof {
    /// The item's first line.
    pub line: u32,
    /// The name in backticks that begins the item.
    pub name: String,
    /// The state in brackets after it; `None` when absent or not known (a problem).
    pub stated: Option<ProofState>,
    /// The rest of the item, lines joined with a space.
    pub text: String,
    /// The paths in backticks after the name, in order (a backticked piece with a space in it is a command,
    /// not a path). The files the server watches; what "Open" opens is the first that exists in the code
    /// commit.
    pub paths: Vec<String>,
    /// The first URL in the item, the target when no path exists.
    pub url: Option<String>,
}

/// A `### <n> kept|answered` section of `## Answers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourAnswer {
    /// The heading's line.
    pub line: u32,
    /// The section's number in the tour file's document.
    pub section: usize,
    /// The reader's note number.
    pub note: u32,
    /// `kept` or `answered`.
    pub form: AnswerForm,
    /// The text under the heading, its lines trimmed and joined with a space.
    pub text: String,
}

/// Why a piece of the change is not toured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum NotTouredKind {
    /// A change with nothing to explain (a lock file's order).
    Mechanical,
    /// Made by a tool.
    Generated,
    /// Left out on purpose. Written `left out`, as the item is.
    #[serde(rename = "left out")]
    LeftOut,
}

/// One item of `## Not toured`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TourNotToured {
    /// The item's line.
    pub line: u32,
    /// The file's path.
    pub path: String,
    /// The code commit's lines; `None` for the whole file.
    pub lines: Option<TourLines>,
    /// The kind.
    pub kind: NotTouredKind,
    /// Why, as written.
    pub why: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Opening,
    Stops,
    Removed,
    Todo,
    Proofs,
    Answers,
    NotToured,
    Unknown,
}

/// An ATX heading line: up to three spaces, one to six `#`, then a space or the end. `None` for any other.
fn atx(line: &str) -> Option<(usize, &str)> {
    let t = line.trim_end();
    let indent = t.len() - t.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let t = &t[indent..];
    let hashes = t.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &t[hashes..];
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let rest = rest.trim();
    // A closing run of `#` is not part of the text.
    let closed = rest.trim_end_matches('#');
    let text = if closed.is_empty() || closed.ends_with([' ', '\t']) {
        closed.trim()
    } else {
        rest
    };
    Some((hashes, text))
}

/// A line that opens or closes a fenced code block: three or more backticks or tildes.
fn fence(line: &str) -> Option<char> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    (t.chars().take_while(|x| *x == c).count() >= 3).then_some(c)
}

/// The item's text of a list line (`- `, `* `, `+ `), `None` for any other.
fn bullet(line: &str) -> Option<&str> {
    let t = line.trim_start();
    ["- ", "* ", "+ "]
        .iter()
        .find_map(|b| t.strip_prefix(b))
        .map(str::trim)
}

fn parse_lines(text: &str) -> Option<TourLines> {
    let (a, b) = text.split_once('-')?;
    let (start, end): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
    (start >= 1 && end >= start).then_some(TourLines { start, end })
}

/// `path` or `path:a-b`.
fn path_and_lines(token: &str) -> Result<(String, Option<TourLines>), String> {
    match token.rsplit_once(':') {
        Some((path, range)) if !path.is_empty() && range.contains(|c: char| c.is_ascii_digit()) => {
            parse_lines(range)
                .map(|l| (path.to_owned(), Some(l)))
                .ok_or_else(|| format!("`{range}` is not a line range: use `<first>-<last>`"))
        }
        _ => Ok((token.to_owned(), None)),
    }
}

fn parse_stop(line: u32, text: &str) -> Result<TourStop, String> {
    let wrong = || {
        "a stop is `#id`, `removed <path>[:<first>-<last>] #id` or `lines <path>:<first>-<last> #id`".to_owned()
    };
    let id_of = |t: &str| -> Result<String, String> {
        let id = t.strip_prefix('#').ok_or_else(wrong)?;
        if id_ok(id) {
            Ok(id.to_owned())
        } else {
            Err(format!("`{id}` is not an id: use letters, digits and `-`"))
        }
    };
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.as_slice() {
        [id] => Ok(TourStop {
            line,
            id: id_of(id)?,
            removed: None,
            at: None,
        }),
        ["removed", at, id] => {
            let (path, lines) = path_and_lines(at)?;
            Ok(TourStop {
                line,
                id: id_of(id)?,
                removed: Some(TourRemovedAt { path, lines }),
                at: None,
            })
        }
        ["lines", at, id] => {
            let (path, lines) = path_and_lines(at)?;
            let lines = lines.ok_or_else(|| {
                "a `lines` stop needs its lines: `lines <path>:<first>-<last> #id`".to_owned()
            })?;
            Ok(TourStop {
                line,
                id: id_of(id)?,
                removed: None,
                at: Some(TourLinesAt { path, lines }),
            })
        }
        _ => Err(wrong()),
    }
}

/// The backticked pieces of an item, in order, and the first URL.
fn pieces(text: &str) -> (Vec<&str>, Option<String>) {
    let mut ticks = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        ticks.push(&after[..close]);
        rest = &after[close + 1..];
    }
    let url = text.split_whitespace().find_map(|w| {
        let at = w.find("https://").or_else(|| w.find("http://"))?;
        let u = w[at..].trim_end_matches(['.', ',', ';', ')', '>', '`']);
        (u.len() > 8).then(|| u.to_owned())
    });
    (ticks, url)
}

fn parse_proof(line: u32, text: &str) -> Result<(TourProof, Option<String>), String> {
    let wrong = || "a proof is `` `name` `` then its state in brackets, then what it is".to_owned();
    let rest = text.strip_prefix('`').ok_or_else(wrong)?;
    let (name, rest) = rest.split_once('`').ok_or_else(wrong)?;
    if name.is_empty() || name.contains(char::is_whitespace) {
        return Err(wrong());
    }
    let rest = rest.trim_start();
    let (stated, problem, rest) = match rest
        .strip_prefix('(')
        .and_then(|r| r.split_once(')'))
        .or_else(|| rest.strip_prefix('[').and_then(|r| r.split_once(']')))
    {
        Some((state, tail)) => match state.trim() {
            "passing" => (Some(ProofState::Passing), None, tail),
            "failing" => (Some(ProofState::Failing), None, tail),
            "not run" => (Some(ProofState::NotRun), None, tail),
            other => (
                None,
                Some(format!(
                    "`{other}` is not a proof's state: use `passing`, `failing` or `not run`"
                )),
                tail,
            ),
        },
        None => (None, None, rest),
    };
    let rest = rest.trim_start_matches([':', ' ']).trim();
    let (ticks, url) = pieces(rest);
    let paths = ticks
        .into_iter()
        .filter(|t| !t.is_empty() && !t.contains(char::is_whitespace))
        .map(str::to_owned)
        .collect();
    Ok((
        TourProof {
            line,
            name: name.to_owned(),
            stated,
            text: rest.to_owned(),
            paths,
            url,
        },
        problem,
    ))
}

fn parse_todo(line: u32, text: &str) -> Result<TourTodo, String> {
    let wrong = || "a to-do item is `- [ ] text`, `- [~] text` or `- [x] text`".to_owned();
    let rest = text.strip_prefix('[').ok_or_else(wrong)?;
    let mut chars = rest.chars();
    let mark = chars.next().ok_or_else(wrong)?;
    let rest = chars.as_str().strip_prefix(']').ok_or_else(wrong)?;
    let state = match mark {
        ' ' => TodoState::Open,
        '~' => TodoState::Doing,
        'x' | 'X' => TodoState::Done,
        _ => return Err(wrong()),
    };
    let text = rest.trim();
    if text.is_empty() {
        return Err("a to-do item says what is to be done".to_owned());
    }
    Ok(TourTodo {
        line,
        state,
        text: text.to_owned(),
    })
}

fn parse_not_toured(line: u32, text: &str) -> Result<TourNotToured, String> {
    let wrong =
        || "an item is `<path>[:<first>-<last>] mechanical|generated|left out: <why>`".to_owned();
    let (token, rest) = text.split_once(char::is_whitespace).ok_or_else(wrong)?;
    let (path, lines) = path_and_lines(token)?;
    let (kind, why) = rest.split_once(':').ok_or_else(wrong)?;
    let kind = match kind
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .as_str()
    {
        "mechanical" => NotTouredKind::Mechanical,
        "generated" => NotTouredKind::Generated,
        "left out" => NotTouredKind::LeftOut,
        other => {
            return Err(format!(
                "`{other}` is not a kind: use `mechanical`, `generated` or `left out`"
            ));
        }
    };
    Ok(TourNotToured {
        line,
        path,
        lines,
        kind,
        why: why.trim().to_owned(),
    })
}

/// A section the lines under a `###` heading belong to.
enum Open {
    None,
    Removed(usize),
    Answer(usize),
}

/// Reads a tour file (RV10). Any bytes at all give a [`TourFile`].
pub fn parse(bytes: &[u8]) -> TourFile {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let mut out = TourFile::default();
    let mut part = Part::Opening;
    let mut part_seen = [false; 6];
    // The section a heading opens is its position among the headings, 1 for the first: section 0 is what
    // precedes it.
    let mut headings = 0usize;
    let mut fenced: Option<char> = None;
    let mut open = Open::None;
    let mut opening_ended = false;
    let mut item: Option<(u32, String)> = None;
    // Items are read when they end, so a continuation line can join them.
    let mut items: Vec<(Part, u32, String)> = Vec::new();

    let flush =
        |item: &mut Option<(u32, String)>, part: Part, items: &mut Vec<(Part, u32, String)>| {
            if let Some((line, t)) = item.take() {
                items.push((part, line, t));
            }
        };

    for (i, raw) in text.lines().enumerate() {
        let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if let Some(c) = fence(raw) {
            match fenced {
                None => fenced = Some(c),
                Some(f) if f == c => fenced = None,
                Some(_) => {}
            }
            continue;
        }
        if fenced.is_some() {
            continue;
        }
        if let Some((level, title)) = atx(raw) {
            flush(&mut item, part, &mut items);
            open = Open::None;
            headings += 1;
            let section = headings;
            match level {
                1 | 2 => {
                    part = match title {
                        "Stops" if level == 2 => Part::Stops,
                        "Removed" if level == 2 => Part::Removed,
                        "To do" if level == 2 => Part::Todo,
                        "Proofs" if level == 2 => Part::Proofs,
                        "Answers" if level == 2 => Part::Answers,
                        "Not toured" if level == 2 => Part::NotToured,
                        _ if !opening_ended => Part::Opening,
                        _ => {
                            out.problems.push(ReviewProblem {
                                line: n,
                                message: format!("`{title}` is not a section of a tour file: use `## Stops`, `## Removed`, `## To do`, `## Proofs`, `## Answers` or `## Not toured`"),
                            });
                            Part::Unknown
                        }
                    };
                    if part == Part::Opening && out.title.is_none() {
                        out.title = Some(title.to_owned());
                    }
                    if part != Part::Opening && part != Part::Unknown {
                        if !opening_ended {
                            out.opening_sections = section;
                            opening_ended = true;
                        }
                        let slot = match part {
                            Part::Stops => 0,
                            Part::Removed => 1,
                            Part::Proofs => 2,
                            Part::Answers => 3,
                            Part::NotToured => 4,
                            _ => 5,
                        };
                        if std::mem::replace(&mut part_seen[slot], true) {
                            out.problems.push(ReviewProblem {
                                line: n,
                                message: format!("`## {title}` is given twice"),
                            });
                        }
                    }
                }
                _ => match part {
                    Part::Removed => match removed_heading(title) {
                        Ok((id, t)) => {
                            out.removed.push(TourRemoved {
                                line: n,
                                section,
                                id,
                                title: t,
                                text: String::new(),
                            });
                            open = Open::Removed(out.removed.len() - 1);
                        }
                        Err(m) => out.problems.push(ReviewProblem {
                            line: n,
                            message: m,
                        }),
                    },
                    Part::Answers => match answer_heading(title) {
                        Ok((note, form)) => {
                            out.answers.push(TourAnswer {
                                line: n,
                                section,
                                note,
                                form,
                                text: String::new(),
                            });
                            open = Open::Answer(out.answers.len() - 1);
                        }
                        Err(m) => out.problems.push(ReviewProblem {
                            line: n,
                            message: m,
                        }),
                    },
                    Part::Opening => {
                        if out.title.is_none() {
                            out.title = Some(title.to_owned());
                        }
                    }
                    Part::Unknown => {}
                    _ => out.problems.push(ReviewProblem {
                        line: n,
                        message: format!(
                            "a `###` heading has no place under `## {}`",
                            part_name(part)
                        ),
                    }),
                },
            }
            continue;
        }
        let t = raw.trim();
        match part {
            Part::Stops | Part::Todo | Part::Proofs | Part::NotToured => {
                if let Some(b) = bullet(raw) {
                    flush(&mut item, part, &mut items);
                    item = Some((n, b.to_owned()));
                } else if t.is_empty() {
                    flush(&mut item, part, &mut items);
                } else if let Some((_, cur)) = &mut item {
                    cur.push(' ');
                    cur.push_str(t);
                } else {
                    out.problems.push(ReviewProblem {
                        line: n,
                        message: format!(
                            "under `## {}` only list items are read: this line is left out",
                            part_name(part)
                        ),
                    });
                }
            }
            Part::Removed | Part::Answers => {
                if t.is_empty() {
                    continue;
                }
                let target = match open {
                    Open::Removed(k) => Some(&mut out.removed[k].text),
                    Open::Answer(k) => Some(&mut out.answers[k].text),
                    Open::None => None,
                };
                match target {
                    Some(s) => {
                        if !s.is_empty() {
                            s.push(' ');
                        }
                        s.push_str(t);
                    }
                    None => out.problems.push(ReviewProblem {
                        line: n,
                        message: format!(
                            "under `## {}` the words go in `###` sections: this line is left out",
                            part_name(part)
                        ),
                    }),
                }
            }
            Part::Opening | Part::Unknown => {}
        }
    }
    flush(&mut item, part, &mut items);
    if !opening_ended {
        out.opening_sections = headings + 1;
    }
    for (part, line, t) in items {
        match part {
            Part::Stops => match parse_stop(line, &t) {
                Ok(stop) => out.stops.push(stop),
                Err(m) => out.problems.push(ReviewProblem { line, message: m }),
            },
            Part::Todo => match parse_todo(line, &t) {
                Ok(x) => out.todo.push(x),
                Err(m) => out.problems.push(ReviewProblem { line, message: m }),
            },
            Part::Proofs => match parse_proof(line, &t) {
                Ok((p, problem)) => {
                    if let Some(m) = problem {
                        out.problems.push(ReviewProblem { line, message: m });
                    }
                    out.proofs.push(p);
                }
                Err(m) => out.problems.push(ReviewProblem { line, message: m }),
            },
            _ => match parse_not_toured(line, &t) {
                Ok(x) => out.not_toured.push(x),
                Err(m) => out.problems.push(ReviewProblem { line, message: m }),
            },
        }
    }
    check_ids(&mut out);
    check_proofs_and_answers(&mut out);
    if !part_seen[0] {
        out.problems.push(ReviewProblem {
            line: 1,
            message: NO_STOPS.to_owned(),
        });
    }
    out.problems.sort_by_key(|p| p.line);
    out
}

fn part_name(p: Part) -> &'static str {
    match p {
        Part::Stops => "Stops",
        Part::Removed => "Removed",
        Part::Todo => "To do",
        Part::Proofs => "Proofs",
        Part::Answers => "Answers",
        Part::NotToured => "Not toured",
        Part::Opening | Part::Unknown => "",
    }
}

/// `#id: Title` of a `### ` heading under `## Removed`.
fn removed_heading(title: &str) -> Result<(String, String), String> {
    let wrong = || "a removed stop's heading is `### #id: Title`".to_owned();
    let rest = title.strip_prefix('#').ok_or_else(wrong)?;
    let (id, t) = rest.split_once(':').ok_or_else(wrong)?;
    let id = id.trim();
    if !id_ok(id) {
        return Err(format!("`{id}` is not an id: use letters, digits and `-`"));
    }
    Ok((id.to_owned(), t.trim().to_owned()))
}

/// `3 kept` of a `### ` heading under `## Answers`.
fn answer_heading(title: &str) -> Result<(u32, AnswerForm), String> {
    let wrong = || {
        "an answer's heading is `### <note number> kept` or `### <note number> answered`".to_owned()
    };
    let mut words = title.split_whitespace();
    let (Some(n), Some(form), None) = (words.next(), words.next(), words.next()) else {
        return Err(wrong());
    };
    let note: u32 = n.parse().map_err(|_| wrong())?;
    if note == 0 {
        return Err("a note number starts at 1".to_owned());
    }
    match form {
        "kept" => Ok((note, AnswerForm::Kept)),
        "answered" => Ok((note, AnswerForm::Answered)),
        _ => Err(wrong()),
    }
}

fn check_ids(out: &mut TourFile) {
    let mut seen: Vec<&str> = Vec::new();
    let mut problems = Vec::new();
    for s in &out.stops {
        if seen.contains(&s.id.as_str()) {
            problems.push(ReviewProblem {
                line: s.line,
                message: format!("the stop `#{}` is listed twice", s.id),
            });
        }
        seen.push(&s.id);
    }
    for r in &out.removed {
        match out.stops.iter().find(|s| s.id == r.id) {
            Some(s) if s.removed.is_some() || s.at.is_some() => {}
            Some(_) => problems.push(ReviewProblem {
                line: r.line,
                message: format!(
                    "`#{}` is a stop in code, not a removed or `lines` one: its words are in the code",
                    r.id
                ),
            }),
            None => problems.push(ReviewProblem {
                line: r.line,
                message: format!("`#{}` is not in `## Stops`", r.id),
            }),
        }
    }
    for s in &out.stops {
        if (s.removed.is_some() || s.at.is_some()) && !out.removed.iter().any(|r| r.id == s.id) {
            problems.push(ReviewProblem {
                line: s.line,
                message: format!(
                    "the stop `#{}` has no `### #{}: …` section under `## Removed`",
                    s.id, s.id
                ),
            });
        }
    }
    out.problems.extend(problems);
}

fn check_proofs_and_answers(out: &mut TourFile) {
    let mut problems = Vec::new();
    for (i, p) in out.proofs.iter().enumerate() {
        if out.proofs[..i].iter().any(|q| q.name == p.name) {
            problems.push(ReviewProblem {
                line: p.line,
                message: format!("the proof `{}` is listed twice", p.name),
            });
        }
    }
    for (i, a) in out.answers.iter().enumerate() {
        if out.answers[..i].iter().any(|b| b.note == a.note) {
            problems.push(ReviewProblem {
                line: a.line,
                message: format!("note {} is answered twice", a.note),
            });
        }
    }
    out.problems.extend(problems);
}

#[cfg(test)]
mod tests {
    use super::atx;

    #[test]
    fn atx_headings() {
        assert_eq!(atx("## Stops"), Some((2, "Stops")));
        assert_eq!(atx("### 3 kept ##"), Some((3, "3 kept")));
        assert_eq!(atx("#tag"), None);
        assert_eq!(atx("    ## code"), None);
        assert_eq!(atx("####### seven"), None);
        assert_eq!(atx("#"), Some((1, "")));
    }
}
