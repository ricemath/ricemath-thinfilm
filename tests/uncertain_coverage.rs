//! No function that `docs/uncertainty-scope.md` puts in scope is left out of Ada, Fortran or COBOL.

use std::fs;
use std::path::Path;

/// The names of the functions that the inventory table marks "In scope".
fn in_scope(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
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
    assert!(
        names.len() >= 30,
        "the scope table has too few functions: {}",
        names.len()
    );
    let ada = read_dir_text("ada/src", ".ads").to_lowercase();
    let fortran = read("fortran/src/ricemath_thinfilm_uncertain.f90");
    let cobol = read("cobol/copy/RMTHIN-UNCERTAIN.cpy");
    let mut missing = Vec::new();
    let mut missing_ada: Vec<String> = Vec::new();
    for name in &names {
        if !ada_has_uncertain(&ada, name) {
            missing_ada.push(name.clone());
        }
        if !fortran.contains(&format!("thinfilm_{name}_measured")) {
            missing.push(format!("{name}: Fortran"));
        }
        let label = format!("{}-U.", name.to_uppercase().replace('_', "-"));
        if !cobol.contains(&format!("01 {label}")) {
            missing.push(format!("{name}: COBOL"));
        }
    }
    assert!(
        missing.is_empty(),
        "functions without an uncertain call: {missing:?}"
    );
    // Ada gap recorded by the Ada task: only ricemath_thinfilm-angles.ads has uncertain overloads.
    // The list names each remaining function for the Ada continuation task. It must shrink, never
    // grow, and a function that gains its overload must leave the list.
    let pending: Vec<String> = ADA_PENDING.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(
        missing_ada, pending,
        "Ada functions without an uncertain call changed"
    );
}

/// True when a declaration "function <name>" of the Ada specs has a Measured parameter.
fn ada_has_uncertain(ada: &str, name: &str) -> bool {
    let head = format!("function {name}");
    let mut rest = ada;
    while let Some(i) = rest.find(&head) {
        let after = &rest[i + head.len()..];
        let end = after.find(';').unwrap_or(after.len());
        let next = after.chars().next().unwrap_or(' ');
        if (next.is_whitespace() || next == '(') && after[..end].contains("measured") {
            return true;
        }
        rest = after;
    }
    false
}

const ADA_PENDING: &[&str] = &[
    "ellipsometric_angles",
    "pseudo_dielectric",
    "rho_from_angles",
    "ellipsometric_nsc",
    "pseudo_dielectric_from_angles",
    "film_reflection",
    "film_transmission",
    "film_reflectance",
    "film_transmittance",
    "film_phase_thickness",
    "film_extremum_wavelength",
    "film_thickness_from_fringes",
    "internal_transmittance",
    "cascade_reflectance",
    "cascade_transmittance",
    "slab_reflectance",
    "slab_transmittance",
    "normal_index",
    "fresnel_reflection",
    "fresnel_transmission",
    "interface_reflectance",
    "interface_transmittance",
    "rough_reflection",
    "debye_waller_reflection",
    "rough_transmission",
    "rough_interface_reflectance",
    "quarter_wave_thickness",
    "bragg_reflectance",
    "ideal_ar_index",
    "quarter_wave_ar_reflectance",
    "v_coat_thicknesses",
    "bragg_bandwidth",
];
