//! Replay of the colour data files (routes O and X) and the route P properties of the colour functions.

#[cfg(test)]
mod common;

use ricemath_thinfilm::color::{cielab, cielch, delta_e76, delta_e2000, xyz_from_cielab};
use ricemath_thinfilm::{Error, Float};

const F64: &str = include_str!("data/color2.tsv");
const F32: &str = include_str!("data/color2_f32.tsv");

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn lab3<T: Float>(a: &[T], at: usize) -> [T; 3] {
    [a[at], a[at + 1], a[at + 2]]
}

fn call<T: Float>(function: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let pick = |r: [T; 3], names: [&str; 3]| r[names.iter().position(|n| *n == variant).unwrap()];
    match function {
        "xyz_from_cielab" => {
            xyz_from_cielab(lab3(a, 0), lab3(a, 3)).map(|r| pick(r, ["x", "y", "z"]))
        }
        "cielch" => cielch(lab3(a, 0)).map(|r| pick(r, ["l", "c", "h"])),
        "delta_e76" => delta_e76(lab3(a, 0), lab3(a, 3)),
        "delta_e2000" => delta_e2000(lab3(a, 0), lab3(a, 3)),
        other => panic!("unknown function {other}"),
    }
}

/// Replays the rows of `function`; returns (rows, error rows, rows with a route X value).
fn replay<T: Float>(text: &str, function: &str) -> (usize, usize, usize) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let col = |n: &str| columns.iter().position(|c| *c == n).unwrap();
    let (cf, cv, ca, ce) = (col("function"), col("variant"), col("args"), col("error"));
    let (co, cs, ck, cx) = (col("o"), col("scale"), col("k"), col("x"));
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    let eps = T::EPSILON.to_f64();
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        if r[cf] != function {
            continue;
        }
        rows += 1;
        let a: Vec<T> = r[ca].split(';').map(|v| T::from_f64(num(v))).collect();
        let got = call(function, r[cv], &a);
        if r[ce] != "-" {
            errors += 1;
            let ok = match r[ce].strip_prefix("InvalidInput:") {
                Some(want) => {
                    matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want)
                }
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(ok, "{function} {line}: expected {}, got {got:?}", r[ce]);
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let (o, bound) = (num(r[co]), num(r[ck]) * eps * num(r[cs]));
        assert!(
            (y - o).abs() <= bound,
            "{line}: route O: got {y:e}, bound {bound:e}"
        );
        if r[cx] != "-" {
            xs += 1;
            let x = num(r[cx]);
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X: got {y:e}"
            );
        }
    }
    assert!(rows > 0, "no rows of {function}");
    (rows, errors, xs)
}

/// Both files, all 4 functions: every row passes; each function has error rows and route X rows.
#[test]
fn replay_rows() {
    for f in ["xyz_from_cielab", "cielch", "delta_e76", "delta_e2000"] {
        for (rows, errors, xs) in [replay::<f64>(F64, f), replay::<f32>(F32, f)] {
            assert!(
                rows > 30 && errors >= 4 && xs > 20,
                "{f}: {rows} {errors} {xs}"
            );
        }
        assert_eq!(replay::<f64>(F64, f).0, replay::<f32>(F32, f).0, "{f}");
    }
}

fn to32(v: [f64; 3]) -> [f32; 3] {
    v.map(<f32 as Float>::from_f64)
}

// input chosen for the test, not a reference value (white point of no found source)
const WHITE: [f64; 3] = [95.047, 100.0, 108.883];
const LABS: [[f64; 3]; 5] = [
    [50.0, 20.0, -30.0],
    [5.0, 1.0, 2.0],
    [95.0, -60.0, 70.0],
    [60.0, 0.0, 0.0],
    [30.0, 80.0, 1.0],
];

/// Route P: `cielab(xyz_from_cielab(lab, w), w)` returns `lab` (absolute 1e-9 for f64, 1e-3 for f32).
#[test]
fn inverse_round_trip() {
    for lab in LABS {
        let xyz = xyz_from_cielab(lab, WHITE).unwrap();
        let back = cielab(xyz, WHITE).unwrap();
        for i in 0..3 {
            assert!((back[i] - lab[i]).abs() <= 1e-9, "{lab:?} {back:?}");
        }
        let w32 = to32(WHITE);
        let l32 = to32(lab);
        let back32 = cielab(xyz_from_cielab(l32, w32).unwrap(), w32).unwrap();
        for i in 0..3 {
            assert!(
                (f64::from(back32[i]) - lab[i]).abs() <= 1e-3,
                "{lab:?} {back32:?}"
            );
        }
    }
}

/// Route P: differences are symmetric, 0 for equal colours, and `delta_e76` of `lab` and the
/// origin is the vector length; f32 stays near f64.
#[test]
fn differences_symmetric_zero_and_f32() {
    for (i, a) in LABS.iter().enumerate() {
        for b in &LABS[i..] {
            let (d76, d2000) = (delta_e76(*a, *b).unwrap(), delta_e2000(*a, *b).unwrap());
            let (r76, r2000) = (delta_e76(*b, *a).unwrap(), delta_e2000(*b, *a).unwrap());
            assert!((d76 - r76).abs() <= 1e-12 * d76.max(1.0), "{a:?} {b:?}");
            assert!(
                (d2000 - r2000).abs() <= 1e-9 * d2000.max(1.0),
                "{a:?} {b:?}"
            );
            let (a32, b32) = (to32(*a), to32(*b));
            let near = |x: f32, y: f64| (f64::from(x) - y).abs() <= 1e-3 * y.max(1.0);
            assert!(near(delta_e76(a32, b32).unwrap(), d76), "{a:?} {b:?}");
            assert!(near(delta_e2000(a32, b32).unwrap(), d2000), "{a:?} {b:?}");
        }
        assert!(delta_e76(*a, *a).unwrap().abs() <= 0.0);
        assert!(delta_e2000(*a, *a).unwrap().abs() <= 0.0);
    }
    let d = delta_e76([0.0, 3.0, 4.0], [0.0; 3]).unwrap();
    assert!((d - 5.0).abs() <= 1e-12);
}

/// Route P: `LCh` has the hue in [0, 2 pi) and `C = hypot(a, b)`; hue 0 for chroma 0.
#[test]
fn lch_range() {
    for lab in LABS {
        let [l, c, h] = cielch(lab).unwrap();
        assert!((l - lab[0]).abs() <= 0.0 && (0.0..2.0 * core::f64::consts::PI).contains(&h));
        assert!((c - lab[1].hypot(lab[2])).abs() <= 1e-12);
    }
    assert!(cielch([1.0_f64, 0.0, -1.0]).unwrap()[2] > 3.0);
    assert!(cielch([1.0_f64, 0.0, 0.0]).unwrap()[2].abs() <= 0.0);
}
