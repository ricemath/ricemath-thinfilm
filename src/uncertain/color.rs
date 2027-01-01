//! Independent measured colour coordinates, with guarded finite differences.
use super::{Measured, Unavailable, Uncertain, UncertainError, Warning};
use crate::{Float, color, numeric_slope};

fn outputs<T: Float, const M: usize>(
    nominal: [T; M],
    deviations: [f64; M],
    warning: Option<Warning>,
) -> Result<[Uncertain<T>; M], UncertainError> {
    let result = core::array::from_fn(|i| Uncertain {
        value: nominal.get(i).copied().unwrap_or(T::ZERO),
        std_dev: T::from_f64(deviations.get(i).copied().unwrap_or(0.0)),
        warning,
    });
    if result.iter().all(|r| r.std_dev.is_finite()) {
        Ok(result)
    } else {
        Err(Unavailable {
            reason: "standard deviation is not finite in the output precision",
        }
        .into())
    }
}

fn propagate<T: Float, const N: usize, const M: usize>(
    inputs: [Measured<T>; N],
    names: [&'static str; N],
    nominal: [T; M],
    function: impl Fn(&[f64; N]) -> Option<[f64; M]>,
) -> Result<[Uncertain<T>; M], UncertainError> {
    let x = inputs.map(|v| v.value().to_f64());
    let u = inputs.map(|v| v.std_dev().to_f64());
    let (sd, warning) = numeric_slope::std_devs(function, &names, &x, &u)?;
    outputs(nominal, sd, warning)
}

/// `chromaticity` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::chromaticity`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, chromaticity_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = chromaticity_u([m(20.0), m(30.0), m(10.0)]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
/// # See also
/// [`color::chromaticity`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#chromaticity_u`.
pub fn chromaticity_u<T: Float>(
    xyz: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let nominal = color::chromaticity(xyz.map(|v| v.value()))?;
    propagate(xyz, ["X", "Y", "Z"], nominal, |x| {
        color::chromaticity(*x).ok()
    })
}

/// `cielch` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::cielch`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, cielch_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = cielch_u([m(50.0), m(20.0), m(10.0)]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
/// # See also
/// [`color::cielch`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#cielch_u`.
pub fn cielch_u<T: Float>(lab: [Measured<T>; 3]) -> Result<[Uncertain<T>; 3], UncertainError> {
    let nominal = color::cielch(lab.map(|v| v.value()))?;
    propagate(lab, ["L", "a", "b"], nominal, |x| color::cielch(*x).ok())
}

/// `cielab` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::cielab`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, cielab_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = cielab_u([m(20.0), m(30.0), m(10.0)], [m(100.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
/// # See also
/// [`color::cielab`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#cielab_u`.
pub fn cielab_u<T: Float>(
    xyz: [Measured<T>; 3],
    white: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let nominal = color::cielab(xyz.map(|v| v.value()), white.map(|v| v.value()))?;
    let [xyz0, xyz1, xyz2] = xyz;
    let [white0, white1, white2] = white;
    propagate(
        [xyz0, xyz1, xyz2, white0, white1, white2],
        ["X", "Y", "Z", "Xn", "Yn", "Zn"],
        nominal,
        |&[a, b, c, d, e, f]| color::cielab([a, b, c], [d, e, f]).ok(),
    )
}

/// `xyz_from_cielab` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::xyz_from_cielab`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, xyz_from_cielab_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = xyz_from_cielab_u([m(50.0), m(20.0), m(10.0)], [m(100.0); 3]).unwrap();
/// assert!(result.iter().all(|v| v.std_dev > 0.0));
/// ```
/// # See also
/// [`color::xyz_from_cielab`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#xyz_from_cielab_u`.
pub fn xyz_from_cielab_u<T: Float>(
    lab: [Measured<T>; 3],
    white: [Measured<T>; 3],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let nominal = color::xyz_from_cielab(lab.map(|v| v.value()), white.map(|v| v.value()))?;
    let [lab0, lab1, lab2] = lab;
    let [white0, white1, white2] = white;
    propagate(
        [lab0, lab1, lab2, white0, white1, white2],
        ["L", "a", "b", "Xn", "Yn", "Zn"],
        nominal,
        |&[a, b, c, d, e, f]| color::xyz_from_cielab([a, b, c], [d, e, f]).ok(),
    )
}

/// `delta_e76` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::delta_e76`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, delta_e76_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = delta_e76_u([m(50.0), m(20.0), m(10.0)], [m(55.0), m(23.0), m(12.0)]).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`color::delta_e76`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#delta_e76_u`.
pub fn delta_e76_u<T: Float>(
    lab1: [Measured<T>; 3],
    lab2: [Measured<T>; 3],
) -> Result<Uncertain<T>, UncertainError> {
    let nominal = [color::delta_e76(
        lab1.map(|v| v.value()),
        lab2.map(|v| v.value()),
    )?];
    let [l_first, a_first, b_first] = lab1;
    let [l_second, a_second, b_second] = lab2;
    let [result] = propagate(
        [l_first, a_first, b_first, l_second, a_second, b_second],
        ["L1", "a1", "b1", "L2", "a2", "b2"],
        nominal,
        |&[a, b, c, d, e, f]| color::delta_e76([a, b, c], [d, e, f]).ok().map(|v| [v]),
    )?;
    Ok(result)
}

/// `delta_e2000` with independent measured real components.
/// # Usage
/// Inputs, scales and output order follow [`color::delta_e2000`]. Every real component,
/// including the reference white when present, can carry a standard deviation.
/// Correlations between output components are not returned; retain the inputs for later propagation.
/// Precision: nominal values use the plain function in `T`; slopes use f64 central differences.
/// Exact inputs are not varied. A two-standard-deviation interval crossing the domain gives a warning.
/// # Errors
/// Returns the plain error for invalid nominal inputs, or an unavailable error when a varied
/// component has no single finite slope (including hue seams and coincident colour differences).
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, delta_e2000_u};
/// let m = |v| Measured::new(v, 0.001_f64).unwrap();
/// let result = delta_e2000_u([m(50.0), m(20.0), m(10.0)], [m(55.0), m(23.0), m(12.0)]).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`color::delta_e2000`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#delta_e2000_u`.
pub fn delta_e2000_u<T: Float>(
    lab1: [Measured<T>; 3],
    lab2: [Measured<T>; 3],
) -> Result<Uncertain<T>, UncertainError> {
    let nominal = [color::delta_e2000(
        lab1.map(|v| v.value()),
        lab2.map(|v| v.value()),
    )?];
    let [l_first, a_first, b_first] = lab1;
    let [l_second, a_second, b_second] = lab2;
    let [result] = propagate(
        [l_first, a_first, b_first, l_second, a_second, b_second],
        ["L1", "a1", "b1", "L2", "a2", "b2"],
        nominal,
        |&[a, b, c, d, e, f]| color::delta_e2000([a, b, c], [d, e, f]).ok().map(|v| [v]),
    )?;
    Ok(result)
}

/// Tristimulus values with independent measured samples and weights.
/// # Usage
/// All four slices have the same nonzero length. `work` contains at least four times
/// that length; its contents are overwritten with nominal inputs. Output order is `[X, Y, Z]`.
/// Weights and units follow [`color::tristimulus`]; the caller supplies all colour tables.
/// Precision: nominal values use the plain function in `T`; analytic derivatives accumulate in f64.
/// Outputs share inputs and can be correlated; this form returns marginal deviations only.
/// # Errors
/// Returns plain input errors, including insufficient workspace, or an unavailable error
/// when a propagated standard deviation is not finite. A y-weight sum within two standard
/// deviations of zero produces a near-limit warning.
/// # Examples
/// ```
/// use ricemath_thinfilm::uncertain::{Measured, tristimulus_u};
/// let m = |v| Measured::exact(v);
/// let xyz = tristimulus_u(&[Measured::new(1.0_f64, 0.01).unwrap()],
///     &[m(2.0)], &[m(4.0)], &[m(1.0)], &mut [0.0; 4]).unwrap();
/// assert!((xyz[1].std_dev - 1.0).abs() < 1e-12);
/// ```
/// # See also
/// [`color::tristimulus`], [`chromaticity_u`].
///
/// # References
///
/// - Method: `docs/methods/uncertain-color.md#tristimulus_u`.
pub fn tristimulus_u<T: Float>(
    spectrum: &[Measured<T>],
    x_weights: &[Measured<T>],
    y_weights: &[Measured<T>],
    z_weights: &[Measured<T>],
    work: &mut [T],
) -> Result<[Uncertain<T>; 3], UncertainError> {
    let n = spectrum.len();
    for (name, len) in [
        ("spectrum", n),
        ("x_weights", x_weights.len()),
        ("y_weights", y_weights.len()),
        ("z_weights", z_weights.len()),
    ] {
        if len != n || n == 0 {
            return Err(
                crate::error::invalid(name, "slices must have equal nonzero length").into(),
            );
        }
    }
    if n > work.len() / 4 {
        return Err(crate::error::invalid("work", "needs four times the spectrum length").into());
    }
    let (s, rest) = work.split_at_mut(n);
    let (x, rest) = rest.split_at_mut(n);
    let (y, rest) = rest.split_at_mut(n);
    let (z, _) = rest.split_at_mut(n);
    for (dst, src) in s
        .iter_mut()
        .zip(spectrum)
        .chain(x.iter_mut().zip(x_weights))
        .chain(y.iter_mut().zip(y_weights))
        .chain(z.iter_mut().zip(z_weights))
    {
        *dst = src.value();
    }
    let nominal = color::tristimulus(s, x, y, z)?;
    let w = y.iter().fold(0.0, |a, v| a + v.to_f64());
    let sums = [x, y, z].map(|weights| {
        s.iter()
            .zip(weights)
            .fold(0.0, |a, (v, weight)| a + v.to_f64() * weight.to_f64())
    });
    let mut sd = [0.0; 3];
    let mut w_sd = 0.0;
    for (((sample, wx), wy), wz) in spectrum.iter().zip(x_weights).zip(y_weights).zip(z_weights) {
        w_sd = libm::hypot(w_sd, wy.std_dev().to_f64());
        for (j, ((out, sum), weight)) in sd.iter_mut().zip(sums).zip([wx, wy, wz]).enumerate() {
            // d/ds = 100 weight/w; d/dweight = 100 s/w;
            // each y weight also differentiates the common denominator.
            let ds = 100.0 * (weight.value().to_f64() / w);
            let direct = 100.0 * (sample.value().to_f64() / w);
            let denominator = -100.0 * (sum / w) / w;
            if sample.std_dev() > T::ZERO {
                *out = libm::hypot(*out, ds * sample.std_dev().to_f64());
            }
            if j == 1 {
                if wy.std_dev() > T::ZERO {
                    *out = libm::hypot(*out, (direct + denominator) * wy.std_dev().to_f64());
                }
            } else {
                if weight.std_dev() > T::ZERO {
                    *out = libm::hypot(*out, direct * weight.std_dev().to_f64());
                }
                if wy.std_dev() > T::ZERO {
                    *out = libm::hypot(*out, denominator * wy.std_dev().to_f64());
                }
            }
        }
    }
    let warning = (w_sd > 0.0 && w.abs() <= 2.0 * w_sd).then(|| super::warn("y_weights"));
    outputs(nominal, sd, warning)
}
