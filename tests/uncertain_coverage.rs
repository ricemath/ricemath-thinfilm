//! No function that docs/uncertainty-scope.md puts in scope is left out of Ada, Fortran or COBOL.

use std::fs;
use std::path::Path;

/// The names of the functions that the inventory table marks "In scope".
fn in_scope(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        if !line.starts_with("| `") || !line.contains("| In scope |") {
            continue;
        }
        let cell = line.split('|').nth(1).unwrap_or("").trim().trim_matches('`');
        let name = cell.rsplit("::").next().unwrap_or("");
        names.push(name.to_string());
    }
    names
}

fn read_dir_text(dir: &str, suffix: &str) -> String {
    let mut all = String::new();
    let entries = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)).unwrap();
    for entry in entries {
        let path = entry.unwrap().path();
        if path.to_string_lossy().ends_with(suffix) {
            all.push_str(&fs::read_to_string(path).unwrap());
        }
    }
    all
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn no_function_in_scope_is_left_out() {
    let names = in_scope(&read("docs/uncertainty-scope.md"));
    assert!(names.len() >= 30, "the scope table has too few functions: {}", names.len());
    let ada = read_dir_text("ada/src", ".ads").to_lowercase();
    let fortran = read("fortran/src/ricemath_thinfilm_uncertain.f90");
    let cobol = read("cobol/copy/RMTHIN-UNCERTAIN.cpy");
    let mut missing = Vec::new();
    for name in &names {
        // Ada: the plain function and its uncertain overload both declare "function <name>".
        let ada_head = format!("function {name}");
        if ada.matches(&ada_head).count() < 2 {
            missing.push(format!("{name}: Ada"));
        }
        if !fortran.contains(&format!("thinfilm_{name}_measured")) {
            missing.push(format!("{name}: Fortran"));
        }
        let label = format!("{}-U.", name.to_uppercase().replace('_', "-"));
        if !cobol.contains(&format!("01 {label}")) {
            missing.push(format!("{name}: COBOL"));
        }
    }
    assert!(missing.is_empty(), "functions without an uncertain call: {missing:?}");
}
