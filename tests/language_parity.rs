//! The gap files of the languages: one file for each language, tested in a temporary tree.

use std::process::Command;

#[test]
fn gap_files_are_per_language_and_merge_without_conflict() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_language_gaps_test.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
