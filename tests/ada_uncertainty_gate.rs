//! The gate runs the Ada uncertainty coverage test, and the test finds a removed form.

#![cfg(unix)]

#[cfg(test)]
mod tool_present;

use std::process::Command;
use tool_present::tool_present;

fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

fn run(flag: &str) -> Option<std::process::Output> {
    if !tool_present("python3", "--version") {
        return None;
    }
    Some(
        Command::new("python3")
            .arg("-I")
            .arg(format!("{}/tests/test_ada_uncertainty_coverage.py", root()))
            .arg(flag)
            .output()
            .expect("python3 runs"),
    )
}

#[test]
fn real_tree_is_covered() {
    if let Some(out) = run("--check") {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn removed_form_is_found() {
    if let Some(out) = run("--check-copy-removed") {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn old_exception_is_found() {
    if let Some(out) = run("--self-test") {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn gate_runs_the_coverage_test() {
    let gate = std::fs::read_to_string(format!("{}/tools/gate.sh", root())).expect("gate");
    assert!(gate.contains("set -euo pipefail"));
    assert!(gate.contains("tests/test_ada_uncertainty_coverage.py --check"));
    assert!(gate.contains("tests/test_ada_uncertainty_coverage.py --check-copy-removed"));
}

#[test]
fn user_page_shows_the_forms() {
    let page = std::fs::read_to_string(format!("{}/docs/ada.md", root())).expect("page");
    assert!(page.contains("Plain : constant Angles.Result := Angles.Brewster_Angle (1.0, 1.5);"));
    assert!(page.contains("Std_Dev => 0.001"));
}
