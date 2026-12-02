//! Concurrent fixture replay checks that every caller owns its output and error details.
#[cfg(test)]
mod tests {
    use ricemath_thinfilm::Float;
    use ricemath_thinfilm_capi::{
        self as c, RmThinfilmComplex as Complex, RmThinfilmErrorDetail as Detail, RmThinfilmLayer,
    };

    fn detail(fill: u8) -> Detail {
        Detail {
            code: i32::from(fill),
            set: u32::from(fill),
            expected: u64::from(fill),
            found: u64::from(fill),
            index: u64::from(fill),
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [core::ffi::c_char::from_ne_bytes([fill]); 32],
            reason: [core::ffi::c_char::from_ne_bytes([fill]); 128],
        }
    }
    fn same_detail(a: &Detail, b: &Detail) -> bool {
        a == b
            && [a.expected_value.to_bits(), a.found_value.to_bits()]
                == [b.expected_value.to_bits(), b.found_value.to_bits()]
    }

    struct Row<T> {
        function: &'static str,
        variant: &'static str,
        values: Vec<T>,
        error: &'static str,
    }
    macro_rules! suite {
        ($name:ident, $t:ty, $file:literal, $marker:expr, $film:ident, $stack:ident, $bragg:ident) => {
            mod $name {
                use super::*;
                fn rows() -> Vec<Row<$t>> {
                    let mut lines = include_str!($file).lines().filter(|l| !l.starts_with('#'));
                    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                    let col = |name| columns.iter().position(|&s| s == name).unwrap();
                    let [cf, cv, ca, ce] = ["function", "variant", "args", "error"].map(col);
                    lines
                        .filter_map(|line| {
                            let row: Vec<_> = line.split('\t').collect();
                            matches!(
                                row[cf],
                                "film_reflection" | "stack_reflectance" | "bragg_reflectance"
                            )
                            .then(|| Row {
                                function: row[cf],
                                variant: row[cv],
                                error: row[ce],
                                values: row[ca]
                                    .split(';')
                                    .map(|s| <$t>::from_f64(s.parse().unwrap()))
                                    .collect(),
                            })
                        })
                        .collect()
                }
                fn run(row: &Row<$t>) -> (i32, [u64; 2], Detail) {
                    let v = &row.values;
                    let mut d = detail(73);
                    let mut output = [<$t>::from_bits($marker); 2];
                    let pol = i32::from(row.variant.starts_with('p'));
                    let code = match row.function {
                        "film_reflection" => {
                            let film = RmThinfilmLayer {
                                index: Complex { re: v[1], im: v[2] },
                                thickness: v[3],
                            };
                            let substrate = Complex { re: v[4], im: v[5] };
                            let mut out = Complex {
                                re: output[0],
                                im: output[1],
                            };
                            // SAFETY: all inputs are live aligned values and each call owns output and detail.
                            let code = unsafe {
                                c::$film(
                                    pol,
                                    v[0],
                                    &raw const film,
                                    &raw const substrate,
                                    v[6],
                                    v[7],
                                    &raw mut out,
                                    &raw mut d,
                                )
                            };
                            output = [out.re, out.im];
                            code
                        }
                        "stack_reflectance" => {
                            let end = v.len() - 4;
                            let layers: Vec<_> = v[1..end]
                                .chunks_exact(3)
                                .map(|a| RmThinfilmLayer {
                                    index: Complex { re: a[0], im: a[1] },
                                    thickness: a[2],
                                })
                                .collect();
                            let substrate = Complex {
                                re: v[end],
                                im: v[end + 1],
                            };
                            // SAFETY: the layer slice is valid even when empty; output and detail belong to this call.
                            unsafe {
                                c::$stack(
                                    pol,
                                    v[0],
                                    layers.as_ptr(),
                                    layers.len(),
                                    &raw const substrate,
                                    v[end + 2],
                                    v[end + 3],
                                    &raw mut output[0],
                                    &raw mut d,
                                )
                            }
                        }
                        "bragg_reflectance" => {
                            let pairs = v[2].to_f64().to_string().parse::<u32>().unwrap();
                            // SAFETY: output and detail are aligned, writable, and disjoint.
                            unsafe {
                                c::$bragg(
                                    v[0],
                                    v[1],
                                    pairs,
                                    v[3],
                                    v[4],
                                    &raw mut output[0],
                                    &raw mut d,
                                )
                            }
                        }
                        _ => unreachable!(),
                    };
                    let bits = output.map(|value| u64::from(value.to_bits()));
                    (code, bits, d)
                }
                #[test]
                fn independent_calls_match_single_thread() {
                    let rows = rows();
                    assert!(rows.iter().any(|r| r.error == "InvalidInput:layers"));
                    assert!(rows.iter().any(|r| r.error == "InvalidInput:ambient"));
                    let baseline: Vec<_> = rows.iter().map(run).collect();
                    for (row, result) in rows.iter().zip(&baseline) {
                        if result.0 == 0 {
                            assert!(
                                same_detail(&result.2, &detail(0)),
                                "{} success detail",
                                row.function
                            );
                        } else {
                            assert_eq!(
                                result.1,
                                [u64::from($marker); 2],
                                "{} error output",
                                row.function
                            );
                        }
                        assert_eq!(
                            result.0 & 255,
                            if row.error == "-" {
                                0
                            } else if row.error == "NoValue" {
                                2
                            } else {
                                1
                            },
                            "{} {}",
                            row.function,
                            row.error
                        );
                    }
                    std::thread::scope(|scope| {
                        for thread in 0..4 {
                            let (rows, baseline) = (&rows, &baseline);
                            scope.spawn(move || {
                                let start = thread * (rows.len() / 4);
                                for round in 0..3 {
                                    for offset in 0..rows.len() {
                                        let i = (start + offset) % rows.len();
                                        let actual = run(&rows[i]);
                                        let expected = &baseline[i];
                                        assert_eq!(
                                            actual.0, expected.0,
                                            "{} row={i} thread={thread} round={round}",
                                            rows[i].function
                                        );
                                        assert_eq!(
                                            actual.1, expected.1,
                                            "{} row={i} thread={thread} round={round}",
                                            rows[i].function
                                        );
                                        assert!(
                                            same_detail(&actual.2, &expected.2),
                                            "{} detail row={i} thread={thread} round={round}",
                                            rows[i].function
                                        );
                                    }
                                }
                            });
                        }
                    });
                    println!(
                        "{}: {} baseline rows ({} error rows, {} NoValue), {} threaded comparisons",
                        $file,
                        rows.len(),
                        rows.iter().filter(|r| r.error != "-").count(),
                        rows.iter().filter(|r| r.error == "NoValue").count(),
                        rows.len() * 12
                    );
                }
            }
        };
    }
    suite!(
        binary64,
        f64,
        "../../tests/fixtures/values.tsv",
        0x7ff4_dead_beef_0001_u64,
        rm_thinfilm_film_reflection,
        rm_thinfilm_stack_reflectance,
        rm_thinfilm_bragg_reflectance
    );
    suite!(
        binary32,
        f32,
        "../../tests/fixtures/values_f32.tsv",
        0x7fa0_beef_u32,
        rm_thinfilm_film_reflection_f32,
        rm_thinfilm_stack_reflectance_f32,
        rm_thinfilm_bragg_reflectance_f32
    );
}
