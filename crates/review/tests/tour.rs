//! RV10: the tour file is read into its parts, every problem is a line and never stops the reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use proptest::prelude::*;
use review::AnswerForm;
use review::tour::{NO_STOPS, NotTouredKind, ProofState, TodoState, TourLines, parse};

const EXAMPLE: &str = include_str!("examples/tour.md");

// covers: RV10
#[test]
fn rv10_the_drafts_example_is_read_whole() {
    let t = parse(EXAMPLE.as_bytes());
    assert!(t.problems.is_empty(), "{:?}", t.problems);
    assert_eq!(t.title.as_deref(), Some("Cache the parsed settings"));
    // Section 0 (nothing before the title) and the title's own: `## Stops` is section 2.
    assert_eq!(t.opening_sections, 2);
    let stops: Vec<_> = t
        .stops
        .iter()
        .map(|s| {
            (
                s.id.as_str(),
                s.removed
                    .as_ref()
                    .map(|r| (r.path.as_str(), r.lines.map(|l| (l.start, l.end)))),
            )
        })
        .collect();
    assert_eq!(
        stops,
        [
            ("shape", None),
            ("load", None),
            ("old-cache", Some(("src/settings/old_cache.rs", None))),
            ("retry", Some(("src/settings/load.rs", Some((40, 58))))),
            ("tests", None),
        ]
    );
    // `# title` 1, `## Stops` 2, `## Removed` 3, `### #old-cache` 4, `### #retry` 5
    let removed: Vec<_> = t
        .removed
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str(), r.section, r.text.as_str()))
        .collect();
    assert_eq!(
        removed,
        [
            (
                "old-cache",
                "Why the old cache went",
                4,
                "The old cache was keyed by path only, so two worktrees shared stale entries."
            ),
            (
                "retry",
                "The retry loop",
                5,
                "Retrying hid a real error; it now fails at once."
            ),
        ]
    );
    let p = &t.proofs;
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].name, "settings-tests");
    assert_eq!(p[0].stated, Some(ProofState::Passing));
    assert_eq!(
        p[0].text,
        "`cargo test -p settings` covers a stale entry and two worktrees."
    );
    assert!(
        p[0].paths.is_empty(),
        "a command is not a path: {:?}",
        p[0].paths
    );
    assert_eq!(
        (p[1].name.as_str(), p[1].stated),
        ("reload-page", Some(ProofState::NotRun))
    );
    assert_eq!(p[1].url, None);
    let a: Vec<_> = t
        .answers
        .iter()
        .map(|a| (a.note, a.form, a.section, a.text.as_str()))
        .collect();
    assert_eq!(
        a,
        [
            (
                3,
                AnswerForm::Kept,
                8,
                "The timeout stays at 5 s, because the slow disk test needs it."
            ),
            (
                5,
                AnswerForm::Answered,
                9,
                "Yes, the cache is per process, never shared."
            ),
        ]
    );
    let n: Vec<_> = t
        .not_toured
        .iter()
        .map(|n| (n.path.as_str(), n.lines, n.kind, n.why.as_str()))
        .collect();
    assert_eq!(
        n,
        [
            (
                "web/core/src/protocol/Settings.ts",
                None,
                NotTouredKind::Generated,
                "protocol types regenerated."
            ),
            (
                "Cargo.lock",
                None,
                NotTouredKind::Mechanical,
                "no new dependency, only the lock's order."
            ),
            (
                "src/settings/log.rs",
                Some(TourLines { start: 10, end: 14 }),
                NotTouredKind::LeftOut,
                "a log line, nothing to explain."
            ),
        ]
    );
}

// covers: RV10
#[test]
fn rv10_a_proof_has_paths_and_a_url_to_open() {
    let text = "# T\n\n## Stops\n\n- #a\n\n## Proofs\n\n- `ui` (failing): open `web/page.ts` and `a b` then\n  see https://example.com/x. Also `other/file.rs`.\n- `bare` no state, https://a.test/q?x=1)\n- `odd` (maybe): x\n";
    let t = parse(text.as_bytes());
    let p = &t.proofs;
    assert_eq!(p[0].stated, Some(ProofState::Failing));
    assert_eq!(p[0].paths, ["web/page.ts", "other/file.rs"]);
    assert_eq!(p[0].url.as_deref(), Some("https://example.com/x"));
    assert_eq!(
        (p[1].stated, p[1].url.as_deref()),
        (None, Some("https://a.test/q?x=1"))
    );
    assert_eq!(p[2].stated, None);
    assert_eq!(t.problems.len(), 1, "{:?}", t.problems);
    assert_eq!(t.problems[0].line, 12);
    assert!(t.problems[0].message.contains("`maybe`"));
}

// covers: RV10, RV3
#[test]
fn rv10_each_problem_is_a_line_and_the_rest_is_read() {
    let text = "# T\n\n## Stops\n\n- #a\n- #a\n- #bad_id\n- removed x.rs:9-3 #c\n- removed y.rs #d\n- words\nloose line\n\n## Removed\n\n### Not a stop\n\n### #z: Zed\n\nz.\n\n### #d: Dee\n\n## Odd\n\n## Answers\n\n### 0 kept\n\n### 4 maybe\n\n### 2 kept\n\ntwo\n\n### 2 answered\n\n## Not toured\n\n- a.rs fine: x\n- b.rs generated no colon\n- c.rs:1-x mechanical: y\n- d.rs mechanical: ok\n";
    let t = parse(text.as_bytes());
    let got: Vec<(u32, &str)> = t
        .problems
        .iter()
        .map(|p| (p.line, p.message.as_str()))
        .collect();
    let lines: Vec<u32> = got.iter().map(|(l, _)| *l).collect();
    assert_eq!(
        lines,
        [6, 7, 8, 10, 15, 17, 23, 27, 29, 35, 39, 40, 41],
        "{got:#?}"
    );
    assert_eq!(
        t.stops.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["a", "a", "d"]
    );
    assert_eq!(
        t.removed.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["z", "d"]
    );
    assert_eq!(
        t.answers.len(),
        2,
        "one answer twice is kept both, and a problem"
    );
    assert_eq!(t.not_toured.len(), 1);
    assert_eq!(t.not_toured[0].path, "d.rs");
}

// covers: RV10
#[test]
fn rv10_headings_in_code_fences_do_not_count_and_the_opening_ends_at_stops() {
    let text = "\u{feff}Words first.\n\n# Title\n\n```md\n## Stops\n- #fake\n```\n\n## Why\n\n### Deeper\n\nx\n\n## Stops\n\n- #a\n";
    let t = parse(text.as_bytes());
    assert_eq!(t.title.as_deref(), Some("Title"));
    // section 0, Title 1, Why 2, Deeper 3: `## Stops` is section 4
    assert_eq!(t.opening_sections, 4);
    assert_eq!(t.stops.len(), 1);
    assert!(t.problems.is_empty(), "{:?}", t.problems);
}

// covers: RV10
#[test]
fn rv10_a_file_with_no_stops_says_so() {
    let t = parse(b"# Only words\n\nHello.\n");
    assert_eq!(t.opening_sections, 2);
    assert_eq!(t.problems.len(), 1);
    assert!(t.problems[0].message.contains("## Stops"));
    let t = parse(b"");
    assert_eq!((t.opening_sections, t.title), (1, None));
}

// covers: RV12
#[test]
fn rv12_to_do_items_have_states_and_end_the_opening() {
    let text = "# Plan\n\nWhy.\n\n## To do\n\n- [ ] first\n- [~] second\n  goes on\n- [x] third\n- [X] fourth\n\n## Proofs\n\n- `p` (not run): runs.\n";
    let t = parse(text.as_bytes());
    assert_eq!(t.opening_sections, 2);
    let got: Vec<_> = t
        .todo
        .iter()
        .map(|x| (x.line, x.state, x.text.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            (7, TodoState::Open, "first"),
            (8, TodoState::Doing, "second goes on"),
            (10, TodoState::Done, "third"),
            (11, TodoState::Done, "fourth"),
        ]
    );
    assert_eq!(t.proofs.len(), 1);
    // only the missing Stops is wrong
    assert_eq!(t.problems.len(), 1);
    assert_eq!(t.problems[0].message, NO_STOPS);
}

// covers: RV12
#[test]
fn rv12_each_bad_to_do_item_is_a_problem_and_the_rest_is_read() {
    let text = "# P\n\n## To do\n\n- no box\n- [?] odd\n- [ ]\n- [ ] ok\n\n## To do\n\n### sub\n";
    let t = parse(text.as_bytes());
    assert_eq!(t.todo.len(), 1);
    assert_eq!(t.todo[0].text, "ok");
    let lines: Vec<u32> = t.problems.iter().map(|p| p.line).collect();
    assert!(
        lines.contains(&5) && lines.contains(&6) && lines.contains(&7),
        "{lines:?}"
    );
    assert!(t.problems.iter().any(|p| p.message.contains("given twice")));
    assert!(
        t.problems
            .iter()
            .any(|p| p.message.contains("no place under `## To do`"))
    );
}

proptest! {
    // covers: RV10, RV3
    #[test]
    fn rv10_no_bytes_make_reading_the_tour_file_fail(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
        let _ = parse(&bytes);
    }

    // covers: RV10, RV3
    #[test]
    fn rv10_lines_of_its_own_words_never_make_it_fail(
        lines in proptest::collection::vec(
            prop_oneof![
                Just("## Stops".to_owned()), Just("## Proofs".to_owned()), Just("## Removed".to_owned()),
                Just("## Answers".to_owned()), Just("## To do".to_owned()), Just("- [~] x".to_owned()), Just("## Not toured".to_owned()), Just("### 3 kept".to_owned()),
                Just("### #a: B".to_owned()), Just("- #a".to_owned()), Just("- removed a:1-2 #b".to_owned()),
                Just("- `p` (passing): `x` http://a.b".to_owned()), Just("- a.rs left out: why".to_owned()),
                Just("```".to_owned()), Just(String::new()), "[ -~]{0,20}",
            ],
            0..30,
        )
    ) {
        let t = parse(lines.join("\n").as_bytes());
        prop_assert!(t.opening_sections >= 1);
    }
}

// covers: RV11, RV10
#[test]
fn rv10_a_marker_free_stop_names_its_lines_and_has_a_section_like_a_removed_one() {
    let text = "# T\n\n## Stops\n\n- #a\n- lines config/app.json:4-9 #cfg\n- lines x.txt #nolines\n- lines y.txt:3-1 #bad\n- lines z.txt:2-2 #lonely\n\n## Removed\n\n### #cfg: The config\n\nThe key moved.\n\n### #a: Not this\n\nx\n";
    let t = parse(text.as_bytes());
    assert_eq!(
        t.stops.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["a", "cfg", "lonely"]
    );
    let at = t.stops[1].at.as_ref().unwrap();
    assert_eq!(
        (at.path.as_str(), at.lines),
        ("config/app.json", TourLines { start: 4, end: 9 })
    );
    assert!(t.stops[1].removed.is_none() && t.stops[0].at.is_none());
    assert_eq!(t.removed[0].section, 4);
    assert_eq!(t.removed[0].text, "The key moved.");
    let got: Vec<(u32, &str)> = t
        .problems
        .iter()
        .map(|p| (p.line, p.message.as_str()))
        .collect();
    let lines: Vec<u32> = got.iter().map(|(l, _)| *l).collect();
    // `lines` with no range, a backwards range, `lonely` with no section, and `#a` whose words are in code
    assert_eq!(lines, [7, 8, 9, 17], "{got:#?}");
}

// covers: RV11, RV4
#[test]
fn rv11_kept_lines_number_the_file_as_strip_leaves_it() {
    let text = "a\n// @@review start #x: T\n// @@voice one\n// continues\nb\n// @@review end\nc";
    let kept = review::kept_lines("x.rs", text.as_bytes());
    assert_eq!(kept, [true, false, false, false, true, false, true]);
    let stripped = review::strip("x.rs", text.as_bytes());
    assert_eq!(
        stripped.bytes.split(|b| *b == b'\n').count(),
        kept.iter().filter(|k| **k).count()
    );
    assert_eq!(review::kept_lines("x.json", b"a\nb\n"), [true, true]);
}
