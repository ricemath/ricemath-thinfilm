//! The comparison tool of the Ada uncertainty forms finds a missing form on small temporary directories.

use std::process::Command;

#[test]
fn comparison_finds_a_missing_form() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .arg("-I")
        .arg(format!("{root}/tests/test_ada_uncertainty_coverage.py"))
        .arg("--self-test")
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
