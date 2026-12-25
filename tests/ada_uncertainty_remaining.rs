//! The Ada exception list has reasons, and the Ada user page names each part of the uncertain forms.

#![cfg(unix)]

#[cfg(test)]
mod tool_present;

use std::process::Command;
use tool_present::tool_present;

fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

#[test]
fn list_missing_prints_no_name() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(format!("{}/tests/test_ada_uncertainty_coverage.py", root()))
        .arg("--list-missing")
        .output()
        .expect("python3 runs");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
}

#[test]
fn each_exception_has_a_reason() {
    let text = std::fs::read_to_string(format!(
        "{}/tests/test_ada_uncertainty_coverage.py",
        root()
    ))
    .expect("script");
    assert!(text.contains("ADA_EXCEPTIONS: dict[str, str] = {}"));
}

#[test]
fn user_page_describes_the_forms() {
    let page = std::fs::read_to_string(format!("{}/docs/ada.md", root())).expect("page");
    for word in [
        "Measured_Complex",
        "`Measured`",
        "`Rho`",
        "correlation",
        "How to read the note",
        "unavailable",
        "ADA_EXCEPTIONS",
    ] {
        assert!(page.contains(word), "docs/ada.md lacks {word}");
    }
}
