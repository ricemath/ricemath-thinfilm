//! Examples of the colour functions with the D65 white point 95.0456, 100, 108.9058
//! (CSS Color Module Level 4). The printed values are the results of the library.

use ricemath_thinfilm::color::{cielab, xyz_from_cielab};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn cielab_example_prints_documented_values() {
    let w = [95.0456_f64, 100.0, 108.9058];
    let lab = cielab([95.0_f64, 100.0, 109.0], w).unwrap();
    assert!(close(lab[0], 100.0));
    assert!(close(lab[1], -0.079_974_409_553_5));
    assert!(close(lab[2], -0.057_647_895_739_8));
}

#[test]
fn xyz_from_cielab_example_prints_documented_values() {
    let w = [95.0456_f64, 100.0, 108.9058];
    let xyz = xyz_from_cielab([50.0_f64, 20.0, -30.0], w).unwrap();
    assert!(close(xyz[0], 21.463_973_360_7));
    assert!(close(xyz[1], 18.418_651_851_2));
    assert!(close(xyz[2], 40.473_913_001_9));
}
