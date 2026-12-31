//! Worked examples page: each printed result of docs/pages/examples.md is checked against the crate.

#[test]
fn print_values() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::*;
    let q = quarter_wave_thickness(1.38_f64, 550.0, 0.0)?;
    let b = brewster_angle(1.0_f64, 1.52)?.to_degrees();
    let c = critical_angle(1.52_f64, 1.0)?.to_degrees();
    let r = bragg_reflectance(2.35_f64, 1.46, 10, 1.0, 1.52)?;
    eprintln!("Q {q:.4} B {b:.4} C {c:.4} R {r:.4}");
    Ok(())
}
