//! Analytic real-component derivatives of passive optical interfaces.
use super::{
    ComplexPropagated, ComplexUncertain, Measured, Propagated, Uncertain, UncertainError, Warning,
    deviation, factor, limits, output, unavailable, warn,
};
use crate::{Complex, Float, Polarization};

#[derive(Clone, Copy)]
enum Kind {
    Normal,
    Reflection,
    Transmission,
    Reflectance,
    Transmittance,
    Rough,
    Debye,
    RoughT,
    RoughR,
}

fn root_derivative(
    n: Complex<f64>,
    q: Complex<f64>,
    xi: f64,
    dn: Complex<f64>,
    dx: f64,
) -> Complex<f64> {
    let top = n * dn - Complex::real(xi * dx);
    if top.re.abs() + top.im.abs() <= 0.0 {
        return Complex::real(0.0);
    }
    if q.abs() <= 0.0 {
        return Complex::new(f64::NAN, f64::NAN);
    }
    top / q
}
fn flux_derivative(
    p: Polarization,
    n: Complex<f64>,
    q: Complex<f64>,
    dn: Complex<f64>,
    dq: Complex<f64>,
) -> f64 {
    match p {
        Polarization::S => dq.re,
        Polarization::P => {
            (((dn * q.conj() + n * dq.conj()) * n.conj() - (n * q.conj()) * dn.conj())
                / (n.conj() * n.conj()))
            .re
        }
    }
}
// Roughness phase scale and its slope; unit(5) and unit(6) seed wavelength and roughness.
fn roughness_scale(roughness: f64, wavelength: f64, dwl: f64, drough: f64) -> (f64, f64) {
    let scale = 2.0 * core::f64::consts::PI * roughness / wavelength;
    let dscale = 2.0
        * core::f64::consts::PI
        * (drough / wavelength - (roughness / wavelength) * dwl / wavelength);
    (scale, dscale)
}
type Side = (Complex<f64>, Complex<f64>, Complex<f64>, Complex<f64>);
// Slope of the transmittance: incident and transmitted (n, q, dn, dq), then (t, dt).
fn transmittance_slope(
    p: Polarization,
    i: Side,
    t_side: Side,
    td: (Complex<f64>, Complex<f64>),
) -> Complex<f64> {
    let ((ni, qi, dni, dqi), (nt, qt, dnt, dqt), (t, dt)) = (i, t_side, td);
    let fi = crate::interface::flux(p, ni, qi);
    let ft = crate::interface::flux(p, nt, qt);
    let dfi = flux_derivative(p, ni, qi, dni, dqi);
    let dft = flux_derivative(p, nt, qt, dnt, dqt);
    Complex::real(
        2.0 * (t.conj() * dt).re * (ft / fi) + t.norm_sqr() * (dft / fi - (ft / fi) * (dfi / fi)),
    )
}
// Differentiate the mathematical coefficients, never the floating-point implementation's branches.
fn slope(kind: Kind, p: Polarization, v: [f64; 7], j: usize) -> Complex<f64> {
    let [nr, nk, tr, tk, xi, wavelength, roughness] = v;
    let ni = Complex::new(nr, nk);
    let nt = Complex::new(tr, tk);
    let unit = |k| if j == k { 1.0 } else { 0.0 };
    let dni = Complex::new(unit(0), unit(1));
    let dnt = Complex::new(unit(2), unit(3));
    let qi = crate::interface::q_of(ni, xi);
    let qt = crate::interface::q_of(nt, xi);
    let dqi = root_derivative(ni, qi, xi, dni, unit(4));
    if matches!(kind, Kind::Normal) {
        return dqi;
    }
    let dqt = root_derivative(nt, qt, xi, dnt, unit(4));
    let (u, du, z, dz, numerator, dnumerator) = match p {
        Polarization::S => (qi, dqi, qt, dqt, qi.scale(2.0), dqi.scale(2.0)),
        Polarization::P => (
            (nt * nt) * qi,
            (nt * dnt * qi).scale(2.0) + (nt * nt) * dqi,
            (ni * ni) * qt,
            (ni * dni * qt).scale(2.0) + (ni * ni) * dqt,
            (ni * nt * qi).scale(2.0),
            ((dni * nt + ni * dnt) * qi + ni * nt * dqi).scale(2.0),
        ),
    };
    let den = u + z;
    let denominator_slope = du + dz;
    let r = (u - z) / den;
    let dr = ((du - dz) - r * denominator_slope) / den;
    let t = numerator / den;
    let dt = (dnumerator - t * denominator_slope) / den;
    match kind {
        Kind::Reflection => dr,
        Kind::Transmission => dt,
        Kind::Reflectance => Complex::real(2.0 * (r.conj() * dr).re),
        Kind::Transmittance => {
            transmittance_slope(p, (ni, qi, dni, dqi), (nt, qt, dnt, dqt), (t, dt))
        }
        Kind::RoughT => {
            let (scale, dscale) = roughness_scale(roughness, wavelength, unit(5), unit(6));
            let diff = qi - qt;
            let slope_diff = dqi - dqt;
            let exponent = (diff * diff).scale(0.5 * scale * scale);
            let dexponent =
                (diff * slope_diff).scale(scale * scale) + (diff * diff).scale(scale * dscale);
            let e = Complex::new(exponent.im, -exponent.re).cis();
            (dt + t * dexponent) * e
        }
        Kind::RoughR => {
            let product = qi * qt;
            let (scale, dscale) = roughness_scale(roughness, wavelength, unit(5), unit(6));
            let exponent = product.scale(-2.0 * scale * scale);
            let dexponent = (dqi * qt + qi * dqt).scale(-2.0 * scale * scale)
                + product.scale(-4.0 * scale * dscale);
            let e = Complex::new(exponent.im, -exponent.re).cis();
            let z = r * e;
            let dz = (dr + r * dexponent) * e;
            Complex::real(2.0 * (z.conj() * dz).re)
        }
        Kind::Rough | Kind::Debye => {
            let product = if matches!(kind, Kind::Rough) {
                qi * qt
            } else {
                qi * qi
            };
            let dproduct = if matches!(kind, Kind::Rough) {
                dqi * qt + qi * dqt
            } else {
                (qi * dqi).scale(2.0)
            };
            let (scale, dscale) = roughness_scale(roughness, wavelength, unit(5), unit(6));
            let exponent = product.scale(-2.0 * scale * scale);
            let dexponent =
                dproduct.scale(-2.0 * scale * scale) + product.scale(-4.0 * scale * dscale);
            let e = Complex::new(exponent.im, -exponent.re).cis();
            (dr + r * dexponent) * e
        }
        Kind::Normal => dqi,
    }
}

fn warning<T: Float, const N: usize>(
    kind: Kind,
    v: [T; N],
    u: [T; N],
    l: &[[f64; N]; N],
) -> Option<Warning> {
    let names = names::<N>(kind);
    let mut w = limits(v, u, names, None);
    let xi_pos = if matches!(kind, Kind::Normal) { 2 } else { 4 };
    let xi = v.get(xi_pos).copied().unwrap_or(T::ZERO).to_f64();
    for (n_pos, k_pos, name) in [
        (0, 1, "index/tangential_index"),
        (2, 3, "transmitted/tangential_index"),
    ] {
        if matches!(kind, Kind::Normal) && n_pos > 0 {
            break;
        }
        let n = v.get(n_pos).copied().unwrap_or(T::ONE).to_f64();
        let k = v.get(k_pos).copied().unwrap_or(T::ZERO).to_f64();
        let gap = core::array::from_fn(|i| {
            if i == n_pos {
                1.0
            } else if i == xi_pos {
                -1.0
            } else {
                0.0
            }
        });
        if k <= 2.0 * u.get(k_pos).copied().unwrap_or(T::ZERO).to_f64()
            && (n - xi).abs() <= 2.0 * deviation(gap, u, l)
            && u.iter().any(|sd| *sd > T::ZERO)
        {
            w = w.or(Some(warn(name)));
        }
    }
    w
}
fn names<const N: usize>(kind: Kind) -> [&'static str; N] {
    core::array::from_fn(|i| {
        if matches!(kind, Kind::Normal) {
            match i {
                0 => "index.re",
                1 => "index.im",
                _ => "tangential_index",
            }
        } else {
            match i {
                0 => "incident.re",
                1 => "incident.im",
                2 => "transmitted.re",
                3 => "transmitted.im",
                4 => "tangential_index",
                5 => "wavelength",
                _ => "roughness",
            }
        }
    })
}
fn run<T: Float, const N: usize>(
    kind: Kind,
    p: Polarization,
    v: [T; N],
    u: [T; N],
    r: Option<[[T; N]; N]>,
    nominal: Complex<T>,
    full: bool,
) -> Result<ComplexPropagated<T, N>, UncertainError> {
    let l = factor(u, r, names(kind))?;
    let get = |i, default| v.get(i).copied().map_or(default, Float::to_f64);
    let vv = if matches!(kind, Kind::Normal) {
        [get(0, 1.0), get(1, 0.0), 1.0, 0.0, get(2, 0.0), 1.0, 0.0]
    } else {
        core::array::from_fn(|i| get(i, if i == 5 { 1.0 } else { 0.0 }))
    };
    let g: [Complex<f64>; N] = core::array::from_fn(|i| {
        slope(
            kind,
            p,
            vv,
            if matches!(kind, Kind::Normal) && i == 2 {
                4
            } else {
                i
            },
        )
    });
    let xi_pos = if matches!(kind, Kind::Normal) { 2 } else { 4 };
    for (n_pos, k_pos) in [(0, 1), (2, 3)] {
        if matches!(kind, Kind::Normal) && n_pos > 0 {
            break;
        }
        if get(xi_pos, 0.0) <= 0.0 && u.get(xi_pos).copied().unwrap_or(T::ZERO) <= T::ZERO {
            continue;
        }
        let gap_gradient = core::array::from_fn(|i| {
            if i == n_pos {
                1.0
            } else if i == xi_pos {
                -1.0
            } else {
                0.0
            }
        });
        let gap_sd = deviation(gap_gradient, u, &l);
        let k_sd = u.get(k_pos).copied().unwrap_or(T::ZERO).to_f64();
        let distance = get(n_pos, 1.0) - get(xi_pos, 0.0);
        if (gap_sd > 0.0 || k_sd > 0.0)
            && distance.abs() <= 2.0 * gap_sd
            && get(k_pos, 0.0) <= 2.0 * k_sd
        {
            return Err(unavailable(if n_pos == 0 {
                "incident/index and tangential_index have a direction-dependent derivative"
            } else {
                "transmitted and tangential_index have a direction-dependent derivative"
            })
            .into());
        }
    }
    let w = warning(kind, v, u, &l);
    let result = ComplexPropagated {
        re: output(nominal.re, g.map(|z| z.re), u, &l, w, (full, names(kind))),
        im: output(nominal.im, g.map(|z| z.im), u, &l, w, (full, names(kind))),
    };
    if result.re.is_err() && result.im.is_err() {
        return Err(unavailable("index/tangential_index has no finite single derivative").into());
    }
    Ok(result)
}
/// Normal index with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: index.re, index.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::normal_index`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = normal_index_u(Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::normal_index`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#normal_index_u`.
pub fn normal_index_u<T: Float>(
    index: Complex<Measured<T>>,
    tangential_index: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let values = [index.re.value(), index.im.value(), tangential_index.value()];
    let std_dev = [
        index.re.std_dev(),
        index.im.std_dev(),
        tangential_index.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, xi] = values;
    let nominal = crate::interface::normal_index(Complex::new(nr, nk), xi)?;
    let result = run(
        Kind::Normal,
        Polarization::S,
        values,
        std_dev,
        correlation,
        nominal,
        false,
    )?;
    Ok(ComplexUncertain {
        re: result.re.map(|x| x.output),
        im: result.im.map(|x| x.output),
    })
}
/// Normal index with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: index.re, index.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::normal_index`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = normal_index_propagate([1.5_f64, 0.1, 0.3], [0.001; 3], None).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::normal_index`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#normal_index_propagate`.
pub fn normal_index_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<ComplexPropagated<T, 3>, UncertainError> {
    let [nr, nk, xi] = values;
    let nominal = crate::interface::normal_index(Complex::new(nr, nk), xi)?;
    let result = run(
        Kind::Normal,
        Polarization::S,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )?;
    Ok(result)
}
/// Fresnel reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::fresnel_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = fresnel_reflection_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::fresnel_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#fresnel_reflection_u`.
pub fn fresnel_reflection_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::fresnel_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Reflection,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        false,
    )?;
    Ok(ComplexUncertain {
        re: result.re.map(|x| x.output),
        im: result.im.map(|x| x.output),
    })
}
/// Fresnel reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::fresnel_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = fresnel_reflection_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3], [0.001; 5], None).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::fresnel_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#fresnel_reflection_propagate`.
pub fn fresnel_reflection_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<ComplexPropagated<T, 5>, UncertainError> {
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::fresnel_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Reflection,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )?;
    Ok(result)
}
/// Fresnel transmission with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::fresnel_transmission`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = fresnel_transmission_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#fresnel_transmission_u`.
pub fn fresnel_transmission_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::fresnel_transmission(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Transmission,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        false,
    )?;
    Ok(ComplexUncertain {
        re: result.re.map(|x| x.output),
        im: result.im.map(|x| x.output),
    })
}
/// Fresnel transmission with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::fresnel_transmission`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = fresnel_transmission_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3], [0.001; 5], None).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::fresnel_transmission`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#fresnel_transmission_propagate`.
pub fn fresnel_transmission_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<ComplexPropagated<T, 5>, UncertainError> {
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::fresnel_transmission(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Transmission,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )?;
    Ok(result)
}
/// Interface reflectance with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::interface_reflectance`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = interface_reflectance_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3)).unwrap();
/// assert!(result.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::interface_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#interface_reflectance_u`.
pub fn interface_reflectance_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::interface_reflectance(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Reflectance,
        polarization,
        values,
        std_dev,
        correlation,
        Complex::real(nominal),
        false,
    )?;
    Ok(result.re?.output)
}
/// Interface reflectance with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::interface_reflectance`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = interface_reflectance_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3], [0.001; 5], None).unwrap();
/// assert!(result.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::interface_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#interface_reflectance_propagate`.
pub fn interface_reflectance_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::interface_reflectance(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Reflectance,
        polarization,
        values,
        std_dev,
        correlation,
        Complex::real(nominal),
        true,
    )?;
    Ok(result.re?)
}
/// Interface transmittance with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::interface_transmittance`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = interface_transmittance_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3)).unwrap();
/// assert!(result.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::interface_transmittance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#interface_transmittance_u`.
pub fn interface_transmittance_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::interface_transmittance(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Transmittance,
        polarization,
        values,
        std_dev,
        correlation,
        Complex::real(nominal),
        false,
    )?;
    Ok(result.re?.output)
}
/// Interface transmittance with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`.
/// Nominal units and ranges match [`crate::interface::interface_transmittance`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = interface_transmittance_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3], [0.001; 5], None).unwrap();
/// assert!(result.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::interface_transmittance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#interface_transmittance_propagate`.
pub fn interface_transmittance_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [nr, nk, tr, tk, xi] = values;
    let nominal = crate::interface::interface_transmittance(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
    )?;
    let result = run(
        Kind::Transmittance,
        polarization,
        values,
        std_dev,
        correlation,
        Complex::real(nominal),
        true,
    )?;
    Ok(result.re?)
}
/// Rough reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::rough_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = rough_reflection_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3), Measured::exact(550.0), Measured::exact(2.0)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::rough_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#rough_reflection_u`.
pub fn rough_reflection_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
    wavelength: Measured<T>,
    roughness: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
        wavelength.value(),
        roughness.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
        wavelength.std_dev(),
        roughness.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi, wavelength, roughness] = values;
    let nominal = crate::interface::rough_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wavelength,
        roughness,
    )?;
    let result = run(
        Kind::Rough,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        false,
    )?;
    Ok(ComplexUncertain {
        re: result.re.map(|x| x.output),
        im: result.im.map(|x| x.output),
    })
}
/// Rough reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::rough_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = rough_reflection_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3, 550.0, 2.0], [0.001; 7], None).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::rough_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#rough_reflection_propagate`.
pub fn rough_reflection_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<ComplexPropagated<T, 7>, UncertainError> {
    let [nr, nk, tr, tk, xi, wavelength, roughness] = values;
    let nominal = crate::interface::rough_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wavelength,
        roughness,
    )?;
    let result = run(
        Kind::Rough,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )?;
    Ok(result)
}
/// Debye waller reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::debye_waller_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = debye_waller_reflection_u(Polarization::S, Complex::new_u(Measured::exact(1.0_f64), Measured::exact(0.01)), Complex::new_u(Measured::exact(1.5_f64), Measured::exact(0.1)), Measured::exact(0.3), Measured::exact(550.0), Measured::exact(2.0)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::debye_waller_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#debye_waller_reflection_u`.
pub fn debye_waller_reflection_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
    wavelength: Measured<T>,
    roughness: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let values = [
        incident.re.value(),
        incident.im.value(),
        transmitted.re.value(),
        transmitted.im.value(),
        tangential_index.value(),
        wavelength.value(),
        roughness.value(),
    ];
    let std_dev = [
        incident.re.std_dev(),
        incident.im.std_dev(),
        transmitted.re.std_dev(),
        transmitted.im.std_dev(),
        tangential_index.std_dev(),
        wavelength.std_dev(),
        roughness.std_dev(),
    ];
    let correlation = None;
    let [nr, nk, tr, tk, xi, wavelength, roughness] = values;
    let nominal = crate::interface::debye_waller_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wavelength,
        roughness,
    )?;
    let result = run(
        Kind::Debye,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        false,
    )?;
    Ok(ComplexUncertain {
        re: result.re.map(|x| x.output),
        im: result.im.map(|x| x.output),
    })
}
/// Debye waller reflection with analytic uncertainty propagation.
/// # Usage
/// Real input components follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::debye_waller_reflection`].
/// The propagate form accepts an optional positive semidefinite correlation matrix.
/// Complex outputs report real and imaginary component availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let result = debye_waller_reflection_propagate(Polarization::S, [1.0_f64, 0.01, 1.5, 0.1, 0.3, 550.0, 2.0], [0.001; 7], None).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::debye_waller_reflection`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#debye_waller_reflection_propagate`.
pub fn debye_waller_reflection_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<ComplexPropagated<T, 7>, UncertainError> {
    let [nr, nk, tr, tk, xi, wavelength, roughness] = values;
    let nominal = crate::interface::debye_waller_reflection(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wavelength,
        roughness,
    )?;
    let result = run(
        Kind::Debye,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )?;
    Ok(result)
}

/// Rough transmission with analytic uncertainty propagation.
/// # Usage
/// Measured inputs follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::rough_transmission`].
/// Real and imaginary components report availability independently.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let m = |x| Measured::exact(x);
/// let result = rough_transmission_u(Polarization::S, Complex::new_u(m(1.0_f64), m(0.0)), Complex::new_u(m(1.5), m(0.0)), m(0.3), m(550.0), m(2.0)).unwrap();
/// assert!(result.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::rough_transmission`].
///
/// # References
///
/// Same method as `rough_transmission_propagate`.
pub fn rough_transmission_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
    wavelength: Measured<T>,
    roughness: Measured<T>,
) -> Result<ComplexUncertain<T>, UncertainError> {
    let (v, u) = rough_arrays(
        incident,
        transmitted,
        tangential_index,
        wavelength,
        roughness,
    );
    let r = rough_transmission_propagate(polarization, v, u, None)?;
    Ok(ComplexUncertain {
        re: r.re.map(|x| x.output),
        im: r.im.map(|x| x.output),
    })
}
/// Rough transmission with analytic uncertainty propagation and full gradients.
/// # Usage
/// Real input components follow the plain signature; the matrix is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or all-unavailable outputs.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Polarization, uncertain::*};
/// let r = rough_transmission_propagate(Polarization::S, [1.0_f64, 0.0, 1.5, 0.0, 0.3, 550.0, 2.0], [0.001; 7], None).unwrap();
/// assert!(r.re.is_ok());
/// ```
/// # See also
/// [`crate::interface::rough_transmission`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#rough_transmission_propagate`.
pub fn rough_transmission_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<ComplexPropagated<T, 7>, UncertainError> {
    let [nr, nk, tr, tk, xi, wl, sg] = values;
    let nominal = crate::interface::rough_transmission(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wl,
        sg,
    )?;
    run(
        Kind::RoughT,
        polarization,
        values,
        std_dev,
        correlation,
        nominal,
        true,
    )
}
/// Rough interface reflectance with analytic uncertainty propagation.
/// # Usage
/// Measured inputs follow the plain signature: incident.re, incident.im, transmitted.re, transmitted.im, `tangential_index`, wavelength, roughness.
/// Nominal units and ranges match [`crate::interface::rough_interface_reflectance`].
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, or an unavailable output.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Complex, Polarization, uncertain::*};
/// let m = |x| Measured::exact(x);
/// let result = rough_interface_reflectance_u(Polarization::S, Complex::new_u(m(1.0_f64), m(0.0)), Complex::new_u(m(1.5), m(0.0)), m(0.3), m(550.0), m(2.0)).unwrap();
/// assert!(result.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::rough_interface_reflectance`].
///
/// # References
///
/// Same method as `rough_interface_reflectance_propagate`.
pub fn rough_interface_reflectance_u<T: Float>(
    polarization: Polarization,
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    tangential_index: Measured<T>,
    wavelength: Measured<T>,
    roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, u) = rough_arrays(
        incident,
        transmitted,
        tangential_index,
        wavelength,
        roughness,
    );
    Ok(rough_interface_reflectance_propagate(polarization, v, u, None)?.output)
}
/// Rough interface reflectance with analytic uncertainty propagation and full gradient.
/// # Usage
/// Real input components follow the plain signature; the matrix is optional.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations, or an unavailable output.
/// # Examples
/// ```
/// use ricemath_thinfilm::{Polarization, uncertain::*};
/// let r = rough_interface_reflectance_propagate(Polarization::S, [1.0_f64, 0.0, 1.5, 0.0, 0.3, 550.0, 2.0], [0.001; 7], None).unwrap();
/// assert!(r.output.std_dev >= 0.0);
/// ```
/// # See also
/// [`crate::interface::rough_interface_reflectance`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#rough_interface_reflectance_propagate`.
pub fn rough_interface_reflectance_propagate<T: Float>(
    polarization: Polarization,
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let [nr, nk, tr, tk, xi, wl, sg] = values;
    let nominal = crate::interface::rough_interface_reflectance(
        polarization,
        Complex::new(nr, nk),
        Complex::new(tr, tk),
        xi,
        wl,
        sg,
    )?;
    let result = run(
        Kind::RoughR,
        polarization,
        values,
        std_dev,
        correlation,
        Complex::real(nominal),
        true,
    )?;
    Ok(result.re?)
}
fn rough_arrays<T: Float>(
    incident: Complex<Measured<T>>,
    transmitted: Complex<Measured<T>>,
    xi: Measured<T>,
    wavelength: Measured<T>,
    roughness: Measured<T>,
) -> ([T; 7], [T; 7]) {
    (
        [
            incident.re.value(),
            incident.im.value(),
            transmitted.re.value(),
            transmitted.im.value(),
            xi.value(),
            wavelength.value(),
            roughness.value(),
        ],
        [
            incident.re.std_dev(),
            incident.im.std_dev(),
            transmitted.re.std_dev(),
            transmitted.im.std_dev(),
            xi.std_dev(),
            wavelength.std_dev(),
            roughness.std_dev(),
        ],
    )
}
