# Batch benchmarks

Measured on 2026-12-14 with the release profile.
Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
The selected kernel was `avx2`. No target CPU flags were set.

Run this command from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
```

The program in `benches/batch.rs` uses the Rust test harness.
It needs no benchmark dependency. The gate skips the timing test.
The gate runs the table and README checks in the same file.

Each value below is nanoseconds per element. Lower is better.
The scalar loop calls the scalar function once per element.
The scalar batch uses `force_scalar_kernel(true)`.
The selected batch uses `force_scalar_kernel(false)`.
On a target without SIMD support, the selected batch also uses scalar code.
`delta_e76_batch` uses scalar code in both modes.

Each cell is the median of seven samples. Each sample lasts at least 25 ms.
One full call warms each path before sampling.
Inputs are finite, valid values that vary across 251 positions.
The benchmark tests both `f32` and `f64`.
It allocates the inputs and outputs before timing.
All three paths write results to output slices.
`black_box` keeps the inputs and results visible to the compiler.
The timer includes loop and clock overhead.
The sizes include both full chunks and a partial final chunk.

| Function | Type | Elements | Scalar loop | Scalar batch | Selected batch |
|---|---|---:|---:|---:|---:|
| `chromaticity_batch` | f32 | 64 | 14.522 | 16.503 | 17.399 |
| `delta_e76_batch` | f32 | 64 | 37.037 | 34.547 | 35.022 |
| `ideal_ar_index_batch` | f32 | 64 | 8.608 | 9.750 | 11.952 |
| `chromaticity_batch` | f64 | 64 | 14.002 | 11.803 | 21.350 |
| `delta_e76_batch` | f64 | 64 | 63.376 | 62.012 | 62.230 |
| `ideal_ar_index_batch` | f64 | 64 | 9.539 | 10.774 | 17.892 |
| `chromaticity_batch` | f32 | 1000 | 13.014 | 12.939 | 16.768 |
| `delta_e76_batch` | f32 | 1000 | 36.579 | 34.092 | 34.212 |
| `ideal_ar_index_batch` | f32 | 1000 | 7.803 | 9.056 | 10.494 |
| `chromaticity_batch` | f64 | 1000 | 13.142 | 10.705 | 19.996 |
| `delta_e76_batch` | f64 | 1000 | 61.339 | 59.675 | 59.553 |
| `ideal_ar_index_batch` | f64 | 1000 | 8.465 | 11.597 | 19.299 |
| `chromaticity_batch` | f32 | 100000 | 14.950 | 15.543 | 18.968 |
| `delta_e76_batch` | f32 | 100000 | 37.550 | 35.303 | 36.152 |
| `ideal_ar_index_batch` | f32 | 100000 | 8.530 | 11.030 | 12.734 |
| `chromaticity_batch` | f64 | 100000 | 16.777 | 11.692 | 25.407 |
| `delta_e76_batch` | f64 | 100000 | 66.285 | 60.508 | 61.900 |
| `ideal_ar_index_batch` | f64 | 100000 | 8.071 | 9.448 | 20.977 |

These results show no SIMD speed gain for this workload on this processor family.
The selected SIMD paths were slower than the scalar batch at every size and type.
For 100,000 `f64` elements, the selected chromaticity path took about 2.17 times as long.
The selected ideal AR index path took about 2.22 times as long.
The delta E path used the same scalar code; its timing differences show run variation.
A second run also showed slower SIMD paths and some large timing variation.
These are elapsed times from a shared environment. They are not fixed performance limits.
Measure your own workload before you enable the feature for speed.
Each batch result has the same bits as its scalar result.
