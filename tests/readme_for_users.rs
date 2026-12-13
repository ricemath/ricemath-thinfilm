//! The README is the crate page: it speaks to users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README.find(&format!("\n{heading}\n"))
}

#[test]
fn readme_starts_with_the_crate_name_the_languages_line_and_a_description() {
    // Given the README, when its start is read, then the name, the Languages line and a
    // plain description come before Install.
    let mut lines = README.lines().filter(|line| !line.is_empty());
    assert_eq!(lines.next(), Some("# ricemath-thinfilm"));
    let languages = lines.next().unwrap_or("");
    assert!(languages.starts_with("**Languages:** [Rust]("));
    let description = lines.next().unwrap_or("");
    assert!(description.starts_with("Many things have a very thin coating"));
    let install = position("## Install");
    assert!(install.is_some_and(|at| README.find(description).is_some_and(|d| d < at)));
}

#[test]
fn readme_gives_the_sections_in_page_order() {
    // Given the README, when read in order, then each section follows the page plan.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = position(heading).unwrap_or(0);
        assert!(at > last, "{heading} is missing or misplaced");
        last = at;
    }
    assert!(README.find("cargo add ricemath-thinfilm") > position("## Install"));
    assert!(position("## Other languages").is_none());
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
        "not yet published",
        "fixture",
        "PLAN.md",
        "mutants",
        "lint standard",
    ] {
        assert!(!README.contains(banned), "README has: {banned}");
    }
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when searched, then it has dated release notes, a link to the full
    // change list and the footer with the home page, the copyright and the licence.
    let notes = README
        .split_once("\n## Release notes\n")
        .and_then(|(_, rest)| rest.split("\n## Help\n").next())
        .unwrap_or("");
    assert!(notes.contains("### 0.1.1 (2026-12-09)"));
    assert!(notes.contains("### 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1") < notes.find("0.1.0"));
    assert!(notes.contains("/blob/main/CHANGELOG.md)"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence") && README.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("Progress"));
}

#[test]
fn readme_sources_do_not_claim_a_read_source() {
    // Given the README, when the Sources section is read, then it links to PROVENANCE.md and
    // does not say that a source was read.
    let sources = README
        .split_once("\n## Sources\n")
        .and_then(|(_, rest)| rest.split("\n## ").next())
        .unwrap_or("");
    assert!(sources.contains("/blob/main/PROVENANCE.md)"));
    assert!(!sources.contains(" read "));
}

#[test]
fn readme_has_every_link_absolute_or_inside_the_page() {
    // Given the README, when its links are listed, then none is a relative file link.
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
    }
}
