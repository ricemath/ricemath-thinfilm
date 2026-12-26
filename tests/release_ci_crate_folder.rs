//! Offline check: the three package-test jobs of `release-ci.yml` copy the number crate into the one unpacked crate folder, and no folder name holds a star.
#![cfg(test)]

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BEGIN: &str = "# crate-folder: begin";
const END: &str = "# crate-folder: end";
const CRATE: &str = "ricemath-thinfilm";

/// The script lines between the markers of each job, with the indentation removed.
fn blocks(text: &str) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == BEGIN {
            current = Some(String::new());
        } else if trimmed == END {
            let body = current.take().ok_or("end marker without begin marker")?;
            found.push(body);
        } else if let Some(body) = current.as_mut() {
            body.push_str(trimmed);
            body.push('\n');
        }
    }
    if current.is_some() {
        return Err("begin marker without end marker".into());
    }
    Ok(found)
}

fn workflow() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release-ci.yml")
}

fn scratch(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let dir = std::env::temp_dir().join(format!("crate-folder-{}-{name}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Runs one script block with `sh`. The working folder holds the repository copy of the number crate;
/// `unpacked` holds the unpacked package folders.
fn run_block(block: &str, repo: &Path, unpacked: &Path) -> Result<bool, Box<dyn Error>> {
    let script = format!(
        "unpacked='{}'\nLIB_CRATE='{CRATE}'\n{block}",
        unpacked.display()
    );
    let status = Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(&script)
        .current_dir(repo)
        .status()?;
    Ok(status.success())
}

fn make_repo(root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let repo = root.join("repo");
    let num = repo.join("vendor/generated/num-core");
    fs::create_dir_all(&num)?;
    fs::write(
        num.join("Cargo.toml"),
        "[package]\nname = \"ricemath-core\"\n",
    )?;
    Ok(repo)
}

fn make_package(unpacked: &Path, folder: &str) -> Result<(), Box<dyn Error>> {
    let dir = unpacked.join(folder);
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"ricemath-thinfilm\"\n",
    )?;
    Ok(())
}

#[test]
fn number_crate_lands_in_the_one_crate_folder() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(workflow())?;
    let found = blocks(&text)?;
    assert_eq!(
        found.len(),
        3,
        "native, Alpine and emulated each need one block"
    );
    for (index, block) in found.iter().enumerate() {
        let root = scratch(&format!("ok-{index}"))?;
        let repo = make_repo(&root)?;
        let unpacked = root.join("unpacked");
        make_package(&unpacked, &format!("{CRATE}-0.1.0"))?;
        assert!(run_block(block, &repo, &unpacked)?, "block {index} failed");
        let copied = unpacked.join(format!(
            "{CRATE}-0.1.0/vendor/generated/num-core/Cargo.toml"
        ));
        assert!(
            copied.is_file(),
            "block {index}: num-core not in the crate folder"
        );
        for entry in fs::read_dir(&unpacked)? {
            let name = entry?.file_name();
            assert!(
                !name.to_string_lossy().contains('*'),
                "block {index}: star in {name:?}"
            );
        }
        assert_eq!(
            fs::read_dir(&unpacked)?.count(),
            1,
            "block {index}: extra folder"
        );
    }
    Ok(())
}

#[test]
fn two_crate_folders_stop_the_script() -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(workflow())?;
    let found = blocks(&text)?;
    for (index, block) in found.iter().enumerate() {
        let root = scratch(&format!("two-{index}"))?;
        let repo = make_repo(&root)?;
        let unpacked = root.join("unpacked");
        make_package(&unpacked, &format!("{CRATE}-0.1.0"))?;
        make_package(&unpacked, &format!("{CRATE}-0.0.9"))?;
        assert!(
            !run_block(block, &repo, &unpacked)?,
            "block {index} accepted two folders"
        );
        let copies = fs::read_dir(&unpacked)?
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("vendor").exists())
            .count();
        assert_eq!(copies, 0, "block {index} copied into a folder anyway");
    }
    Ok(())
}
