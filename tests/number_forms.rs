//! Exact number forms preserve their plain functions and reject invalid inputs.

#[cfg(test)]
mod common;

use ricemath_thinfilm::{
    ExactNumber, Fraction, brewster_angle, brewster_angle_ratio, cascade_reflectance,
    cascade_reflectance_ratio, cascade_transmittance, cascade_transmittance_ratio,
    quarter_wave_ar_reflectance_ratio,
};

#[test]
fn integer_widths_and_fraction_inputs_agree() {
    // Given all supported integer types, their ratio forms preserve the plain result bits.
    let expected = brewster_angle(1.0_f64, 2.0).unwrap().to_bits();
    assert_eq!(
        brewster_angle_ratio(1_i32, 2_u32).unwrap().to_bits(),
        expected
    );
    assert_eq!(
        brewster_angle_ratio(1_i64, 2_u64).unwrap().to_bits(),
        expected
    );
    let one = Fraction::from_int(1);
    assert_eq!(
        brewster_angle_ratio(one, (2, 1)).unwrap().to_bits(),
        expected
    );
}

#[test]
fn exact_cascades_agree_away_from_zero_internal_transmittance() {
    // Given nonzero round trips, exact arithmetic agrees with the existing floating formulas.
    let reflection =
        cascade_reflectance_ratio((1, 4), (1, 2), (1, 4), (1, 2), (1, 4), (1, 2)).unwrap();
    let transmission = cascade_transmittance_ratio((1, 2), (1, 4), (1, 4), (1, 2), (1, 2)).unwrap();
    let expected_reflection = cascade_reflectance(0.25_f64, 0.5, 0.25, 0.5, 0.25, 0.5).unwrap();
    let expected_transmission = cascade_transmittance(0.5_f64, 0.25, 0.25, 0.5, 0.5).unwrap();
    assert!((reflection.to_float::<f64>().unwrap() - expected_reflection).abs() < 1e-14);
    assert!((transmission.to_float::<f64>().unwrap() - expected_transmission).abs() < 1e-14);
    // An antireflection match is exactly zero, rather than a rounded residual.
    assert_eq!(
        quarter_wave_ar_reflectance_ratio(1_i32, 2_i64, 4_u64).unwrap(),
        Fraction::from_int(0)
    );
}

#[test]
fn invalid_exact_inputs_and_plain_domain_errors_are_rejected() {
    // Given invalid ratios or optical domains, generated forms return an error.
    assert!(brewster_angle_ratio((1, 0), 2_i32).is_err());
    assert!(brewster_angle_ratio(9_007_199_254_740_993_i64, 2_i32).is_err());
    assert!(brewster_angle_ratio(-1_i32, 2_i32).is_err());
    assert!(cascade_transmittance_ratio(1_i32, 1_i32, 1_i32, 1_i32, 1_i32).is_err());
    assert!(quarter_wave_ar_reflectance_ratio(u64::MAX, u64::MAX, u64::MAX).is_err());
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    use std::fs;
    use std::path::{Path, PathBuf};
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Inline check for python3: the gate has it; a packaged crate has no tools/ folder.
    let python = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !python || !here.join("tools").is_dir() {
        eprintln!("SKIP: python3 or tools/ is absent");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-legacy");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
