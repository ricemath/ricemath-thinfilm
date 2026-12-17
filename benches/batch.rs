//! Repeatable batch timings and checks of the published benchmark table.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

const COMMAND: &str = "nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture";
const HEADER: &str = "| Function | Type | Elements | Scalar loop | Scalar batch | Selected batch |";
const FUNCTIONS: [&str; 3] = [
    "chromaticity_batch",
    "delta_e76_batch",
    "ideal_ar_index_batch",
];
const SIZES: [u32; 3] = [64, 1_000, 100_000];

#[test]
fn document_has_three_measurements_per_function_and_repeat_command() -> std::io::Result<()> {
    // Given the document, when read, then every function, type and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains(COMMAND));
    assert!(doc.contains(HEADER));
    assert!(doc.contains("|---|---|---:|---:|---:|---:|"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * 2 * SIZES.len());
    for name in FUNCTIONS {
        for kind in ["f32", "f64"] {
            for size in SIZES {
                let prefix = format!("| `{name}` | {kind} | {size} | ");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "missing or duplicate row: {prefix}");
                let values: Vec<_> = matches[0].split('|').map(str::trim).collect();
                assert_eq!(values.len(), 8);
                for value in &values[4..7] {
                    let ns: f64 = value.parse().unwrap();
                    assert!(ns.is_finite() && ns > 0.0, "invalid timing: {value}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_feature_and_same_bits() {
    // Given the README, when read, then it shows feature use and the bit guarantee.
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("docs/benchmarks.md"));
    assert!(readme.contains("The measured SIMD paths were slower than the scalar batch paths."));
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_thinfilm::batch::force_scalar_kernel;
    use ricemath_thinfilm::color::delta_e76;
    use ricemath_thinfilm::quarterwave::ideal_ar_index;
    use ricemath_thinfilm::{
        BatchError, Float, batch_kernel, chromaticity, chromaticity_batch, delta_e76_batch,
        ideal_ar_index_batch,
    };
    use std::io::Write;
    use std::time::Instant;

    type RunResult = Result<(), Box<dyn core::error::Error>>;

    fn measure(n: u32, mut run: impl FnMut() -> Result<(), BatchError>) -> Result<f64, BatchError> {
        run()?;
        let mut samples = [0.0_f64; 7];
        for sample in &mut samples {
            let start = Instant::now();
            let mut count = 0_u32;
            loop {
                run()?;
                count += 1;
                if start.elapsed() >= Duration::from_millis(25) {
                    break;
                }
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / (f64::from(count) * f64::from(n));
        }
        samples.sort_by(f64::total_cmp);
        Ok(samples[3])
    }

    fn compare(
        name: &str,
        kind: &str,
        n: u32,
        scalar: impl FnMut() -> Result<(), BatchError>,
        mut batch: impl FnMut() -> Result<(), BatchError>,
    ) -> RunResult {
        let direct = measure(n, scalar)?;
        force_scalar_kernel(true);
        let scalar_batch = measure(n, &mut batch);
        force_scalar_kernel(false);
        let scalar_batch = scalar_batch?;
        let selected = measure(n, batch)?;
        writeln!(
            std::io::stdout(),
            "| `{name}` | {kind} | {n} | {direct:.3} | {scalar_batch:.3} | {selected:.3} |"
        )?;
        Ok(())
    }

    fn run<T: Float>(kind: &str, n: u32) -> RunResult {
        let value = |i: u32, offset: u32| T::from_f64(0.25 + f64::from((i + offset) % 251) / 127.0);
        let a: Vec<_> = (0..n)
            .map(|i| [value(i, 0), value(i, 7), value(i, 13)])
            .collect();
        let b: Vec<_> = (0..n)
            .map(|i| [value(i, 3), value(i, 9), value(i, 17)])
            .collect();
        let len = a.len();
        let mut direct = vec![chromaticity([T::ONE; 3]); len];
        let mut out = direct.clone();
        compare(
            "chromaticity_batch",
            kind,
            n,
            || {
                for (o, x) in black_box(&mut direct).iter_mut().zip(black_box(&a)) {
                    *o = chromaticity(*x);
                }
                black_box(&direct);
                Ok(())
            },
            || {
                chromaticity_batch(black_box(&a), black_box(&mut out))?;
                black_box(&out);
                Ok(())
            },
        )?;
        let mut direct = vec![delta_e76([T::ONE; 3], [T::ONE; 3]); len];
        let mut out = direct.clone();
        compare(
            "delta_e76_batch",
            kind,
            n,
            || {
                for ((o, x), y) in black_box(&mut direct)
                    .iter_mut()
                    .zip(black_box(&a))
                    .zip(black_box(&b))
                {
                    *o = delta_e76(*x, *y);
                }
                black_box(&direct);
                Ok(())
            },
            || {
                delta_e76_batch(black_box(&a), black_box(&b), black_box(&mut out))?;
                black_box(&out);
                Ok(())
            },
        )?;
        let a: Vec<_> = (0..n).map(|i| value(i, 0)).collect();
        let b: Vec<_> = (0..n).map(|i| value(i, 3)).collect();
        let mut direct = vec![ideal_ar_index(T::ONE, T::ONE); len];
        let mut out = direct.clone();
        compare(
            "ideal_ar_index_batch",
            kind,
            n,
            || {
                for ((o, x), y) in black_box(&mut direct)
                    .iter_mut()
                    .zip(black_box(&a))
                    .zip(black_box(&b))
                {
                    *o = ideal_ar_index(*x, *y);
                }
                black_box(&direct);
                Ok(())
            },
            || {
                ideal_ar_index_batch(black_box(&a), black_box(&b), black_box(&mut out))?;
                black_box(&out);
                Ok(())
            },
        )
    }

    #[test]
    #[ignore = "manual timing run; use the command in docs/benchmarks.md"]
    fn measure_batches() -> RunResult {
        force_scalar_kernel(false);
        println!("Selected kernel: {}", batch_kernel());
        println!("{}", super::HEADER);
        println!("|---|---|---:|---:|---:|---:|");
        for n in super::SIZES {
            run::<f32>("f32", n)?;
            run::<f64>("f64", n)?;
        }
        Ok(())
    }
}
