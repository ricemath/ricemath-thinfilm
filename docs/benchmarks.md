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
| `chromaticity_batch` | f32 | 64 | 19.182 | 12.482 | 16.889 |
| `delta_e76_batch` | f32 | 64 | 29.022 | 29.041 | 28.578 |
| `ideal_ar_index_batch` | f32 | 64 | 6.382 | 6.272 | 12.683 |
| `chromaticity_batch` | f64 | 64 | 16.388 | 14.931 | 21.742 |
| `delta_e76_batch` | f64 | 64 | 57.522 | 56.899 | 56.261 |
| `ideal_ar_index_batch` | f64 | 64 | 8.971 | 7.269 | 20.911 |
| `chromaticity_batch` | f32 | 1000 | 16.076 | 15.177 | 19.438 |
| `delta_e76_batch` | f32 | 1000 | 30.536 | 30.229 | 34.321 |
| `ideal_ar_index_batch` | f32 | 1000 | 8.624 | 6.411 | 13.123 |
| `chromaticity_batch` | f64 | 1000 | 14.312 | 9.475 | 19.752 |
| `delta_e76_batch` | f64 | 1000 | 50.224 | 61.248 | 63.394 |
| `ideal_ar_index_batch` | f64 | 1000 | 9.370 | 11.002 | 20.686 |
| `chromaticity_batch` | f32 | 100000 | 16.338 | 13.056 | 17.258 |
| `delta_e76_batch` | f32 | 100000 | 28.769 | 32.941 | 32.783 |
| `ideal_ar_index_batch` | f32 | 100000 | 8.236 | 8.809 | 12.560 |
| `chromaticity_batch` | f64 | 100000 | 12.923 | 12.055 | 25.433 |
| `delta_e76_batch` | f64 | 100000 | 64.472 | 68.781 | 74.539 |
| `ideal_ar_index_batch` | f64 | 100000 | 10.134 | 11.138 | 21.325 |

These results show no SIMD speed gain for this workload on this processor family.
The selected SIMD paths were slower than the scalar batch at every size and type.
For 100,000 `f64` elements, the selected chromaticity path took about 2.11 times as long.
The selected ideal AR index path took about 1.91 times as long.
The delta E path used the same scalar code; its timing differences show run variation.
A second run also showed slower SIMD paths and some large timing variation.
These are elapsed times from a shared environment. They are not fixed performance limits.
Measure your own workload before you enable the feature for speed.
Each batch result has the same bits as its scalar result.

## Plain scalar calls

Measured on 2026-12-23 from the unchanged library sources at this head, with the release
profile and no target CPU flags. Library source revision:
`17c61a2ab97bdd18d31cd0d3180a8d23f5229f72`.
No usage telemetry exists in this repository; these three
common entry points represent an angle, an interface, and a single film calculation.
Compiler: `rustc 1.100.0`.

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture
```

`benches/plain_calls.rs` needs no dependency. Each value is the median of seven samples
of 50,000 calls. Inputs vary across 251 positions; `black_box` wraps the varying input
and the successful result. All inputs are finite and valid. Each timed sample includes
loop and result-check overhead. The first sample warms the code; no sample is discarded.
Elapsed times vary with load; these observations are not performance limits.

| Plain function | Type | Nanoseconds per call |
|---|---|---:|
| brewster_angle | f64 | 19.290 |
| interface_reflectance | f64 | 18.066 |
| film_reflectance | f64 | 127.643 |
| brewster_angle | f32 | 12.930 |
| interface_reflectance | f32 | 16.946 |
| film_reflectance | f32 | 107.985 |
