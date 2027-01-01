//! The remaining colour and layer absorption functions have uncertainty forms or reasons.
#![cfg(test)]
#[cfg(test)]
mod common;

#[test]
fn remaining_functions_have_no_open_uncertainty_marks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, names) in [
        (
            "color",
            &[
                "chromaticity",
                "cielab",
                "cielch",
                "delta_e2000",
                "delta_e76",
                "tristimulus",
                "xyz_from_cielab",
            ][..],
        ),
        ("stack", &["stack_layer_absorptances"][..]),
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header.iter().position(|name| *name == "reason").unwrap();
        for name in names {
            let row: Vec<_> = text
                .lines()
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap_or_else(|| panic!("missing {module}::{name}"))
                .split('\t')
                .collect();
            assert!(
                !row.get(reason).unwrap().contains("to do"),
                "{module}::{name} has unfinished reason"
            );
        }
    }
}
