//! RV6 to RV9: the markers beyond RV2 (an id, flags on a voice, a proof, an answer). Each is read in every
//! comment style, each wrong form is a problem and never stops the reading, and `strip` and `check` see each.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use review::{AnswerForm, Review, Style, TABLE, VoiceFlag, markers, parse, strip};

fn names() -> Vec<(String, Style)> {
    let mut out = Vec::new();
    for e in TABLE {
        for x in e.extensions {
            out.push((format!("dir/file.{x}"), e.style));
        }
        for n in e.names {
            out.push(((*n).to_owned(), e.style));
        }
    }
    out
}

fn comment(style: Style, text: &str) -> String {
    match style {
        Style::Line(op) => format!("{op} {text}"),
        Style::Block(open, close) => format!("{open} {text} {close}"),
    }
}

/// Lines of comments written in the file's own style.
fn file(style: Style, lines: &[&str]) -> String {
    let mut s = lines
        .iter()
        .map(|l| {
            if l.is_empty() || l.starts_with('~') {
                l.trim_start_matches('~').to_owned()
            } else {
                comment(style, l)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    s.push('\n');
    s
}

/// The review of `lines`, written in the style of every name in the table, each checked by `check`.
fn every_style(lines: &[&str], check: impl Fn(&str, &str, &Review)) {
    for (name, style) in names() {
        let text = file(style, lines);
        let r = parse(&name, text.as_bytes());
        check(&name, &text, &r);
    }
}

// covers: RV6
#[test]
fn rv6_a_block_has_an_id_in_every_style() {
    every_style(
        &[
            "@@review start #load: How settings are loaded",
            "@@voice Text.",
            "@@review end",
            "@@review start: no id",
            "@@review end",
            "@@review start #a-1 : spaced",
            "@@review end",
        ],
        |name, _, r| {
            assert!(r.problems.is_empty(), "{name}: {:?}", r.problems);
            let ids: Vec<_> = r.blocks.iter().map(|b| b.id.as_deref()).collect();
            assert_eq!(ids, [Some("load"), None, Some("a-1")], "{name}");
            assert_eq!(r.blocks[0].title, "How settings are loaded", "{name}");
            assert_eq!(r.blocks[2].title, "spaced", "{name}");
        },
    );
}

// covers: RV6, RV3
#[test]
fn rv6_a_wrong_id_is_a_problem_and_the_block_is_still_read() {
    let text = "// @@review start #load_it: Title\n// @@review end\n\
                // @@review start #one: A\n// @@review end\n\
                // @@review start #one: B\n// @@review end\n\
                // @@review start #nocolon\n// @@review end\n\
                // @@review start #: x\n// @@review end\n";
    let r = parse("a.ts", text.as_bytes());
    let lines: Vec<u32> = r.problems.iter().map(|p| p.line).collect();
    assert_eq!(lines, [1, 5, 7, 8, 9], "{:?}", r.problems);
    assert!(r.problems[0].message.contains("not an id"));
    assert!(r.problems[1].message.contains("already used"));
    assert!(r.problems[2].message.contains("colon"));
    let ids: Vec<_> = r.blocks.iter().map(|b| b.id.as_deref()).collect();
    // `#nocolon` is no block start: its end is a problem too, so the lines above hold the blocks that exist.
    assert_eq!(ids[..3], [None, Some("one"), None], "{ids:?}");
    assert_eq!(r.blocks[0].title, "Title");
}

// covers: RV7
#[test]
fn rv7_flags_belong_to_the_voice_and_are_not_voiced_in_every_style() {
    every_style(
        &[
            "@@review start #a: A",
            "@@voice (unsure) The retry count is a guess,",
            "so check it.",
            "@@voice (choice) I kept the old name.",
            "@@voice (unsure, choice) Both.",
            "@@voice (choice, choice) Once.",
            "@@voice (see below) is text, not flags.",
            "@@voice No flags.",
            "@@review end",
        ],
        |name, text, r| {
            assert!(r.problems.is_empty(), "{name}: {:?}", r.problems);
            let v = &r.blocks[0].voices;
            let flags: Vec<_> = v.iter().map(|v| v.flags.clone()).collect();
            use VoiceFlag::{Choice, Unsure};
            assert_eq!(
                flags,
                [
                    vec![Unsure],
                    vec![Choice],
                    vec![Unsure, Choice],
                    vec![Choice],
                    vec![],
                    vec![]
                ],
                "{name}"
            );
            assert_eq!(
                v[0].text, "The retry count is a guess, so check it.",
                "{name}"
            );
            assert_eq!(v[4].text, "(see below) is text, not flags.", "{name}");
            // The places say where the voiced words are, never the flag word.
            let at = v[0].texts[0];
            assert_eq!(
                &text[at.start..at.end],
                "The retry count is a guess,",
                "{name}"
            );
        },
    );
}

// covers: RV7, RV3
#[test]
fn rv7_an_unknown_flag_is_a_problem_and_the_voice_is_still_read() {
    let text = "// @@review start: A\n// @@voice (unsur) Text.\n// @@voice (unsure, maybe) More.\n// @@review end\n";
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(
        r.problems.iter().map(|p| p.line).collect::<Vec<_>>(),
        [2, 3]
    );
    assert!(r.problems[0].message.contains("`unsur`"));
    let v = &r.blocks[0].voices;
    assert_eq!((v[0].text.as_str(), v[0].flags.len()), ("Text.", 0));
    assert_eq!(
        (v[1].text.as_str(), v[1].flags.clone()),
        ("More.", vec![VoiceFlag::Unsure])
    );
}

// covers: RV8
#[test]
fn rv8_a_block_names_its_proof_in_every_style() {
    every_style(
        &[
            "@@review start #a: A",
            "@@proof settings-tests",
            "@@voice Text.",
            "@@review end",
            "@@review start #b: B",
            "@@review end",
        ],
        |name, _, r| {
            assert!(r.problems.is_empty(), "{name}: {:?}", r.problems);
            assert_eq!(
                r.blocks[0].proof.as_deref(),
                Some("settings-tests"),
                "{name}"
            );
            assert_eq!(r.blocks[0].proof_line, Some(2), "{name}");
            assert_eq!(r.blocks[1].proof, None, "{name}");
        },
    );
}

// covers: RV8, RV3
#[test]
fn rv8_a_proof_with_no_name_outside_a_block_or_given_twice_is_a_problem() {
    let text = "// @@proof out\n// @@review start: A\n// @@proof\n// @@proof two words\n// @@proof one\n// @@proof two\n// @@review end\n";
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(
        r.problems.iter().map(|p| p.line).collect::<Vec<_>>(),
        [1, 3, 4, 6]
    );
    assert_eq!(r.blocks[0].proof.as_deref(), Some("one"));
    // every one is still a marker line, so none is left behind by strip
    assert_eq!(markers("a.ts", text.as_bytes()).len(), 7);
    assert_eq!(strip("a.ts", text.as_bytes()).bytes, b"");
}

// covers: RV9
#[test]
fn rv9_an_answer_continues_like_a_voice_in_every_style() {
    every_style(
        &[
            "@@review start #a: A",
            "@@voice Said.",
            "@@answers 3 changed: moved the check",
            "before the loop.",
            "@@answers 5 kept: it stays.",
            "@@answers 6 answered:",
            "per process.",
            "@@review end",
        ],
        |name, text, r| {
            assert!(r.problems.is_empty(), "{name}: {:?}", r.problems);
            let b = &r.blocks[0];
            assert_eq!(b.voices.len(), 1, "{name}");
            let got: Vec<_> = b
                .answers
                .iter()
                .map(|a| (a.note, a.form, a.text.as_str(), a.line_start, a.line_end))
                .collect();
            assert_eq!(
                got,
                [
                    (
                        3,
                        AnswerForm::Changed,
                        "moved the check before the loop.",
                        3,
                        4
                    ),
                    (5, AnswerForm::Kept, "it stays.", 5, 5),
                    (6, AnswerForm::Answered, "per process.", 6, 7),
                ],
                "{name}"
            );
            let said: Vec<&str> = b.answers[0]
                .texts
                .iter()
                .map(|t| &text[t.start..t.end])
                .collect();
            assert_eq!(said, ["moved the check", "before the loop."], "{name}");
        },
    );
}

// covers: RV9, RV3
#[test]
fn rv9_a_wrong_answer_is_a_problem_and_its_lines_are_still_markers() {
    let text = "// @@review start: A\n\
                // @@answers\n// @@answers 0 kept: zero\n// @@answers 2 done: x\n// @@answers x kept: y\n\
                // @@answers 4 kept: fine\n// @@review end\n// @@answers 1 kept: outside\n// goes with it\n// @@answers\n// stays\n";
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(
        r.problems.iter().map(|p| p.line).collect::<Vec<_>>(),
        [2, 3, 4, 5, 8, 10]
    );
    assert_eq!(r.blocks[0].answers.len(), 1);
    assert_eq!(r.blocks[0].answers[0].note, 4);
    // A wrong marker is stripped alone; the one outside a block takes its continuation line with it.
    assert_eq!(markers("a.ts", text.as_bytes()).len(), 9);
    assert_eq!(strip("a.ts", text.as_bytes()).bytes, b"// stays\n");
}

// covers: RV6, RV7, RV8, RV9
#[test]
fn the_new_markers_are_not_markers_after_code_or_in_a_string() {
    let text =
        "let a = 1; // @@proof x\nlet s = \"// @@answers 1 kept: y\";\n// see @@voice (unsure) z\n";
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(r, Review::default());
    assert!(markers("a.ts", text.as_bytes()).is_empty());
    assert_eq!(strip("a.ts", text.as_bytes()).bytes, text.as_bytes());
}
