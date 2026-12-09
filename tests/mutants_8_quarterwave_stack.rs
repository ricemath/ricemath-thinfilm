//! Tests that catch mutants of `src/color.rs`; see `docs/mutants/8-quarterwave-stack.md`.

use ricemath_thinfilm::color::{cielab, tristimulus, xyz_from_cielab};

/// A black spectrum, or a zero weight column, gives `+0` and not `-0`: the y weights are positive,
/// so the normalising factor is positive. (Kills `+` to `-` in the running sums.)
#[test]
fn tristimulus_of_zero_is_positive_zero() {
    let black = tristimulus(&[0.0_f64, 0.0], &[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]).unwrap();
    assert_eq!(black.map(f64::to_bits), [0.0_f64.to_bits(); 3]);

    let no_x = tristimulus(&[0.5_f32], &[0.0], &[1.0], &[1.0]).unwrap();
    assert_eq!(no_x[0].to_bits(), 0.0_f32.to_bits());
}

/// `cielab` inverts `xyz_from_cielab`, here at `L* = 8`, where the linear segment meets the cube
/// root. (Kills `>` to `>=` in `xyz_from_cielab`: in `f32` the other branch does not return 8.)
#[test]
fn lightness_at_the_segment_limit_survives_the_round_trip() {
    for scale in [1.0_f32, 100.0] {
        let white = [scale; 3];
        let xyz = xyz_from_cielab([8.0, 0.0, 0.0], white).unwrap();
        let lightness = cielab(xyz, white).unwrap()[0];
        assert_eq!(lightness.to_bits(), 8.0_f32.to_bits(), "white {scale}");
    }
}
