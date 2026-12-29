//! RV4: `strip` leaves the code as it was, byte for byte, and RV5's other half (a stripped file has no marker
//! left for `check` to find). As properties over generated files in every style of the table, and as examples.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use proptest::prelude::*;
use review::{Style, TABLE, markers, parse, strip, style_of};

const BOM: &str = "\u{feff}";

/// One file name for each style, and a few more of each kind of name.
fn names() -> Vec<&'static str> {
  let mut out=Vec::new();
        for e in TABLE {
    out.push( e.extensions[0] );
            out.push(e.extensions[e.extensions.len() - 1]);
  }
      out
}

fn name_of(i: usize) -> String {
    let all = names();
    format!("src/file.{}", all[i % all.len()])
}

fn comment(style: Style, text: &str) -> String {
    match style {
        Style::Line(op) => format!("{op} {text}"),
        Style::Block(open, close) => format!("{open} {text} {close}"),
    }
}

fn is_comment(style: Style, line: &str) -> bool {
    let t = line.trim_start();
    match style {
        Style::Line(op) => t.starts_with(op),
        Style::Block(open, _) => t.starts_with(open),
    }
}

fn indent() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("  ".to_owned()),
        Just("\t".to_owned())
    ]
}

/// A line of code, a blank line, or a comment that is not a marker. `want_comments` is false where a comment
/// would be read as the continuation of a voice.
fn code_line(style: Style) -> impl Strategy<Value = String> {
    prop_oneof![
        4 => (indent(), "[a-z][a-z0-9 (){};=,.]{0,15}").prop_map(|(i, c)| format!("{i}{c}")),
        1 => Just(String::new()),
        1 => Just("   ".to_owned()),
        2 => (indent(), "[a-z ]{1,12}").prop_map(move |(i, t)| format!("{i}{}", comment(style, &t))),
        // looks like a marker, but is not one
        1 => Just(format!("let s = \"{}\";", comment(style, "@@voice no"))),
        1 => Just(format!("code {}", comment(style, "@@review end"))),
        1 => Just(comment(style, "see @@voice and @@review start: x")),
    ]
}

/// Marker lines to insert as one group: a start, an end, or a voice with continuation lines.
fn group(style: Style) -> impl Strategy<Value = (bool, Vec<String>)> {
    let line = move |t: String| comment(style, &t);
    prop_oneof![
        ("[ A-Za-z:]{0,12}", indent()).prop_map(move |(t, i)| (
            false,
            vec![format!("{i}{}", line(format!("@@review start: {t}")))]
        )),
        indent().prop_map(move |i| (
            false,
            vec![format!("{i}{}", line("@@review end".to_owned()))]
        )),
        (
            "[a-z ]{0,12}",
            proptest::collection::vec("[a-z]{1,8}", 0..3),
            indent()
        )
            .prop_map(move |(t, more, i)| {
                let mut lines = vec![format!("{i}{}", line(format!("@@voice {t}")))];
                lines.extend(more.into_iter().map(|m| format!("{i}{}", line(m))));
                (true, lines)
            }),
        // the markers of RV6 to RV9: an id, flags, a proof, an answer that continues like a voice
        ("[ A-Za-z]{0,12}", "[a-z0-9-]{1,6}", indent()).prop_map(move |(t, id, i)| (
            false,
            vec![format!("{i}{}", line(format!("@@review start #{id}: {t}")))]
        )),
        (
            "[a-z ]{0,12}",
            prop_oneof![
                Just("unsure"),
                Just("choice"),
                Just("unsure, choice"),
                Just("bogus")
            ],
            proptest::collection::vec("[a-z]{1,8}", 0..3),
            indent()
        )
            .prop_map(move |(t, flags, more, i)| {
                let mut lines = vec![format!("{i}{}", line(format!("@@voice ({flags}) {t}")))];
                lines.extend(more.into_iter().map(|m| format!("{i}{}", line(m))));
                (true, lines)
            }),
        ("[a-z-]{0,8}", indent())
            .prop_map(move |(n, i)| (false, vec![format!("{i}{}", line(format!("@@proof {n}")))])),
        (
            1u32..12,
            prop_oneof![Just("changed"), Just("kept"), Just("answered")],
            "[a-z ]{0,12}",
            proptest::collection::vec("[a-z]{1,8}", 0..3),
            indent()
        )
            .prop_map(move |(n, form, t, more, i)| {
                let mut lines = vec![format!("{i}{}", line(format!("@@answers {n} {form}: {t}")))];
                lines.extend(more.into_iter().map(|m| format!("{i}{}", line(m))));
                (true, lines)
            }),
        // a marker that is wrong
        Just((false, vec![line("@@review start no colon".to_owned())])),
        Just((false, vec![line("@@review start #bad id: x".to_owned())])),
        Just((false, vec![line("@@answers".to_owned())])),
        Just((false, vec![line("@@answers 0 kept: x".to_owned())])),
        Just((false, vec![line("@@answers 2 done: x".to_owned())])),
        Just((false, vec![line("@@review whatever".to_owned())])),
    ]
}

#[derive(Debug, Clone)]
struct Plan {
    name_index: usize,
    crlf: bool,
    final_newline: bool,
    bom: bool,
    orig: Vec<String>,
    /// (position before original line n, group)
    inserts: Vec<(usize, (bool, Vec<String>))>,
}

fn plan() -> impl Strategy<Value = Plan> {
    (0usize..64).prop_flat_map(|name_index| {
        let style = style_of(&name_of(name_index)).unwrap();
        (
            Just(name_index),
            any::<bool>(),
            any::<bool>(),
            any::<bool>(),
            proptest::collection::vec(code_line(style), 0..14),
            proptest::collection::vec((0usize..16, group(style)), 0..8),
        )
            .prop_map(
                |(name_index, crlf, final_newline, bom, orig, inserts)| Plan {
                    name_index,
                    crlf,
                    final_newline,
                    bom,
                    orig,
                    inserts,
                },
            )
    })
}

fn text(plan: &Plan, lines: &[String]) -> Vec<u8> {
    let eol = if plan.crlf { "\r\n" } else { "\n" };
    let mut s = String::new();
    if plan.bom {
        s.push_str(BOM);
    }
    s.push_str(&lines.join(eol));
    if plan.final_newline && !lines.is_empty() {
        s.push_str(eol);
    }
    s.into_bytes()
}

/// The original, and the original with the groups put in. The last line of a file without a final newline is
/// never empty (it would not be a line), and a voice is never put right before a comment of the code, which
/// would be read as part of it.
fn build(plan: &Plan) -> (Vec<u8>, Vec<u8>) {
    let style = style_of(&name_of(plan.name_index)).unwrap();
    let mut orig = plan.orig.clone();
    if !plan.final_newline && orig.last().is_some_and(String::is_empty) {
        orig.pop();
    }
    let mut at: Vec<Vec<&(bool, Vec<String>)>> = vec![Vec::new(); orig.len() + 1];
    for (p, g) in &plan.inserts {
        at[(*p).min(orig.len())].push(g);
    }
    let end = comment(style, "@@review end");
    let mut with = Vec::new();
    for (i, groups) in at.iter().enumerate() {
        for (k, (is_voice, lines)) in groups.iter().enumerate() {
            with.extend(lines.iter().cloned());
            let last = k + 1 == groups.len();
            if *is_voice && last && orig.get(i).is_some_and(|l| is_comment(style, l)) {
                with.push(end.clone());
            }
        }
        if let Some(l) = orig.get(i) {
            with.push(l.clone());
        }
    }
    (text(plan, &orig), text(plan, &with))
}

fn lines_of(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|b| *b == b'\n').collect()
}

fn config() -> ProptestConfig {
    ProptestConfig::with_cases(3000)
}

proptest! {
    #![proptest_config(config())]

    // covers: RV4
    #[test]
    fn rv4_markers_put_into_generated_code_strip_back_to_the_original_exactly(plan in plan()) {
        let name = name_of(plan.name_index);
        let (orig, with) = build(&plan);
        let out = strip(&name, &with);
        prop_assert_eq!(
            String::from_utf8_lossy(&out.bytes).into_owned(),
            String::from_utf8_lossy(&orig).into_owned()
        );
        prop_assert_eq!(&out.bytes, &orig);
    }

    // covers: RV4
    #[test]
    fn rv4_what_strip_gives_has_no_marker_and_stripping_again_changes_nothing(plan in plan()) {
        let name = name_of(plan.name_index);
        let (_, with) = build(&plan);
        let once = strip(&name, &with);
        prop_assert!(markers(&name, &once.bytes).is_empty());
        let r = parse(&name, &once.bytes);
        prop_assert!(r.blocks.is_empty() && r.loose_voices.is_empty() && r.problems.is_empty());
        let twice = strip(&name, &once.bytes);
        prop_assert_eq!(&twice.bytes, &once.bytes);
        prop_assert_eq!(twice.removed, 0);
    }

    // covers: RV4
    #[test]
    fn rv4_a_file_with_no_markers_is_unchanged(plan in plan()) {
        let name = name_of(plan.name_index);
        let (orig, _) = build(&plan);
        let out = strip(&name, &orig);
        prop_assert_eq!(&out.bytes, &orig);
        prop_assert_eq!(out.removed, 0);
    }

    // covers: RV4
    #[test]
    fn rv4_strip_only_takes_lines_out_and_counts_them(plan in plan()) {
        let name = name_of(plan.name_index);
        let (_, with) = build(&plan);
        let out = strip(&name, &with);
        // Every line kept is a line of the input, in order; a line of the input that is a marker is gone.
        let no_bom = |b: &'_ [u8]| b.strip_prefix(BOM.as_bytes()).unwrap_or(b).to_vec();
        let (with, kept) = (no_bom(&with), no_bom(&out.bytes));
        let before = lines_of(&with);
        let after = lines_of(&kept);
        // When the last line had no newline and was taken out, the line before it loses its newline, so what
        // was a whole line there may now be nothing: one line fewer than the count says.
        let lost = before.len() - after.len() - out.removed as usize;
        prop_assert!(lost == 0 || (lost == 1 && !with.ends_with(b"\n")), "lost {}", lost);
        let mut at = 0;
        for line in &after {
            let trimmed: &[u8] = line.strip_suffix(b"\n").unwrap_or(line);
            let trimmed = trimmed.strip_suffix(b"\r").unwrap_or(trimmed);
            let found = before[at..].iter().position(|b| {
                let b: &[u8] = b.strip_suffix(b"\n").unwrap_or(b);
                b.strip_suffix(b"\r").unwrap_or(b) == trimmed
            });
            prop_assert!(found.is_some(), "a line that was not there: {:?}", String::from_utf8_lossy(line));
            at += found.unwrap() + 1;
        }
    }

    // covers: RV3
    #[test]
    fn rv3_no_input_makes_reading_or_stripping_fail(
        i in 0usize..64,
        bytes in proptest::collection::vec(any::<u8>(), 0..300),
    ) {
        let name = name_of(i);
        let _ = parse(&name, &bytes);
        let out = strip(&name, &bytes);
        prop_assert!(markers(&name, &out.bytes).is_empty());
    }
}

// covers: RV4
#[test]
fn rv4_the_voice_continuation_goes_with_it_and_a_comment_after_an_empty_comment_line_stays() {
    let text = "a\n// @@voice one\n// two\n//\n// kept\nb\n";
    assert_eq!(strip("a.ts", text.as_bytes()).bytes, b"a\n//\n// kept\nb\n");
    assert_eq!(strip("a.ts", text.as_bytes()).removed, 2);
}

// covers: RV4
#[test]
fn rv4_a_last_line_without_a_newline_that_is_taken_out_takes_the_line_before_its_newline_too() {
    assert_eq!(strip("a.py", b"x\n# @@review end").bytes, b"x");
    assert_eq!(strip("a.py", b"x\r\n# @@review end").bytes, b"x");
    assert_eq!(strip("a.py", b"x\n# @@review end\n").bytes, b"x\n");
    assert_eq!(strip("a.py", b"# @@review end").bytes, b"");
    assert_eq!(strip("a.py", b"x\n\n# @@voice a\n# b").bytes, b"x\n");
}

// covers: RV4
#[test]
fn rv4_a_byte_order_mark_stays_when_the_first_line_is_taken_out() {
    let out = strip(
        "a.py",
        b"\xef\xbb\xbf# @@review start: T\nx = 1\n# @@review end\n",
    );
    assert_eq!(out.bytes, b"\xef\xbb\xbfx = 1\n");
}

// covers: RV4
#[test]
fn rv4_bytes_that_are_not_text_pass_through() {
    let input = b"\xff\xfe odd\n// @@voice hi\n\x80\x81 more\n";
    assert_eq!(strip("a.rs", input).bytes, b"\xff\xfe odd\n\x80\x81 more\n");
}

// covers: RV4
#[test]
fn rv4_the_two_worked_examples_strip_to_their_code() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/examples");
    for name in ["load-user.ts", "retry.py"] {
        let path = format!("{dir}/{name}");
        let bytes = std::fs::read(&path).unwrap();
        let out = strip(name, &bytes);
        let text = String::from_utf8(out.bytes).unwrap();
        assert!(!text.contains("@@"), "{name}: {text}");
        assert!(out.removed > 0);
    }
    let ts = std::fs::read(format!("{dir}/load-user.ts")).unwrap();
    let out = String::from_utf8(strip("load-user.ts", &ts).bytes).unwrap();
    assert_eq!(
        out,
        "import { cache, fetchUser } from \"./store\";\n\nexport async function loadUser(id: string) {\n  const hit = cache.get(id);\n  if (hit) return hit;\n  const user = await fetchUser(id);\n  cache.set(id, user);\n  return user;\n}\n\nexport function forgetUser(id: string) {\n  cache.delete(id);\n}\n"
    );
    let py = std::fs::read(format!("{dir}/retry.py")).unwrap();
    let out = String::from_utf8(strip("retry.py", &py).bytes).unwrap();
    assert_eq!(
        out,
        "import time\n\n\ndef retry(call, tries=3, wait=0.5):\n    for attempt in range(tries):\n        try:\n            return call()\n        except OSError:\n            if attempt == tries - 1:\n                raise\n            time.sleep(wait * 2**attempt)\n"
    );
}

// covers: RV2
#[test]
fn rv2_the_two_worked_examples_are_read() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/examples");
    let ts = parse(
        "load-user.ts",
        &std::fs::read(format!("{dir}/load-user.ts")).unwrap(),
    );
    assert!(ts.problems.is_empty() && ts.loose_voices.is_empty());
    assert_eq!(ts.blocks.len(), 2);
    assert_eq!(
        ts.blocks[0].title,
        "Loads the user, using the cache when it can"
    );
    assert_eq!((ts.blocks[0].start_line, ts.blocks[0].end_line), (3, 14));
    assert_eq!(ts.blocks[0].voices.len(), 2);
    assert_eq!(
        ts.blocks[0].voices[0].text,
        "This first looks in the cache, so most calls never touch the network. It is the only place that decides when a stored user is good enough."
    );
    assert_eq!(
        (
            ts.blocks[0].voices[0].line_start,
            ts.blocks[0].voices[0].line_end
        ),
        (4, 5)
    );
    assert_eq!(
        ts.blocks[0].voices[1].text,
        "On a miss we go to the network, and store the answer for next time."
    );
    assert_eq!(ts.blocks[1].title, "Forgets a user");
    assert_eq!((ts.blocks[1].start_line, ts.blocks[1].end_line), (16, 21));
    let py = parse(
        "retry.py",
        &std::fs::read(format!("{dir}/retry.py")).unwrap(),
    );
    assert!(py.problems.is_empty() && py.loose_voices.is_empty());
    assert_eq!(py.blocks.len(), 1);
    assert_eq!(py.blocks[0].title, "Calls a function again when it fails");
    assert_eq!(py.blocks[0].voices.len(), 2);
    assert_eq!(
        py.blocks[0].voices[0].text,
        "The wait doubles after each failure, so a service that is down is not hammered, and the last error is raised once the tries run out."
    );
}

// covers: RV5
#[test]
fn rv5_markers_lists_each_marker_line_and_not_the_continuations() {
    let text = "a\n// @@review start: T\n// @@voice x\n// y\nb\n// @@review end\n";
    let m = markers("a.ts", text.as_bytes());
    assert_eq!(
        m.iter()
            .map(|m| (m.line, m.text.as_str()))
            .collect::<Vec<_>>(),
        [
            (2, "// @@review start: T"),
            (3, "// @@voice x"),
            (6, "// @@review end")
        ]
    );
}

// covers: RV2, RV4
#[test]
fn rv2_a_voice_above_a_doc_comment_leaves_the_doc_comment_in_rust_c_cpp_and_typescript() {
    for (name, doc) in [
        ("a.rs", "/// Whether it is set.\nfn is_set() {}\n"),
        ("a.rs", "//! The module.\nfn f() {}\n"),
        ("a.c", "/// Whether it is set.\nint is_set(void);\n"),
        ("a.h", "/** Whether it is set. */\nint is_set(void);\n"),
        ("a.cpp", "/// Whether it is set.\nbool is_set();\n"),
        ("a.cc", "//! Whether it is set.\nbool is_set();\n"),
        ("a.ts", "/** Whether it is set. */\nexport const x = 1;\n"),
        (
            "a.ts",
            "/// <reference path=\"x.d.ts\" />\nexport const x = 1;\n",
        ),
        ("a.py", "#! not a continuation\nx = 1\n"),
        ("a.py", "## still a doc\nx = 1\n"),
        ("a.hs", "-- | Doc\nx = 1\n"),
    ] {
        let opener = match style_of(name).unwrap() {
            Style::Line(op) | Style::Block(op, _) => op,
        };
        let voice = format!("{opener} @@voice It tells whether it is set.\n");
        let file = format!("{voice}{doc}");
        let out = strip(name, file.as_bytes());
        // `-- | Doc` is a plain comment of the style with a space after `--`: it does continue, so it is the one
        // example here that is taken out.
        let kept = if name == "a.hs" { "x = 1\n" } else { doc };
        assert_eq!(
            String::from_utf8(out.bytes).unwrap(),
            kept,
            "{name}: {file:?}"
        );
        let r = parse(name, file.as_bytes());
        assert_eq!(
            r.loose_voices[0].line_end,
            if name == "a.hs" { 2 } else { 1 },
            "{name}"
        );
    }
}

// covers: RV2, RV4
#[test]
fn rv2_a_comment_with_a_space_after_its_opener_still_continues_and_one_without_does_not() {
    let file = "// @@voice One\n// two\n//three\n//\n// four\nx\n";
    let r = parse("a.ts", file.as_bytes());
    assert_eq!(r.loose_voices[0].text, "One two");
    assert_eq!(
        strip("a.ts", file.as_bytes()).bytes,
        b"//three\n//\n// four\nx\n"
    );
    // a tab after the opener counts as a space
    let tab = "// @@voice One\n//\ttwo\nx\n";
    assert_eq!(strip("a.ts", tab.as_bytes()).bytes, b"x\n");
    // a block comment style: the opener `<!--` must be followed by a space, `<!---x-->` is not a continuation
    let html = "<!-- @@voice One -->\n<!-- two -->\n<!--three-->\n<p>\n";
    assert_eq!(
        strip("a.html", html.as_bytes()).bytes,
        b"<!--three-->\n<p>\n"
    );
}

// covers: RV4
#[test]
fn rv4_a_voice_followed_by_a_repeat_of_its_opener_keeps_that_line_in_every_line_style() {
    for e in TABLE {
        let Style::Line(op) = e.style else { continue };
        let last = op.chars().last().unwrap();
        let name = format!("f.{}", e.extensions[0]);
        for doc in [
            format!("{op}{last} doc"),
            format!("{op}!"),
            format!("{op}!doc"),
        ] {
            let file = format!("{op} @@voice said\n{doc}\ncode\n");
            let out = strip(&name, file.as_bytes());
            assert_eq!(
                String::from_utf8(out.bytes).unwrap(),
                format!("{doc}\ncode\n"),
                "{name}"
            );
            assert_eq!(out.removed, 1, "{name}");
        }
    }
}
