//! Batch functions: each lane has the bits or the error of the scalar function.

#[cfg(test)]
mod common;

use ricemath_thinfilm::color::delta_e76;
use ricemath_thinfilm::quarterwave::ideal_ar_index;
use ricemath_thinfilm::{
    BatchError, Error, Float, chromaticity, chromaticity_batch, delta_e76_batch,
    ideal_ar_index_batch,
};

const LANES: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn val<T: Float>(i: usize, k: usize) -> T {
    T::from_f64(0.25 + f64::from(u32::try_from(i * 7 + k * 3).unwrap()) * 0.173)
}

fn poke<T: Float>(v: &mut [T], bad: usize, which: usize) {
    if let Some(x) = v.get_mut(bad) {
        *x = T::from_f64([f64::NAN, f64::INFINITY, -1.0][which]);
    }
}

fn same<R: Copy>(a: &Result<R, Error>, b: &Result<R, Error>, bits: impl Fn(R) -> [u64; 2]) {
    match (a, b) {
        (Ok(x), Ok(y)) => assert_eq!(bits(*x), bits(*y)),
        (Err(x), Err(y)) => assert_eq!(x, y),
        _ => panic!("Ok and Err differ"),
    }
}

fn run<T: Float>() {
    for n in LANES {
        for which in 0..3 {
            let bad = n / 2;
            let mut xyz: Vec<[T; 3]> = (0..n).map(|i| [val(i, 0), val(i, 1), val(i, 2)]).collect();
            if let Some(l) = xyz.get_mut(bad) {
                poke(l, 0, which);
            }
            let mut out = vec![chromaticity([T::ONE; 3]); n];
            chromaticity_batch(&xyz, &mut out).unwrap();
            for (l, o) in xyz.iter().zip(&out) {
                let bits = |r: [T; 2]| [r[0].to_f64().to_bits(), r[1].to_f64().to_bits()];
                same(o, &chromaticity(*l), bits);
            }

            let a = xyz.clone();
            let mut b: Vec<[T; 3]> = (0..n).map(|i| [val(i, 3), val(i, 4), val(i, 5)]).collect();
            if let Some(l) = b.get_mut(bad) {
                poke(l, 1, which);
            }
            let mut out = vec![delta_e76([T::ONE; 3], [T::ONE; 3]); n];
            delta_e76_batch(&a, &b, &mut out).unwrap();
            for ((x, y), o) in a.iter().zip(&b).zip(&out) {
                let bits = |r: T| [r.to_f64().to_bits(), 0];
                same(o, &delta_e76(*x, *y), bits);
            }

            let amb: Vec<T> = (0..n).map(|i| val(i, 0)).collect();
            let mut sub: Vec<T> = (0..n).map(|i| val(i, 1)).collect();
            poke(&mut sub, bad, which);
            let mut out = vec![ideal_ar_index(T::ONE, T::ONE); n];
            ideal_ar_index_batch(&amb, &sub, &mut out).unwrap();
            for ((x, y), o) in amb.iter().zip(&sub).zip(&out) {
                let bits = |r: T| [r.to_f64().to_bits(), 0];
                same(o, &ideal_ar_index(*x, *y), bits);
            }
        }
    }
}

#[test]
fn lanes_match_scalar_f64() {
    run::<f64>();
}

#[test]
fn lanes_match_scalar_f32() {
    run::<f32>();
}

#[test]
fn wrong_lengths_return_error_and_write_nothing() {
    let sentinel = chromaticity([1.0_f64, 1.0, 1.0]);
    let xyz = [[1.0_f64, 2.0, 3.0]; 3];
    let mut out = [sentinel; 2];
    let e = chromaticity_batch(&xyz, &mut out).unwrap_err();
    assert_eq!(
        e,
        BatchError::LengthMismatch {
            expected: 3,
            actual: 2
        }
    );
    assert!(out.iter().all(|o| *o == sentinel));

    let s2 = delta_e76([1.0_f64; 3], [1.0; 3]);
    let lab = [[1.0_f64; 3]; 3];
    let mut out = [s2; 3];
    assert!(delta_e76_batch(&lab, &lab[..2], &mut out).is_err());
    assert!(delta_e76_batch(&lab, &lab, &mut out[..2]).is_err());
    let s3 = ideal_ar_index(1.0_f64, 1.0);
    let mut o3 = [s3; 3];
    assert!(ideal_ar_index_batch(&[1.0; 3], &[1.0; 2], &mut o3).is_err());
    assert!(ideal_ar_index_batch(&[1.0; 3], &[1.0; 3], &mut o3[..1]).is_err());
    assert!(out.iter().all(|o| *o == s2) && o3.iter().all(|o| *o == s3));
}

#[cfg(feature = "simd")]
#[test]
fn simd_and_forced_scalar_kernels_match_scalar() {
    use ricemath_thinfilm::batch::force_scalar_kernel;
    force_scalar_kernel(false);
    let name = ricemath_thinfilm::batch_kernel();
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    assert_eq!(name == "avx2", std::is_x86_feature_detected!("avx2"));
    #[cfg(all(target_arch = "aarch64", feature = "std"))]
    assert_eq!(name, "neon");
    assert!(matches!(name, "avx2" | "neon" | "scalar"));
    run::<f64>();
    run::<f32>();
    exceptional_lanes_match_scalar();
    force_scalar_kernel(true);
    assert_eq!(ricemath_thinfilm::batch_kernel(), "scalar");
    run::<f64>();
    run::<f32>();
    force_scalar_kernel(false);
}

// Given exceptional values in full vectors and tails, SIMD must keep scalar bits and errors.
#[test]
fn exceptional_lanes_match_scalar() {
    fn check<T: Float>() {
        let values = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
            f64::from(f32::MIN_POSITIVE),
            f64::from(f32::from_bits(1)),
            f64::from(f32::MAX),
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        let values: Vec<T> = values.into_iter().map(T::from_f64).collect();
        for &x in &values {
            for &y in &values {
                let xyz: Vec<_> = values.iter().map(|&z| [x, y, z]).collect();
                let mut out = vec![chromaticity([T::ONE; 3]); xyz.len()];
                chromaticity_batch(&xyz, &mut out).unwrap();
                for (l, o) in xyz.iter().zip(&out) {
                    same(o, &chromaticity(*l), |r| {
                        [r[0].to_f64().to_bits(), r[1].to_f64().to_bits()]
                    });
                }
            }
            let ambient = vec![x; values.len()];
            let mut out = vec![ideal_ar_index(T::ONE, T::ONE); values.len()];
            ideal_ar_index_batch(&ambient, &values, &mut out).unwrap();
            for (&y, o) in values.iter().zip(&out) {
                same(o, &ideal_ar_index(x, y), |r| [r.to_f64().to_bits(), 0]);
            }
        }
    }
    check::<f64>();
    check::<f32>();
}
