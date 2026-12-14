//! AVX2 lane kernels. Each lane does the operations of the scalar function in the same order,
//! with no fused multiply-add. A lane with a bad input or a result that is not finite is
//! given to the scalar function, so the errors are the same too.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd,
    _mm256_storeu_ps,
};

use crate::color::chromaticity as chromaticity_scalar;
use crate::error::Error;
use crate::float::Float;
use crate::quarterwave::ideal_ar_index as ideal_scalar;

/// True when the processor has AVX2.
pub(crate) fn available() -> bool {
    std::is_x86_feature_detected!("avx2")
}

macro_rules! kernels {
    ($t:ty, $w:literal, $chroma:ident, $ideal:ident, $chroma_lanes:ident, $ideal_lanes:ident,
     $load:ident, $store:ident, $add:ident, $div:ident, $mul:ident, $sqrt:ident) => {
        /// `[(x + y) + z, x / sum, y / sum]` of the lanes.
        #[target_feature(enable = "avx2")]
        unsafe fn $chroma(x: &[$t; $w], y: &[$t; $w], z: &[$t; $w]) -> [[$t; $w]; 3] {
            // SAFETY: each array has as many elements as the unaligned load reads.
            let vx = unsafe { $load(x.as_ptr()) };
            // SAFETY: as above.
            let vy = unsafe { $load(y.as_ptr()) };
            // SAFETY: as above.
            let vz = unsafe { $load(z.as_ptr()) };
            let sum = $add($add(vx, vy), vz);
            let (rx, ry) = ($div(vx, sum), $div(vy, sum));
            let mut o = [[0.0; $w]; 3];
            let [s, a, b] = &mut o;
            // SAFETY: each array has as many elements as the unaligned store writes.
            unsafe { $store(s.as_mut_ptr(), sum) };
            // SAFETY: as above.
            unsafe { $store(a.as_mut_ptr(), rx) };
            // SAFETY: as above.
            unsafe { $store(b.as_mut_ptr(), ry) };
            o
        }

        /// `sqrt(a) * sqrt(b)` of the lanes.
        #[target_feature(enable = "avx2")]
        unsafe fn $ideal(a: &[$t; $w], b: &[$t; $w]) -> [$t; $w] {
            // SAFETY: each array has as many elements as the unaligned load reads.
            let va = unsafe { $load(a.as_ptr()) };
            // SAFETY: as above.
            let vb = unsafe { $load(b.as_ptr()) };
            let mut o = [0.0; $w];
            // SAFETY: the array has as many elements as the unaligned store writes.
            unsafe { $store(o.as_mut_ptr(), $mul($sqrt(va), $sqrt(vb))) };
            o
        }

        fn $chroma_lanes<T: Float>(input: &[[T; 3]], out: &mut [Result<[T; 2], Error>]) {
            let mut rest = input.chunks_exact($w).zip(out.chunks_exact_mut($w));
            for (i, o) in rest.by_ref() {
                let col = |c: usize| -> [$t; $w] {
                    core::array::from_fn(|k| {
                        i.get(k)
                            .and_then(|l| l.get(c))
                            .map_or(0.0, |v| <$t as Float>::from_f64(v.to_f64()))
                    })
                };
                let (x, y, z) = (col(0), col(1), col(2));
                // SAFETY: the caller checked `available()`, so the processor has AVX2.
                let [_, rx, ry] = unsafe { $chroma(&x, &y, &z) };
                for (k, (l, slot)) in i.iter().zip(o.iter_mut()).enumerate() {
                    let r = rx.get(k).zip(ry.get(k));
                    *slot = match r {
                        Some((a, b))
                            if l.iter().all(|v| v.is_finite())
                                && a.is_finite()
                                && b.is_finite() =>
                        {
                            Ok([
                                T::from_f64(<$t as Float>::to_f64(*a)),
                                T::from_f64(<$t as Float>::to_f64(*b)),
                            ])
                        }
                        _ => chromaticity_scalar(*l),
                    };
                }
            }
            let done = input.len() - input.len() % $w;
            for (l, slot) in input.iter().zip(out.iter_mut()).skip(done) {
                *slot = chromaticity_scalar(*l);
            }
        }

        fn $ideal_lanes<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>]) {
            let groups = a.chunks_exact($w).zip(b.chunks_exact($w));
            for ((ia, ib), o) in groups.zip(out.chunks_exact_mut($w)) {
                let conv = |s: &[T]| -> [$t; $w] {
                    core::array::from_fn(|k| {
                        s.get(k)
                            .map_or(1.0, |v| <$t as Float>::from_f64(v.to_f64()))
                    })
                };
                // SAFETY: the caller checked `available()`, so the processor has AVX2.
                let r = unsafe { $ideal(&conv(ia), &conv(ib)) };
                for (k, ((x, y), slot)) in ia.iter().zip(ib).zip(o.iter_mut()).enumerate() {
                    *slot = match r.get(k) {
                        Some(v)
                            if *x > T::ZERO
                                && *y > T::ZERO
                                && x.is_finite()
                                && y.is_finite()
                                && v.is_finite() =>
                        {
                            Ok(T::from_f64(<$t as Float>::to_f64(*v)))
                        }
                        _ => ideal_scalar(*x, *y),
                    };
                }
            }
            let done = a.len() - a.len() % $w;
            for ((x, y), slot) in a.iter().zip(b).zip(out.iter_mut()).skip(done) {
                *slot = ideal_scalar(*x, *y);
            }
        }
    };
}

kernels!(
    f64,
    4,
    chroma4,
    ideal4,
    chroma_lanes_f64,
    ideal_lanes_f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_div_pd,
    _mm256_mul_pd,
    _mm256_sqrt_pd
);
kernels!(
    f32,
    8,
    chroma8,
    ideal8,
    chroma_lanes_f32,
    ideal_lanes_f32,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_div_ps,
    _mm256_mul_ps,
    _mm256_sqrt_ps
);

/// `chromaticity` of each lane. Uses the scalar function when the processor has no AVX2.
pub(crate) fn chromaticity_lanes<T: Float>(input: &[[T; 3]], out: &mut [Result<[T; 2], Error>]) {
    if !available() {
        for (l, slot) in input.iter().zip(out.iter_mut()) {
            *slot = chromaticity_scalar(*l);
        }
    } else if T::MANTISSA_DIGITS == 24 {
        chroma_lanes_f32(input, out);
    } else {
        chroma_lanes_f64(input, out);
    }
}

/// `ideal_ar_index` of each lane. Uses the scalar function when the processor has no AVX2.
pub(crate) fn ideal_ar_index_lanes<T: Float>(a: &[T], b: &[T], out: &mut [Result<T, Error>]) {
    if !available() {
        for ((x, y), slot) in a.iter().zip(b).zip(out.iter_mut()) {
            *slot = ideal_scalar(*x, *y);
        }
    } else if T::MANTISSA_DIGITS == 24 {
        ideal_lanes_f32(a, b, out);
    } else {
        ideal_lanes_f64(a, b, out);
    }
}
