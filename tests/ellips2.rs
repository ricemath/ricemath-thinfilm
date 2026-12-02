//! Generated O/X references and P identities for stack ellipsometry and angle conversions.
#[cfg(test)]
mod common;
use ricemath_thinfilm::ellipsometry::{
    ellipsometric_angles, ellipsometric_nsc, pseudo_dielectric_from_angles, rho_from_angles,
    stack_ellipsometric_angles,
};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization, fresnel_reflection};

fn call<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    match name {
        "stack_ellipsometric_angles" => {
            let end = a.len() - 4;
            let layers: Vec<_> = a[1..end]
                .chunks_exact(3)
                .map(|v| Layer {
                    index: Complex::new(v[0], v[1]),
                    thickness: v[2],
                })
                .collect();
            stack_ellipsometric_angles(
                a[0],
                &layers,
                Complex::new(a[end], a[end + 1]),
                a[end + 2],
                a[end + 3],
            )
            .map(Vec::from)
        }
        "ellipsometric_nsc" => ellipsometric_nsc(a[0], a[1]).map(Vec::from),
        _ => {
            let z = if name == "rho_from_angles" {
                rho_from_angles(a[0], a[1])
            } else {
                pseudo_dielectric_from_angles(a[0], a[1], a[2], a[3])
            }?;
            Ok(vec![z.re, z.im])
        }
    }
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let got = call::<T>(c[0], &common::args(c[1]));
        if let Some(want) = c[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput {name, ..}) if name == want),
                "{line}: {got:?}"
            );
            continue;
        }
        if c[2] == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })));
            continue;
        }
        let bound =
            c[5].parse::<f64>().unwrap() * T::EPSILON.to_f64() * c[4].parse::<f64>().unwrap();
        for ((y, o), x) in got
            .unwrap()
            .into_iter()
            .zip(common::args::<f64>(c[3]))
            .zip(common::args::<f64>(c[6]))
        {
            assert!(
                common::within((y.to_f64() - o).abs(), bound),
                "{line}: {y} {o} {bound}"
            );
            assert!(common::within(
                (x - o).abs(),
                1e-6 * c[4].parse::<f64>().unwrap().max(1.0)
            ));
            assert!(common::within(
                (y.to_f64() - x).abs(),
                bound + (x - o).abs()
            ));
        }
        counts[usize::from(c[0] == "rho_from_angles")
            + 2 * usize::from(c[0] == "ellipsometric_nsc")
            + 3 * usize::from(c[0] == "pseudo_dielectric_from_angles")] += 1;
    }
    assert!(counts.into_iter().all(|n| n >= 4));
}
#[test]
fn generated_references() {
    replay::<f64>(include_str!("data/ellips2.tsv"));
    replay::<f32>(include_str!("data/ellips2_f32.tsv"));
}
fn identities<T: Float>() {
    let one = T::ONE;
    let tol = T::from_f64(256.0) * T::EPSILON;
    for psi in [T::from_f64(0.1), T::from_f64(0.7), T::from_f64(1.5)] {
        for delta in [-T::PI, -one, T::ZERO, one, T::PI] {
            let [n, c, s] = ellipsometric_nsc(psi, delta).unwrap();
            assert!((n * n + c * c + s * s - one).abs() <= tol);
            let [p, d] =
                ellipsometric_angles(rho_from_angles(psi, delta).unwrap(), Complex::real(one))
                    .unwrap();
            // The f32 representation of pi lies across the principal-phase branch cut.
            assert!((p - psi).abs() <= tol);
            assert!((d - delta).sin().abs() <= tol && (d - delta).cos() > T::ZERO);
        }
    }
    for ambient in [one, T::from_f64(1.3)] {
        for substrate in [
            Complex::new(T::from_f64(3.88), T::from_f64(0.02)),
            Complex::new(T::from_f64(0.18), T::from_f64(3.4)),
        ] {
            let angle = T::from_f64(1.2);
            let xi = ambient * angle.sin();
            let rp =
                fresnel_reflection(Polarization::P, Complex::real(ambient), substrate, xi).unwrap();
            let rs =
                fresnel_reflection(Polarization::S, Complex::real(ambient), substrate, xi).unwrap();
            let want = ellipsometric_angles(rp, rs).unwrap();
            let got =
                stack_ellipsometric_angles(ambient, &[], substrate, T::from_f64(633.0), angle)
                    .unwrap();
            assert!((got[0] - want[0]).abs() <= tol && (got[1] - want[1]).abs() <= tol);
            let eps = pseudo_dielectric_from_angles(got[0], got[1], ambient, angle).unwrap();
            assert!((eps - substrate * substrate).abs() <= tol * (substrate * substrate).abs());
        }
    }
}
#[test]
fn physical_identities() {
    identities::<f64>();
    identities::<f32>();
}
