//! The COBOL uncertain calls: reference table, `near_limit` note, errors, example, old replay.
//! Runs `tools/cobol_uncertain.sh` when `cobc` and the C library (`target/release`) exist.

use std::path::Path;
use std::process::Command;

fn available() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target/release/libricemath_thinfilm_capi.so");
    let cobc = Command::new("cobc").arg("--version").output().is_ok();
    if !cobc || !lib.exists() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: cobc or the C library"
        );
        eprintln!("SKIPPED: cobc or the C library is missing");
    }
    cobc && lib.exists()
}

#[test]
fn cobol_calls_agree_with_the_reference_table() {
    if !available() {
        return;
    }
    let out = Command::new("bash")
        .arg("tools/cobol_uncertain.sh")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("0 failures"), "{text}");
    assert!(text.contains("near_limit"), "{text}");
}
