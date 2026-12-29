# `review`

**Owns:** Review blocks in code: the markers an agent writes in a file's comments, what they say, and taking them out again.

**Must not know:** Files, networks, markdown (the tour file is read for its headings and list items only; its words are `document`'s).

**May use:** none

Its requirements are RV1 to RV10 in [`requirement/backend.md`](../../requirement/backend.md). How an agent writes
blocks is "Writing review blocks" in [`crates/code-viewer/README.md`](../code-viewer/README.md).

## The API

```rust
review::parse(name, bytes)    // Review { blocks, loose_voices, problems }: RV1 to RV3 and RV6 to RV9, never fails.
                              // A block has id, proof, proof_line, answers; a voice has flags
                              // Also where the words are: a block's `title_at` and a voice's `texts`, `{ line, start, end }`
                              // in bytes of the file as given, so `document` can place each word in the file
review::markers(name, bytes)  // every marker line still there: { line, text } (what `check` lists)
review::strip(name, bytes)    // Stripped { bytes, removed }: the file without its marker lines (RV4)
review::style_of(name)        // Some(Style::Line("//")) | Some(Style::Block("<!--", "-->")) | None
review::tour::parse(bytes)    // TourFile { title, opening_sections, stops, removed, proofs, answers, not_toured, problems }: RV10
```

`name` is the file's name (a path is judged by its last part). The feature `ts` (off by default; `protocol`
turns it on) derives `ts_rs::TS` for `Review`, `ReviewBlock`, `ReviewVoice`, `ReviewText`, `ReviewAnswer`, `AnswerForm`, `VoiceFlag` and `ReviewProblem`, so the page's types
come from them.

## The comment styles (`TABLE`, in `src/styles.rs`)

| Style | Files |
| --- | --- |
| `//` | `ts tsx mts cts js jsx mjs cjs json5 jsonc rs go java c h cc cpp cxx hh hpp hxx cs swift kt kts scala dart php zig proto groovy gradle scss less sass sol` |
| `#` | `py pyi rb sh bash zsh fish yml yaml toml pl pm r mk ps1 tf nix jl ex exs cmake gitignore dockerignore conf properties`, and the names `Makefile makefile GNUmakefile Dockerfile Rakefile Gemfile CMakeLists.txt justfile` |
| `--` | `sql lua hs elm ada adb ads` |
| `;` | `lisp lsp cl el clj cljs scm rkt ini asm` |
| `%` | `tex sty cls erl hrl` |
| `<!-- -->` | `html htm xhtml xml svg md markdown` |
| `/* */` | `css` |

The extension's case does not matter. A name not in the table (`json`, `txt`, no extension) is never read for
markers. A new style is a row of the table and a test follows from it: the table test reads one example in every
row.

## Decisions

- **A marker is a whole-line comment (RV1).** Only spaces may come before the opener. A comment after code
  (`x = 1  # @@voice ...`) is not a marker, and so is never taken out with its line, which would remove code. After
  the opener, repeats of its last character are skipped, so `///`, `##`, `;;`, `%%` and `/**` work. A block comment
  (`<!-- -->`, `/* */`) is a marker, or a continuation, only when it opens and closes on the same line.
  Not told apart: a line inside a multi-line string that starts like a comment (the file is not parsed as code).
- **A voice's end (RV2).** A continuation is a comment of the same style with some text whose opener is followed by
  a space or the line's end (`// more`, not `/// doc`, `//! doc`, `/** doc */` or `#!`). A blank line, an empty
  comment line, code, any marker, or a comment written another way ends it. So a doc comment right under a voice
  stays, with no empty comment line between. An ordinary `//` comment right under a voice still continues it.
- **A `start` inside an open block (RV3)** ends the open one at the line before it, so that a forgotten `end` costs one
  problem and no block. The block never closed ends at the file's last line.
- **A wrong marker is still a marker line.** `@@review start` without a colon, `@@review begin: x`, `@@review end now`
  are problems, and `check` and `strip` still see their lines, so a typo is never left behind.
- **No newline at the end (RV4).** Taking out the last line when it has no newline also takes the previous line's
  newline, so the file still ends without one, as it did. Only then can "markers put in" and "markers taken out"
  be exact opposites.
- **Bytes that are not text** are read as lossy UTF-8 for finding markers only; the bytes written back are the
  original ones.
- **A wrong `@@answers`** has no text of its own, so it takes no continuation lines: the comment lines under it stay. An
  answer that is well formed but outside a block is read, dropped, and stripped with its continuation lines.
- **Flags** are the bracket group at the start of a voice's text when every entry is one lowercase word; `(see below) text` is
  text. A word that is not a flag is a problem.
- **Lines** are cut at `\n`; a `\r` before it is part of the terminator. Numbers count from 1.

## Checks

```sh
cargo test -p review
cargo clippy -p review --all-targets -- -D warnings
cargo xtask check        # everything, for the whole workspace
```

`tests/grammar.rs` (RV6 to RV9 in every style, each problem), `tests/tour.rs` (RV10; the example is the draft's, `tests/examples/tour.md`), `tests/styles.rs` (the table, the grammar, each problem) and `tests/strip.rs` (the properties, over generated code in
every style; the two examples in `tests/examples/` are the README's).
