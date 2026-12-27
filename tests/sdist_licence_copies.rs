//! The source package is built by `tools/python/build_sdist.sh`, which moves the licence copies out of python/
//! before maturin runs. Proves: the script builds the package while python/ holds the copies, the archive has
//! each licence file once at its root, the copies are back afterwards, and no workflow runs `maturin sdist`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Builds the source package with the script, with the copies present in python/.
/// Returns the folder of the archive and whether the copies were there before the test.
fn build_with_copies() -> Result<(PathBuf, Vec<bool>), String> {
    let root = repo();
    let existed: Vec<bool> = LICENCES
        .iter()
        .map(|n| root.join("python").join(n).exists())
        .collect();
    for name in LICENCES {
        fs::copy(root.join(name), root.join("python").join(name))
            .map_err(|e| format!("copy {name} into python/: {e}"))?;
    }
    let out = std::env::temp_dir().join(format!("sdist-licence-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .current_dir(&root)
        .status()
        .map_err(|e| format!("start build_sdist.sh: {e}"))?;
    if !status.success() {
        return Err(format!(
            "build_sdist.sh exited {status} with the copies in python/"
        ));
    }
    for name in LICENCES {
        let copy = root.join("python").join(name);
        if !copy.exists() {
            return Err(format!("python/{name} is not back after the script"));
        }
        if fs::read(&copy).map_err(|e| e.to_string())?
            != fs::read(root.join(name)).map_err(|e| e.to_string())?
        {
            return Err(format!(
                "python/{name} differs from the root file after the script"
            ));
        }
    }
    Ok((out, existed))
}

fn restore_state(existed: &[bool]) {
    for (name, was) in LICENCES.iter().zip(existed) {
        if !was {
            let _ = fs::remove_file(repo().join("python").join(name));
        }
    }
}

#[test]
fn script_builds_sdist_with_copies_and_restores_them() {
    let (out, existed) = match build_with_copies() {
        Ok(v) => v,
        Err(e) => panic!("{e}"),
    };
    let result = (|| -> Result<(), String> {
        let archive = fs::read_dir(&out)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("pyrmaththinfilm-") && n.ends_with(".tar.gz"))
            })
            .ok_or("no pyrmaththinfilm-*.tar.gz in the output folder")?;
        let listing = Command::new("tar")
            .arg("-tzf")
            .arg(&archive)
            .output()
            .map_err(|e| format!("start tar: {e}"))?;
        if !listing.status.success() {
            return Err("tar -tzf failed".to_string());
        }
        let text = String::from_utf8_lossy(&listing.stdout);
        let entries: Vec<&str> = text.lines().collect();
        for name in LICENCES {
            // One folder level: <package>/<name>, the root of the source package.
            let count = entries
                .iter()
                .filter(|e| {
                    let parts: Vec<&str> = e.trim_end_matches('/').split('/').collect();
                    parts.len() == 2 && parts[1] == name
                })
                .count();
            if count != 1 {
                return Err(format!(
                    "archive holds {count} copies of {name} at its root, want 1"
                ));
            }
        }
        Ok(())
    })();
    restore_state(&existed);
    let _ = fs::remove_dir_all(&out);
    if let Err(e) = result {
        panic!("{e}");
    }
}

fn collect_yml(dir: &Path, found: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_yml(&p, found);
            } else if p.extension().is_some_and(|x| x == "yml" || x == "yaml") {
                found.push(p);
            }
        }
    }
}

#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    let mut files = Vec::new();
    collect_yml(&repo().join(".github/workflows"), &mut files);
    assert!(!files.is_empty(), "no workflow files found");
    let mut bad = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).expect("read workflow file");
        for (no, line) in text.lines().enumerate() {
            if line.contains("maturin sdist") {
                bad.push(format!("{}:{}", file.display(), no + 1));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "workflow runs maturin sdist directly (use tools/python/build_sdist.sh): {bad:?}"
    );
}
