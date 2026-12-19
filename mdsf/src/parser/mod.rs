use core::{iter::Enumerate, str::Lines};

use regex::Regex;

const GO_TEMPORARY_PACKAGE_NAME: &str = "package mdsfformattertemporarynamespace\n";

// Tabs in Markdown indentation advance to the next four-column stop.
#[inline]
pub fn indent_columns(indentation: &str) -> usize {
    indentation.bytes().fold(0, |column, byte| {
        if byte == b'\t' {
            column + (4 - column % 4)
        } else {
            column + 1
        }
    })
}

#[inline]
pub fn closes_fence(line: &str, width: usize, indent: usize) -> bool {
    let text = line.trim_start_matches([' ', '\t']);
    let marker = text.trim_end_matches([' ', '\t']);
    marker.len() >= width
        && marker.bytes().all(|b| b == b'`')
        && indent_columns(&line[..line.len() - text.len()]) <= indent.max(3)
}

#[inline]
pub fn parse_generic_codeblock<'a>(
    lines: &mut Enumerate<Lines<'a>>,
    width: usize,
    indent: usize,
) -> (Option<&'a str>, String, usize) {
    let mut code_snippet = String::new();

    let mut snippet_lines = 0;

    for (_, subline) in lines.by_ref() {
        snippet_lines += 1;

        if closes_fence(subline, width, indent) {
            return (Some(subline), code_snippet, snippet_lines);
        }

        code_snippet.push_str(subline);

        code_snippet.push(crate::config::LF_NEWLINE_CHAR);
    }

    (None, code_snippet, snippet_lines)
}

#[inline]
pub fn parse_go_codeblock<'a>(
    lines: &mut Enumerate<Lines<'a>>,
    width: usize,
    indent: usize,
) -> (Option<&'a str>, String, usize) {
    let (closing, mut code_snippet, snippet_lines) = parse_generic_codeblock(lines, width, indent);

    if closing.is_some() && !GO_PACKAGE_RE.is_match(&code_snippet) {
        code_snippet.insert_str(0, GO_TEMPORARY_PACKAGE_NAME);
    }

    (closing, code_snippet, snippet_lines)
}

// TODO: check for multiline comments
pub static GO_PACKAGE_RE: std::sync::LazyLock<Regex> =
    std::sync::LazyLock::new(|| Regex::new(r"^\s*package\s+\w").unwrap());

#[inline]
pub fn remove_go_package(snippet: String) -> String {
    if snippet.contains(GO_TEMPORARY_PACKAGE_NAME) {
        snippet.replace(GO_TEMPORARY_PACKAGE_NAME, "")
    } else {
        snippet
    }
}

#[inline]
pub fn indent_codeblock(indentation: &str, snippet: String) -> String {
    if indentation.is_empty() {
        snippet
    } else {
        snippet
            .lines()
            .map(|line| format!("{indentation}{line}"))
            .collect::<Vec<_>>()
            .join(crate::config::Newline::Lf.as_str())
    }
}

#[cfg(test)]
mod test_go_package_re {
    use crate::parser::GO_PACKAGE_RE;

    #[test]
    fn it_should_match() {
        for s in [
            "package\tmdsf",
            "package mdsf ",
            "  package mdsf",
            "\n package mdsf",
            "\n package mdsf\t",
            "\n package    mdsf",
            "\n package \tmdsf",
            "\n package\tmdsf",
            "\n \tpackage\t\n\nmdsf\n",
        ] {
            assert!(GO_PACKAGE_RE.is_match(s), "'{s}' did not match");
        }
    }

    #[test]
    fn it_should_not_match() {
        for s in [
            "packageasd",
            "missing pkg name",
            "// package mdsf ",
            "//package mdsf",
            "//\tpackage mdsf",
        ] {
            assert!(!GO_PACKAGE_RE.is_match(s), "'{s}' matched");
        }
    }
}
