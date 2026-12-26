//! Offline check: `release-ci.yml` tests the unpacked crate package in the jobs native, musl (Alpine) and emulated.
#![cfg(test)]

use core::error::Error;
use std::fs;
use std::path::Path;

const PATCH: &str = "patch.crates-io.ricemath-core.path=";

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Text of one job: from its `  name:` line to the next job.
fn job<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let start = text.find(&format!("\n  {name}:\n"))?;
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .find(|(at, _)| {
            rest[at + 3..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase())
        })
        .map_or(rest.len(), |(at, _)| at);
    rest.get(..end)
}

fn package_checks(text: &str) -> Result<(), String> {
    for name in ["native", "musl", "emulated"] {
        let body = job(text, name).ok_or(format!("job {name} is missing"))?;
        for needle in [
            "--workspace --exclude",
            "cargo package --locked --no-verify --allow-dirty",
            PATCH,
            "-*.crate",
            "vendor/generated/num-core",
            "tar -xzf",
        ] {
            if !body.contains(needle) {
                return Err(format!("job {name} lacks {needle}"));
            }
        }
    }
    let native = job(text, "native").ok_or("no native job")?;
    for needle in [
        "cygpath -u",
        "cargo test --release --config",
        "-eq 1",
        "${CARGO_TARGET_DIR:-target}/package",
    ] {
        if !native.contains(needle) {
            return Err(format!("native lacks {needle}"));
        }
    }
    let musl = job(text, "musl").ok_or("no musl job")?;
    for needle in [
        "\"${CARGO_TARGET_DIR:-target}/package/$LIB_CRATE\"-*.crate",
        "test \"$#\" -eq 1",
        "cargo test --release --config",
    ] {
        if !musl.contains(needle) {
            return Err(format!("musl lacks {needle}"));
        }
    }
    let emulated = job(text, "emulated").ok_or("no emulated job")?;
    for needle in [
        "cross test --release --target ${{ matrix.target }} --config",
        "CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml",
        "-eq 1",
    ] {
        if !emulated.contains(needle) {
            return Err(format!("emulated lacks {needle}"));
        }
    }
    Ok(())
}

#[test]
fn the_three_jobs_test_the_unpacked_package() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(root().join(".github/workflows/release-ci.yml"))?;
    package_checks(&text)?;
    Ok(())
}

#[test]
fn a_workflow_without_the_package_step_is_refused() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(root().join(".github/workflows/release-ci.yml"))?;
    assert!(package_checks(&text.replace("cargo package --locked", "cargo package")).is_err());
    assert!(package_checks(&text.replace("cygpath -u", "echo")).is_err());
    assert!(package_checks(&text.replace("-eq 1", "-ge 1")).is_err());
    Ok(())
}

#[test]
fn cross_config_has_a_table_for_each_matrix_target() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(root().join(".github/workflows/release-ci.yml"))?;
    let cross = fs::read_to_string(root().join(".github/cross.toml"))?;
    let emulated = job(&text, "emulated").ok_or("no emulated job")?;
    let targets: Vec<&str> = emulated
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .filter(|name| name.contains("-unknown-linux-"))
        .collect();
    assert_eq!(targets.len(), 5);
    for target in targets {
        let table = format!("[target.{target}]");
        let at = cross
            .find(&table)
            .ok_or(format!("cross.toml lacks {table}"))?;
        let section = cross[at + table.len()..]
            .split("\n[")
            .next()
            .unwrap_or_default();
        let native = target.starts_with("s390x") || target.starts_with("powerpc64le");
        assert_eq!(section.contains("runner = \"native\""), native, "{target}");
    }
    Ok(())
}
