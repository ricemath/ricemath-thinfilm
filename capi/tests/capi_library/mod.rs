//! Builds the C static library into a folder of the repository and returns its path, whatever CARGO_TARGET_DIR is.

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository root (the parent of the `capi` package).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The folder that holds the test build of the C library: `<repository>/target/capi-tests`.
fn target_dir() -> PathBuf {
    root().join("target").join("capi-tests")
}

/// The path of the static library in that folder.
pub(crate) fn library_path() -> PathBuf {
    target_dir().join("release").join("libricemath_thinfilm_capi.a")
}

/// Build the C library with `cargo build --offline --locked --release -p ricemath-thinfilm-capi` into
/// `<repository>/target/capi-tests`, then return its path. `CARGO_BUILD_TARGET` is removed from the
/// environment of the build. A failed build is an error that carries the text of cargo.
pub(crate) fn library() -> Result<PathBuf, Box<dyn Error>> {
    let target = target_dir();
    let out = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-thinfilm-capi",
            "--target-dir",
        ])
        .arg(&target)
        .env_remove("CARGO_BUILD_TARGET")
        .current_dir(root())
        .output()?;
    if !out.status.success() {
        return Err(format!(
            "the C library did not build ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    let lib = library_path();
    if !lib.is_file() {
        return Err(format!("the build did not write {}", lib.display()).into());
    }
    Ok(lib)
}

/// The error text of `nm -g` for `lib`, for a message of a failed test (empty when nm printed nothing).
pub(crate) fn nm_error_text(lib: &Path) -> String {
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
fn library_path_is_under_capi_tests() {
    // Given the repository, when the library path is built, then it is in target/capi-tests/release.
    let p = library_path();
    assert!(p.ends_with("target/capi-tests/release/libricemath_thinfilm_capi.a"));
}
