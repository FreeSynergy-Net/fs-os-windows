//! The gate: no file of this repo but `calls.rs` of this crate has the word `unsafe` in code, and `unsafe_code` is allowed in exactly
//! one place. A mutant row proves that the gate sees an `unsafe` block in another crate. Pure text, runs on every target.

use std::fs;
use std::path::{Path, PathBuf};

/// The root of the crate: the only file that may name `allow(unsafe_code)`.
const ALLOWED_ROOT: &str = "crates/fs-os-windows-calls/src/lib.rs";

/// This file: it names the forbidden words in its own rows, so it is skipped by its exact path and no other.
const GATE: &str = "crates/fs-os-windows-calls/tests/unsafe_gate.rs";

/// The one file that may hold `unsafe`, relative to the repo root.
const ALLOWED: &str = "crates/fs-os-windows-calls/src/calls/";

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| n == "target" || n == ".git")
            {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The code of a line without its `//` comment (a text that holds `//` inside a string is cut too: the gate errs on the strict side).
fn code_of(line: &str) -> &str {
    line.split("//").next().unwrap_or("")
}

/// Whether a code line switches the lint `unsafe_code` off or expects it, in any spelling: `allow(unsafe_code)`, `expect(unsafe_code)`,
/// spaces inside, several lints in one attribute (`allow(dead_code, unsafe_code)`).
fn switches_lint_off(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    ["allow(", "expect("].iter().any(|opener| {
        compact.match_indices(opener).any(|(at, _)| {
            compact[at..]
                .split(')')
                .next()
                .is_some_and(|inner| inner.contains("unsafe_code"))
        })
    })
}

fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        edge(before) && edge(after)
    })
}

/// The files under `root` (relative names) that hold `unsafe` in code or `allow(unsafe_code)`, except the allowed file.
fn offenders(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    rust_files(root, &mut files);
    let mut bad = Vec::new();
    for file in files {
        let name = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if name.starts_with(ALLOWED) || name == GATE {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        if text
            .lines()
            .map(code_of)
            .any(|l| has_word(l, "unsafe") || (name != ALLOWED_ROOT && switches_lint_off(l)))
        {
            bad.push(name);
        }
    }
    bad
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn no_file_but_the_calls_module_has_unsafe() {
    assert_eq!(offenders(&repo_root()), Vec::<String>::new());
}

#[test]
fn the_crate_root_denies_unsafe_and_one_module_allows_it() {
    let lib =
        fs::read_to_string(repo_root().join("crates/fs-os-windows-calls/src/lib.rs")).unwrap();
    assert!(lib.contains("#![deny(unsafe_code)]"));
    let compact: String = lib.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(compact.matches("allow(unsafe_code)").count(), 1);
    assert!(!compact.contains("expect(unsafe_code"));
}

#[test]
fn mutant_an_unsafe_block_in_another_crate_is_seen() {
    let dir = tempfile_dir("unsafe-mutant");
    let other = dir.join("crates/other/src");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("lib.rs"), "pub fn f() { unsafe { } }\n").unwrap();
    assert_eq!(offenders(&dir), vec!["crates/other/src/lib.rs".to_owned()]);
    fs::write(other.join("lib.rs"), "#[allow(unsafe_code)]\nmod m;\n").unwrap();
    assert_eq!(offenders(&dir), vec!["crates/other/src/lib.rs".to_owned()]);
    for form in [
        "#[expect(unsafe_code)]\nmod m;\n",
        "#[allow( unsafe_code )]\nmod m;\n",
        "#[ allow (unsafe_code)]\nmod m;\n",
        "#![allow(dead_code, unsafe_code)]\n",
    ] {
        fs::write(other.join("lib.rs"), form).unwrap();
        assert_eq!(
            offenders(&dir),
            vec!["crates/other/src/lib.rs".to_owned()],
            "{form}"
        );
    }
    // a file of another crate that is merely NAMED like the gate is not skipped
    fs::write(other.join("lib.rs"), "").unwrap();
    let foreign_tests = dir.join("crates/other/tests");
    fs::create_dir_all(&foreign_tests).unwrap();
    fs::write(
        foreign_tests.join("unsafe_gate.rs"),
        "fn f() { unsafe { } }\n",
    )
    .unwrap();
    assert_eq!(
        offenders(&dir),
        vec!["crates/other/tests/unsafe_gate.rs".to_owned()]
    );
    fs::remove_file(foreign_tests.join("unsafe_gate.rs")).unwrap();
    fs::write(
        other.join("lib.rs"),
        "// unsafe is only a word here\nfn unsafely() {}\n",
    )
    .unwrap();
    assert!(
        offenders(&dir).is_empty(),
        "a comment and a longer word are not the keyword"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A fresh folder below the target directory of the build (never `/tmp`).
fn tempfile_dir(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    base
}
