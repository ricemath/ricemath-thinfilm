//! Given lint standard v1, when enforcement runs, then weakened rules and stale baselines fail.

#![cfg(unix)]

#[cfg(test)]
mod common;

#[cfg(test)]
mod tool_present;

use std::io::Write;
use std::process::{Command, Output, Stdio};
use tool_present::tool_present;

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
    if !tool_present("python3", "--version") {
        return Ok(());
    }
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
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = python(
        r"
import pathlib
import runpy
from unittest.mock import patch
m = runpy.run_path('tools/lint/check_lints.py')
root = pathlib.Path.cwd()
faults = []
with patch('shutil.which', return_value=None):
    m['ruff_pairs'](root, faults)
assert 'MISSING TOOL: ruff' in faults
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
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout)?.contains("self-test ok"));
    Ok(())
}

#[test]
fn javascript_lint_requires_tools_and_keeps_file_guard() -> Result<(), Box<dyn core::error::Error>>
{
    let gate = std::fs::read_to_string("tools/gate.sh")?;
    let section = gate
        .split("step \"JavaScript lint v1\"")
        .nth(1)
        .and_then(|tail| tail.split("step \"Python lint v1\"").next())
        .ok_or("missing JavaScript lint step")?;
    if !tool_present("bash", "--version") {
        return Ok(());
    }
    let absent = format!("find() {{ return 1; }}\n{section}\n");
    let skipped = Command::new("bash")
        .args(["-euo", "pipefail", "-c", &absent])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(skipped.status.success(), "{skipped:?}");
    assert!(String::from_utf8(skipped.stdout)?.contains("no JavaScript files"));

    let present = format!(
        "find() {{ if [ \"$1\" = wasm ]; then echo wasm/js/sample.js; fi; }}\n\
         node() {{ printf '%s\\n' 'node: command not found' >&2; exit 127; }}\n\
         {section}\n"
    );
    let required = Command::new("bash")
        .args(["-euo", "pipefail", "-c", &present])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(!required.status.success(), "{required:?}");
    let stdout = String::from_utf8(required.stdout)?;
    let stderr = String::from_utf8(required.stderr)?;
    assert!(
        !stdout.contains("SKIPPED") && !stderr.contains("SKIPPED"),
        "{stdout}{stderr}"
    );
    assert!(stderr.contains("node:"), "{stderr}");
    Ok(())
}
