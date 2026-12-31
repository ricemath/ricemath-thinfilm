//! Run `r/tests/testthat/test-uncertain.R` for the scenarios of the `uncertain_r_*` feature files under `tests/features/`.
//! Offline. Builds the C library with cargo when `RICEMATH_THINFILM_LIB_DIR` is not set; skips when R or testthat is missing.

mod tool_present;

use std::path::Path;
use std::process::Command;
use tool_present::tool_present;

fn have_r() -> bool {
    Command::new("Rscript")
        .args(["-e", "library(testthat)"])
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn r_uncertain_scenarios() {
    if !tool_present("Rscript", "--version") || !have_r() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: Rscript with testthat"
        );
        eprintln!("skipped: Rscript with testthat is not available");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib_dir = std::env::var("RICEMATH_THINFILM_LIB_DIR")
        .unwrap_or_else(|_| root.join("target/release").display().to_string());
    if std::env::var_os("RICEMATH_THINFILM_LIB_DIR").is_none() {
        let status = Command::new("cargo")
            .args(["build", "--release", "-p", "ricemath-thinfilm-capi"])
            .current_dir(root)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "C library build failed");
    }
    let rlib = root.join("target/r-uncertain-lib");
    std::fs::create_dir_all(&rlib).expect("library folder");
    let include = root.join("capi/include");
    let install = Command::new("R")
        .args(["CMD", "INSTALL", "--no-test-load", "-l"])
        .arg(&rlib)
        .arg("r")
        .env("RICEMATH_THINFILM_INCLUDE_DIR", &include)
        .env("RICEMATH_THINFILM_LIB_DIR", &lib_dir)
        .current_dir(root)
        .output()
        .expect("R CMD INSTALL runs");
    assert!(
        install.status.success(),
        "{}",
        String::from_utf8_lossy(&install.stderr)
    );
    let out = Command::new("Rscript")
        .args([
            "-e",
            "library(testthat); library(ricemaththinfilm); \
             r <- as.data.frame(test_file('test-uncertain.R', reporter = 'silent')); \
             if (any(r$failed > 0 | r$error)) quit(status = 1)",
        ])
        .env("R_LIBS", &rlib)
        .env("LD_LIBRARY_PATH", &lib_dir)
        .current_dir(root.join("r/tests/testthat"))
        .output()
        .expect("Rscript runs");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
