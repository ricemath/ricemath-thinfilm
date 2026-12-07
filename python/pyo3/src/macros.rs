//! The macros that write one Python function per C export, in the f64 and f32 forms.
//!
//! The argument kinds are the kinds of `capi/src/lib.rs`: `T` real, `Pol` polarization code,
//! `u32` unsigned count, `Complex`, `Layer`, `In3` three reals. As in the ctypes layer, all
//! arguments are converted first; then the polarization code is checked; then the core function
//! runs with the GIL released.

/// One Python function per precision over a core function with fixed arguments.
macro_rules! export {
    ($f64:ident, $f32:ident, $module:ident::$core:ident, ($($a:ident: $kind:ident),*)) => {
        export!(@one $f64, f64, $module::$core, ($($a: $kind),*));
        export!(@one $f32, f32, $module::$core, ($($a: $kind),*));
    };
    (@one $name:ident, $t:ty, $module:ident::$core:ident, ($($a:ident: $kind:ident),*)) => {
        #[doc = concat!("The core function `", stringify!($module), "::", stringify!($core), "` in ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = ($($a),*))]
        fn $name(py: Python<'_>, $($a: export!(@type $t, $kind)),*) -> PyResult<Py<PyAny>> {
            let inputs: &[&str] = &[$(stringify!($a),)* "out"];
            $(let $a = export!(@read $t, $kind, $a);)*
            $(let $a = export!(@pol $kind, $a, inputs, py);)*
            let value = py
                .detach(|| ricemath_thinfilm::$module::$core($($a),*))
                .map_err(|e| crate::core_error(py, &e, inputs))?;
            crate::args::output(py, stringify!($core), value)
        }
    };
    (@type $t:ty, T) => { $t };
    (@type $t:ty, Pol) => { i32 };
    (@type $t:ty, u32) => { u32 };
    (@type $t:ty, $kind:ident) => { Bound<'_, PyAny> };
    (@read $t:ty, Complex, $a:ident) => { crate::args::complex::<$t>(&$a)? };
    (@read $t:ty, Layer, $a:ident) => { crate::args::layer::<$t>(&$a)? };
    (@read $t:ty, In3, $a:ident) => { crate::args::three::<$t>(&$a)? };
    (@read $t:ty, $kind:ident, $a:ident) => { $a };
    (@pol Pol, $a:ident, $inputs:ident, $py:ident) => { crate::args::polarization($py, $a, $inputs)? };
    (@pol $kind:ident, $a:ident, $inputs:ident, $py:ident) => { $a };
}

/// Add the functions to the module.
macro_rules! register {
    ($m:ident; $($name:ident),* $(,)?) => {
        $($m.add_function(wrap_pyfunction!($name, $m)?)?;)*
    };
}
