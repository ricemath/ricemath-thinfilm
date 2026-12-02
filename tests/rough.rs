//! Rough-interface routes O and X replay, and route P limiting properties.
#[cfg(test)]
mod common;
use ricemath_thinfilm::interface::{
    debye_waller_reflection, rough_interface_reflectance, rough_reflection, rough_transmission,
};
use ricemath_thinfilm::{
    Complex, Error, Float, Polarization, fresnel_reflection, fresnel_transmission,
};

fn call<T: Float>(name: &str, p: Polarization, a: &[T]) -> Result<Complex<T>, Error> {
    let ni = Complex::new(a[0], a[1]);
    let nt = Complex::new(a[2], a[3]);
    match name {
        "rough_reflection" => rough_reflection(p, ni, nt, a[4], a[5], a[6]),
        "debye_waller_reflection" => debye_waller_reflection(p, ni, nt, a[4], a[5], a[6]),
        "rough_transmission" => rough_transmission(p, ni, nt, a[4], a[5], a[6]),
        "rough_interface_reflectance" => {
            rough_interface_reflectance(p, ni, nt, a[4], a[5], a[6]).map(Complex::real)
        }
        _ => panic!("unknown function {name}"),
    }
}
fn numbers(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}
fn bounded(a: f64, b: f64, bound: f64, context: &str) {
    assert!(
        common::within((a - b).abs(), bound),
        "{context}: {a} {b} {bound}"
    );
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    let mut errors = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 9);
        let a: Vec<_> = numbers(c[2]).into_iter().map(T::from_f64).collect();
        let p = if c[1] == "s" {
            Polarization::S
        } else {
            Polarization::P
        };
        let got = call(c[0], p, &a);
        if let Some(want) = c[3].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            errors += 1;
            continue;
        }
        let y = got.unwrap();
        let ni = Complex::new(a[0], a[1]);
        let nt = Complex::new(a[2], a[3]);
        if a[6] == T::ZERO {
            let want = match c[0] {
                "rough_transmission" => fresnel_transmission(p, ni, nt, a[4]).unwrap(),
                "rough_interface_reflectance" => {
                    Complex::real(fresnel_reflection(p, ni, nt, a[4]).unwrap().norm_sqr())
                }
                _ => fresnel_reflection(p, ni, nt, a[4]).unwrap(),
            };
            assert_eq!(y.re.to_f64().to_bits(), want.re.to_f64().to_bits());
            assert_eq!(y.im.to_f64().to_bits(), want.im.to_f64().to_bits());
        }
        let double = call(c[0], p, &numbers(c[2])).unwrap();
        let scale = c[6].parse::<f64>().unwrap();
        let bound = c[7].parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        for ((part, double), (o, x)) in [y.re, y.im]
            .into_iter()
            .zip([double.re, double.im])
            .zip(numbers(c[4]).into_iter().zip(numbers(c[8])))
        {
            let part = part.to_f64();
            bounded(part, double, 32.0 * T::EPSILON.to_f64() * scale, line);
            bounded(part, o, bound, line);
            bounded(x, o, 1e-6 * scale.max(1.0), line);
            bounded(part, x, bound + (x - o).abs(), line);
        }
        let index = match c[0] {
            "rough_reflection" => 0,
            "debye_waller_reflection" => 1,
            "rough_transmission" => 2,
            _ => 3,
        };
        counts[index] += 1;
    }
    assert!(counts.into_iter().all(|n| n >= 30));
    assert!(errors >= 40);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/rough.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/rough_f32.tsv"));
}

#[test]
fn equal_wavevectors() {
    for p in [Polarization::S, Polarization::P] {
        let n = Complex::new(1.5_f64, 0.2);
        let r = rough_reflection(p, n, n, 0.7, 550.0, 10.0).unwrap();
        let d = debye_waller_reflection(p, n, n, 0.7, 550.0, 10.0).unwrap();
        assert!(common::within((r - d).abs(), 0.0));
    }
}
