//! Offline checks for the C release workflow and archive instructions.
use core::error::Error;
use std::fs;
use std::path::Path;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- uses: "))
        .collect();
    build.contains("tags: ['v*', 'c-v*']")
        && build.contains("  workflow_dispatch:\n")
        && build.contains("permissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && pins.len() == 5
        && pins.iter().all(|pin| {
            pin.split_once('@').is_some_and(|(_, rest)| {
                rest.split_whitespace().next().is_some_and(|sha| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            })
        })
        && release.lines().any(|line| line == RELEASE_GUARD)
        && release.contains("    needs: build\n")
        && release.contains("    permissions:\n      contents: write\n")
        && release.contains("sha256sum")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
        && release.contains("--clobber")
        && !build.contains("gh release")
}

#[test]
fn tag_release_contract_and_mutations() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let workflow = fs::read_to_string(root.join(".github/workflows/c-release.yml"))?;
    assert!(
        valid_workflow(&workflow),
        "C release contract is incomplete"
    );
    for replacement in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
    ] {
        assert!(!valid_workflow(
            &workflow.replace(RELEASE_GUARD, replacement)
        ));
    }
    assert!(!valid_workflow(&workflow.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    )));
    Ok(())
}

#[test]
fn archive_instructions_cover_targets_and_verification() -> Result<(), Box<dyn Error>> {
    let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-thinfilm/releases",
        "ricemath-thinfilm-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(
            page.contains(required),
            "missing archive instruction: {required}"
        );
    }
    Ok(())
}
