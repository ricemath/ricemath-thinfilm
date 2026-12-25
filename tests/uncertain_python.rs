//! Run `python/tests/uncertain_python_check.py` for each scenario of the `uncertain_python` feature files under `tests/features/`.
//! Offline. Needs the C library: built here with cargo when `RICEMATH_THINFILM_LIB` is not set.

#![cfg(unix)]

#[cfg(test)]
mod tool_present;

use std::path::Path;
use std::process::Command;
use std::sync::Once;
use tool_present::tool_present;

static BUILD: Once = Once::new();

fn run(scenario: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    BUILD.call_once(|| {
        if std::env::var_os("RICEMATH_THINFILM_LIB").is_none() {
            let status = Command::new("cargo")
                .args(["build", "--release", "-p", "ricemath-thinfilm-capi"])
                .current_dir(root)
                .status()
                .expect("cargo runs");
            assert!(status.success(), "C library build failed");
        }
    });
    let out = Command::new("python3")
        .args(["-I", "python/tests/uncertain_python_check.py", scenario])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{scenario}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn plain() {
    run("plain");
}
#[test]
fn values() {
    run("values");
}
#[test]
fn correlation() {
    run("correlation");
}
#[test]
fn limits() {
    run("limits");
}
#[test]
fn seam() {
    run("seam");
}
#[test]
fn errors() {
    run("errors");
}
#[test]
fn stub() {
    run("stub");
}
