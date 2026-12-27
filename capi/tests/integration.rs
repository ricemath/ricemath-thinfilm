//! Release and documentation integration of the optional uncertainty header.
#![cfg(unix)]

#[cfg(test)]
mod capi_library;
#[cfg(test)]
mod nm_symbols;
#[cfg(test)]
mod tool_present;

use capi_library::library;
use core::error::Error;
use nm_symbols::{apple_target, defined_exports, nm_text};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[test]
#[cfg(not(target_env = "musl"))]
fn release_ships_uncertain_header() -> Result<(), Box<dyn Error>> {
    // Given the C release workflow, when its steps are read, then both headers are staged and listed.
    let flow = fs::read_to_string(root().join(".github/workflows/c-release.yml"))?;
    assert!(flow.contains("LIB_HEADER_UNCERTAIN: ricemath_thinfilm_uncertain.h"));
    assert!(flow.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(flow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    // Given the headers, when a consumer includes the optional one and links, then it builds and runs.
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let dir = std::env::temp_dir().join(format!("rm_integration_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let source = dir.join("consumer.c");
    fs::write(
        &source,
        "#include <stddef.h>\n#include \"ricemath_thinfilm_uncertain.h\"\nint main(void) {\n    rm_thinfilm_measured a = {1.0, 0.01};\n    rm_thinfilm_measured b = {1.5, 0.01};\n    rm_thinfilm_measured out;\n    int32_t note[1];\n    return (int)rm_thinfilm_brewster_angle_u(a, b, &out, note, NULL);\n}\n",
    )?;
    let exe = dir.join("consumer");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&source)
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()?;
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(Command::new(&exe).status()?.success());
    fs::remove_dir_all(&dir)?;
    Ok(())
}

/// The error text of `nm -g` for `lib`, for the message of a failed test.
fn nm_error_text(lib: &Path) -> String {
    match Command::new("nm").arg("-g").arg(lib).output() {
        Ok(out) => format!(
            "nm exit {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Err(e) => format!("nm could not start: {e}"),
    }
}

#[test]
fn declarations_are_exported() -> Result<(), Box<dyn Error>> {
    // Given both headers and the built library, when symbols are listed, then each declared function is exported.
    if !tool_present("nm", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let exports = defined_exports(&nm_text(&lib)?, apple_target());
    assert!(
        !exports.is_empty(),
        "nm listed no defined symbols in {}: {}",
        lib.display(),
        nm_error_text(&lib)
    );
    let mut checked = 0_usize;
    for name in ["ricemath_thinfilm.h", "ricemath_thinfilm_uncertain.h"] {
        let header = fs::read_to_string(root().join("capi/include").join(name))?;
        for line in header.lines() {
            let Some(rest) = line.strip_prefix("int32_t rm_thinfilm_") else {
                continue;
            };
            let Some((func, _)) = rest.split_once('(') else {
                continue;
            };
            let full = format!("rm_thinfilm_{func}");
            assert!(
                exports.contains(&full),
                "{full} is declared in {name} but not exported"
            );
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} declarations found");
    Ok(())
}

#[test]
fn documentation_order() -> Result<(), Box<dyn Error>> {
    // Given docs/c-api.md, when its headings are read, then the plain parts come first and the uncertainty parts follow in order.
    let page = fs::read_to_string(root().join("docs/c-api.md"))?;
    let at = |needle: &str| page.find(needle);
    let quick = at("\n## Quick start\n");
    let functions = at("\n## Functions\n");
    let numbers = at("\n## Number types\n");
    let section = at("\n## Numbers with an uncertainty\n");
    assert!(quick < functions && functions < numbers && numbers < section);
    let notes = at("\n### Inspect the notes\n");
    let warn = at("\n### Warning and error\n");
    let lower = at("\n### Correlated inputs\n");
    assert!(section < notes && notes < warn && warn < lower);
    let release = at("\n## Release notes\n");
    assert!(lower < release);
    Ok(())
}
