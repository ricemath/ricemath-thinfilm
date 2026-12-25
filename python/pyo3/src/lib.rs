//! The pyo3 extension module `pyrmaththinfilm._native_pyo3`.
//!
//! Part (a) of the pyo3 route: the exception classes. They have the same names, bases, fields
//! and status numbers as the classes of `python/pyrmaththinfilm/_errors.py`, and a status code maps
//! to the same class as in the ctypes layer (the error kind is the low byte of the status code;
//! the argument position, one based, is in the high bytes).

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_thinfilm::Error;

#[macro_use]
mod macros;
mod angles;
mod args;
mod color;
mod ellipsometry;
mod film;
mod incoherent;
mod interface;
mod keep;
mod quarterwave;
mod stack;

/// The full name of the module.
pub(crate) const MODULE_NAME: &str = "pyrmaththinfilm._native_pyo3";

/// Status kind of an invalid input (C `RM_THINFILM_INVALID_INPUT`).
pub(crate) const INVALID_INPUT: i32 = 1;
/// Status kind of a valid input with no value (C `RM_THINFILM_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// Status kind of an error with no other kind (C `RM_THINFILM_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// The exception classes. Each `__init__` stores the fields that `_errors.py` stores.
const CLASSES: &core::ffi::CStr = cr#"
class ThinfilmError(Exception):
    """A call failed; fields come from the status code and the error detail."""

    def __init__(self, status, kind, kind_name, name, reason, numbers):
        self.status = status
        self.kind = kind
        self.kind_name = kind_name
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= 256 else None
        for field in ("expected", "found", "index", "expected_value", "found_value"):
            setattr(self, field, numbers.get(field))
        super().__init__(f"{kind_name}: {name}: {reason}")


class InvalidInputError(ThinfilmError, ValueError):
    """Kind 1: an argument is outside its domain."""


class NoValueError(ThinfilmError, ArithmeticError):
    """Kind 2: the input is valid and the result does not exist."""


class NullPointerError(ThinfilmError, ValueError):
    """Kind 3: a required pointer is null."""


class PanicError(ThinfilmError, RuntimeError):
    """Kind 4: the library had an internal error."""


class UnknownError(ThinfilmError, RuntimeError):
    """Kind 5: the error has no other class."""


class NearLimitWarning(UserWarning):
    """The interval nominal +/- 2 std_dev of an input reaches a limit or seam of the function."""
"#;

/// The names of the exception classes, in the order of `_errors.py`.
const CLASS_NAMES: [&str; 6] = [
    "ThinfilmError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The error kind of a status code (its low byte).
const fn kind_of(status: i32) -> i32 {
    status & 255
}

/// The name of the error kind of a status code, as `rm_thinfilm_error_kind_name` gives it.
const fn kind_name(status: i32) -> &'static str {
    match kind_of(status) {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        6 => "bad_std_dev",
        7 => "bad_correlation",
        8 => "unavailable",
        _ => "unknown",
    }
}

/// The class that the ctypes layer raises for a status code (`_errors.check`).
const fn class_name(status: i32) -> &'static str {
    match kind_of(status) {
        1 | 6 | 7 => "InvalidInputError",
        2 | 8 => "NoValueError",
        3 => "NullPointerError",
        4 => "PanicError",
        _ => "UnknownError",
    }
}

/// The status code of a core error, as the C layer encodes it: the kind, plus 256 times the one
/// based position of the named argument in `inputs` when it is there.
fn status_of(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .zip(1_i32..)
            .find(|(input, _)| **input == *name)
            .map_or(INVALID_INPUT, |(_, position)| {
                INVALID_INPUT + 256 * position
            }),
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The name and reason of a core error.
fn text_of(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// The exception of a status code, with the field name, the reason and the detail numbers.
pub(crate) fn status_error(
    py: Python<'_>,
    status: i32,
    name: &str,
    reason: &str,
    numbers: Option<&Bound<'_, PyDict>>,
) -> PyErr {
    let built = (|| -> PyResult<PyErr> {
        let module = py.import(MODULE_NAME)?;
        let class = module.getattr(class_name(status))?;
        let numbers = match numbers {
            Some(n) => n.clone(),
            None => PyDict::new(py),
        };
        let args = PyTuple::new(
            py,
            [
                status.into_pyobject(py)?.into_any(),
                kind_of(status).into_pyobject(py)?.into_any(),
                kind_name(status).into_pyobject(py)?.into_any(),
                name.into_pyobject(py)?.into_any(),
                reason.into_pyobject(py)?.into_any(),
                numbers.into_any(),
            ],
        )?;
        Ok(PyErr::from_value(class.call1(args)?))
    })();
    built.unwrap_or_else(|e| e)
}

/// The exception of a core error; `inputs` are the argument names in the order of the C call.
#[must_use]
pub(crate) fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (name, reason) = text_of(e);
    status_error(py, status_of(e, inputs), name, reason, None)
}

/// Raise the exception of a status code (no effect for status 0), as `_errors.check` does.
#[pyfunction]
#[pyo3(signature = (status, name, reason, numbers=None))]
fn check(
    py: Python<'_>,
    status: i32,
    name: &str,
    reason: &str,
    numbers: Option<&Bound<'_, PyDict>>,
) -> PyResult<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(status_error(py, status, name, reason, numbers))
    }
}

/// Raise the exception of a core error: `kind` is `"invalid_input"` or `"no_value"`, `inputs`
/// the argument names in the order of the C call.
#[pyfunction]
fn raise_core_error(
    py: Python<'_>,
    kind: &str,
    name: &str,
    reason: &str,
    inputs: Vec<String>,
) -> PyResult<()> {
    let status = match kind {
        "invalid_input" => inputs
            .into_iter()
            .zip(1_i32..)
            .find(|(input, _)| input == name)
            .map_or(INVALID_INPUT, |(_, position)| {
                INVALID_INPUT + 256 * position
            }),
        "no_value" => NO_VALUE,
        _ => return Err(PyTypeError::new_err(format!("unknown error kind {kind}"))),
    };
    let field = if status == NO_VALUE { "" } else { name };
    Err(status_error(py, status, field, reason, None))
}

/// The module `pyrmaththinfilm._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let classes = PyModule::from_code(
        py,
        CLASSES,
        c"_native_pyo3_errors.py",
        c"_native_pyo3_errors",
    )?;
    for name in CLASS_NAMES {
        let class = classes.getattr(name)?;
        class.setattr("__module__", MODULE_NAME)?;
        m.add(name, class)?;
    }
    let warning = classes.getattr("NearLimitWarning")?;
    warning.setattr("__module__", MODULE_NAME)?;
    m.add("NearLimitWarning", warning)?;
    let helpers = PyModule::from_code(
        py,
        args::HELPERS,
        c"_native_pyo3_helpers.py",
        c"_native_pyo3_helpers",
    )?;
    for name in args::HELPER_NAMES {
        let item = helpers.getattr(name)?;
        if !name.starts_with('_') {
            item.setattr("__module__", MODULE_NAME)?;
        }
        m.add(name, item)?;
    }
    m.add("_out", helpers.getattr("_out")?)?;
    angles::register(m)?;
    color::register(m)?;
    ellipsometry::register(m)?;
    film::register(m)?;
    incoherent::register(m)?;
    interface::register(m)?;
    quarterwave::register(m)?;
    stack::register(m)?;
    m.add_function(wrap_pyfunction!(check, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add("__name__", MODULE_NAME)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, class_name, kind_name, status_of};

    #[test]
    fn status_of_core_errors() {
        let e = Error::InvalidInput {
            name: "n1",
            reason: "r",
        };
        assert_eq!(status_of(&e, &["n0", "n1"]), 1 + 256 * 2);
        assert_eq!(status_of(&e, &[]), 1);
        assert_eq!(status_of(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(class_name(1 + 256), "InvalidInputError");
        assert_eq!(class_name(9), "UnknownError");
        assert_eq!(class_name(6), "InvalidInputError");
        assert_eq!(class_name(8), "NoValueError");
        assert_eq!(kind_name(3), "null_pointer");
    }
}
