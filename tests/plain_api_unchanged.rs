//! Pin plain signatures and numeric result bits; additions are allowed.
//!
//! Regenerate explicitly: `python3 -I tools/oracle/gen_plain_api.py`
//! The tests only read the data. The ignored emitter writes to stdout for that command.

// not here: batch_kernel: gives the name of the kernel, no number to pin
// not here: force_scalar_kernel: switches the kernel, takes a flag only
// not here: error_kind: C API helper for an error code, no number result
// not here: error_kind_name: C API helper that gives a text
// not here: is_finite: C API helper that answers a flag
// not here: uncertain_note_text: C API helper that gives a text
// not here: version: C API helper that gives a text

#[path = "plain_api/calls.rs"]
mod calls;
#[cfg(test)]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

type Pins = BTreeMap<String, String>;

fn declarations(path: &Path, pins: &mut Pins) -> std::io::Result<()> {
    // Generated forms inherit the scope and fixtures of the plain functions.
    if path == Path::new("src/generated") {
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        if path.is_dir() {
            declarations(&path, pins)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path)?;
            let code = text
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            for prefix in ["pub fn ", "pub const fn "] {
                for rest in code.split(prefix).skip(1) {
                    let signature = rest.split('{').next().unwrap_or(rest);
                    let name = signature.split(['<', '(']).next().unwrap_or(signature);
                    let key = format!("RUST\t{}::{name}", path.display());
                    let signature = format!("{prefix}{signature}");
                    pins.insert(
                        key,
                        signature.chars().filter(|c| !c.is_whitespace()).collect(),
                    );
                }
            }
            if path == Path::new("src/float.rs") {
                for line in code
                    .lines()
                    .map(str::trim)
                    .filter(|line| line.starts_with("fn "))
                {
                    if !line.ends_with(';') {
                        continue;
                    }
                    let name = line
                        .trim_start_matches("fn ")
                        .split('(')
                        .next()
                        .unwrap_or(line);
                    pins.insert(
                        format!("RUST\tsrc/float.rs::Float::{name}"),
                        line.chars().filter(|c| !c.is_whitespace()).collect(),
                    );
                }
            }
        }
    }
    Ok(())
}

fn snapshot() -> std::io::Result<Pins> {
    let mut pins = Pins::new();
    declarations(Path::new("src"), &mut pins)?;
    let header = fs::read_to_string("capi/include/ricemath_thinfilm.h")?;
    for line in header
        .lines()
        .filter(|line| line.contains("rm_thinfilm_") && line.ends_with(");"))
    {
        let name = line
            .split("rm_thinfilm_")
            .nth(1)
            .unwrap_or("")
            .split('(')
            .next()
            .unwrap_or("");
        pins.insert(
            format!("C\trm_thinfilm_{name}"),
            line.chars().filter(|c| !c.is_whitespace()).collect(),
        );
    }
    export_pins(&fs::read_to_string("src/lib.rs")?, &mut pins);
    calls::results(&mut pins);
    Ok(pins)
}

fn export_pins(source: &str, pins: &mut Pins) {
    for export in source.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or(export);
        let normalized: String = declaration.chars().filter(|c| !c.is_whitespace()).collect();
        if let Some((module, names)) = normalized.split_once("::{") {
            for name in names
                .trim_end_matches('}')
                .split(',')
                .filter(|name| !name.is_empty())
            {
                let path = format!("{module}::{name}");
                pins.insert(format!("EXPORT\t{path}"), path);
            }
        } else {
            pins.insert(format!("EXPORT\t{normalized}"), normalized);
        }
    }
}

fn differences(expected: &Pins, actual: &Pins) -> Vec<String> {
    expected
        .iter()
        .filter(|(name, value)| actual.get(*name) != Some(*value))
        .map(|(name, value)| format!("{name}: pinned {value}; current {:?}", actual.get(name)))
        .collect()
}

#[test]
fn plain_signatures_and_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    // Given a pin, when its signature or bits change or disappear, then name the function.
    let text = fs::read_to_string("tests/data/plain_api.txt")?;
    let expected: Pins = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| line.split("\t|\t"))
        .map(|line| {
            let (key, value) = line.rsplit_once('\t').unwrap();
            (key.to_owned(), value.to_owned())
        })
        .collect();
    assert!(expected.len() > 300, "missing baseline data");
    let errors = differences(&expected, &snapshot()?);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

#[test]
fn signature_and_result_mutations_name_the_function() -> std::io::Result<()> {
    let mut before = Pins::new();
    let mut after = Pins::new();
    export_pins("pub use angles::{brewster_angle};", &mut before);
    export_pins("pub use angles::{brewster_angle, new_angle};", &mut after);
    assert_eq!(differences(&before, &after), Vec::<String>::new());
    let baseline = snapshot()?;
    for key in [
        "RUST\tsrc/angles.rs::brewster_angle",
        "C\trm_thinfilm_brewster_angle",
        "BITS\tbrewster_angle/f64/0",
    ] {
        let expected = Pins::from([(key.to_owned(), baseline.get(key).unwrap().clone())]);
        let mut actual = expected.clone();
        actual.insert("RUST\tnew_function".to_owned(), "new".to_owned());
        assert_eq!(differences(&expected, &actual), Vec::<String>::new());
        actual.insert(key.to_owned(), "changed".to_owned());
        assert!(differences(&expected, &actual)[0].contains("brewster_angle"));
        actual.remove(key);
        assert!(differences(&expected, &actual)[0].contains("brewster_angle"));
    }
    Ok(())
}

#[test]
fn scope_table_covers_every_public_function() -> std::io::Result<()> {
    // Given the scope page, when compared with src/, then every function has a decision.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let mut pins = Pins::new();
    declarations(Path::new("src"), &mut pins)?;
    for key in pins.keys() {
        let name = key.strip_prefix("RUST\t").unwrap();
        // A macro placeholder such as `$prop` is not a function name; the macro
        // expansions are the rows of the scope page.
        if name.contains("::$") {
            continue;
        }
        let prefix = format!("| `{name}` | ");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope row missing or duplicated: {name}");
        let row = rows[0];
        assert!(
            row.contains("| In scope |") || row.contains("| Not in scope:"),
            "scope decision missing: {name}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "explicit stdout emitter for tools/oracle/gen_plain_api.py"]
fn emit_plain_api() -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    writeln!(out, "BEGIN PLAIN API")?;
    writeln!(
        out,
        "# Generated by python3 -I tools/oracle/gen_plain_api.py; do not edit."
    )?;
    writeln!(
        out,
        "# Compatibility observations, not independent accuracy references."
    )?;
    for (name, value) in snapshot()? {
        writeln!(out, "{name}\t{value}")?;
    }
    writeln!(out, "END PLAIN API")
}

#[test]
fn libm_version_is_exact_in_each_manifest() {
    // Given each Cargo.toml that names libm, when it is read, then the version is `=0.2.16`.
    let text = fs::read_to_string("Cargo.toml").unwrap();
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("libm"))
        .collect();
    assert!(!lines.is_empty(), "Cargo.toml does not name libm");
    for line in lines {
        assert!(line.contains("\"=0.2.16\""), "libm is not exact: {line}");
    }
}
