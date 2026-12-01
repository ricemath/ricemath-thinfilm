//! Replay the generated fixtures through the crate root and print a deterministic report.
use core::error::Error as StdError;
use ricemath_thinfilm::{
    Complex, Error, Float, Layer, Polarization, bragg_bandwidth, bragg_reflectance, brewster_angle,
    cascade_reflectance, cascade_transmittance, chromaticity, cielab, critical_angle,
    ellipsometric_angles, film_reflectance, film_reflection, film_transmission, film_transmittance,
    fresnel_reflection, fresnel_transmission, interface_reflectance, interface_transmittance,
    internal_transmittance, normal_index, pseudo_dielectric, quarter_wave_thickness,
    refraction_angle, slab_reflectance, slab_transmittance, stack_absorptance, stack_reflectance,
    stack_reflection, stack_transmission, stack_transmittance, tristimulus,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
};

type Checked<T> = Result<T, Box<dyn StdError>>;
fn part<T: Float>(v: &str, z: Complex<T>) -> Checked<T> {
    match v.rsplit('.').next() {
        Some("re") => Ok(z.re),
        Some("im") => Ok(z.im),
        _ => Err(format!("invalid complex variant {v}").into()),
    }
}
fn element<T: Float>(v: &str, a: &[T]) -> Checked<T> {
    let i = match v {
        "psi" | "x" | "l" => 0,
        "delta" | "y" | "a" => 1,
        "z" | "b" => 2,
        _ => return Err(format!("invalid array variant {v}").into()),
    };
    a.get(i)
        .copied()
        .ok_or_else(|| "missing array element".into())
}
fn optical<T: Float>(name: &str, v: &str, a: &[T]) -> Checked<T> {
    let p = match v.split('.').next() {
        Some("s") => Polarization::S,
        Some("p") => Polarization::P,
        _ => return Err(format!("invalid polarization {v}").into()),
    };
    match (name, a) {
        ("fresnel_reflection", &[nr, ni, mr, mi, xi]) => part(
            v,
            fresnel_reflection(p, Complex::new(nr, ni), Complex::new(mr, mi), xi)?,
        ),
        ("fresnel_transmission", &[nr, ni, mr, mi, xi]) => part(
            v,
            fresnel_transmission(p, Complex::new(nr, ni), Complex::new(mr, mi), xi)?,
        ),
        ("interface_reflectance", &[nr, ni, mr, mi, xi]) => Ok(interface_reflectance(
            p,
            Complex::new(nr, ni),
            Complex::new(mr, mi),
            xi,
        )?),
        ("interface_transmittance", &[nr, ni, mr, mi, xi]) => Ok(interface_transmittance(
            p,
            Complex::new(nr, ni),
            Complex::new(mr, mi),
            xi,
        )?),
        (
            "film_reflection" | "film_transmission" | "film_reflectance" | "film_transmittance",
            &[ambient, nr, ni, d, sr, si, wave, angle],
        ) => {
            let layer = Layer::new(Complex::new(nr, ni), d);
            let substrate = Complex::new(sr, si);
            match name {
                "film_reflection" => part(
                    v,
                    film_reflection(p, ambient, layer, substrate, wave, angle)?,
                ),
                "film_transmission" => part(
                    v,
                    film_transmission(p, ambient, layer, substrate, wave, angle)?,
                ),
                "film_reflectance" => {
                    Ok(film_reflectance(p, ambient, layer, substrate, wave, angle)?)
                }
                _ => Ok(film_transmittance(
                    p, ambient, layer, substrate, wave, angle,
                )?),
            }
        }
        ("slab_reflectance", &[ambient, nr, ni, d, sub, wave, angle]) => Ok(slab_reflectance(
            p,
            ambient,
            Layer::new(Complex::new(nr, ni), d),
            sub,
            wave,
            angle,
        )?),
        ("slab_transmittance", &[ambient, nr, ni, d, sub, wave, angle]) => Ok(slab_transmittance(
            p,
            ambient,
            Layer::new(Complex::new(nr, ni), d),
            sub,
            wave,
            angle,
        )?),
        _ => stack_value(name, v, p, a),
    }
}
fn stack_value<T: Float>(name: &str, v: &str, p: Polarization, a: &[T]) -> Checked<T> {
    match (name, a) {
        (name, &[ambient, ref layers @ .., sr, si, wave, angle]) if name.starts_with("stack_") => {
            let layers = layers
                .chunks(3)
                .map(|a| match *a {
                    [nr, ni, d] => Ok(Layer::new(Complex::new(nr, ni), d)),
                    _ => Err("incomplete layer"),
                })
                .collect::<Result<Vec<_>, _>>()?;
            let sub = Complex::new(sr, si);
            match name {
                "stack_reflection" => {
                    part(v, stack_reflection(p, ambient, &layers, sub, wave, angle)?)
                }
                "stack_transmission" => part(
                    v,
                    stack_transmission(p, ambient, &layers, sub, wave, angle)?,
                ),
                "stack_reflectance" => {
                    Ok(stack_reflectance(p, ambient, &layers, sub, wave, angle)?)
                }
                "stack_transmittance" => {
                    Ok(stack_transmittance(p, ambient, &layers, sub, wave, angle)?)
                }
                "stack_absorptance" => {
                    Ok(stack_absorptance(p, ambient, &layers, sub, wave, angle)?)
                }
                _ => Err(format!("unknown function {name}").into()),
            }
        }
        _ => Err(format!("invalid arguments for {name}").into()),
    }
}
fn evaluate<T: Float>(name: &str, v: &str, a: &[T]) -> Checked<T> {
    match (name, a) {
        ("normal_index", &[nr, ni, xi]) => part(v, normal_index(Complex::new(nr, ni), xi)?),
        ("internal_transmittance", &[nr, ni, d, xi, wave]) => Ok(internal_transmittance(
            Layer::new(Complex::new(nr, ni), d),
            xi,
            wave,
        )?),
        ("cascade_reflectance", &[r, t, rb, tb, r2, attenuation]) => {
            Ok(cascade_reflectance(r, t, rb, tb, r2, attenuation)?)
        }
        ("cascade_transmittance", &[t, rb, r2, t2, attenuation]) => {
            Ok(cascade_transmittance(t, rb, r2, t2, attenuation)?)
        }
        ("ellipsometric_angles", &[pr, pi, sr, si]) => element(
            v,
            &ellipsometric_angles(Complex::new(pr, pi), Complex::new(sr, si))?,
        ),
        ("pseudo_dielectric", &[pr, pi, sr, si, ambient, angle]) => part(
            v,
            pseudo_dielectric(Complex::new(pr, pi), Complex::new(sr, si), ambient, angle)?,
        ),
        ("brewster_angle", &[n, m]) => Ok(brewster_angle(n, m)?),
        ("critical_angle", &[n, m]) => Ok(critical_angle(n, m)?),
        ("refraction_angle", &[n, m, angle]) => Ok(refraction_angle(n, m, angle)?),
        ("quarter_wave_thickness", &[n, wave, xi]) => Ok(quarter_wave_thickness(n, wave, xi)?),
        ("bragg_bandwidth", &[high, low]) => Ok(bragg_bandwidth(high, low)?),
        ("bragg_reflectance", &[high, low, pairs, ambient, sub]) => Ok(bragg_reflectance(
            high,
            low,
            pairs.to_f64().to_string().parse()?,
            ambient,
            sub,
        )?),
        ("chromaticity", &[x, y, z]) => element(v, &chromaticity([x, y, z])?),
        ("cielab", &[x, y, z, wx, wy, wz]) => element(v, &cielab([x, y, z], [wx, wy, wz])?),
        ("tristimulus", a) if a.len() % 4 == 0 => {
            let n = a.len() / 4;
            let (s, rest) = a.split_at(n);
            let (x, rest) = rest.split_at(n);
            let (y, z) = rest.split_at(n);
            element(v, &tristimulus(s, x, y, z)?)
        }
        _ => optical(name, v, a),
    }
}
#[derive(Default)]
struct Report {
    rows: usize,
    error_rows: usize,
    largest_o_error: f64,
    k: f64,
    x_rows: usize,
}
impl Report {
    fn record<T: Float>(&mut self, fields: &[&str]) -> Checked<()> {
        let &[name, variant, args, error, oracle, _decimal, scale, k, x] = fields else {
            return Err("expected nine fixture columns".into());
        };
        let args = if args == "-" {
            Vec::new()
        } else {
            args.split(';')
                .map(|s| Ok(T::from_f64(s.parse()?)))
                .collect::<Checked<Vec<_>>>()?
        };
        let got = evaluate(name, variant, &args);
        self.rows += 1;
        if error != "-" {
            self.error_rows += 1;
            let actual = got.as_ref().err().and_then(|e| e.downcast_ref::<Error>());
            let matches = match (error.strip_prefix("InvalidInput:"), actual) {
                (Some(want), Some(Error::InvalidInput { name, .. })) => want == *name,
                (None, Some(Error::NoValue { .. })) if error == "NoValue" => true,
                _ => false,
            };
            if !matches {
                return Err(format!("expected {error}, got {got:?}").into());
            }
            return Ok(());
        }
        let y = got?.to_f64();
        let o: f64 = oracle.parse()?;
        let scale: f64 = scale.parse()?;
        let k: f64 = k.parse()?;
        if !o.is_finite() || !scale.is_finite() || scale < 0.0 || !k.is_finite() || k <= 0.0 {
            return Err("invalid oracle, scale or bound".into());
        }
        if self.k > 0.0 && self.k.to_bits() != k.to_bits() {
            return Err("inconsistent k".into());
        }
        self.k = k;
        let unit = T::EPSILON.to_f64() * scale;
        let error = (y - o).abs();
        if !y.is_finite() || error > k * unit {
            return Err(format!("route O: got {y:e}, oracle {o:e}, bound {:e}", k * unit).into());
        }
        if unit > 0.0 {
            self.largest_o_error = self.largest_o_error.max(error / unit);
        }
        if x != "-" {
            self.x_rows += 1;
            let x: f64 = x.parse()?;
            if !x.is_finite() || (y - x).abs() > k * unit + (x - o).abs() {
                return Err("route X bound exceeded".into());
            }
        }
        Ok(())
    }

    fn json(&self) -> String {
        format!(
            "{{\"error_rows\": {}, \"k\": {:.0}, \"largest_o_error\": {:.3}, \"rows\": {}, \"x_rows\": {}}}",
            self.error_rows, self.k, self.largest_o_error, self.rows, self.x_rows
        )
    }
}
fn replay<T: Float>(file: &str) -> Checked<BTreeMap<String, Report>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file);
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some("function\tvariant\targs\terror\to\to_dec\tscale\tk\tx") {
        return Err(format!("{file}: invalid header").into());
    }
    let mut reports = BTreeMap::<String, Report>::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields.first().ok_or("missing function")?;
        reports
            .entry((*name).to_owned())
            .or_default()
            .record::<T>(&fields)
            .map_err(|e| format!("{file}: {line}\n{e}"))?;
    }
    if reports.len() != 30
        || reports
            .values()
            .any(|r| r.rows <= r.error_rows || r.k <= 0.0)
    {
        return Err(format!("{file}: expected 30 functions with value rows").into());
    }
    Ok(reports)
}
fn main() -> Checked<()> {
    let f32 = replay::<f32>("values_f32.tsv")?;
    let f64 = replay::<f64>("values.tsv")?;
    if !f32.keys().eq(f64.keys()) {
        return Err("function sets differ".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{{")?;
    for (i, (name, large)) in f64.iter().enumerate() {
        let small = f32.get(name).ok_or("missing f32 function")?;
        let comma = if i + 1 == f64.len() { "" } else { "," };
        writeln!(
            out,
            "  \"{name}\": {{\"f32\": {}, \"f64\": {}}}{comma}",
            small.json(),
            large.json()
        )?;
    }
    writeln!(out, "}}")?;
    out.flush()?;
    Ok(())
}
