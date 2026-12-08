//! Argument and result conversion, with the same rules as `python/pyrmaththinfilm/_functions.py`.
//!
//! Composite arguments (complex numbers, layers, three values) are unpacked by the small Python
//! helpers of `HELPERS`, so the Python errors are the errors of the ctypes layer. Arrays of reals
//! come through the buffer protocol; an object with no buffer of the element type is read as a
//! tuple, as the ctypes layer reads it.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFloat};
use ricemath_thinfilm::{Complex, Float, Layer, Polarization};

use crate::{INVALID_INPUT, MODULE_NAME, status_error};

/// Maximum layer count of the C interface (`RM_THINFILM_MAX_LAYERS`).
const MAX_LAYERS: usize = 64;

/// Argument names of the stack functions in the order of the C call.
pub(crate) const STACK: &[&str] = &[
    "polarization",
    "ambient",
    "layers",
    "layers_len",
    "substrate",
    "wavelength",
    "angle",
    "out",
];

/// Argument names of the incoherent stack functions in the order of the C call.
pub(crate) const INCOHERENT: &[&str] = &[
    "polarization",
    "ambient",
    "layers",
    "layers_len",
    "exit",
    "wavelength",
    "angle",
    "out",
];

/// The Python helpers and result classes of the module.
pub(crate) const HELPERS: &core::ffi::CStr = cr#"
import dataclasses
import enum


class Polarization(enum.IntEnum):
    """Polarization code of the C library."""

    S = 0
    P = 1


class _Fields:
    def __iter__(self):
        return iter(dataclasses.astuple(self))


@dataclasses.dataclass(frozen=True)
class Complex(_Fields):
    """Complex number as the C library returns it."""

    re: float
    im: float

    def __complex__(self):
        """Return the Python complex number."""
        return complex(self.re, self.im)


@dataclasses.dataclass(frozen=True)
class Layer(_Fields):
    """Complex index and thickness of one layer."""

    index: complex
    thickness: float


@dataclasses.dataclass(frozen=True)
class PhaseShifts(_Fields):
    """Phase shifts of the s and p waves."""

    s: float
    p: float


@dataclasses.dataclass(frozen=True)
class Chromaticity(_Fields):
    """CIE chromaticity coordinates."""

    x: float
    y: float


@dataclasses.dataclass(frozen=True)
class XYZ(_Fields):
    """CIE tristimulus values."""

    x: float
    y: float
    z: float


@dataclasses.dataclass(frozen=True)
class Lab(_Fields):
    """CIELAB values."""

    lightness: float
    a: float
    b: float


@dataclasses.dataclass(frozen=True)
class LCh(_Fields):
    """CIELCh values."""

    lightness: float
    chroma: float
    hue: float


_RESULTS = {
    "tir_phase_shifts": PhaseShifts,
    "chromaticity": Chromaticity,
    "tristimulus": XYZ,
    "xyz_from_cielab": XYZ,
    "cielab": Lab,
    "cielch": LCh,
}


def _complex(value):
    z = complex(value)
    return (z.real, z.imag)


def _layer(item):
    index, thickness = item
    z = complex(index)
    return (z.real, z.imag, thickness)


def _layers(value):
    len(value)
    return [_layer(item) for item in value]


def _three(value):
    items = tuple(value)
    if len(items) != 3:
        raise ValueError("expected three values")
    return items


def _array(value):
    return tuple(value)


def _out(name, kind, values):
    if kind == "C":
        return Complex(*values)
    return _RESULTS[name](*values) if name in _RESULTS else tuple(values)
"#;

/// The class names of `HELPERS` that the module exports.
pub(crate) const HELPER_NAMES: [&str; 13] = [
    "Polarization",
    "Complex",
    "Layer",
    "PhaseShifts",
    "Chromaticity",
    "XYZ",
    "Lab",
    "LCh",
    "_complex",
    "_layer",
    "_layers",
    "_three",
    "_array",
];

/// A real type of the library (`f64` or `f32`).
pub(crate) trait Real: Float + Element + Send + Sync + 'static {
    /// The value of a Python float in this type, rounded as ctypes rounds it.
    fn narrow(v: f64) -> Self;
    /// The value as a Python float.
    fn wide(self) -> f64;
}

impl Real for f64 {
    fn narrow(v: f64) -> Self {
        v
    }
    fn wide(self) -> f64 {
        self
    }
}

impl Real for f32 {
    /// ctypes `c_float` rounds a double to the nearest float; pyo3 extraction does the same.
    fn narrow(v: f64) -> Self {
        Python::attach(|py| PyFloat::new(py, v).extract::<f32>()).unwrap_or(f32::NAN)
    }
    fn wide(self) -> f64 {
        f64::from(self)
    }
}

/// Call the helper `name` of the module with one argument.
fn helper<'py>(v: &Bound<'py, PyAny>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    v.py().import(MODULE_NAME)?.getattr(name)?.call1((v,))
}

/// A complex argument (`complex(value)`).
pub(crate) fn complex<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<Complex<T>> {
    let (re, im): (f64, f64) = helper(v, "_complex")?.extract()?;
    Ok(Complex {
        re: T::narrow(re),
        im: T::narrow(im),
    })
}

/// A layer from its three numbers.
fn layer_of<T: Real>((re, im, thickness): (f64, f64, f64)) -> Layer<T> {
    Layer {
        index: Complex {
            re: T::narrow(re),
            im: T::narrow(im),
        },
        thickness: T::narrow(thickness),
    }
}

/// A layer argument (`index, thickness = item`).
pub(crate) fn layer<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<Layer<T>> {
    Ok(layer_of(helper(v, "_layer")?.extract()?))
}

/// A sequence of layers.
pub(crate) fn layers<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<Vec<Layer<T>>> {
    let items: Vec<(f64, f64, f64)> = helper(v, "_layers")?.extract()?;
    Ok(items.into_iter().map(layer_of).collect())
}

/// Three reals (`ValueError` for another count).
pub(crate) fn three<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<[T; 3]> {
    let items: [f64; 3] = helper(v, "_three")?.extract()?;
    Ok(items.map(T::narrow))
}

/// An array of reals through the buffer protocol, else as a tuple.
pub(crate) fn array<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(v) {
        if buffer.dimensions() == 1 {
            return buffer.to_vec(v.py());
        }
    }
    let items: Vec<f64> = helper(v, "_array")?.extract()?;
    Ok(items.into_iter().map(T::narrow).collect())
}

/// The polarization of a code, else the invalid input error of the C layer.
pub(crate) fn polarization(py: Python<'_>, code: i32, inputs: &[&str]) -> PyResult<Polarization> {
    match code {
        0 => Ok(Polarization::S),
        1 => Ok(Polarization::P),
        _ => {
            let position = inputs
                .iter()
                .zip(1_i32..)
                .find(|(input, _)| **input == "polarization")
                .map_or(0, |(_, p)| p);
            Err(status_error(
                py,
                INVALID_INPUT + 256 * position,
                "polarization",
                "the code is not 0 or 1",
                None,
            ))
        }
    }
}

/// The layer count limit of the C layer (status 1025, `layers_len`).
pub(crate) fn limit(py: Python<'_>, len: usize) -> PyResult<()> {
    if len <= MAX_LAYERS {
        return Ok(());
    }
    let numbers = PyDict::new(py);
    numbers.set_item("expected", MAX_LAYERS)?;
    numbers.set_item("found", len)?;
    Err(status_error(
        py,
        1025,
        "layers_len",
        "must be at most 64",
        Some(&numbers),
    ))
}

/// A core result as numbers, with its kind: `T` real, `C` complex, `N` several reals.
pub(crate) trait Values {
    /// The kind and the numbers.
    fn values(self) -> (&'static str, Vec<f64>);
}

impl Values for f64 {
    fn values(self) -> (&'static str, Vec<f64>) {
        ("T", vec![self])
    }
}

impl Values for f32 {
    fn values(self) -> (&'static str, Vec<f64>) {
        ("T", vec![f64::from(self)])
    }
}

impl<T: Real> Values for Complex<T> {
    fn values(self) -> (&'static str, Vec<f64>) {
        ("C", vec![self.re.wide(), self.im.wide()])
    }
}

impl<T: Real, const N: usize> Values for [T; N] {
    fn values(self) -> (&'static str, Vec<f64>) {
        ("N", self.iter().map(|v| v.wide()).collect())
    }
}

impl<T: Real> Values for Vec<T> {
    fn values(self) -> (&'static str, Vec<f64>) {
        ("N", self.iter().map(|v| v.wide()).collect())
    }
}

/// The Python result of the core function `name`, as the ctypes layer builds it.
pub(crate) fn output(py: Python<'_>, name: &str, value: impl Values) -> PyResult<Py<PyAny>> {
    let (kind, values) = value.values();
    if kind == "T" {
        let v = values.first().copied().unwrap_or(f64::NAN);
        return Ok(PyFloat::new(py, v).into_any().unbind());
    }
    let out = py
        .import(MODULE_NAME)?
        .getattr("_out")?
        .call1((name, kind, values))?;
    Ok(out.unbind())
}
