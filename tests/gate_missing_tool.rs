//! The gate names every missing tool; package users need no repository scripts.
#![cfg(unix)]

#[cfg(test)]
mod common;

use std::io;
use std::path::Path;
use std::process::Command;

fn read_gate(path: &Path, repository_tests: bool) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(gate) => Ok(Some(gate)),
        Err(error) if error.kind() == io::ErrorKind::NotFound && !repository_tests => Ok(None),
        Err(error) => Err(error),
    }
}

#[test]
fn missing_tool_fails_and_is_named() -> Result<(), Box<dyn core::error::Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    let repository_tests = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    let Some(gate) = read_gate(&path, repository_tests)? else {
        return Ok(());
    };
    let start = gate.find("require_tools() {").ok_or("function absent")?;
    let end = start + gate[start..].find("\n}\n").ok_or("function end absent")? + 3;
    let script = format!(
        "{}\nrequire_tools no-such-tool-a no-such-tool-b\n",
        &gate[start..end]
    );
    let out = Command::new("/bin/bash")
        .arg("-c")
        .arg(script)
        .env("PATH", "")
        .env("JS_TOOLS", "")
        .output()?;
    let err = String::from_utf8(out.stderr)?;
    assert_eq!(out.status.code(), Some(1));
    assert!(err.contains("MISSING TOOL: no-such-tool-a"), "{err}");
    assert!(err.contains("MISSING TOOL: no-such-tool-b"), "{err}");
    Ok(())
}

#[test]
fn absent_gate_is_optional_only_outside_repository_tests() -> io::Result<()> {
    // An empty path is absent in both the checkout and the package.
    let absent = Path::new("");
    assert!(read_gate(absent, false)?.is_none());
    assert!(read_gate(absent, true).is_err());
    Ok(())
}
