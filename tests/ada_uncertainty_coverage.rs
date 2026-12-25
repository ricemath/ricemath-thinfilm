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
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn written_forms_are_not_listed_as_missing() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .arg("-I")
        .arg(format!("{root}/tests/test_ada_uncertainty_coverage.py"))
        .arg("--list-missing")
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    for name in [
        "bragg_bandwidth",
        "bragg_reflectance",
        "ideal_ar_index",
        "cascade_reflectance",
        "cascade_transmittance",
    ] {
        assert!(
            !text.lines().any(|l| l == name),
            "{name} is still listed as missing"
        );
    }
}
