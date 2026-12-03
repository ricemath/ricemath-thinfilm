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
        r#"
import pathlib
import runpy
import subprocess
from unittest.mock import patch
m = runpy.run_path('tools/lint/check_lints.py')
root = pathlib.Path.cwd()
for code, stdout in [(2, ''), (2, '[]'), (0, 'not json')]:
    done = subprocess.CompletedProcess([], code, stdout, 'invalid configuration')
    faults = []
    with patch('shutil.which', return_value='/mock/ruff'), patch('subprocess.run', return_value=done):
        m['ruff_pairs'](root, faults)
    assert faults, (code, stdout)
"#,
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
