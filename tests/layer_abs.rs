//! Absorptance of each layer: the replay of `data/layer_abs*.tsv` (routes O and X, error rows)
//! and the route P properties.

use ricemath_thinfilm::stack::{
    stack_absorptance, stack_layer_absorptance, stack_layer_absorptances,
};
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};

const F64: &str = include_str!("data/layer_abs.tsv");
const F32: &str = include_str!("data/layer_abs_f32.tsv");

/// Replays every row; returns the value rows and error rows, and checks route P on the way:
/// the layer sum against `stack_absorptance` and the slice form against the one-layer form.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let eps = T::EPSILON.to_f64();
    let num = |s: &str| s.parse::<f64>().unwrap();
    let (mut values, mut errors) = (0, 0);
    // (polarization and args) -> (layers seen, sum of A_j, sum of bounds).
    let mut sums = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (pol, layer) = f[1].split_once('.').unwrap();
        let layer: usize = layer.parse().unwrap();
        let p = if pol == "s" {
            Polarization::S
        } else {
            Polarization::P
        };
        let a: Vec<T> = f[2].split(';').map(|v| T::from_f64(num(v))).collect();
        let n = a.len();
        let layers: Vec<Layer<T>> = a[1..n - 4]
            .chunks(3)
            .map(|c| Layer::new(Complex::new(c[0], c[1]), c[2]))
            .collect();
        let sub = Complex::new(a[n - 4], a[n - 3]);
        let one = |j| stack_layer_absorptance(p, a[0], &layers, sub, a[n - 2], a[n - 1], j);
        let mut out = vec![T::ZERO; layers.len()];
        let all = stack_layer_absorptances(p, a[0], &layers, sub, a[n - 2], a[n - 1], &mut out);
        let got = if f[0] == "stack_layer_absorptance" {
            one(layer)
        } else {
            all.map(|()| out[layer])
        };
        if let Some(name) = f[3].strip_prefix("InvalidInput:") {
            errors += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}: {got:?}"
            );
            continue;
        }
        values += 1;
        let y = got.unwrap().to_f64();
        let (o, bound) = (num(f[4]), num(f[7]) * eps * num(f[6]));
        assert!(
            (y - o).abs() <= bound,
            "route O: {line}: got {y:e}, bound {bound:e}"
        );
        if f[8] != "-" {
            let x = num(f[8]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "route X: {line}: got {y:e}"
            );
        }
        assert_eq!(
            y.to_bits(),
            one(layer).unwrap().to_f64().to_bits(),
            "{line}"
        );
        // Lossless substrate: the layer sum is the absorptance of the stack.
        if f[0] == "stack_layer_absorptance" && sub.im <= T::ZERO {
            let total = stack_absorptance(p, a[0], &layers, sub, a[n - 2], a[n - 1]).unwrap();
            let entry = sums.entry((pol.to_string(), f[2].to_string())).or_insert((
                0,
                0.0,
                16.0 * eps * (2.0 + total.to_f64().abs()),
            ));
            *entry = (entry.0 + 1, entry.1 + y, entry.2 + bound);
            if entry.0 == layers.len() {
                let (sum, limit) = (entry.1, entry.2);
                assert!(
                    (sum - total.to_f64()).abs() <= limit,
                    "sum {line}: {sum:e} {total}"
                );
            }
        }
    }
    assert!(!sums.is_empty());
    (values, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(F64), (120, 18));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(F32), (116, 18));
}

/// Route P: lossless layers absorb nothing, also beyond the critical angle.
#[test]
fn lossless_layers_give_zero() {
    let layers = [
        Layer::new(Complex::new(1.0_f64, 0.0), 100.0),
        Layer::new(Complex::new(2.4, 0.0), 57.0),
        Layer::new(Complex::new(1.38, 0.0), 99.0),
    ];
    let sub = Complex::new(1.52, 0.0);
    for p in [Polarization::S, Polarization::P] {
        for angle in [0.0, 0.5, 1.2] {
            let mut out = [1.0; 3];
            stack_layer_absorptances(p, 1.5, &layers, sub, 550.0, angle, &mut out).unwrap();
            assert!(
                out.iter().all(|a| a.abs() <= 1e-13),
                "{p:?} {angle} {out:?}"
            );
        }
    }
}

/// Route P: the names of the errors of the slice length and the layer number.
#[test]
fn out_length_and_layer_number() {
    let layers = [Layer::new(Complex::new(1.4_f64, 0.1), 10.0)];
    let sub = Complex::new(1.5, 0.0);
    let p = Polarization::S;
    for len in [0, 2] {
        let mut out = vec![0.0; len];
        let got = stack_layer_absorptances(p, 1.0, &layers, sub, 500.0, 0.0, &mut out);
        assert!(matches!(got, Err(Error::InvalidInput { name: "out", .. })));
    }
    let got = stack_layer_absorptance(p, 1.0, &layers, sub, 500.0, 0.0, 1);
    assert!(matches!(
        got,
        Err(Error::InvalidInput { name: "layer", .. })
    ));
    assert_eq!(
        stack_layer_absorptances::<f64>(p, 1.0, &[], sub, 500.0, 0.0, &mut []),
        Ok(())
    );
}
