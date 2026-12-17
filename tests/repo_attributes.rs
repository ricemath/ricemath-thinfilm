//! Given `.gitattributes`, when git checks out a text file, then the file has LF line ends.

mod repo_tools;

use std::process::Command;

#[test]
fn text_files_have_lf_line_ends() -> Result<(), Box<dyn core::error::Error>> {
    if !repo_tools::available("git", &["rev-parse", "--is-inside-work-tree"]) {
        return Ok(());
    }
    let files = [
        "Cargo.toml",
        "README.md",
        "tools/gate.sh",
        "tests/fixtures/MANIFEST",
    ];
    let output = Command::new("git")
        .args(["check-attr", "text", "eol", "--"])
        .args(files)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success(), "{output:?}");
    let report = String::from_utf8(output.stdout)?;
    for file in files {
        for attribute in ["text: auto", "eol: lf"] {
            let line = format!("{file}: {attribute}");
            assert!(report.lines().any(|found| found == line), "{report}");
        }
    }
    Ok(())
}

#[test]
fn a_missing_tool_is_reported_as_unavailable() {
    assert!(!repo_tools::available("no-such-repository-tool", &[]));
}
