//! Given public functions, when the documentation check runs, then required sections are enforced.

#![cfg(unix)]

#[cfg(test)]
mod common;

#[cfg(test)]
mod tool_present;

use std::io::Write;
use std::process::{Command, Output, Stdio};
use tool_present::tool_present;

fn check(source: &str) -> Result<Output, Box<dyn core::error::Error>> {
    check_at(source, "src/sample.rs")
}

fn check_at(source: &str, path: &str) -> Result<Output, Box<dyn core::error::Error>> {
    let mut child = Command::new("python3")
        .args(["-I", "-c", "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); errors = m['check_source'](sys.stdin.read(), sys.argv[1]); print(chr(10).join(errors)); sys.exit(bool(errors))"])
        .arg(path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("missing stdin")?
        .write_all(source.as_bytes())?;
    Ok(child.wait_with_output()?)
}

const DOCS: &str = "/// # Usage\n/// Call this.\n/// # Examples\n/// ```\n/// example();\n/// ```\n/// # See also\n/// Other functions.\n";

#[test]
fn missing_sections_report_location() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = check("pub fn missing() -> Result<(), Error> {}")?;
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout)?;
    assert!(message.contains("src/sample.rs:1"), "{message}");
    for section in ["# Usage", "# Examples", "# See also", "# Errors"] {
        assert!(message.contains(section), "{message}");
    }
    Ok(())
}

#[test]
fn result_requires_errors_only_in_return_type() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = check(&format!(
        "{DOCS}pub fn f()\n -> core::result::Result<(), Error> {{}}"
    ))?;
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stdout)?.contains("# Errors"));
    let output = check(&format!(
        "{DOCS}/// # Errors\n#[must_use]\npub fn f() -> Result<(), Error> {{}}"
    ))?;
    assert!(output.status.success(), "{output:?}");
    let output = check(&format!(
        "{DOCS}pub fn f(x: Result<(), Error>) -> bool {{}}"
    ))?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[test]
fn methods_attributes_and_false_headings() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = check(&format!(
        "impl Thing {{\n{DOCS}#[must_use]\npub const fn new() -> Self {{}}\n}}"
    ))?;
    assert!(output.status.success(), "{output:?}");
    for section in ["# Usage", "# Examples", "# See also"] {
        let output = check(&format!(
            "{}pub fn f() {{}}",
            DOCS.replace(section, "Details")
        ))?;
        assert_eq!(output.status.code(), Some(1));
    }
    let output =
        check("/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn f() {}")?;
    assert_eq!(output.status.code(), Some(1));
    let output = check(
        "/*\npub fn comment() {}\n*/\nconst S: &str = r#\"\npub fn string() {}\n\"#;\npub(crate) fn internal() {}\nfn private() {}",
    )?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[test]
fn crate_passes_documentation_check() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[test]
fn only_generated_forms_inherit_documentation() -> Result<(), Box<dyn core::error::Error>> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let source = "pub fn example_ratio() -> Result<(), Error> {}";
    assert!(
        check_at(source, "src/generated/example.rs")?
            .status
            .success()
    );
    assert!(!check_at(source, "src/example.rs")?.status.success());
    assert!(
        !check_at(source, "src/generated_extra/example.rs")?
            .status
            .success()
    );
    Ok(())
}
