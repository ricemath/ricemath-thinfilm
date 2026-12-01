//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan. The textbook tests give the error rows from the fixture and compute the value rows by
//! the textbook form of a planned function: the hard-case rows reject them.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_thinfilm::interface::{
    fresnel_reflection, fresnel_transmission, interface_reflectance, normal_index,
};
use ricemath_thinfilm::{Complex, Error, Float, Polarization};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("interface_reflectance", |v, a| {
        let c = common::complex::<f64>;
        interface_reflectance(common::pol(v), c(&a[0..2]), c(&a[2..4]), a[4])
            .map(|r| r * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("normal_index", |v, a| {
        normal_index(common::complex(&a[0..2]), a[2]).map(|z| common::part(v, z) * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("normal_index", |v, a| {
        if a[2] < 0.0 {
            return Ok(1.0);
        }
        normal_index(common::complex(&a[0..2]), a[2]).map(|z| common::part(v, z))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("normal_index", |v, a| {
        normal_index(common::complex(&a[0..2]), a[2])
            .map(|z| common::part(v, z))
            .map_err(|_| Error::InvalidInput {
                name: "x",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_other_polarization() {
    common::replay::<f64, _>("fresnel_reflection", |v, a| {
        let c = common::complex::<f64>;
        let p = match common::pol(v) {
            Polarization::S => Polarization::P,
            Polarization::P => Polarization::S,
        };
        fresnel_reflection(p, c(&a[0..2]), c(&a[2..4]), a[4]).map(|z| common::part(v, z))
    });
}

type Key = (String, String, Vec<u64>);

/// The fixture result of each row, by (function, variant, bits of the arguments).
struct Oracle {
    map: HashMap<Key, Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, a, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("args"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&r[a])
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[v].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 30);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 30);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// Replays `function` with the error rows of the fixture and the value rows of `textbook`.
fn replay_textbook<T: Float>(function: &str, textbook: impl Fn(&str, &[T]) -> T) {
    let oracle = Oracle::new::<T>();
    common::replay::<T, _>(function, |v, a| {
        oracle.get(function, v, a)?;
        Ok(textbook(v, a))
    });
}

type Matrix = [[Complex<f64>; 2]; 2];

fn mul(a: &Matrix, b: &Matrix) -> Matrix {
    let e = |i: usize, j: usize| a[i][0] * b[0][j] + a[i][1] * b[1][j];
    [[e(0, 0), e(0, 1)], [e(1, 0), e(1, 1)]]
}

/// The textbook transfer matrix of a stack: `e^(-i delta)` overflows for a thick gold layer.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_transfer_matrix() {
    replay_textbook::<f64>("stack_reflectance", |v, a| {
        let p = common::pol(v);
        let n = a.len();
        let layers = common::layers(&a[1..n - 4]);
        let mut idx = vec![Complex::new(a[0], 0.0)];
        idx.extend(layers.iter().map(|l| l.index));
        idx.push(common::complex(&a[n - 4..n - 2]));
        let xi = a[0] * Float::sin(a[n - 1]);
        let one = Complex::new(1.0, 0.0);
        let r01 = fresnel_reflection(p, idx[0], idx[1], xi).unwrap();
        let t01 = fresnel_transmission(p, idx[0], idx[1], xi).unwrap();
        let mut m: Matrix = [[one / t01, r01 / t01], [r01 / t01, one / t01]];
        for (j, l) in layers.iter().enumerate() {
            let q = normal_index(l.index, xi).unwrap();
            let delta = q.scale(2.0 * core::f64::consts::PI * l.thickness / a[n - 2]);
            let (em, ep) = ((-delta).cis(), delta.cis());
            let rj = fresnel_reflection(p, idx[j + 1], idx[j + 2], xi).unwrap();
            let tj = fresnel_transmission(p, idx[j + 1], idx[j + 2], xi).unwrap();
            let step: Matrix = [[em / tj, em * rj / tj], [ep * rj / tj, ep / tj]];
            m = mul(&m, &step);
        }
        (m[1][0] / m[0][0]).norm_sqr()
    });
}

/// The textbook power `(high / low)^(2 pairs)` of a quarter-wave mirror overflows.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_bragg_power() {
    replay_textbook::<f64>("bragg_reflectance", |_, a| {
        let pairs = i32::try_from(common::count(a[2])).unwrap();
        let y = (a[0] / a[1]).powi(2 * pairs) * a[4];
        ((a[3] - y) / (a[3] + y)).powi(2)
    });
}

/// The textbook modulus `sqrt(re^2 + im^2)` underflows in f32 for `r_p = 1e-25`.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_psi_in_f32() {
    replay_textbook::<f32>("ellipsometric_angles", |v, a| {
        let mp = (a[0] * a[0] + a[1] * a[1]).sqrt();
        let ms = (a[2] * a[2] + a[3] * a[3]).sqrt();
        if v == "psi" {
            (mp / ms).atan()
        } else {
            (a[1] * a[2] - a[0] * a[3]).atan2(a[0] * a[2] + a[1] * a[3])
        }
    });
}

/// The textbook `asin(|high - low| / (high + low))` loses the band width near a ratio of 1.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_bandwidth_in_f32() {
    replay_textbook::<f32>("bragg_bandwidth", |_, a| {
        4.0 / core::f32::consts::PI * ((a[0] - a[1]).abs() / (a[0] + a[1])).asin()
    });
}

/// The textbook `116 f(Y / Yn) - 16` cancels for a very dark colour.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_lightness() {
    replay_textbook::<f64>("cielab", |v, a| {
        let f = |t: f64| {
            if t > 216.0 / 24389.0 {
                t.cbrt()
            } else {
                t * 841.0 / 108.0 + 4.0 / 29.0
            }
        };
        let (fx, fy, fz) = (f(a[0] / a[3]), f(a[1] / a[4]), f(a[2] / a[5]));
        match v {
            "l" => 116.0 * fy - 16.0,
            "a" => 500.0 * (fx - fy),
            _ => 200.0 * (fy - fz),
        }
    });
}

/// The variant texts of the fixture name what the helpers of `tests/common/` expect.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v) = (t.col("function"), t.col("variant"));
    let z = Complex::new(1.0_f64, 2.0);
    for r in &t.rows {
        let (name, variant) = (r[f].as_str(), r[v].as_str());
        let polarized = name.contains("fresnel")
            || name.starts_with("interface")
            || name.starts_with("film")
            || name.starts_with("stack")
            || name.starts_with("slab");
        if polarized {
            let _ = common::pol(variant);
        }
        match variant {
            "re" | "im" | "s.re" | "s.im" | "p.re" | "p.im" => {
                assert!(common::part(variant, z) >= 1.0);
            }
            "psi" | "delta" | "x" | "y" | "z" | "l" | "a" | "b" => {
                assert!(common::element(variant, &[1.0_f64, 2.0, 3.0]) >= 1.0);
            }
            "s" | "p" | "-" => {}
            other => panic!("unknown variant {other}"),
        }
    }
}
