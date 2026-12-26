//! Names defined and exported by a library, read from the text of `nm -g`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// The stdout of `nm -g` for `lib`. A non-zero exit of nm is not an error here: Xcode nm prints the
/// symbols of this crate and then fails on some members of the standard library, so stdout is read anyway.
pub(crate) fn nm_text(lib: &Path) -> std::io::Result<String> {
    let out = Command::new("nm").arg("-g").arg(lib).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// True when the test is built for an Apple target, where C names carry one extra leading `_`.
pub(crate) fn apple_target() -> bool {
    cfg!(target_vendor = "apple")
}

/// Names of the defined global symbols in `text`. A line of the form `address type name` counts when its
/// type letter is an upper-case letter other than `U` (undefined). When `apple` is true, one leading `_`
/// of the name is removed. Lines of any other form are skipped.
pub(crate) fn defined_exports(text: &str, apple: bool) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [_, kind, name] = words.as_slice() else {
            continue;
        };
        let kind = kind.as_bytes();
        if kind.len() != 1 || !kind[0].is_ascii_uppercase() || kind[0] == b'U' {
            continue;
        }
        let plain = if apple {
            name.strip_prefix('_').unwrap_or(name)
        } else {
            name
        };
        names.insert(plain.to_string());
    }
    names
}

#[test]
fn linux_form_is_read() {
    // Given the Linux form of nm, when it is read, then defined names are listed and undefined ones are not.
    let text = "0000000000001234 T rm_thinfilm_a\n0000000000001240 D rm_thinfilm_b\n                 U memcpy\n";
    let names = defined_exports(text, false);
    assert!(names.contains("rm_thinfilm_a"));
    assert!(names.contains("rm_thinfilm_b"));
    assert!(!names.contains("memcpy"));
    assert!(!names.contains("_rm_thinfilm_a"));
}

#[test]
fn apple_form_drops_one_underscore() {
    // Given the macOS form of nm, when it is read for an Apple target, then one leading underscore is removed.
    let text = "0000000000001234 T _rm_thinfilm_a\n0000000000001240 T __cxa_x\n";
    let names = defined_exports(text, true);
    assert!(names.contains("rm_thinfilm_a"));
    assert!(names.contains("_cxa_x"));
    assert!(!names.contains("_rm_thinfilm_a"));
}

#[test]
fn non_apple_keeps_underscore() {
    // Given the macOS form of nm, when it is read for a non-Apple target, then the name keeps its underscore.
    let names = defined_exports("0000000000001234 T _rm_thinfilm_a\n", false);
    assert!(names.contains("_rm_thinfilm_a"));
    assert!(!names.contains("rm_thinfilm_a"));
}

#[test]
fn missing_symbol_is_not_listed() {
    // Given a listing without a symbol, when names are read, then that symbol is absent and the test fails on it.
    let names = defined_exports("0000000000001234 T rm_thinfilm_a\n", false);
    assert!(!names.contains("rm_thinfilm_missing"));
}

#[test]
fn empty_listing_is_empty() {
    // Given an empty listing, when names are read, then no name is found.
    assert!(defined_exports("", false).is_empty());
    assert!(defined_exports("nm: error: no symbols\n", true).is_empty());
}
