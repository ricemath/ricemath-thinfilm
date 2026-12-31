//! Worked examples page: the printed results in docs/pages/examples.md match the crate.

use ricemath_thinfilm::{
    Error, bragg_reflectance, brewster_angle, critical_angle, quarter_wave_thickness,
};

const PAGE: &str = "docs/pages/examples.md";

#[test]
fn worked_examples_printed_results_match_the_crate() -> Result<(), Error> {
    // Given the examples page, when each example runs, then its printed result is on the page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        eprintln!("docs/pages is not in this folder; worked examples check skipped");
        return Ok(());
    }
    let page = std::fs::read_to_string(root.join(PAGE)).expect("docs/pages/examples.md is missing");

    let thickness = quarter_wave_thickness(1.38_f64, 550.0, 0.0)?;
    let angle = brewster_angle(1.0_f64, 1.52)?.to_degrees();
    let critical = critical_angle(1.52_f64, 1.0)?.to_degrees();
    let reflectance = bragg_reflectance(2.35_f64, 1.46, 10, 1.0, 1.52)?;
    let printed = [
        format!("Thickness: {thickness:.4} nm"),
        format!("Brewster angle: {angle:.4} degrees"),
        format!("Critical angle: {critical:.4} degrees"),
        format!("Mirror reflectance: {reflectance:.4}"),
    ];
    for line in &printed {
        assert!(
            page.contains(line.as_str()),
            "printed result missing: {line}"
        );
    }
    let calls = [
        "quarter_wave_thickness(1.38, 550.0, 0.0)",
        "brewster_angle(1.0, 1.52)",
        "critical_angle(1.52, 1.0)",
        "bragg_reflectance(2.35, 1.46, 10, 1.0, 1.52)",
    ];
    for call in calls {
        assert!(page.contains(call), "call missing: {call}");
    }
    Ok(())
}

#[test]
fn worked_examples_have_four_complete_examples() -> std::io::Result<()> {
    // Given the examples page, when its structure is read, then each example has code in both languages and a result.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        return Ok(());
    }
    let page = std::fs::read_to_string(root.join(PAGE))?;
    assert!(page.starts_with("# Worked examples\n"));
    assert_eq!(page.matches("\n## ").count(), 4, "example headings");
    assert_eq!(page.matches("```rust\n").count(), 4, "Rust blocks");
    assert_eq!(page.matches("```python\n").count(), 4, "Python blocks");
    assert_eq!(page.matches("```text\n").count(), 4, "result blocks");
    Ok(())
}

#[test]
fn readme_links_worked_examples_after_install() -> std::io::Result<()> {
    // Given README, when its links are read, then one link to the examples page follows "## Install".
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        return Ok(());
    }
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let install = readme.find("## Install").expect("## Install is missing");
    let link = "](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/examples.md)";
    let at = readme
        .find(link)
        .expect("link to the examples page is missing");
    assert!(at > install, "the link comes before ## Install");
    assert_eq!(
        readme.matches(link).count(),
        1,
        "one link to the examples page"
    );
    Ok(())
}
