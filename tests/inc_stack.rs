//! Incoherent stack oracle replay (O, X), input errors, and energy properties (P).
use ricemath_thinfilm::incoherent::{
    incoherent_stack_absorptance as absorb, incoherent_stack_reflectance as reflect,
    incoherent_stack_transmittance as transmit,
};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};
#[cfg(test)]
mod common;

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text.lines().filter(|l| !l.starts_with("#")).skip(1) {
        let f: Vec<_> = line.split("\t").collect();
        let a: Vec<T> = f[2]
            .split(";")
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let n = a.len();
        let layers: Vec<_> = a[1..n - 3]
            .chunks(3)
            .map(|c| Layer::new(Complex::new(c[0], c[1]), c[2]))
            .collect();
        let p = if f[1] == "s" {
            Polarization::S
        } else {
            Polarization::P
        };
        let call = |fun: fn(Polarization, T, &[Layer<T>], T, T, T) -> Result<T, Error>| {
            fun(p, a[0], &layers, a[n - 3], a[n - 2], a[n - 1])
        };
        let results = [call(reflect), call(transmit), call(absorb)];
        let j = match f[0] {
            "incoherent_stack_reflectance" => 0,
            "incoherent_stack_transmittance" => 1,
            "incoherent_stack_absorptance" => 2,
            _ => unreachable!(),
        };
        let got = results[j];
        if let Some(name) = f[3].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                "{line}: {got:?}"
            );
            counts[1] += 1;
        } else {
            let num = |i: usize| f[i].parse::<f64>().unwrap();
            let y = got.unwrap().to_f64();
            let bound = num(6) * T::EPSILON.to_f64() * num(7);
            assert!((y - num(4)).abs() <= bound, "O: {line}: {y:e}");
            assert!(
                (y - num(8)).abs() <= bound + 128.0 * f64::EPSILON,
                "X: {line}: {y:e}"
            );
            let sum: f64 = results.into_iter().map(|v| v.unwrap().to_f64()).sum();
            assert!((sum - 1.0).abs() <= 8.0 * T::EPSILON.to_f64());
            counts[0] += 1;
        }
    }
    assert_eq!(counts, [36, 18]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/inc_stack.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/inc_stack_f32.tsv"));
}

#[test]
fn slab_and_lossless_properties() {
    use ricemath_thinfilm::incoherent::{slab_reflectance, slab_transmittance};
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0, 0.5, 1.2] {
            for k in [0.0, 1e-6, 0.044] {
                let slab = Layer::new(Complex::new(1.5_f64, k), 3e6);
                let r = reflect(p, 1.0, &[slab], 1.3, 550.0, angle).unwrap();
                let t = transmit(p, 1.0, &[slab], 1.3, 550.0, angle).unwrap();
                assert!(
                    (r - slab_reflectance(p, 1.0, slab, 1.3, 550.0, angle).unwrap()).abs()
                        <= 1e-14 * r.abs()
                );
                assert!(
                    (t - slab_transmittance(p, 1.0, slab, 1.3, 550.0, angle).unwrap()).abs()
                        <= 1e-14 * t.abs()
                );
            }
            let glass = Layer::new(Complex::new(1.5, 0.0), 3e6);
            let air = Layer::new(Complex::new(1.0, 0.0), 2e6);
            for fun in [reflect, transmit, absorb] {
                let a = fun(p, 1.0, &[glass, air, glass], 1.3, 550.0, angle).unwrap();
                let b = fun(p, 1.0, &[air, glass, glass, air, glass], 1.3, 550.0, angle).unwrap();
                assert!((a - b).abs() < 1e-14);
            }
            assert!(
                absorb(p, 1.0, &[glass, air, glass], 1.3, 550.0, angle)
                    .unwrap()
                    .abs()
                    < 1e-14
            );
        }
    }
}
