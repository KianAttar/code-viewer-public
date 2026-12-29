//! Which comment style a file uses, by its name: the one table (RV1).

/// How a comment is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// From the opener to the end of the line.
    Line( &'static str ),
    /// From the opener to the closer, on one line.
    Block( &'static str,&'static str ),
}

/// One row of the table: a style, and the files that use it.
pub struct Entry {
    pub style: Style,
    /// File extensions, lower case, without the dot (`.d.ts` is `ts`; `.gitignore` is `gitignore`).
    pub extensions: &'static [&'static str],
    /// Whole file names (matched as written).
    pub names: &'static [&'static str],
}

/// Every comment style a marker can be written in. A language with line comments is listed with them; a
/// language that has only block comments (HTML, CSS) with those.
pub const TABLE: &[Entry] = &[
    Entry {
        style: Style::Line("//"),
        extensions: &[
            "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "json5", "jsonc", "rs", "go",
            "java", "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "hxx", "cs", "swift", "kt", "kts",
            "scala", "dart", "php", "zig", "proto", "groovy", "gradle", "scss", "less", "sass",
            "sol",
        ],
        names: &[],
    },
    Entry {
        style: Style::Line("#"),
        extensions: &[
            "py",
            "pyi",
            "rb",
            "sh",
            "bash",
            "zsh",
            "fish",
            "yml",
            "yaml",
            "toml",
            "pl",
            "pm",
            "r",
            "mk",
            "ps1",
            "tf",
            "nix",
            "jl",
            "ex",
            "exs",
            "cmake",
            "gitignore",
            "dockerignore",
            "conf",
            "properties",
        ],
        names: &[
            "Makefile",
            "makefile",
            "GNUmakefile",
            "Dockerfile",
            "Rakefile",
            "Gemfile",
            "CMakeLists.txt",
            "justfile",
        ],
    },
    Entry {
        style: Style::Line("--"),
        extensions: &["sql", "lua", "hs", "elm", "ada", "adb", "ads"],
        names: &[],
    },
    Entry {
        style: Style::Line(";"),
        extensions: &[
            "lisp", "lsp", "cl", "el", "clj", "cljs", "scm", "rkt", "ini", "asm",
        ],
        names: &[],
    },
    Entry {
        style: Style::Line("%"),
        extensions: &["tex", "sty", "cls", "erl", "hrl"],
        names: &[],
    },
    Entry {
        style: Style::Block("<!--", "-->"),
        extensions: &["html", "htm", "xhtml", "xml", "svg", "md", "markdown"],
        names: &[],
    },
    Entry {
        style: Style::Block("/*", "*/"),
        extensions: &["css"],
        names: &[],
    },
];

/// The comment style of a file, by its name (only the last part of a path is looked at). `None` when the
/// name is not in the table: the file is not read for markers.
pub fn style_of(name: &str) -> Option<Style> {
    let base = name.rsplit('/').next().unwrap_or(name);
    if let Some(e) = TABLE.iter().find(|e| e.names.contains(&base)) {
        return Some(e.style);
    }
    let ext = base.rsplit_once('.')?.1.to_ascii_lowercase();
    TABLE
        .iter()
        .find(|e| e.extensions.contains(&ext.as_str()))
        .map(|e| e.style)
}
