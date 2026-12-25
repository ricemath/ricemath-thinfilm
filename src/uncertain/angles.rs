//! Analytic derivatives of lossless-interface angles.
use super::{
    Measured, PhasePropagated, PhaseShifts, Propagated, Uncertain, UncertainError, deviation,
    factor, limits, output, warn,
};
use crate::Float;

#[derive(Clone, Copy)]
enum Kind {
    Brewster,
    Critical,
    Refraction,
    PhaseS,
    PhaseP,
    Difference,
    Depth,
}

fn slopes(kind: Kind, v: [f64; 4]) -> [f64; 4] {
    let [a, b, angle, wavelength] = v;
    let n = b / a;
    if matches!(kind, Kind::Brewster) {
        let h = libm::hypot(a, b);
        return [-(b / h) / h, (a / h) / h, 0.0, 0.0];
    }
    if matches!(kind, Kind::Critical) {
        let h = libm::sqrt((1.0 - n) * (1.0 + n));
        return [-n / (a * h), 1.0 / (a * h), 0.0, 0.0];
    }
    let sin = libm::sin(angle);
    let cos = libm::cos(angle);
    if matches!(kind, Kind::Refraction) {
        let s = a * sin / b;
        let h = libm::sqrt((1.0 - s) * (1.0 + s));
        return [sin / (b * h), -s / (b * h), (a / b) * cos / h, 0.0];
    }
    let w = libm::sqrt(sin * sin - n * n);
    let dn = [-n / a, 1.0 / a, 0.0, 0.0];
    let mut gs = [0.0; 4];
    let mut gp = [0.0; 4];
    let mut depth = [0.0; 4];
    let y = wavelength / (2.0 * core::f64::consts::PI * a * w);
    for (i, (((slope_s, slope_p), slope_d), dn)) in gs
        .iter_mut()
        .zip(&mut gp)
        .zip(&mut depth)
        .zip(dn)
        .enumerate()
    {
        let da = if i == 2 { 1.0 } else { 0.0 };
        let dw = (sin * cos * da - n * dn) / w;
        *slope_s = -2.0 * (cos * dw + w * sin * da) / (cos * cos + w * w);
        let d = n * n * cos;
        *slope_p = -2.0 * (d * dw - w * (2.0 * n * cos * dn - n * n * sin * da)) / (d * d + w * w);
        *slope_d = -y * dw / w - if i == 0 { y / a } else { 0.0 }
            + if i == 3 {
                1.0 / (2.0 * core::f64::consts::PI * a * w)
            } else {
                0.0
            };
    }
    match kind {
        Kind::PhaseS => gs,
        Kind::PhaseP => gp,
        Kind::Difference => core::array::from_fn(|i| {
            gp.get(i).copied().unwrap_or(0.0) - gs.get(i).copied().unwrap_or(0.0)
        }),
        _ => depth,
    }
}
fn run<T: Float, const N: usize>(
    kind: Kind,
    v: [T; N],
    u: [T; N],
    r: Option<[[T; N]; N]>,
    plain: impl FnOnce([T; N]) -> Result<T, crate::Error>,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let names = core::array::from_fn(|i| match i {
        0 => "incident",
        1 => "transmitted",
        2 => "angle",
        _ => "wavelength",
    });
    let l = factor(u, r, names)?;
    let nominal = plain(v)?;
    let a = v.first().copied().unwrap_or(T::ONE).to_f64();
    let b = v.get(1).copied().unwrap_or(T::ONE).to_f64();
    let angle = v.get(2).copied().unwrap_or(T::ZERO).to_f64();
    let vv = [a, b, angle, v.get(3).copied().unwrap_or(T::ONE).to_f64()];
    let slopes = slopes(kind, vv);
    let g = core::array::from_fn(|i| slopes.get(i).copied().unwrap_or(0.0));
    let mut warning = limits(v, u, names, if N >= 3 { Some(2) } else { None });
    if !matches!(kind, Kind::Brewster) {
        let (distance, edge_gradient) = if matches!(kind, Kind::Critical) {
            (a - b, [-1.0, 1.0, 0.0, 0.0])
        } else {
            (
                b - a * libm::sin(angle),
                [-libm::sin(angle), 1.0, -a * libm::cos(angle), 0.0],
            )
        };
        let edge = core::array::from_fn(|i| edge_gradient.get(i).copied().unwrap_or(0.0));
        if distance.abs() <= 2.0 * deviation(edge, u, &l) && u.iter().any(|sd| *sd > T::ZERO) {
            warning = warning.or(Some(warn("incident sin(angle) = transmitted")));
        }
    }
    Ok(output(nominal, g, u, &l, warning, (full, names))?)
}
/// Brewster angle with independent measured inputs.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::brewster_angle`].
/// Use the propagate form to supply correlations or obtain the full gradient.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = brewster_angle_u(Measured::new(1.0_f64, 0.001).unwrap(), Measured::new(1.5, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::brewster_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#brewster_angle_u`.
pub fn brewster_angle_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Brewster,
        [incident.value(), transmitted.value()],
        [incident.std_dev(), transmitted.std_dev()],
        None,
        |[incident, transmitted]| crate::angles::brewster_angle(incident, transmitted),
        false,
    )?
    .output)
}
/// Brewster angle with the full analytic gradient.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::brewster_angle`].
/// Arrays follow plain real-input order; correlation defaults to identity.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = brewster_angle_propagate([1.0_f64, 1.5], [0.001, 0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::brewster_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#brewster_angle_propagate`.
pub fn brewster_angle_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    run(
        Kind::Brewster,
        values,
        std_dev,
        correlation,
        |[incident, transmitted]| crate::angles::brewster_angle(incident, transmitted),
        true,
    )
}
/// Critical angle with independent measured inputs.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::critical_angle`].
/// Use the propagate form to supply correlations or obtain the full gradient.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = critical_angle_u(Measured::new(1.5_f64, 0.001).unwrap(), Measured::new(1.0, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::critical_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#critical_angle_u`.
pub fn critical_angle_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Critical,
        [incident.value(), transmitted.value()],
        [incident.std_dev(), transmitted.std_dev()],
        None,
        |[incident, transmitted]| crate::angles::critical_angle(incident, transmitted),
        false,
    )?
    .output)
}
/// Critical angle with the full analytic gradient.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::critical_angle`].
/// Arrays follow plain real-input order; correlation defaults to identity.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = critical_angle_propagate([1.5_f64, 1.0], [0.001, 0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::critical_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#critical_angle_propagate`.
pub fn critical_angle_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    run(
        Kind::Critical,
        values,
        std_dev,
        correlation,
        |[incident, transmitted]| crate::angles::critical_angle(incident, transmitted),
        true,
    )
}
/// Refraction angle with independent measured inputs.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::refraction_angle`].
/// Use the propagate form to supply correlations or obtain the full gradient.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = refraction_angle_u(Measured::new(1.0_f64, 0.001).unwrap(), Measured::new(1.5, 0.001).unwrap(), Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::refraction_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#refraction_angle_u`.
pub fn refraction_angle_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Refraction,
        [incident.value(), transmitted.value(), angle.value()],
        [incident.std_dev(), transmitted.std_dev(), angle.std_dev()],
        None,
        |[incident, transmitted, angle]| {
            crate::angles::refraction_angle(incident, transmitted, angle)
        },
        false,
    )?
    .output)
}
/// Refraction angle with the full analytic gradient.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::refraction_angle`].
/// Arrays follow plain real-input order; correlation defaults to identity.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = refraction_angle_propagate([1.0_f64, 1.5, 0.3], [0.001, 0.001, 0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::refraction_angle`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#refraction_angle_propagate`.
pub fn refraction_angle_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(
        Kind::Refraction,
        values,
        std_dev,
        correlation,
        |[incident, transmitted, angle]| {
            crate::angles::refraction_angle(incident, transmitted, angle)
        },
        true,
    )
}
/// Tir phase difference with independent measured inputs.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::tir_phase_difference`].
/// Use the propagate form to supply correlations or obtain the full gradient.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = tir_phase_difference_u(Measured::new(1.5_f64, 0.001).unwrap(), Measured::new(1.0, 0.001).unwrap(), Measured::new(1.0, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::tir_phase_difference`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#tir_phase_difference_u`.
pub fn tir_phase_difference_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Difference,
        [incident.value(), transmitted.value(), angle.value()],
        [incident.std_dev(), transmitted.std_dev(), angle.std_dev()],
        None,
        |[incident, transmitted, angle]| {
            crate::angles::tir_phase_difference(incident, transmitted, angle)
        },
        false,
    )?
    .output)
}
/// Tir phase difference with the full analytic gradient.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::tir_phase_difference`].
/// Arrays follow plain real-input order; correlation defaults to identity.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = tir_phase_difference_propagate([1.5_f64, 1.0, 1.0], [0.001, 0.001, 0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::tir_phase_difference`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#tir_phase_difference_propagate`.
pub fn tir_phase_difference_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    run(
        Kind::Difference,
        values,
        std_dev,
        correlation,
        |[incident, transmitted, angle]| {
            crate::angles::tir_phase_difference(incident, transmitted, angle)
        },
        true,
    )
}
/// Penetration depth with independent measured inputs.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::penetration_depth`].
/// Use the propagate form to supply correlations or obtain the full gradient.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = penetration_depth_u(Measured::new(1.5_f64, 0.001).unwrap(), Measured::new(1.0, 0.001).unwrap(), Measured::new(1.0, 0.001).unwrap(), Measured::new(550.0, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::penetration_depth`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#penetration_depth_u`.
pub fn penetration_depth_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
    angle: Measured<T>,
    wavelength: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(run(
        Kind::Depth,
        [
            incident.value(),
            transmitted.value(),
            angle.value(),
            wavelength.value(),
        ],
        [
            incident.std_dev(),
            transmitted.std_dev(),
            angle.std_dev(),
            wavelength.std_dev(),
        ],
        None,
        |[incident, transmitted, angle, wavelength]| {
            crate::angles::penetration_depth(incident, transmitted, angle, wavelength)
        },
        false,
    )?
    .output)
}
/// Penetration depth with the full analytic gradient.
/// # Usage
/// Inputs have the units and nominal ranges of [`crate::angles::penetration_depth`].
/// Arrays follow plain real-input order; correlation defaults to identity.
/// A two-standard-deviation interval reaching a domain edge produces a warning.
/// # Errors
/// Rejects invalid nominal inputs, standard deviations, correlations or unavailable derivatives.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = penetration_depth_propagate([1.5_f64, 1.0, 1.0, 550.0], [0.001, 0.001, 0.001, 0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`crate::angles::penetration_depth`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#penetration_depth_propagate`.
pub fn penetration_depth_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    run(
        Kind::Depth,
        values,
        std_dev,
        correlation,
        |[incident, transmitted, angle, wavelength]| {
            crate::angles::penetration_depth(incident, transmitted, angle, wavelength)
        },
        true,
    )
}
/// Independently available s and p phase shifts with uncertainty.
/// # Usage
/// Inputs are dimensionless indices and a radian angle in the plain function's TIR domain.
/// Arrays and correlations, when supplied, follow incident, transmitted, angle order.
/// # Errors
/// Returns nominal validation errors or invalid uncertainty/correlation errors.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = tir_phase_shifts_u(Measured::exact(1.5_f64), Measured::exact(1.0), Measured::exact(1.0)).unwrap();
/// assert!(result.s.is_ok());
/// ```
/// # See also
/// [`crate::angles::tir_phase_shifts`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#tir_phase_shifts_u`.
pub fn tir_phase_shifts_u<T: Float>(
    incident: Measured<T>,
    transmitted: Measured<T>,
    angle: Measured<T>,
) -> Result<PhaseShifts<T>, UncertainError> {
    let values = [incident.value(), transmitted.value(), angle.value()];
    let std_dev = [incident.std_dev(), transmitted.std_dev(), angle.std_dev()];
    let correlation = None;
    let s = run(
        Kind::PhaseS,
        values,
        std_dev,
        correlation,
        |[a, b, c]| Ok(crate::angles::tir_phase_shifts(a, b, c)?[0]),
        false,
    )?;
    let p = run(
        Kind::PhaseP,
        values,
        std_dev,
        correlation,
        |[a, b, c]| Ok(crate::angles::tir_phase_shifts(a, b, c)?[1]),
        false,
    )?;
    Ok(PhaseShifts {
        s: Ok(s.output),
        p: Ok(p.output),
    })
}
/// Independently available s and p phase shifts with uncertainty.
/// # Usage
/// Inputs are dimensionless indices and a radian angle in the plain function's TIR domain.
/// Arrays and correlations, when supplied, follow incident, transmitted, angle order.
/// # Errors
/// Returns nominal validation errors or invalid uncertainty/correlation errors.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::*;
/// let result = tir_phase_shifts_propagate([1.5_f64, 1.0, 1.0], [0.001; 3], None).unwrap();
/// assert!(result.s.is_ok());
/// ```
/// # See also
/// [`crate::angles::tir_phase_shifts`].
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#tir_phase_shifts_propagate`.
pub fn tir_phase_shifts_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<PhasePropagated<T>, UncertainError> {
    let s = run(
        Kind::PhaseS,
        values,
        std_dev,
        correlation,
        |[a, b, c]| Ok(crate::angles::tir_phase_shifts(a, b, c)?[0]),
        true,
    )?;
    let p = run(
        Kind::PhaseP,
        values,
        std_dev,
        correlation,
        |[a, b, c]| Ok(crate::angles::tir_phase_shifts(a, b, c)?[1]),
        true,
    )?;
    Ok(PhasePropagated { s: Ok(s), p: Ok(p) })
}
