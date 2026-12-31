//! Offline check of the "Ada: `AUnit` tests" step of tools/gate.sh: the step is cut out of the gate, run in bash with stub programs, and must not hide a compile error as SKIPPED.
#![cfg(unix)]
#![cfg(test)]

#[cfg(test)]
mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const STEP_START: &str = "step \"Ada: AUnit tests";
const STEP_END: &str = "test -z \"$(git ls-files --others";

/// The gate lines from the `AUnit` step up to, not including, the untracked-files check.
fn step_body(gate: &str) -> Result<String, String> {
    let lines: Vec<&str> = gate.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with(STEP_START))
        .ok_or("AUnit step not found in tools/gate.sh")?;
    let end = lines
        .iter()
        .position(|l| l.starts_with(STEP_END))
        .ok_or("end of AUnit step not found in tools/gate.sh")?;
    if end <= start {
        return Err("end of AUnit step is before its start".into());
    }
    Ok(lines[start..end].join("\n"))
}

/// Prelude copied from the gate: strict mode, `step` and `fail`, then the step itself.
fn script(body: &str) -> String {
    format!(
        "set -euo pipefail\nstep() {{ printf '\\n== %s\\n' \"$*\"; }}\nfail() {{ printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }}\nexport GPR_PROJECT_PATH=/usr/share/gpr\n{body}\n"
    )
}

fn write_exec(path: &Path, text: &str) {
    fs::write(path, text).expect("write stub");
    let mut perm = fs::metadata(path).expect("stat stub").permissions();
    perm.set_mode(0o755);
    fs::set_permissions(path, perm).expect("chmod stub");
}

/// A temporary work folder with stub gprbuild, gprls and `test_runner`.
fn sandbox(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ada_test_step_{}_{}", name, std::process::id()));
    let bin = root.join("bin");
    fs::create_dir_all(&bin).expect("mkdir bin");
    fs::create_dir_all(root.join("target/ada/bin")).expect("mkdir runner");
    write_exec(
        &bin.join("gprbuild"),
        "#!/bin/sh\nif [ -n \"${STUB_BUILD_FAIL:-}\" ]; then\n  case \"$*\" in *ricemath_thinfilm_tests.gpr*)\n    echo 'ada/tests/stack_tests.adb:12:4: error: expression expected' >&2\n    exit 1;;\n  esac\nfi\nexit 0\n",
    );
    write_exec(
        &bin.join("gprls"),
        "#!/bin/sh\ncase \"$*\" in *aunit*) exit \"${STUB_AUNIT_RC:-0}\";; esac\nexit 0\n",
    );
    write_exec(
        &root.join("target/ada/bin/test_runner"),
        "#!/bin/sh\necho 'Failed Assertions: 0'\necho 'Unexpected Errors: 0'\n",
    );
    root
}

fn run(root: &Path, path_var: &str, env: &[(&str, &str)], body: &str) -> Output {
    let mut cmd = Command::new("/bin/bash");
    cmd.arg("-c")
        .arg(script(body))
        .current_dir(root)
        .env_clear()
        .env("PATH", path_var)
        .env("HOME", root);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run bash")
}

/// The step text, or None when tools/gate.sh is not in this tree (the unpacked crate
/// package has no tools/ folder; the repository gate runs these tests with the script present).
fn gate_body() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !path.exists() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "gate script is required in repository tests"
        );
        return None;
    }
    let gate = fs::read_to_string(path).expect("read tools/gate.sh");
    Some(step_body(&gate).expect("extract step"))
}

#[test]
fn syntax_error_in_test_source_fails_and_is_not_skipped() {
    let Some(body) = gate_body() else {
        println!("SKIPPED: tools/gate.sh is absent from the unpacked crate package");
        return;
    };
    let root = sandbox("syntax");
    let bin = root.join("bin");
    let path_var = format!("{}:/usr/bin:/bin", bin.display());
    let out = run(&root, &path_var, &[("STUB_BUILD_FAIL", "1")], &body);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "step must fail, stdout: {stdout}");
    assert!(
        stderr.contains("expression expected"),
        "compiler message missing: {stderr}"
    );
    assert!(
        !stdout.contains("SKIPPED"),
        "tests must not be SKIPPED: {stdout}"
    );
}

#[test]
fn missing_aunit_exits_one_and_names_aunit() {
    let Some(body) = gate_body() else {
        println!("SKIPPED: tools/gate.sh is absent from the unpacked crate package");
        return;
    };
    let root = sandbox("noaunit");
    let bin = root.join("bin");
    let path_var = format!("{}:/usr/bin:/bin", bin.display());
    let out = run(&root, &path_var, &[("STUB_AUNIT_RC", "4")], &body);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(1),
        "exit code must be 1, stderr: {stderr}"
    );
    assert!(
        stderr.contains("AUnit"),
        "message must name AUnit: {stderr}"
    );
}

#[test]
fn no_gprbuild_exits_one_and_names_tool() {
    let Some(body) = gate_body() else {
        println!("SKIPPED: tools/gate.sh is absent from the unpacked crate package");
        return;
    };
    let root = sandbox("nogpr");
    let empty = root.join("empty");
    fs::create_dir_all(&empty).expect("mkdir empty");
    let out = run(&root, &empty.display().to_string(), &[], &body);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("MISSING TOOL: gprbuild"),
        "missing-tool line absent: {stderr}"
    );
}

#[test]
fn tests_pass_when_built_and_run() {
    let Some(body) = gate_body() else {
        println!("SKIPPED: tools/gate.sh is absent from the unpacked crate package");
        return;
    };
    let root = sandbox("pass");
    let path_var = format!("{}:/usr/bin:/bin", root.join("bin").display());
    let out = run(&root, &path_var, &[], &body);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "step must pass: {stdout}");
    assert!(
        stdout.contains("Failed Assertions: 0"),
        "runner output missing: {stdout}"
    );
}
