//! RV1 and RV2 for every comment style in the table: a marker is read only inside a comment of the file's own
//! style, at the start of its text. RV3: each problem is reported and never stops the reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use review::{Review, Style, TABLE, markers, parse, style_of};

/// A file name of each extension and name in the table, with its style.
fn every_name() -> Vec<(String, Style)> {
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

/// The example of the requirements, written in one style.
fn sample(style: Style) -> String {
    let c = |t: &str| comment(style, t);
    [
        "first line".to_owned(),
        c("@@review start: Loads the user"),
        c("@@voice It looks in the cache first,"),
        c("so most calls never touch the network."),
        "the code".to_owned(),
        format!("  {}", c("@@voice On a miss we ask the network.")),
        "more code".to_owned(),
        c("@@review end"),
        String::new(),
    ]
    .join("\n")
}

/// Every `title_at` and `texts` entry slices the file to the words it stands for.
fn assert_places_slice(file: &str, review: &Review) {
    for b in &review.blocks {
        let at = b.title_at.expect("a title");
        assert_eq!(&file[at.start..at.end], b.title);
        for v in &b.voices {
            let said: Vec<&str> = v.texts.iter().map(|t| &file[t.start..t.end]).collect();
            assert_eq!(said.join(" "), v.text);
            assert_eq!(v.texts.first().map(|t| t.line), Some(v.line_start));
            assert_eq!(v.texts.last().map(|t| t.line), Some(v.line_end));
        }
    }
}

/// The review with the byte places taken out, so reviews of files that differ only in line endings or a
/// byte-order mark can be compared.
fn without_places(mut r: Review) -> Review {
    for b in r.blocks.iter_mut() {
        b.title_at = None;
        b.voices.iter_mut().for_each(|v| v.texts.clear());
    }
    r.loose_voices.iter_mut().for_each(|v| v.texts.clear());
    r
}

// covers: RV1, RV2
#[test]
fn rv2_every_style_in_the_table_reads_the_same_example() {
    let names = every_name();
    assert!(names.len() > 60, "the table is not small: {}", names.len());
    for (name, style) in names {
        assert_eq!(style_of(&name), Some(style), "{name}");
        let text = sample(style);
        let found = parse(&name, text.as_bytes());
        assert_places_slice(&text, &found);
        let got = without_places(found);
        let want: Review = serde_json::from_value(serde_json::json!({
            "blocks": [{
                "id": null,
                "proof": null,
                "proof_line": null,
                "answers": [],
                "title": "Loads the user",
                "start_line": 2,
                "end_line": 8,
                "voices": [
                    { "line_start": 3, "line_end": 4, "flags": [],
                      "text": "It looks in the cache first, so most calls never touch the network.", "texts": [] },
                    { "line_start": 6, "line_end": 6, "flags": [], "text": "On a miss we ask the network.", "texts": [] }
                ]
            }],
            "loose_voices": [],
            "problems": []
        }))
        .unwrap();
        assert_eq!(got, want, "{name}");
    }
}

// covers: RV1
#[test]
fn rv1_the_table_is_the_one_in_the_ticket() {
    let line = |name: &str| match style_of(name) {
        Some(Style::Line(op)) => op,
        other => panic!("{name}: {other:?}"),
    };
    for n in [
        "a.ts", "a.js", "a.rs", "a.go", "a.java", "a.c", "a.cpp", "a.cs", "a.swift", "a.kt",
    ] {
        assert_eq!(line(n), "//", "{n}");
    }
    for n in [
        "a.py",
        "a.rb",
        "a.sh",
        "a.yml",
        "a.yaml",
        "a.toml",
        "Makefile",
        "Dockerfile",
    ] {
        assert_eq!(line(n), "#", "{n}");
    }
    for n in ["a.sql", "a.lua", "a.hs"] {
        assert_eq!(line(n), "--", "{n}");
    }
    for n in ["a.lisp", "a.ini"] {
        assert_eq!(line(n), ";", "{n}");
    }
    for n in ["a.tex", "a.erl"] {
        assert_eq!(line(n), "%", "{n}");
    }
    assert_eq!(style_of("a.html"), Some(Style::Block("<!--", "-->")));
    assert_eq!(style_of("a.xml"), Some(Style::Block("<!--", "-->")));
    assert_eq!(style_of("a.md"), Some(Style::Block("<!--", "-->")));
    assert_eq!(style_of("a.css"), Some(Style::Block("/*", "*/")));
    // The extension's case does not matter; a path is judged by its last part; a name with no style has none.
    assert_eq!(style_of("src/A.TS"), Some(Style::Line("//")));
    assert_eq!(style_of("src.py/readme"), None);
    assert_eq!(style_of("a.json"), None);
    assert_eq!(style_of("noextension"), None);
}

// covers: RV1
#[test]
fn rv1_a_marker_counts_only_inside_a_comment_of_the_files_own_style() {
    let cases: &[(&str, &str, usize)] = &[
        // another language's comment is code here
        ("a.py", "// @@review start: x\n// @@review end\n", 0),
        ("a.ts", "# @@review start: x\n# @@review end\n", 0),
        ("a.sql", "// @@voice no\n", 0),
        ("a.html", "// @@voice no\n", 0),
        ("a.css", "<!-- @@voice no -->\n", 0),
        // not at the start of the comment's text
        ("a.ts", "// see @@voice here\n", 0),
        ("a.ts", "// note: @@review end\n", 0),
        // after code on the same line, or inside a string
        ("a.ts", "let a = 1; // @@voice no\n", 0),
        ("a.ts", "let s = \"// @@voice no\";\n", 0),
        ("a.py", "x = 1  # @@voice no\n", 0),
        // a block comment must close on its own line
        ("a.html", "<!-- @@voice open\n", 0),
        // not a whole word
        ("a.ts", "// @@voices no\n", 0),
        ("a.ts", "// @@reviewer start: x\n", 0),
        // and these are
        ("a.ts", "//@@voice yes\n", 1),
        ("a.ts", "    \t// @@voice yes\n", 1),
        ("a.rs", "/// @@voice yes\n", 1),
        ("a.py", "## @@voice yes\n", 1),
        ("a.lisp", ";; @@voice yes\n", 1),
        ("a.tex", "%% @@voice yes\n", 1),
        ("a.css", "/** @@voice yes */\n", 1),
        ("a.html", "  <!--@@voice yes-->\n", 1),
        ("a.ts", "// @@voice\n", 1),
    ];
    for (name, text, want) in cases {
        let got = markers(name, text.as_bytes()).len();
        assert_eq!(got, *want, "{name}: {text:?}");
        let review = parse(name, text.as_bytes());
        if *want == 0 {
            assert_eq!(review, Review::default(), "{name}: {text:?}");
        }
    }
}

// covers: RV2
#[test]
fn rv2_the_grammar_title_colon_end_and_voices() {
    let read = |t: &str| parse("a.ts", t.as_bytes());
    // The title is the rest of the line, trimmed; it may be empty; a colon in it is part of it.
    let r = read("// @@review start:   A: B   \n// @@review end\n");
    assert_eq!(r.blocks[0].title, "A: B");
    let r = read("// @@review start:\n// @@review end\n");
    assert_eq!(r.blocks[0].title, "");
    assert!(r.problems.is_empty());
    let r = read("// @@review start :x\n// @@review end\n");
    assert_eq!(r.blocks[0].title, "x");
    // Lines of a block run from its start marker to its end marker.
    let r = read("a\n// @@review start: T\nb\nc\n// @@review end\nd\n");
    assert_eq!((r.blocks[0].start_line, r.blocks[0].end_line), (2, 5));
    // A voice continues over comment lines, and ends at code, an empty comment line, a marker or a block's end.
    let r = read(
        "// @@review start: T\n// @@voice one\n// two\n//   three  \ncode\n// @@voice four\n//\n// not said\n// @@voice five\n// @@voice six\n// seven\n// @@review end\n",
    );
    let texts: Vec<_> = r.blocks[0]
        .voices
        .iter()
        .map(|v| (v.line_start, v.line_end, v.text.as_str()))
        .collect();
    assert_eq!(
        texts,
        [
            (2, 4, "one two three"),
            (6, 6, "four"),
            (9, 9, "five"),
            (10, 11, "six seven")
        ]
    );
    // A blank line is not a comment line: it ends a voice too.
    let r = read("// @@voice a\n\n// b\n");
    assert_eq!(r.loose_voices.len(), 1);
    assert_eq!(r.loose_voices[0].text, "a");
    // A voice outside any block belongs to no section, kept in order.
    let r =
        read("// @@voice early\n// @@review start: T\n// @@review end\ncode\n// @@voice late\n");
    assert_eq!(
        r.loose_voices
            .iter()
            .map(|v| v.text.as_str())
            .collect::<Vec<_>>(),
        ["early", "late"]
    );
    assert!(r.blocks[0].voices.is_empty());
    // Blocks are in file order and each keeps only its own voices.
    let r = read(
        "// @@review start: A\n// @@voice a\n// @@review end\n// @@review start: B\n// @@voice b\n// @@review end\n",
    );
    assert_eq!(r.blocks.len(), 2);
    assert_eq!(r.blocks[0].voices[0].text, "a");
    assert_eq!(r.blocks[1].voices[0].text, "b");
}

// covers: RV2
#[test]
fn rv2_line_endings_a_missing_final_newline_and_a_byte_order_mark() {
    let lf = parse(
        "a.py",
        b"# @@review start: T\n# @@voice x\n# @@review end\n",
    );
    let crlf = parse(
        "a.py",
        b"# @@review start: T\r\n# @@voice x\r\n# @@review end\r\n",
    );
    let bare = parse("a.py", b"# @@review start: T\n# @@voice x\n# @@review end");
    let bom = parse(
        "a.py",
        b"\xef\xbb\xbf# @@review start: T\n# @@voice x\n# @@review end\n",
    );
    assert_eq!(lf.blocks[0].title, "T");
    assert_eq!(lf.blocks[0].voices[0].text, "x");
    let lf_plain = without_places(lf.clone());
    assert_eq!(lf_plain, without_places(crlf.clone()));
    assert_eq!(lf_plain, without_places(bare.clone()));
    assert_eq!(lf_plain, without_places(bom.clone()));
    // The places are in the bytes of each file: CRLF moves them, a byte-order mark moves them by 3.
    let at = |r: &Review| r.blocks[0].voices[0].texts[0];
    assert_eq!((at(&lf).start, at(&lf).end), (30, 31));
    assert_eq!(at(&crlf).start, 31);
    assert_eq!(at(&bare).start, 30);
    assert_eq!(at(&bom).start, 33);
    assert_eq!(parse("a.py", b""), Review::default());
}

fn problems(name: &str, text: &str) -> Vec<(u32, String)> {
    parse(name, text.as_bytes())
        .problems
        .into_iter()
        .map(|p| (p.line, p.message))
        .collect()
}

// covers: RV3
#[test]
fn rv3_a_start_inside_an_open_block_is_a_problem_and_the_first_block_ends_before_it() {
    let text = "// @@review start: A\n// @@voice a\ncode\n// @@review start: B\n// @@voice b\n// @@review end\n";
    let r = parse("a.ts", text.as_bytes());
    let p = problems("a.ts", text);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].0, 4);
    assert!(
        p[0].1.contains("\"A\"") && p[0].1.contains("line 1"),
        "{}",
        p.len()
    );
    assert_eq!(r.blocks.len(), 2);
    assert_eq!(
        (
            r.blocks[0].title.as_str(),
            r.blocks[0].start_line,
            r.blocks[0].end_line
        ),
        ("A", 1, 3)
    );
    assert_eq!(
        (
            r.blocks[1].title.as_str(),
            r.blocks[1].start_line,
            r.blocks[1].end_line
        ),
        ("B", 4, 6)
    );
    assert_eq!(r.blocks[0].voices[0].text, "a");
    assert_eq!(r.blocks[1].voices[0].text, "b");
}

// covers: RV3
#[test]
fn rv3_an_end_with_no_block_open_is_a_problem() {
    let p = problems(
        "a.go",
        "code\n// @@review end\n// @@review start: A\n// @@review end\n// @@review end\n",
    );
    assert_eq!(p.iter().map(|p| p.0).collect::<Vec<_>>(), [2, 5]);
    assert!(p[0].1.contains("no block open"));
}

// covers: RV3
#[test]
fn rv3_a_block_never_closed_is_a_problem_on_its_start_and_ends_at_the_last_line() {
    let text = "a\n// @@review start: Open\n// @@voice says\nb\nc\n";
    let p = problems("a.ts", text);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].0, 2);
    assert!(p[0].1.contains("never closed"));
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(r.blocks.len(), 1);
    assert_eq!((r.blocks[0].start_line, r.blocks[0].end_line), (2, 5));
    assert_eq!(r.blocks[0].voices[0].text, "says");
}

// covers: RV3
#[test]
fn rv3_a_start_with_no_colon_and_an_unknown_marker_are_problems_and_still_marker_lines() {
    let text = "// @@review start Title\n// @@review begin: x\n// @@review\n// @@review end now\n// @@review start: ok\n// @@review end\n";
    let p = problems("a.ts", text);
    assert_eq!(p.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 2, 3, 4]);
    assert!(p[0].1.contains("colon"));
    // The good block after them is still read.
    let r = parse("a.ts", text.as_bytes());
    assert_eq!(r.blocks.len(), 1);
    assert_eq!(r.blocks[0].title, "ok");
    // Each one is a marker line, so `check` finds it and `strip` removes it.
    assert_eq!(markers("a.ts", text.as_bytes()).len(), 6);
}

// covers: RV3
#[test]
fn rv3_nothing_fails_on_any_bytes() {
    for name in ["a.ts", "a.py", "a.html", "a.css", "a.unknown"] {
        for bytes in [
            &b""[..],
            b"\n\n\n",
            b"\xff\xfe // @@voice\n",
            b"// @@review start: \xff\xfe\n// @@review end\n",
            b"\r\r\n\r",
            b"// @@voice",
            b"<!-- @@voice x -->",
            b"/* @@voice x */",
        ] {
            let _ = parse(name, bytes);
            let _ = markers(name, bytes);
            let _ = review::strip(name, bytes);
        }
    }
}

// covers: RV1
#[test]
fn a_file_of_no_known_style_has_nothing_to_read() {
    let text = "// @@review start: x\n# @@voice y\n";
    assert_eq!(parse("data.json", text.as_bytes()), Review::default());
    assert!(markers("data.json", text.as_bytes()).is_empty());
    assert_eq!(
        review::strip("data.json", text.as_bytes()).bytes,
        text.as_bytes()
    );
}

// covers: RV2
#[test]
fn rv2_places_are_the_files_bytes_with_other_bytes_around() {
    // A line with bytes that are not text before the marker's text, and multibyte letters in it.
    let file: &[u8] = b"x\n# \xff @@voice nope\n# @@voice caf\xc3\xa9 ok\n# and more\n";
    let r = parse("a.py", file);
    let v = &r.loose_voices[0];
    assert_eq!(v.text, "caf\u{e9} ok and more");
    let said: Vec<&[u8]> = v.texts.iter().map(|t| &file[t.start..t.end]).collect();
    assert_eq!(said, vec![&b"caf\xc3\xa9 ok"[..], &b"and more"[..]]);
    // A comment with a bad byte inside the text still gets places that slice the file on byte edges.
    let file: &[u8] = b"# @@voice a\xffb c\n";
    let r = parse("a.py", file);
    let t = r.loose_voices[0].texts[0];
    assert_eq!(&file[t.start..t.end], b"a\xffb c");
}
