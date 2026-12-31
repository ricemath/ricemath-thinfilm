//! Offline check of the release workflows: each `$LIB_` name that is used is defined, and each job that
//! calls `pytest`, `cpanm`, `javac`, `java` or `mvn` has the step that makes the program available.
//! The unpacked crate has no `.github/` folder: then the test prints a message and passes.
#![cfg(test)]

use std::fs;
use std::path::Path;

/// One job: its name and its text.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
            continue;
        }
        if in_jobs {
            if let Some(job) = out.last_mut() {
                job.1.push_str(line);
                job.1.push('\n');
            }
        }
    }
    out
}

/// The `$LIB_` names used in `text`, with `LIB_` and the name characters.
fn used_lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("LIB_") {
        let before = rest[..i].chars().next_back();
        let tail = &rest[i..];
        let len = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..len];
        if !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') && name.len() > 4 {
            names.push(name.to_string());
        }
        rest = &tail[len.max(4)..];
    }
    names
}

/// The names that the `env:` block at the top of `text` defines.
fn defined_lib_names(text: &str) -> Vec<String> {
    text.lines()
        .take_while(|l| !l.starts_with("jobs:"))
        .filter(|l| l.starts_with("  LIB_"))
        .filter_map(|l| l.trim().split(':').next().map(str::to_string))
        .collect()
}

/// Every problem found in one workflow text.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let defined = defined_lib_names(text);
    let mut used = used_lib_names(text);
    used.sort();
    used.dedup();
    for name in used {
        if !defined.contains(&name) {
            found.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, body) in jobs(text) {
        let has = |needle: &str| body.contains(needle);
        let calls = |program: &str| {
            body.lines().any(|l| {
                let t = l.trim_start();
                !t.starts_with('#')
                    && l.split(|c: char| !(c.is_alphanumeric() || c == '-'))
                        .any(|w| w == program)
                    && !t.starts_with("- name:")
            })
        };
        if calls("pytest")
            && !(has("install") && has("pytest") && body.find("pip install").is_some())
        {
            found.push(format!(
                "{file}: job {job} calls pytest and installs no pytest"
            ));
        }
        if calls("cpanm") && !(has("runs-on: ubuntu") || has("install cpanminus")) {
            found.push(format!(
                "{file}: job {job} calls cpanm and the image may not have it"
            ));
        }
        if calls("cpanm") && has("local::lib") && !has("PERL5LIB") {
            found.push(format!(
                "{file}: job {job} calls cpanm and sets no PERL5LIB"
            ));
        }
        let java = ["javac", "java", "mvn"].iter().any(|p| calls(p));
        if java && !has("actions/setup-java@") {
            found.push(format!(
                "{file}: job {job} uses Java and has no setup-java step"
            ));
        }
        if has("JAVA_HOME_") {
            found.push(format!(
                "{file}: job {job} searches for a Java of the machine"
            ));
        }
        let offline_line = body.lines().position(|l| {
            let t = l.trim_start();
            !t.starts_with('#')
                && !t.starts_with("- name:")
                && ((t.contains("cargo ") && t.contains("--offline"))
                    || t.contains("csharp/pack.sh"))
        });
        if let Some(offline_idx) = offline_line {
            let fetch_idx = body.lines().position(|l| {
                let t = l.trim_start();
                !t.starts_with('#') && !t.starts_with("- name:") && t.contains("cargo fetch")
            });
            if fetch_idx.is_none_or(|i| i >= offline_idx) {
                found.push(format!(
                    "{file}: job {job} runs cargo --offline without a preceding cargo fetch step"
                ));
            }
        }
    }
    found
}

#[test]
fn checker_names_an_undefined_lib_name() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = problems("t.yml", text);
    assert_eq!(
        found,
        vec!["t.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn checker_finds_java_without_setup() {
    let text = "jobs:\n  j:\n    runs-on: x\n    steps:\n      - run: mvn -B package\n";
    assert_eq!(problems("t.yml", text).len(), 1);
    let ok = format!("{text}      - uses: actions/setup-java@abc # v5\n");
    let found = problems("t.yml", &ok);
    assert_eq!(found.len(), 0, "{found:?}");
}

#[test]
fn checker_finds_offline_cargo_without_fetch() {
    let text = "jobs:\n  j:\n    runs-on: x\n    steps:\n      - run: cargo build --offline\n";
    assert_eq!(problems("t.yml", text).len(), 1);
    let ok = "jobs:\n  j:\n    runs-on: x\n    steps:\n      - run: cargo fetch --locked\n      - run: cargo build --offline\n";
    let found = problems("t.yml", ok);
    assert_eq!(found.len(), 0, "{found:?}");
}

#[test]
fn release_workflows_have_their_programs_and_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("SKIP: no .github/workflows folder here (unpacked crate)");
        return;
    }
    let mut all = Vec::new();
    for file in [
        "c-release",
        "maven",
        "npm",
        "nuget",
        "release",
        "release-ci",
        "wheels",
        "cpan",
    ] {
        let path = dir.join(format!("{file}.yml"));
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        all.extend(problems(file, &text));
    }
    assert!(all.is_empty(), "workflow problems:\n{}", all.join("\n"));
}
