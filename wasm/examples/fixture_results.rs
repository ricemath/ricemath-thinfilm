//! Native numbered-call results for every generated fixture, for language replays.
use core::error::Error;
use ricemath_thinfilm::Float;
use ricemath_thinfilm_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn Error>>;

macro_rules! files {
    ($($name:literal),*) => { [$(
        ($name, false, include_str!(concat!("../../tests/", $name, ".tsv"))),
        ($name, true, include_str!(concat!("../../tests/", $name, "_f32.tsv"))),
    )*] };
}

fn number(n: usize) -> Result<f64> {
    Ok(f64::from(u32::try_from(n)?))
}

fn range(a: &[f64], start: usize, end: usize) -> Result<&[f64]> {
    a.get(start..end)
        .ok_or_else(|| "invalid fixture layout".into())
}

fn arguments(function: u32, variant: &str, a: &[f64]) -> Result<Vec<f64>> {
    let mut wire = Vec::new();
    let polarized = matches!(function, 1..=4 | 8..=11 | 15..=16 | 24..=28 | 44..=46 | 50..=57);
    if polarized {
        wire.push(match variant.split('.').next() {
            Some("s") => 0.0,
            Some("p") => 1.0,
            _ => return Err("missing fixture polarization".into()),
        });
    }
    if matches!(function, 24..=28 | 37 | 44..=46 | 50..=53) {
        let tail = match function {
            44..=46 => 3,
            52..=53 => 5,
            _ => 4,
        };
        let end = a.len().checked_sub(tail).ok_or("short layer fixture")?;
        let layers = range(a, 1, end)?;
        if layers.len() % 3 != 0 {
            return Err("incomplete fixture layer".into());
        }
        wire.extend(range(a, 0, 1)?);
        wire.push(number(layers.len() / 3)?);
        wire.extend(layers);
        wire.extend(range(a, end, a.len())?);
        if matches!(function, 50 | 52 | 53) {
            let index = variant
                .split_once('.')
                .ok_or("missing layer index")?
                .1
                .parse()?;
            if function >= 52 {
                let depth = wire.pop().ok_or("missing depth")?;
                wire.extend([index, depth]);
            } else {
                wire.push(index);
            }
        }
    } else if function == 29 {
        if a.len() % 4 != 0 {
            return Err("incomplete spectrum fixture".into());
        }
        let n = a.len() / 4;
        for i in 0..4 {
            if i < 3 {
                wire.push(number(n)?);
            }
            wire.extend(range(a, i * n, (i + 1) * n)?);
        }
    } else {
        wire.extend(a);
    }
    Ok(wire)
}

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(";")
}

fn outcome(result: core::result::Result<(), Fault>, expected: &str) -> Result<(i32, String)> {
    match result {
        Ok(()) if expected == "-" => Ok((0, String::from("-"))),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let field: String = detail
                .field
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| char::from(c.to_ne_bytes()[0]))
                .collect();
            let agrees = match expected.strip_prefix("InvalidInput:") {
                Some(want) => detail.code & 255 == 1 && field == want,
                None => match expected {
                    "InvalidInput" => detail.code & 255 == 1,
                    "NoValue" => detail.code == 2,
                    _ => false,
                },
            };
            if !agrees {
                return Err(format!("expected {expected}, got {fault:?}").into());
            }
            Ok((
                detail.code,
                if field.is_empty() { "-".into() } else { field },
            ))
        }
        other => Err(format!("expected {expected}, got {other:?}").into()),
    }
}

fn replay<T: Float>(name: &str, text: &str, out: &mut impl Write) -> Result<usize> {
    let mut lines = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let columns: Vec<_> = lines
        .next()
        .ok_or("missing fixture header")?
        .split('\t')
        .collect();
    let mut count = 0;
    for (row, line) in lines.enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() {
            return Err(format!("{name}:{row}: wrong column count").into());
        }
        let get = |key| -> Result<&str> {
            columns
                .iter()
                .position(|c| *c == key)
                .and_then(|i| fields.get(i))
                .copied()
                .ok_or_else(|| format!("missing fixture column {key}").into())
        };
        let function = get("function")?;
        let id = u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == function.as_bytes())
                .ok_or("unknown fixture function")?,
        )?;
        let variant = if columns.contains(&"variant") {
            get("variant")?
        } else {
            "-"
        };
        let a = get("args")?
            .split(';')
            .filter(|v| *v != "-")
            .map(str::parse)
            .collect::<core::result::Result<Vec<f64>, _>>()?;
        let a = arguments(id, variant, &a)?;
        let mut results = Vec::new();
        let expected = get("error")?;
        let (status, field) = outcome(call::<T>(id, &a, &mut results), expected)
            .map_err(|e| format!("{name}:{row}: {e}"))?;
        let precision = if T::MANTISSA_DIGITS == 53 {
            "f64"
        } else {
            "f32"
        };
        writeln!(
            out,
            "R\t{precision}\t{id}\t{name}:{}:{variant}\t{}\t{}\t{status}\t{field}",
            row + 1,
            bits(&a),
            bits(&results)
        )?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    for (name, single, text) in files!(
        "fixtures/values",
        "data/ar_design",
        "data/color2",
        "data/ellips2",
        "data/fringes",
        "data/inc_stack",
        "data/layer_abs",
        "data/profile",
        "data/rough",
        "data/tir"
    ) {
        count += if single {
            replay::<f32>(name, text, &mut out)?
        } else {
            replay::<f64>(name, text, &mut out)?
        };
    }
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
