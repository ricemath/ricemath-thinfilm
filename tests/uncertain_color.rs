//! Independent measured colour propagation, nominal identity and nonsmooth boundaries.
#[cfg(test)]
mod common;

use ricemath_thinfilm::{color, uncertain::*};

fn measured<const N: usize>(v: [f64; N], u: [f64; N]) -> [Measured<f64>; N] {
    core::array::from_fn(|i| Measured::new(v[i], u[i]).unwrap())
}

// Fixed-seed uniform perturbations have standard deviation one after scaling by sqrt(3).
fn monte_carlo<const N: usize, const M: usize>(
    v: [f64; N],
    u: [f64; N],
    result: [Uncertain<f64>; M],
    plain: impl Fn([f64; N]) -> [f64; M],
) {
    assert_eq!(
        result.map(|r| r.value.to_bits()),
        plain(v).map(f64::to_bits)
    );
    let mut seed = 0x82ab_128d_4910_7ac3_u64;
    let mut mean = [0.0; M];
    let mut squares = [0.0; M];
    for count in 1..=4000 {
        let x = core::array::from_fn(|i| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let uniform = f64::from(u32::try_from(seed >> 32).unwrap()) / f64::from(u32::MAX);
            v[i] + u[i] * (2.0 * uniform - 1.0) * libm::sqrt(3.0)
        });
        for (j, value) in plain(x).into_iter().enumerate() {
            let delta = value - mean[j];
            mean[j] += delta / f64::from(count);
            squares[j] += delta * (value - mean[j]);
        }
    }
    for (j, r) in result.into_iter().enumerate() {
        let sample = libm::sqrt(squares[j] / 3999.0);
        assert!(
            (sample - r.std_dev).abs() <= 0.05 * r.std_dev,
            "component {j}: MC {sample}, propagated {}",
            r.std_dev
        );
    }
}

#[test]
fn chromaticity_agrees_with_monte_carlo_and_analytic_derivative() {
    let v = [20.0, 30.0, 10.0];
    let u = [0.002, 0.003, 0.001];
    let r = chromaticity_u(measured(v, u)).unwrap();
    monte_carlo(v, u, r, |x| color::chromaticity(x).unwrap());
    let sum: f64 = v.iter().sum();
    for j in 0..2 {
        let sd = (0..3)
            .map(|i| {
                let derivative = (if i == j { sum } else { 0.0 } - v[j]) / (sum * sum);
                (derivative * u[i]).powi(2)
            })
            .sum::<f64>()
            .sqrt();
        assert!((sd - r[j].std_dev).abs() <= 1e-6 * sd);
    }
}

#[test]
fn cielab_agrees_with_monte_carlo_including_measured_white() {
    let v = [20.0, 30.0, 10.0, 95.0, 100.0, 108.0];
    let u = [0.002; 6];
    let [a, b, c, d, e, f] = measured(v, u);
    let r = cielab_u([a, b, c], [d, e, f]).unwrap();
    monte_carlo(v, u, r, |[a, b, c, d, e, f]| {
        color::cielab([a, b, c], [d, e, f]).unwrap()
    });
}

#[test]
fn inverse_cielab_agrees_with_monte_carlo_including_measured_white() {
    let v = [50.0, 20.0, 10.0, 95.0, 100.0, 108.0];
    let u = [0.002; 6];
    let [a, b, c, d, e, f] = measured(v, u);
    let r = xyz_from_cielab_u([a, b, c], [d, e, f]).unwrap();
    monte_carlo(v, u, r, |[a, b, c, d, e, f]| {
        color::xyz_from_cielab([a, b, c], [d, e, f]).unwrap()
    });
}

#[test]
fn cielch_agrees_with_monte_carlo() {
    let v = [50.0, 20.0, 10.0];
    let u = [0.002; 3];
    monte_carlo(v, u, cielch_u(measured(v, u)).unwrap(), |x| {
        color::cielch(x).unwrap()
    });
}

#[test]
fn delta_e76_agrees_with_monte_carlo_and_analytic_derivative() {
    let v = [50.0, 20.0, 10.0, 55.0, 23.0, 12.0];
    let u = [0.002; 6];
    let [a, b, c, d, e, f] = measured(v, u);
    let r = delta_e76_u([a, b, c], [d, e, f]).unwrap();
    monte_carlo(v, u, [r], |[a, b, c, d, e, f]| {
        [color::delta_e76([a, b, c], [d, e, f]).unwrap()]
    });
    // Equal independent deviations give sqrt(2) times the input deviation for a Euclidean norm.
    assert!((r.std_dev - libm::sqrt(2.0) * u[0]).abs() <= 1e-6 * r.std_dev);
}

#[test]
fn delta_e2000_agrees_with_monte_carlo() {
    let v = [50.0, 20.0, 10.0, 55.0, 23.0, 12.0];
    let u = [0.002; 6];
    let [a, b, c, d, e, f] = measured(v, u);
    let r = delta_e2000_u([a, b, c], [d, e, f]).unwrap();
    monte_carlo(v, u, [r], |[a, b, c, d, e, f]| {
        [color::delta_e2000([a, b, c], [d, e, f]).unwrap()]
    });
}

#[test]
fn tristimulus_agrees_with_monte_carlo_for_all_measured_slices() {
    let v = [0.4, 0.6, 2.0, 3.0, 4.0, 2.0, 1.0, 5.0];
    let u = [0.0001; 8];
    let [a, b, c, d, e, f, g, h] = measured(v, u);
    let r = tristimulus_u(&[a, b], &[c, d], &[e, f], &[g, h], &mut [0.0; 8]).unwrap();
    monte_carlo(v, u, r, |[a, b, c, d, e, f, g, h]| {
        color::tristimulus(&[a, b], &[c, d], &[e, f], &[g, h]).unwrap()
    });
    let m = Measured::<f64>::exact;
    let r = tristimulus_u(
        &[Measured::new(1.0, 0.01).unwrap()],
        &[m(2.0)],
        &[m(4.0)],
        &[m(1.0)],
        &mut [0.0; 4],
    )
    .unwrap();
    for (r, expected) in r.into_iter().zip([0.5, 1.0, 0.25]) {
        assert!((r.std_dev - expected).abs() < 1e-12);
    }
}

#[test]
fn exact_corners_are_available_but_uncertain_corners_and_hue_seams_are_not() {
    let exact = [Measured::exact(0.0_f64); 3];
    assert!(delta_e76_u(exact, exact).unwrap().std_dev.abs() < f64::EPSILON);
    assert!(delta_e2000_u(exact, exact).unwrap().std_dev.abs() < f64::EPSILON);
    assert!(cielch_u(exact).is_ok());
    let uncertain = measured([0.0; 3], [0.01; 3]);
    assert!(matches!(
        delta_e76_u(uncertain, exact),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        delta_e2000_u(uncertain, exact),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        cielch_u(uncertain),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        cielch_u(measured([50.0, 20.0, 0.0], [0.0, 0.0, 0.01])),
        Err(UncertainError::Unavailable(_))
    ));
}

#[test]
fn domain_edges_warnings_invalid_inputs_and_workspace() {
    let r = cielab_u(
        measured([0.0, 0.0, 0.0], [0.0001; 3]),
        [Measured::exact(100.0); 3],
    )
    .unwrap();
    assert!(r.iter().all(|v| v.warning.is_some()));
    assert!(cielab_u([Measured::exact(-1.0); 3], [Measured::exact(100.0); 3]).is_err());
    assert!(chromaticity_u([Measured::exact(0.0); 3]).is_err());
    let m = Measured::exact(1.0);
    assert!(tristimulus_u::<f64>(&[], &[], &[], &[], &mut []).is_err());
    assert!(tristimulus_u(&[m], &[], &[m], &[m], &mut [0.0; 4]).is_err());
    assert!(tristimulus_u(&[m], &[m], &[m], &[m], &mut [0.0; 3]).is_err());
    let r = tristimulus_u(
        &[m],
        &[m],
        &[Measured::new(1.0, 0.6).unwrap()],
        &[m],
        &mut [0.0; 4],
    )
    .unwrap();
    assert!(r.iter().all(|v| v.warning.is_some()));
}

#[test]
fn f32_nominal_values_are_bit_identical() {
    let v = [20.0_f32, 30.0, 10.0];
    let w = [100.0_f32; 3];
    let m = |v| Measured::new(v, 0.001_f32).unwrap();
    let check = |r: [Uncertain<f32>; 3], plain: [f32; 3]| {
        assert_eq!(r.map(|v| v.value.to_bits()), plain.map(f32::to_bits));
    };
    assert_eq!(
        chromaticity_u(v.map(m)).unwrap().map(|r| r.value.to_bits()),
        color::chromaticity(v).unwrap().map(f32::to_bits)
    );
    check(
        cielab_u(v.map(m), w.map(m)).unwrap(),
        color::cielab(v, w).unwrap(),
    );
    check(
        xyz_from_cielab_u(v.map(m), w.map(m)).unwrap(),
        color::xyz_from_cielab(v, w).unwrap(),
    );
    check(cielch_u(v.map(m)).unwrap(), color::cielch(v).unwrap());
    assert_eq!(
        delta_e76_u(v.map(m), w.map(m)).unwrap().value.to_bits(),
        color::delta_e76(v, w).unwrap().to_bits()
    );
    assert_eq!(
        delta_e2000_u(v.map(m), w.map(m)).unwrap().value.to_bits(),
        color::delta_e2000(v, w).unwrap().to_bits()
    );
    check(
        tristimulus_u(&v.map(m), &w.map(m), &w.map(m), &w.map(m), &mut [0.0; 12]).unwrap(),
        color::tristimulus(&v, &w, &w, &w).unwrap(),
    );
}
