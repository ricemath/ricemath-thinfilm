//! Build and run each C example of docs/c-api.md and compare its output with the page.
use std::path::{Path, PathBuf};
use std::process::Command;

/// Return the pairs (c block, text block after it) of the page.
fn examples(page: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] == "```c" {
            let start = i + 1;
            let mut end = start;
            while lines[end] != "```" {
                end += 1;
            }
            let mut next = end + 1;
            while next < lines.len() && lines[next].is_empty() {
                next += 1;
            }
            if next < lines.len() && lines[next] == "```text" {
                let mut stop = next + 1;
                while lines[stop] != "```" {
                    stop += 1;
                }
                let code = lines[start..end].join("\n") + "\n";
                let text = lines[next + 1..stop].join("\n") + "\n";
                found.push((code, text));
                i = stop;
            } else {
                i = end;
            }
        }
        i += 1;
    }
    found
}

fn library(root: &Path) -> Option<PathBuf> {
    let target = root.join("target");
    let find = || {
        ["release", "debug"]
            .iter()
            .map(|p| target.join(p).join("libricemath_thinfilm_capi.a"))
            .find(|p| p.is_file())
    };
    find().or_else(|| {
        let built = Command::new("cargo")
            .args(["build", "--offline", "-p", "ricemath-thinfilm-capi"])
            .current_dir(root)
            .status()
            .ok()?;
        built.success().then(find)?
    })
}

#[test]
fn each_example_of_the_c_page_prints_the_text_after_it() {
    // Given each C block of docs/c-api.md that a text block follows,
    // when it is built and run, then its output is the text block.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let blocks = examples(&page);
    assert!(blocks.len() >= 60, "found {} examples", blocks.len());
    if Command::new("cc").arg("--version").output().is_err() {
        eprintln!("no C compiler: examples not run");
        return;
    }
    let lib = library(&root).expect("static library");
    let dir = std::env::temp_dir().join(format!("c_page_examples_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    for (number, (code, expected)) in blocks.iter().enumerate() {
        let source = if code.contains("#include") {
            code.clone()
        } else {
            let body: String = code.lines().map(|l| format!("    {l}\n")).collect();
            format!(
                "#include \"ricemath_thinfilm.h\"\n#include <stdio.h>\n\nint main(void) {{\n{body}    return 0;\n}}\n"
            )
        };
        let c_file = dir.join(format!("e{number}.c"));
        let exe = dir.join(format!("e{number}"));
        std::fs::write(&c_file, source).expect("write");
        let built = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&c_file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc");
        assert!(
            built.status.success(),
            "example {number} did not build: {}\n{code}",
            String::from_utf8_lossy(&built.stderr)
        );
        let run = Command::new(&exe).output().expect("run");
        assert!(run.status.success(), "example {number} failed:\n{code}");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            *expected,
            "example {number}:\n{code}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_page_parser_pairs_a_block_with_its_output() {
    // Given a page with one pair and one lone block, when parsed, then one pair is found.
    let page = "```c\nint a;\n```\n\n```text\nx\n```\n\n```c\nint b;\n```\n\ntext\n";
    assert_eq!(examples(page), vec![("int a;\n".into(), "x\n".into())]);
}
