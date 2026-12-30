//! The Python and R user pages for uncertain numbers, the scope table and the change log.
//! Offline. Reads repository files only.

#[cfg(unix)]
#[cfg(test)]
mod tool_present;

use std::fs;
use std::path::Path;
#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use tool_present::tool_present;

const PAGES: [&str; 3] = ["python/README.md", "docs/python.md", "r/README.md"];
const HEADING: &str = "## Numbers with an uncertainty";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("file is readable")
}

/// The text of the section that starts at HEADING and ends at the next `## ` heading.
fn section(text: &str) -> &str {
    let start = text
        .find(HEADING)
        .expect("page has the uncertainty section");
    let rest = &text[start + HEADING.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn plain_first() {
    for page in PAGES {
        let text = read(page);
        let at = text.find(HEADING).expect("section exists");
        let before = text[..at].to_lowercase();
        assert!(
            !before.contains("uncertain"),
            "{page}: word about uncertainty before the section"
        );
        assert!(
            !before.contains("std_dev"),
            "{page}: std_dev before the section"
        );
    }
}

#[test]
fn side_by_side_example() {
    for page in PAGES {
        let text = read(page);
        let body = section(&text);
        assert!(
            body.contains("brewster_angle(1.0, 1.5)"),
            "{page}: plain call missing"
        );
        let uncertain = body.contains("brewster_angle(1.0, Num(1.5, 0.01))")
            || body.contains("brewster_angle(1.0, x)");
        assert!(uncertain, "{page}: uncertain call missing");
        assert!(
            body.contains("Plain calls do not change."),
            "{page}: sentence missing"
        );
        assert_eq!(
            body.matches("```").count() % 2,
            0,
            "{page}: unclosed code block"
        );
    }
}

#[test]
fn scope_table_complete() {
    let scope = read("docs/uncertainty-scope.md");
    let r = read("r/R/functions.R");
    let py = read("python/pyrmaththinfilm/__init__.pyi");
    let mut count = 0;
    for line in scope.lines() {
        if !line.starts_with("| `") || !line.contains("| In scope |") {
            continue;
        }
        let cell = line
            .split('|')
            .nth(1)
            .unwrap_or("")
            .trim()
            .trim_matches('`');
        let name = cell.rsplit("::").next().unwrap_or("");
        assert!(
            r.contains(&format!(".rm_object(\"{name}\"")),
            "R: no uncertain entry for {name}"
        );
        assert!(
            py.contains(&format!("def {name}(")) || py.contains(&format!("{name} = ")),
            "Python: no function {name}"
        );
        count += 1;
    }
    assert!(count > 0);
    assert!(
        scope.contains("Python and R: each in-scope function"),
        "scope page lacks the Python and R note"
    );
}

#[cfg(unix)]
#[test]
fn page_check_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
#[test]
fn changelog_entry() {
    // CHANGELOG.md is joined from CHANGELOG.d/; a fresh clone does not have it.
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).expect("text");
    let unreleased = text.split("\n## 0.").next().unwrap_or("");
    let line = unreleased
        .lines()
        .find(|l| l.starts_with("- Python:") && l.contains("uncertain"))
        .expect("Python entry for uncertain numbers");
    let lower = line.to_lowercase();
    for word in ["box", "machine", "hostname", "wsl"] {
        assert!(!lower.contains(word), "entry names a build machine: {word}");
    }
}
