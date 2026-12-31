//! The gate stops at once, and names every missing tool, when a tool is not on PATH.
use std::process::Command;

fn run_check(tools: &str, path: &str) -> (Option<i32>, String) {
    let gate =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh")).unwrap();
    let start = gate.find("require_tools() {").expect("function present");
    let end = start + gate[start..].find("\n}\n").expect("function end") + 3;
    let script = format!("{}\nrequire_tools {}\n", &gate[start..end], tools);
    let out = Command::new("/bin/bash")
        .arg("-c")
        .arg(script)
        .env("PATH", path)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn missing_tool_fails_and_is_named() {
    let (code, err) = run_check("no-such-tool-a no-such-tool-b", "/usr/bin:/bin");
    assert_eq!(code, Some(1));
    assert!(err.contains("MISSING TOOL: no-such-tool-a"), "{err}");
    assert!(err.contains("MISSING TOOL: no-such-tool-b"), "{err}");
}
