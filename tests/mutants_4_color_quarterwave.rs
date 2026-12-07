//! Tests for the mutants of `src/color.rs` (`delta_e2000`) listed in
//! `docs/mutants/4-color-quarterwave.md`: the hue-difference wrap and the mean-hue branch at their
//! exact boundaries.

use ricemath_thinfilm::color::delta_e2000;

fn de(p: [f64; 3], q: [f64; 3]) -> f64 {
    match delta_e2000(p, q) {
        Ok(v) => v,
        Err(e) => panic!("delta_e2000 failed: {e:?}"),
    }
}

fn near(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs(),
        "got {got}, want {want}"
    );
}

#[test]
fn delta_e2000_is_bit_symmetric_across_the_hue_wrap() {
    // Swapping the two colours negates dL, dC and dh exactly, so the result has the same bits.
    // Many pairs have a hue difference above pi, so both wrap branches run.
    let pts = [
        [50.0, 40.0, 22.0],
        [60.0, 30.0, -30.0],
        [50.0, -20.0, 40.0],
        [55.0, 25.0, 40.0],
        [50.0, 35.0, -10.0],
        [45.0, -33.0, -7.0],
        [70.0, 3.0, -61.0],
        [30.0, -55.0, 1.5],
        [65.0, 12.0, 77.0],
        [40.0, -9.0, -44.0],
    ];
    let mut n = 0;
    for p in pts {
        for q in pts {
            assert_eq!(de(p, q).to_bits(), de(q, p).to_bits(), "{p:?} {q:?}");
            n += 1;
        }
    }
    assert_eq!(n, 100);
}

#[test]
fn delta_e2000_keeps_a_hue_difference_of_exactly_pi() {
    // Hue pi/2 and 3 pi/2 on the b* axis: a* = 0 makes a' = 0 for every G, and
    // atan2(-100, 0) + 2 pi - pi/2 is exactly pi in binary. The code keeps dh = pi (no wrap), so the
    // value is the limit from a hue difference just below pi.
    let p = [50.0, 0.0, 50.0];
    let q = [50.0, 0.0, -100.0];
    let below = [50.0, -1e-9, -100.0];
    near(de(p, q), de(p, below), 1e-9);
    // The order swapped gives dh = -pi exactly, which the code also keeps.
    near(de(q, p), de(below, p), 1e-9);
}

#[test]
fn delta_e2000_mean_hue_at_a_hue_sum_of_exactly_two_pi() {
    // Hues t and 2 pi - t (t = atan2(20, 40 (1 + G))), the second chroma twice the first: the sum
    // is exactly 2 pi and the difference is above pi, so the mean hue is (2 pi - 2 pi) / 2 = 0.
    // That is the limit from a hue sum just above 2 pi.
    let p = [50.0, 40.0, 20.0];
    let q = [50.0, 80.0, -40.0];
    let above = [50.0, 80.0, -40.0 * (1.0 - 1e-9)];
    near(de(p, q), de(p, above), 1e-9);
    near(de(q, p), de(above, p), 1e-9);
}
