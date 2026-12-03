//! Given lint standard v1, when enforcement runs, then weakened rules and stale baselines fail.

#[cfg(test)]
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn python(script: &str) -> Result<Output, Box<dyn core::error::Error>> {
    let mut child = Command::new("python3")
        .args(["-I", "-"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("missing stdin")?
        .write_all(script.as_bytes())?;
    Ok(child.wait_with_output()?)
}

#[test]
fn nested_conditional_attributes_are_all_checked() -> Result<(), Box<dyn core::error::Error>> {
    let output = python(
        r#"
import runpy
m = runpy.run_path('tools/lint/check_lints.py')
source = '#[' + 'cfg_attr(test, expect(dead_code, reason = "x"), allow(unused))]'
assert [kind for kind, _ in m['attributes'](source)] == ['expect', 'allow']
source = '#![' + 'cfg_attr(test, cfg_attr(unix, expect(dead_code, reason = "x")), expect(unused, reason = "x"))]'
assert [kind for kind, _ in m['attributes'](source)] == ['expect', 'expect']
"#,
    )?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[test]
fn ruff_process_errors_fail_the_check() -> Result<(), Box<dyn core::error::Error>> {
    let output = python(
        r"
import pathlib
import runpy
from unittest.mock import patch
m = runpy.run_path('tools/lint/check_lints.py')
root = pathlib.Path.cwd()
for code, stdout in [(2, ''), (2, '[]'), (0, 'not json')]:
    async def fake(cmd, cwd, code=code, stdout=stdout):
        return code, stdout, 'invalid configuration'
    faults = []
    with patch('shutil.which', return_value='/mock/ruff'), patch.dict(m['ruff_pairs'].__globals__, {'run_argv': fake}):
        m['ruff_pairs'](root, faults)
    assert faults, (code, stdout)
",
    )?;
    assert!(output.status.success(), "{output:?}");
    Ok(())
}

#[test]
fn repository_and_required_mutations_pass_self_test() -> Result<(), Box<dyn core::error::Error>> {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout)?.contains("self-test ok"));
    Ok(())
}

#[test]
fn javascript_lint_reports_optional_skips() -> Result<(), Box<dyn core::error::Error>> {
    let gate = std::fs::read_to_string("tools/gate.sh")?;
    let section = gate
        .split("step \"JavaScript lint v1\"")
        .nth(1)
        .and_then(|tail| tail.split("step \"Python lint v1\"").next())
        .ok_or("missing JavaScript lint step")?;
    for (find, reason) in [
        ("find() { return 1; }", "SKIPPED: no JavaScript files"),
        (
            "find() { if [ \"$1\" = wasm ]; then echo wasm/js/sample.js; fi; }",
            "SKIPPED: node is not installed",
        ),
    ] {
        let script = format!(
            "{find}\nhave() {{ echo \"SKIPPED: $1 is not installed\"; return 1; }}\n{section}\n"
        );
        let output = Command::new("bash")
            .args(["-euo", "pipefail", "-c", &script])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()?;
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8(output.stdout)?.contains(reason));
    }
    Ok(())
}
