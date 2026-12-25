//! Coverage gate: each function of the C header with a `_u` or `_propagate` form has the same
//! form in go/. The test reads only the C header and the go/ sources (no logfile).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions that cannot have a Go form. Each entry: (C base name, reason).
const REASON_COMPLEX: &str = "Takes or returns a complex measured number; the Go uncertain API has only real Measured[T] and a Result with one real value, and the dual type is real.";
const REASON_LAYER: &str =
    "Takes a complex-index measured layer; the Go Measured[T] and dual type are real only.";
const REASON_MULTI: &str =
    "Returns several outputs; the Go Result type holds one real value and one gradient.";

const NO_GO_FORM: &[(&str, &str)] = &[
    ("normal_index", REASON_COMPLEX),
    ("fresnel_reflection", REASON_COMPLEX),
    ("fresnel_transmission", REASON_COMPLEX),
    ("interface_reflectance", REASON_COMPLEX),
    ("interface_transmittance", REASON_COMPLEX),
    ("rough_reflection", REASON_COMPLEX),
    ("rough_transmission", REASON_COMPLEX),
    ("rough_interface_reflectance", REASON_COMPLEX),
    ("debye_waller_reflection", REASON_COMPLEX),
    ("rho_from_angles", REASON_COMPLEX),
    ("pseudo_dielectric", REASON_COMPLEX),
    ("pseudo_dielectric_from_angles", REASON_COMPLEX),
    ("film_reflection", REASON_LAYER),
    ("film_transmission", REASON_LAYER),
    ("film_reflectance", REASON_LAYER),
    ("film_transmittance", REASON_LAYER),
    ("film_phase_thickness", REASON_LAYER),
    ("slab_reflectance", REASON_LAYER),
    ("slab_transmittance", REASON_LAYER),
    ("ellipsometric_angles", REASON_MULTI),
    ("ellipsometric_nsc", REASON_MULTI),
    ("v_coat_thicknesses", REASON_MULTI),
];

/// Form kinds: the C suffix and the Go suffix.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    U,
    Propagate,
}

fn root(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// C base names (without the `rm_thinfilm_` prefix and without `_f32`) with their form kind.
/// The `_f32` form counts with its f64 form.
fn c_forms(header: &str) -> BTreeSet<(String, Kind)> {
    let mut set = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_thinfilm_") else {
            continue;
        };
        let Some(end) = rest.find('(') else { continue };
        let mut name = rest[..end].to_string();
        let kind = if let Some(n) = name.strip_suffix("_propagate_f32") {
            name = n.to_string();
            Kind::Propagate
        } else if let Some(n) = name.strip_suffix("_propagate") {
            name = n.to_string();
            Kind::Propagate
        } else if let Some(n) = name.strip_suffix("_f32_u") {
            name = n.to_string();
            Kind::U
        } else if let Some(n) = name.strip_suffix("_u") {
            name = n.to_string();
            Kind::U
        } else {
            continue;
        };
        set.insert((name, kind));
    }
    set
}

/// Go exported function names (lower case, no underscore) from go/*.go, tests excluded.
fn go_names() -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for entry in fs::read_dir(root("go")).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if path.extension().is_none_or(|e| e != "go") || file.ends_with("_test.go") {
            continue;
        }
        for line in fs::read_to_string(&path).unwrap().lines() {
            if let Some(rest) = line.strip_prefix("func ") {
                let end = rest.find(['[', '(']).unwrap_or(rest.len());
                set.insert(rest[..end].to_lowercase());
            }
        }
    }
    set
}

/// The forms missing from `go`, as C names; skipped functions need a real reason.
fn missing(forms: &BTreeSet<(String, Kind)>, go: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for (name, kind) in forms {
        if NO_GO_FORM.iter().any(|(n, _)| n == name) {
            continue;
        }
        let suffix = match kind {
            Kind::U => "u",
            Kind::Propagate => "propagate",
        };
        let want = format!("{}{}", name.replace('_', ""), suffix);
        if !go.contains(&want) {
            out.push(format!("{name}_{suffix}"));
        }
    }
    out
}

fn header() -> String {
    fs::read_to_string(root("capi/include/ricemath_thinfilm_uncertain.h")).unwrap()
}

#[test]
fn every_u_and_propagate_form_has_a_go_form() {
    let forms = c_forms(&header());
    assert!(
        forms.len() >= 60,
        "header parse found too few forms: {}",
        forms.len()
    );
    let gone = missing(&forms, &go_names());
    assert_eq!(gone, Vec::<String>::new(), "go/ lacks forms");
}

/// In-memory go/ name set that has every form: the real names plus each wanted name.
fn complete_go(forms: &BTreeSet<(String, Kind)>) -> BTreeSet<String> {
    let mut go = go_names();
    for (name, kind) in forms {
        let suffix = match kind {
            Kind::U => "u",
            Kind::Propagate => "propagate",
        };
        go.insert(format!("{}{}", name.replace('_', ""), suffix));
    }
    go
}

#[test]
fn removing_one_form_fails_the_check_and_names_it() {
    let forms = c_forms(&header());
    let mut go = complete_go(&forms);
    assert_eq!(missing(&forms, &go), Vec::<String>::new());
    assert!(go.remove("brewsterangleu"));
    let gone = missing(&forms, &go);
    assert_eq!(gone, vec!["brewster_angle_u".to_string()]);
    let mut go = complete_go(&forms);
    assert!(go.remove("brewsteranglepropagate"));
    assert_eq!(
        missing(&forms, &go),
        vec!["brewster_angle_propagate".to_string()]
    );
}

#[test]
fn f32_form_counts_with_f64_form() {
    let forms = c_forms(
        "int32_t rm_thinfilm_x_y_f32_u(a);\nint32_t rm_thinfilm_x_y_u(a);\n\
         int32_t rm_thinfilm_x_y_propagate_f32(a);\n",
    );
    let want: BTreeSet<(String, Kind)> = [
        ("x_y".to_string(), Kind::U),
        ("x_y".to_string(), Kind::Propagate),
    ]
    .into();
    assert_eq!(forms, want);
}

#[test]
fn skipped_functions_have_a_real_reason() {
    for (name, reason) in NO_GO_FORM {
        let r = reason.trim().to_lowercase();
        assert!(!name.is_empty() && !r.is_empty(), "{name}: empty reason");
        assert!(!r.contains("not written yet"), "{name}: not a reason");
    }
}

#[test]
fn skipped_forms_are_skipped_with_a_real_reason_in_the_check() {
    let forms = c_forms(&header());
    let go = BTreeSet::new();
    for (name, _) in NO_GO_FORM {
    for (name, reason) in NO_GO_FORM {
        assert!(!gone.iter().any(|g| g.starts_with(&format!("{name}_"))));
    }
}
