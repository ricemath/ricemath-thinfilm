//! Depth profiles: generated references and conservation properties.
#[cfg(test)]
mod common;
use ricemath_thinfilm::stack::{
    stack_absorption_density, stack_flux_at, stack_layer_absorptance, stack_reflectance,
};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let (pol, j) = f[1].split_once('.').unwrap();
        let p = if pol == "s" {
            Polarization::S
        } else {
            Polarization::P
        };
        let a: Vec<T> = f[2]
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let n = a.len();
        let layers: Vec<_> = a[1..n - 5]
            .chunks(3)
            .map(|c| Layer::new(Complex::new(c[0], c[1]), c[2]))
            .collect();
        let fun = if f[0] == "stack_flux_at" {
            stack_flux_at
        } else {
            stack_absorption_density
        };
        let got = fun(
            p,
            a[0],
            &layers,
            Complex::new(a[n - 5], a[n - 4]),
            a[n - 3],
            a[n - 2],
            j.parse().unwrap(),
            a[n - 1],
        );
        if let Some(name) = f[3].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name: v, .. }) if v == name),
                "{line}: {got:?}"
            );
            continue;
        }
        count += 1;
        let y = got.unwrap().to_f64();
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let bound = num(7) * T::EPSILON.to_f64() * num(6);
        assert!((y - num(4)).abs() <= bound, "{line}: {y:e} bound {bound:e}");
        if f[8] != "-" {
            assert!(
                (y - num(8)).abs() <= bound + (num(8) - num(4)).abs(),
                "route X {line}"
            );
        }
    }
    assert!(count > 100);
}
#[test]
fn references() {
    replay::<f64>(include_str!("data/profile.tsv"));
    replay::<f32>(include_str!("data/profile_f32.tsv"));
}
#[test]
fn conservation() {
    let layers = [
        Layer::new(Complex::new(1.46, 0.0), 80.0),
        Layer::new(Complex::new(0.97, 1.87), 20.0),
    ];
    let sub = Complex::new(1.5, 0.0);
    for p in [Polarization::S, Polarization::P] {
        for j in 0..layers.len() {
            let d = layers[j].thickness;
            let flux = |z| stack_flux_at(p, 1.0, &layers, sub, 550.0, 0.5, j, z).unwrap();
            let rho = |z| stack_absorption_density(p, 1.0, &layers, sub, 550.0, 0.5, j, z).unwrap();
            let a = stack_layer_absorptance(p, 1.0, &layers, sub, 550.0, 0.5, j).unwrap();
            assert!((flux(0.0) - flux(d) - a).abs() < 1e-14);
            let sum: f64 = (0..=64)
                .map(|i| {
                    rho(d * f64::from(i) / 64.0)
                        * if i == 0 || i == 64 {
                            1.0
                        } else if i % 2 == 0 {
                            2.0
                        } else {
                            4.0
                        }
                })
                .sum();
            assert!((sum * d / 192.0 - a).abs() < 1e-8);
            if j == 0 {
                assert!(rho(d / 2.0).abs() < 1e-15);
                let r = stack_reflectance(p, 1.0, &layers, sub, 550.0, 0.5).unwrap();
                assert!((flux(0.0) - (1.0 - r)).abs() < 1e-14);
            }
        }
    }
}

#[test]
fn precision_agreement() {
    for p in [Polarization::S, Polarization::P] {
        let a = [Layer::new(Complex::new(1.7_f32, 0.02), 100.0)];
        let b = [Layer::new(Complex::new(1.7_f64, 0.02), 100.0)];
        let x = stack_flux_at(p, 1.0, &a, Complex::new(1.5, 0.0), 550.0, 0.5, 0, 33.0).unwrap();
        let y = stack_flux_at(p, 1.0, &b, Complex::new(1.5, 0.0), 550.0, 0.5, 0, 33.0).unwrap();
        assert!((f64::from(x) - y).abs() < 1e-6);
        let x = stack_absorption_density(p, 1.0, &a, Complex::new(1.5, 0.0), 550.0, 0.5, 0, 33.0)
            .unwrap();
        let y = stack_absorption_density(p, 1.0, &b, Complex::new(1.5, 0.0), 550.0, 0.5, 0, 33.0)
            .unwrap();
        assert!((f64::from(x) - y).abs() < 1e-9);
    }
}
