//! The README is the crate page: it speaks to users of the crate.

const README: &str = include_str!("../README.md");

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when read, then the crate name comes first and a description follows it.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-thinfilm"));
    let description = lines.find(|line| !line.is_empty()).unwrap_or("");
    assert!(description.starts_with("This crate calculates "));
}

#[test]
fn readme_gives_install_then_example_then_licence() {
    // Given the README, when read in order, then install, example and licence headings follow.
    let position = |heading: &str| README.find(&format!("\n{heading}\n"));
    let install = position("## Install");
    let example = position("## Example");
    let licence = position("## Citations and licence");
    assert!(install.is_some() && install < example && example < licence);
    let command = README.find("cargo add ricemath-thinfilm");
    assert!(install < command && command < example);
    if let Some(others) = position("## Other languages") {
        assert!(example < Some(others));
    }
}

#[test]
fn readme_has_no_text_about_work_on_the_repository() {
    // Given the README, when searched, then no progress, branch or publish-state text occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README has: {banned}");
    }
}

#[test]
fn readme_has_a_section_for_each_language() {
    // Given the README, when read, then each language has a header, a status and its document.
    let others = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split("\n## ").next())
        .unwrap_or("");
    let expected = [
        ("Python", "python"),
        ("C", "c-api"),
        ("WebAssembly and JavaScript", "wasm"),
        ("Go", "go"),
        ("Perl", "perl"),
        ("Excel (Office add-in)", "excel"),
        ("Excel (XLL add-in)", "excel-xll"),
        ("MATLAB and Octave", "matlab"),
    ];
    let sections: Vec<&str> = others.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), expected.len());
    for (section, (language, document)) in sections.iter().zip(expected) {
        assert_eq!(section.lines().next(), Some(language));
        assert!(section.contains("Status: complete, not yet published."));
        let link = format!("See [docs/{document}.md](docs/{document}.md).");
        assert!(section.contains(&link), "{language}");
    }
}
