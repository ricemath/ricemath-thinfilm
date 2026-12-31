//! Runs the self-test of `tools/gate_scope.py`. Passes with a message when python3 or the file is absent
//! outside repository tests (the crate package has no tools/).
use std::path::Path;
use std::process::Command;

/// The gate scope self-test passes.
#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    let repository_tests = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    if !script.exists() {
        assert!(!repository_tests, "repository gate script is required");
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            assert!(!repository_tests, "MISSING TOOL: python3");
            eprintln!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
