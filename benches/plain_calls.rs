//! Dependency-free timings for three common scalar optical operations.
//!
//! Run: `nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture`

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
#[ignore = "elapsed timings are observations, not a gate threshold"]
fn time_plain_calls() {
    use core::hint::black_box;
    use ricemath_thinfilm::{
        Complex, Layer, Polarization, brewster_angle, film_reflectance, interface_reflectance,
    };
    use std::time::Instant;

    macro_rules! measure {
        ($ty:ty, $name:literal, $call:expr) => {{
            let mut samples = Vec::new();
            for _ in 0..7 {
                let start = Instant::now();
                for i in 0_u16..50_000 {
                    let x: $ty = <$ty>::from(i % 251) * 0.0001;
                    let f = $call;
                    black_box(f(black_box(x)).unwrap());
                }
                samples.push(start.elapsed().as_secs_f64() * 1e9 / 50_000.0);
            }
            samples.sort_by(f64::total_cmp);
            println!("{} {} {:.3} ns/call", $name, stringify!($ty), samples[3]);
        }};
    }
    macro_rules! run {
        ($ty:ty) => {
            measure!($ty, "brewster_angle", |x: $ty| brewster_angle(1.0 + x, 1.5));
            measure!(
                $ty,
                "interface_reflectance",
                |x: $ty| interface_reflectance(
                    Polarization::S,
                    Complex::real(1.0 + x),
                    Complex::new(1.5, 0.1),
                    0.3
                )
            );
            measure!($ty, "film_reflectance", |x: $ty| film_reflectance(
                Polarization::S,
                1.0 + x,
                Layer::new(Complex::new(2.0, 0.05), 100.0),
                Complex::real(1.5),
                550.0,
                0.3
            ));
        };
    }
    run!(f64);
    run!(f32);
}

#[test]
fn plain_benchmark_table_has_each_function_and_precision() {
    let doc = include_str!("../docs/benchmarks.md");
    assert!(doc.contains("--release --bench plain_calls -- --ignored --nocapture"));
    for name in [
        "brewster_angle",
        "interface_reflectance",
        "film_reflectance",
    ] {
        for kind in ["f64", "f32"] {
            let prefix = format!("| {name} | {kind} | ");
            let rows: Vec<_> = doc.lines().filter(|row| row.starts_with(&prefix)).collect();
            assert_eq!(rows.len(), 1, "missing or duplicate timing: {name} {kind}");
            let value: f64 = rows[0]
                .trim_end_matches('|')
                .rsplit('|')
                .next()
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            assert!(
                value.is_finite() && value > 0.0,
                "invalid timing: {name} {kind}"
            );
        }
    }
}
