//! The functions of the core module `stack`, in the f64 and f32 forms.
use pyo3::prelude::*;

macro_rules! stack {
    ($name:ident, $t:ty, $core:ident ($($x:ident: $xt:ty),*)) => {
        #[doc = concat!("The core function `stack::", stringify!($core), "` in ", stringify!($t), ".")]
        #[pyfunction]
        #[pyo3(signature = (polarization, ambient, layers, substrate, wavelength, angle $(, $x)*))]
        #[expect(clippy::too_many_arguments, reason = "the parameters of the C function")]
        fn $name(
            py: Python<'_>,
            polarization: i32,
            ambient: $t,
            layers: Bound<'_, PyAny>,
            substrate: Bound<'_, PyAny>,
            wavelength: $t,
            angle: $t,
            $($x: $xt,)*
        ) -> PyResult<Py<PyAny>> {
            let inputs = crate::args::STACK;
            let layers = crate::args::layers::<$t>(&layers)?;
            let substrate = crate::args::complex::<$t>(&substrate)?;
            let polarization = crate::args::polarization(py, polarization, inputs)?;
            crate::args::limit(py, layers.len())?;
            let value = py
                .detach(|| stack!(@call $core, polarization, ambient, &layers, substrate, wavelength, angle $(, $x)*))
                .map_err(|e| crate::core_error(py, &e, inputs))?;
            crate::args::output(py, stringify!($core), value)
        }
    };
    (@call stack_layer_absorptances, $p:expr, $a:expr, $l:expr, $s:expr, $w:expr, $g:expr) => {{
        let layers: &[_] = $l;
        let mut out = vec![<_>::default(); layers.len()];
        ricemath_thinfilm::stack::stack_layer_absorptances($p, $a, layers, $s, $w, $g, &mut out)
            .map(|()| out)
    }};
    (@call $core:ident, $($arg:expr),*) => {
        ricemath_thinfilm::stack::$core($($arg),*)
    };
}
stack!(stack_reflection, f64, stack_reflection());
stack!(stack_reflection_f32, f32, stack_reflection());
stack!(stack_transmission, f64, stack_transmission());
stack!(stack_transmission_f32, f32, stack_transmission());
stack!(stack_reflectance, f64, stack_reflectance());
stack!(stack_reflectance_f32, f32, stack_reflectance());
stack!(stack_transmittance, f64, stack_transmittance());
stack!(stack_transmittance_f32, f32, stack_transmittance());
stack!(stack_absorptance, f64, stack_absorptance());
stack!(stack_absorptance_f32, f32, stack_absorptance());
stack!(
    stack_layer_absorptance,
    f64,
    stack_layer_absorptance(layer: usize)
);
stack!(
    stack_layer_absorptance_f32,
    f32,
    stack_layer_absorptance(layer: usize)
);
stack!(stack_layer_absorptances, f64, stack_layer_absorptances());
stack!(
    stack_layer_absorptances_f32,
    f32,
    stack_layer_absorptances()
);
stack!(stack_flux_at, f64, stack_flux_at(layer: usize, depth: f64));
stack!(
    stack_flux_at_f32,
    f32,
    stack_flux_at(layer: usize, depth: f32)
);
stack!(
    stack_absorption_density,
    f64,
    stack_absorption_density(layer: usize, depth: f64)
);
stack!(
    stack_absorption_density_f32,
    f32,
    stack_absorption_density(layer: usize, depth: f32)
);

/// Add the functions of `stack` to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m; stack_reflection, stack_reflection_f32, stack_transmission, stack_transmission_f32, stack_reflectance, stack_reflectance_f32, stack_transmittance, stack_transmittance_f32, stack_absorptance, stack_absorptance_f32, stack_layer_absorptance, stack_layer_absorptance_f32, stack_layer_absorptances, stack_layer_absorptances_f32, stack_flux_at, stack_flux_at_f32, stack_absorption_density, stack_absorption_density_f32);
    Ok(())
}
