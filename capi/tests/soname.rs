//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]
use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_thinfilm_capi.so";

fn shared_library() -> Result<PathBuf, Box<dyn Error>> {
    // The cdylib is written to target/<profile>/ by `cargo build -p ricemath-thinfilm-capi`.
    // `cargo test` does not build it, so the gate builds target/release first; look in
    // target/debug and target/release of the target folder above the test binary.
    let exe = std::env::current_exe()?;
    exe.ancestors()
        .flat_map(|folder| {
            [
                folder.join(SHORT_NAME),
                folder.join("release").join(SHORT_NAME),
            ]
        })
        .find(|path| path.exists())
        .ok_or_else(|| {
            format!(
                "{SHORT_NAME} not found above {}; run cargo build -p ricemath-thinfilm-capi first",
                exe.display()
            )
            .into()
        })
}

fn readelf(args: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new("readelf").args(args).output()?;
    if !output.status.success() {
        return Err(format!("readelf {args:?} failed").into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn soname(text: &str) -> Option<String> {
    text.lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split_once("Library soname: ["))
        .and_then(|(_, rest)| rest.strip_suffix(']'))
        .map(str::to_owned)
}

fn needed(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split_once("Shared library: ["))
        .filter_map(|(_, rest)| rest.strip_suffix(']'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> Result<(), Box<dyn Error>> {
    let library = shared_library()?;
    let text = readelf(&["-d", library.to_str().ok_or("path is not UTF-8")?])?;
    assert_eq!(
        soname(&text).as_deref(),
        Some(SHORT_NAME),
        "SONAME of {}",
        library.display()
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), Box<dyn Error>> {
    let library = shared_library()?;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("soname-check");
    fs::create_dir_all(&dir)?;
    let source = dir.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n")?;
    let program = dir.join("linked_by_full_path");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-Wl,--no-as-needed")
        .arg(&source)
        .arg(&library)
        .arg("-o")
        .arg(&program)
        .status()?;
    assert!(
        status.success(),
        "cc failed to link with {}",
        library.display()
    );
    let text = readelf(&["-d", program.to_str().ok_or("path is not UTF-8")?])?;
    let names = needed(&text);
    assert!(
        names.iter().any(|name| name == SHORT_NAME),
        "NEEDED list {names:?} lacks {SHORT_NAME}"
    );
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "NEEDED list {names:?} holds a path"
    );
    Ok(())
}
