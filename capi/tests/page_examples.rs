//! The C examples of docs/c-api.md: each C block with a `printf` is compiled, run, and its output compared with the text block after it.
#[cfg(all(test, unix, not(target_env = "musl")))]
#[cfg(test)]
mod tool_present;

#[cfg(all(test, unix, not(target_env = "musl")))]
mod tests {

    use super::tool_present::tool_present;
    use core::error::Error;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    struct Block {
        lang: String,
        body: String,
    }

    /// Return the fenced blocks of the page, with the indent of the opening fence removed.
    fn blocks(page: &str) -> Vec<Block> {
        let mut out = Vec::new();
        let mut open: Option<(usize, Block)> = None;
        for line in page.lines() {
            let trimmed = line.trim_start();
            let indent = line.len() - trimmed.len();
            if let Some((cut, mut block)) = open.take() {
                if trimmed == "```" {
                    out.push(block);
                } else {
                    block
                        .body
                        .push_str(line.get(cut.min(indent)..).unwrap_or(""));
                    block.body.push('\n');
                    open = Some((cut, block));
                }
            } else if let Some(lang) = trimmed.strip_prefix("```") {
                open = Some((
                    indent,
                    Block {
                        lang: lang.to_string(),
                        body: String::new(),
                    },
                ));
            }
        }
        out
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn library() -> Result<PathBuf, Box<dyn Error>> {
        let lib = root().join("target/release/libricemath_thinfilm_capi.a");
        if !lib.is_file() {
            let status = Command::new("cargo")
                .args([
                    "build",
                    "--offline",
                    "--release",
                    "-p",
                    "ricemath-thinfilm-capi",
                ])
                .current_dir(root())
                .status()?;
            assert!(status.success(), "the C library did not build");
        }
        Ok(lib)
    }

    fn run_block(
        dir: &Path,
        number: usize,
        code: &str,
        lib: &Path,
    ) -> Result<String, Box<dyn Error>> {
        let source = if code.contains("int main") {
            code.to_string()
        } else {
            format!(
                "#include <stdint.h>\n#include <stdio.h>\n#include \"ricemath_thinfilm.h\"\nint main(void) {{\n{code}return 0;\n}}\n"
            )
        };
        let c_file = dir.join(format!("p{number}.c"));
        let exe = dir.join(format!("p{number}"));
        fs::write(&c_file, source)?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&c_file)
            .arg(lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            build.status.success(),
            "example {number} did not compile: {}\n{code}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output()?;
        Ok(String::from_utf8(run.stdout)?)
    }

    #[test]
    fn page_examples_print_what_the_page_shows() -> Result<(), Box<dyn Error>> {
        // Given docs/c-api.md, when each C example is compiled and run, then its output is the text block after it.
        if !tool_present("cc", "--version") {
            return Ok(());
        }
        let page = fs::read_to_string(root().join("docs/c-api.md"))?;
        let all = blocks(&page);
        let lib = library()?;
        let dir = std::env::temp_dir().join(format!("rm_page_examples_{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let mut checked = 0_usize;
        for pair in all.windows(2) {
            if let [code, shown] = pair {
                if code.lang == "c" && shown.lang == "text" && code.body.contains("printf") {
                    let got = run_block(&dir, checked, &code.body, &lib)?;
                    assert_eq!(
                        got.trim_end(),
                        shown.body.trim_end(),
                        "example {checked}:\n{}",
                        code.body
                    );
                    checked += 1;
                }
            }
        }
        // 58 functions have one example each; the quick start has two programs.
        assert!(checked >= 60, "only {checked} examples found");
        fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn every_function_of_the_header_has_a_section() -> Result<(), Box<dyn Error>> {
        // Given the header, when its double-precision functions are listed, then the page has a section for each.
        let header = fs::read_to_string(root().join("capi/include/ricemath_thinfilm.h"))?;
        let page = fs::read_to_string(root().join("docs/c-api.md"))?;
        let mut count = 0_usize;
        for line in header.lines() {
            let Some(rest) = line.strip_prefix("int32_t rm_thinfilm_") else {
                continue;
            };
            let Some((name, _)) = rest.split_once('(') else {
                continue;
            };
            if name.ends_with("_f32") || name.starts_with("error_kind") {
                continue;
            }
            assert!(
                page.contains(&format!("\n### `{name}`\n")),
                "no section for {name}"
            );
            count += 1;
        }
        assert_eq!(count, 58);
        Ok(())
    }
}
