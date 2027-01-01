//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]
// Hosted static and shared libraries need a panic runtime even with the std feature off.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use core::ffi::c_char;
use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};
mod generated_number_forms;
mod measured;
mod number_forms;
pub use generated_number_forms::*;
/// An exact signed ratio; a zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator, normalized to positive on output.
    pub den: i64,
}

mod uncertain;
pub use measured::*;
pub use uncertain::*;
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    // A firmware image links one Rust static library, which must hold the handler.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_THINFILM_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_THINFILM_INVALID_INPUT: i32 = 1;
/// Core `Error::NoValue`.
pub const RM_THINFILM_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_THINFILM_NULL_POINTER: i32 = 3;
/// The core call panicked.
pub const RM_THINFILM_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_THINFILM_UNKNOWN_ERROR: i32 = 5;
/// S polarization.
pub const RM_THINFILM_POLARIZATION_S: i32 = 0;
/// P polarization.
pub const RM_THINFILM_POLARIZATION_P: i32 = 1;
/// Maximum layer count supported by the C interface.
pub const RM_THINFILM_MAX_LAYERS: usize = 64;
/// The `expected` integer is present.
pub const RM_THINFILM_DETAIL_EXPECTED: u32 = 1;
/// The `found` integer is present.
pub const RM_THINFILM_DETAIL_FOUND: u32 = 2;
/// The `index` integer is present.
pub const RM_THINFILM_DETAIL_INDEX: u32 = 4;
/// The `expected_value` number is present.
pub const RM_THINFILM_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` number is present.
pub const RM_THINFILM_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details, shared by both floating-point precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmThinfilmErrorDetail {
    /// Encoded status code.
    pub code: i32,
    /// Bits indicating which numeric fields are present.
    pub set: u32,
    /// Expected integer, or zero when absent.
    pub expected: u64,
    /// Found integer, or zero when absent.
    pub found: u64,
    /// Item index, or zero when absent.
    pub index: u64,
    /// Expected floating-point value, or zero when absent.
    pub expected_value: f64,
    /// Found floating-point value, or zero when absent.
    pub found_value: f64,
    /// Core argument name as nul-terminated UTF-8.
    pub field: [c_char; 32],
    /// Reason as nul-terminated UTF-8.
    pub reason: [c_char; 128],
}
impl RmThinfilmErrorDetail {
    const ZERO: Self = Self {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
}
/// Compact failure carried internally until the final C boundary write.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
impl Fault {
    fn new(code: i32, field: &'static str, reason: &'static str) -> Self {
        Self {
            code,
            field,
            reason,
            expected: None,
            found: None,
        }
    }
    /// Expand a failure into a zero-filled C detail struct.
    #[must_use]
    pub fn detail(&self) -> RmThinfilmErrorDetail {
        let mut d = RmThinfilmErrorDetail::ZERO;
        d.code = self.code;
        if let Some(n) = self.expected {
            d.expected = n;
            d.set |= RM_THINFILM_DETAIL_EXPECTED;
        }
        if let Some(n) = self.found {
            d.found = n;
            d.set |= RM_THINFILM_DETAIL_FOUND;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(source: &str, target: &mut [c_char]) {
    let mut end = source.len().min(target.len().saturating_sub(1));
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, byte) in target.iter_mut().zip(source.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
/// Preserve the core name and reason while encoding the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault::new(error_code(e, inputs), field, reason)
}
fn finish(result: Result<(), Fault>, detail: *mut RmThinfilmErrorDetail) -> i32 {
    let (code, value) = result.map_or_else(
        |f| (f.code, f.detail()),
        |()| (0, RmThinfilmErrorDetail::ZERO),
    );
    if !detail.is_null() {
        // SAFETY: the C caller guarantees aligned writable detail, disjoint from all other arguments.
        unsafe {
            detail.write(value);
        }
    }
    code
}
/// C layout of a complex value.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmThinfilmComplex<T> {
    /// Real part.
    pub re: T,
    /// Imaginary part.
    pub im: T,
}
/// C layout of an optical layer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmThinfilmLayer<T> {
    /// Complex refractive index, dimensionless.
    pub index: RmThinfilmComplex<T>,
    /// Thickness in the caller's length unit.
    pub thickness: T,
}
impl<T> From<RmThinfilmComplex<T>> for Complex<T> {
    fn from(z: RmThinfilmComplex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
impl<T> From<Complex<T>> for RmThinfilmComplex<T> {
    fn from(z: Complex<T>) -> Self {
        Self { re: z.re, im: z.im }
    }
}
impl<T> From<RmThinfilmLayer<T>> for Layer<T> {
    fn from(v: RmThinfilmLayer<T>) -> Self {
        Self {
            index: v.index.into(),
            thickness: v.thickness,
        }
    }
}
impl<T> From<Layer<T>> for RmThinfilmLayer<T> {
    fn from(v: Layer<T>) -> Self {
        Self {
            index: v.index.into(),
            thickness: v.thickness,
        }
    }
}
fn argument_code(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    inputs
        .iter()
        .zip(1_i32..)
        .find(|(input, _)| **input == name)
        .map_or(kind, |(_, position)| kind + 256 * position)
}
/// Encode the error kind and its argument position (one based, in the high bytes).
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => argument_code(RM_THINFILM_INVALID_INPUT, name, inputs),
        Error::NoValue { .. } => RM_THINFILM_NO_VALUE,
        _ => RM_THINFILM_UNKNOWN_ERROR,
    }
}
/// Decode a C polarization code.
#[must_use]
pub fn polarization(code: i32) -> Option<Polarization> {
    match code {
        RM_THINFILM_POLARIZATION_S => Some(Polarization::S),
        RM_THINFILM_POLARIZATION_P => Some(Polarization::P),
        _ => None,
    }
}
fn invoke(call: impl FnOnce() -> Result<(), Fault>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call))
            .map_err(|_| Fault::new(RM_THINFILM_PANIC, "", "the library had an internal error"))?
    }
    #[cfg(not(feature = "std"))]
    {
        call()
    }
}
macro_rules! abi {
    (@type $t:ty, T) => { $t };
    (@type $t:ty, Pol) => { i32 };
    (@type $t:ty, u32) => { u32 };
    (@type $t:ty, Complex) => { *const RmThinfilmComplex<$t> };
    (@type $t:ty, In3) => { *const $t };
    (@out $t:ty, Out2) => { $t };
    (@out $t:ty, Out3) => { $t };
    (@null In3, $a:ident) => { $a.is_null() };
    (@read $t:ty, In3, $a:ident) => {
        // SAFETY: null was rejected; the caller provides three aligned initialized values.
        let $a = unsafe { $a.cast::<[$t; 3]>().read() };
    };
    (@write Out2, $out:ident, $value:ident) => {
        // SAFETY: the caller provides two aligned writable values.
        unsafe { $out.cast::<[_; 2]>().write($value); }
    };
    (@write Out3, $out:ident, $value:ident) => {
        // SAFETY: the caller provides three aligned writable values.
        unsafe { $out.cast::<[_; 3]>().write($value); }
    };
    (@write $kind:ident, $out:ident, $value:ident) => {
        // SAFETY: null was rejected; the caller guarantees writable aligned output.
        unsafe { $out.write($value.into()); }
    };
    (@type $t:ty, Layer) => { *const RmThinfilmLayer<$t> };
    (@out $t:ty, T) => { $t };
    (@out $t:ty, Complex) => { RmThinfilmComplex<$t> };
    (@null Complex, $a:ident) => { $a.is_null() };
    (@null Layer, $a:ident) => { $a.is_null() };
    (@null $kind:ident, $a:ident) => { false };
    (@pol Pol, $a:ident, $inputs:ident) => {
        let Some($a) = polarization($a) else {
            return Err(Fault::new(argument_code(RM_THINFILM_INVALID_INPUT, stringify!($a), $inputs), stringify!($a), "the code is not 0 or 1"));
        };
    };
    (@pol $kind:ident, $a:ident, $inputs:ident) => {};
    (@read $t:ty, Complex, $a:ident) => {
        // SAFETY: null was rejected; the caller guarantees a valid aligned input.
        let $a = Complex::from(unsafe { $a.read() });
    };
    (@read $t:ty, Layer, $a:ident) => {
        // SAFETY: null was rejected; the caller guarantees a valid aligned input.
        let $a = Layer::from(unsafe { $a.read() });
    };
    (@read $t:ty, $kind:ident, $a:ident) => {};
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, $module:ident::$core:ident, ($($a:ident: $kind:ident),*) -> $out:ident) => {
        export!(@one $doc, $f64, f64, $module::$core, ($($a: $kind),*) -> $out);
        export!(@one $doc, $f32, f32, $module::$core, ($($a: $kind),*) -> $out);
    };
    (@one $doc:literal, $name:ident, $t:ty, $module:ident::$core:ident, ($($a:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null inputs must point to initialized, aligned values, readable for this call.
        /// Non-null `out` must be aligned and writable for one result. Inputs may alias `out`.
        /// Array inputs hold three values; array outputs hold two or three as documented.
        /// `detail` is null, or aligned and writable for one detail struct, with no overlap
        /// with another argument (not checked). Each thread or task owns a struct per call in progress.
        /// No pointed-to memory may be concurrently modified during this call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!(@type $t, $kind),)* out: *mut abi!(@out $t, $out), detail: *mut RmThinfilmErrorDetail) -> i32 {
            let result = invoke(|| {
                let inputs = &[$(stringify!($a),)* "out"];
                $(if abi!(@null $kind, $a) {
                    return Err(Fault::new(argument_code(RM_THINFILM_NULL_POINTER, stringify!($a), inputs), stringify!($a), "the pointer is null"));
                })*
                if out.is_null() { return Err(Fault::new(argument_code(RM_THINFILM_NULL_POINTER, "out", inputs), "out", "the pointer is null")); }
                $(abi!(@pol $kind, $a, inputs);)*
                $(abi!(@read $t, $kind, $a);)*
                let value = ricemath_thinfilm::$module::$core($($a),*).map_err(|e| fault_of(&e, inputs))?;
                abi!(@write $out, out, value);
                Ok(())
            });
            finish(result, detail)
        }
    };
}
export!("Normal refractive index, dimensionless.", rm_thinfilm_normal_index, rm_thinfilm_normal_index_f32, interface::normal_index, (index: Complex, tangential_index: T) -> Complex);
export!("Fresnel reflection amplitude, dimensionless.", rm_thinfilm_fresnel_reflection, rm_thinfilm_fresnel_reflection_f32, interface::fresnel_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> Complex);
export!("Fresnel transmission amplitude, dimensionless.", rm_thinfilm_fresnel_transmission, rm_thinfilm_fresnel_transmission_f32, interface::fresnel_transmission, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> Complex);
export!("Interface reflectance, dimensionless.", rm_thinfilm_interface_reflectance, rm_thinfilm_interface_reflectance_f32, interface::interface_reflectance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> T);
export!("Interface transmittance, dimensionless.", rm_thinfilm_interface_transmittance, rm_thinfilm_interface_transmittance_f32, interface::interface_transmittance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> T);
export!("Brewster angle in radians.", rm_thinfilm_brewster_angle, rm_thinfilm_brewster_angle_f32, angles::brewster_angle, (incident: T, transmitted: T) -> T);
export!("Critical angle in radians.", rm_thinfilm_critical_angle, rm_thinfilm_critical_angle_f32, angles::critical_angle, (incident: T, transmitted: T) -> T);
export!("Refraction angle in radians.", rm_thinfilm_refraction_angle, rm_thinfilm_refraction_angle_f32, angles::refraction_angle, (incident: T, transmitted: T, angle: T) -> T);
export!("Film reflection, dimensionless; lengths share a unit, angle in radians.", rm_thinfilm_film_reflection, rm_thinfilm_film_reflection_f32, film::film_reflection, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> Complex);
export!("Film transmission, dimensionless; lengths share a unit, angle in radians.", rm_thinfilm_film_transmission, rm_thinfilm_film_transmission_f32, film::film_transmission, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> Complex);
export!("Film reflectance, dimensionless; lengths share a unit, angle in radians.", rm_thinfilm_film_reflectance, rm_thinfilm_film_reflectance_f32, film::film_reflectance, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> T);
export!("Film transmittance, dimensionless; lengths share a unit, angle in radians.", rm_thinfilm_film_transmittance, rm_thinfilm_film_transmittance_f32, film::film_transmittance, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> T);
export!("Incoherent internal transmittance, dimensionless; lengths share a unit, angles in radians.", rm_thinfilm_internal_transmittance, rm_thinfilm_internal_transmittance_f32, incoherent::internal_transmittance, (layer: Layer, tangential_index: T, wavelength: T) -> T);
export!("Incoherent cascade reflectance, dimensionless; lengths share a unit, angles in radians.", rm_thinfilm_cascade_reflectance, rm_thinfilm_cascade_reflectance_f32, incoherent::cascade_reflectance, (front_reflectance: T, front_transmittance: T, front_reflectance_back: T, front_transmittance_back: T, back_reflectance: T, internal: T) -> T);
export!("Incoherent cascade transmittance, dimensionless; lengths share a unit, angles in radians.", rm_thinfilm_cascade_transmittance, rm_thinfilm_cascade_transmittance_f32, incoherent::cascade_transmittance, (front_transmittance: T, front_reflectance_back: T, back_reflectance: T, back_transmittance: T, internal: T) -> T);
export!("Incoherent slab reflectance, dimensionless; lengths share a unit, angles in radians.", rm_thinfilm_slab_reflectance, rm_thinfilm_slab_reflectance_f32, incoherent::slab_reflectance, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T) -> T);
export!("Incoherent slab transmittance, dimensionless; lengths share a unit, angles in radians.", rm_thinfilm_slab_transmittance, rm_thinfilm_slab_transmittance_f32, incoherent::slab_transmittance, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T) -> T);
export!("Pseudo dielectric function, dimensionless; angle in radians.", rm_thinfilm_pseudo_dielectric, rm_thinfilm_pseudo_dielectric_f32, ellipsometry::pseudo_dielectric, (r_p: Complex, r_s: Complex, ambient: T, angle: T) -> Complex);
export!("Quarter-wave thickness in the wavelength unit.", rm_thinfilm_quarter_wave_thickness, rm_thinfilm_quarter_wave_thickness_f32, quarterwave::quarter_wave_thickness, (index: T, wavelength: T, tangential_index: T) -> T);
export!("Bragg reflectance, dimensionless.", rm_thinfilm_bragg_reflectance, rm_thinfilm_bragg_reflectance_f32, quarterwave::bragg_reflectance, (high: T, low: T, pairs: u32, ambient: T, substrate: T) -> T);
export!("Bragg bandwidth in inverse relative wavelength, dimensionless.", rm_thinfilm_bragg_bandwidth, rm_thinfilm_bragg_bandwidth_f32, quarterwave::bragg_bandwidth, (high: T, low: T) -> T);
export!("Ellipsometric angles [psi, delta], two values in radians.", rm_thinfilm_ellipsometric_angles, rm_thinfilm_ellipsometric_angles_f32, ellipsometry::ellipsometric_angles, (r_p: Complex, r_s: Complex) -> Out2);
export!("Chromaticity [x, y], two dimensionless values from three XYZ values.", rm_thinfilm_chromaticity, rm_thinfilm_chromaticity_f32, color::chromaticity, (xyz: In3) -> Out2);
export!("CIELAB [L, a, b], three dimensionless values from XYZ and reference white.", rm_thinfilm_cielab, rm_thinfilm_cielab_f32, color::cielab, (xyz: In3, white: In3) -> Out3);
fn required(null: bool, name: &'static str, inputs: &[&str]) -> Result<(), Fault> {
    if null {
        Err(Fault::new(
            argument_code(RM_THINFILM_NULL_POINTER, name, inputs),
            name,
            "the pointer is null",
        ))
    } else {
        Ok(())
    }
}
fn stack_call<T: Float, V: Into<R>, R>(
    pol: i32,
    ambient: T,
    layers: (*const RmThinfilmLayer<T>, usize),
    substrate: *const RmThinfilmComplex<T>,
    wave_angle: (T, T),
    out: *mut R,
    call: impl FnOnce(Polarization, T, &[Layer<T>], Complex<T>, T, T) -> Result<V, Error>,
) -> Result<(), Fault> {
    let inputs = &[
        "polarization",
        "ambient",
        "layers",
        "layers_len",
        "substrate",
        "wavelength",
        "angle",
        "out",
    ];
    let (layers, len) = layers;
    required(layers.is_null(), "layers", inputs)?;
    required(substrate.is_null(), "substrate", inputs)?;
    required(out.is_null(), "out", inputs)?;
    let pol = polarization(pol)
        .ok_or_else(|| Fault::new(257, "polarization", "the code is not 0 or 1"))?;
    if len > RM_THINFILM_MAX_LAYERS {
        return Err(Fault {
            code: 1025,
            field: "layers_len",
            reason: "must be at most 64",
            expected: Some(64),
            found: u64::try_from(len).ok(),
        });
    }
    let mut buffer = [Layer {
        index: Complex {
            re: T::ONE,
            im: T::ZERO,
        },
        thickness: T::ZERO,
    }; RM_THINFILM_MAX_LAYERS];
    let target = buffer
        .get_mut(..len)
        .ok_or_else(|| Fault::new(1025, "layers_len", "must be at most 64"))?;
    // SAFETY: non-null caller storage holds len initialized aligned layers; len is at most 64.
    let source = unsafe { core::slice::from_raw_parts(layers, len) };
    for (dst, src) in target.iter_mut().zip(source) {
        *dst = (*src).into();
    }
    // SAFETY: null was rejected; the caller provides an initialized aligned substrate.
    let substrate = unsafe { substrate.read() }.into();
    let value = call(pol, ambient, target, substrate, wave_angle.0, wave_angle.1)
        .map_err(|e| fault_of(&e, inputs))?;
    // SAFETY: null was rejected; the caller provides an aligned writable result.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
macro_rules! stack_export {
    ($name:ident, $t:ty, $core:ident, $out:ty) => {
        /// Coherent stack result, dimensionless; thickness and wavelength share a unit, angle in radians.
        /// # Safety
        /// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
        /// Substrate holds one aligned initialized complex value; out holds one writable result.
        /// Inputs may alias out; memory must not be concurrently modified.
        /// Detail is null or aligned writable storage disjoint from every other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            polarization: i32,
            ambient: $t,
            layers: *const RmThinfilmLayer<$t>,
            layers_len: usize,
            substrate: *const RmThinfilmComplex<$t>,
            wavelength: $t,
            angle: $t,
            out: *mut $out,
            detail: *mut RmThinfilmErrorDetail,
        ) -> i32 {
            let result = invoke(|| {
                stack_call(
                    polarization,
                    ambient,
                    (layers, layers_len),
                    substrate,
                    (wavelength, angle),
                    out,
                    ricemath_thinfilm::stack::$core,
                )
            });
            finish(result, detail)
        }
    };
}
stack_export!(
    rm_thinfilm_stack_reflection,
    f64,
    stack_reflection,
    RmThinfilmComplex<f64>
);
stack_export!(
    rm_thinfilm_stack_reflection_f32,
    f32,
    stack_reflection,
    RmThinfilmComplex<f32>
);
stack_export!(
    rm_thinfilm_stack_transmission,
    f64,
    stack_transmission,
    RmThinfilmComplex<f64>
);
stack_export!(
    rm_thinfilm_stack_transmission_f32,
    f32,
    stack_transmission,
    RmThinfilmComplex<f32>
);
stack_export!(rm_thinfilm_stack_reflectance, f64, stack_reflectance, f64);
stack_export!(
    rm_thinfilm_stack_reflectance_f32,
    f32,
    stack_reflectance,
    f32
);
stack_export!(
    rm_thinfilm_stack_transmittance,
    f64,
    stack_transmittance,
    f64
);
stack_export!(
    rm_thinfilm_stack_transmittance_f32,
    f32,
    stack_transmittance,
    f32
);
stack_export!(rm_thinfilm_stack_absorptance, f64, stack_absorptance, f64);
stack_export!(
    rm_thinfilm_stack_absorptance_f32,
    f32,
    stack_absorptance,
    f32
);
fn tristimulus_call<T: Float>(
    pointers: [*const T; 4],
    len: usize,
    out: *mut T,
) -> Result<(), Fault> {
    let inputs = &[
        "spectrum",
        "x_weights",
        "y_weights",
        "z_weights",
        "len",
        "out",
    ];
    for (pointer, &name) in pointers.iter().zip(inputs.iter()) {
        required(pointer.is_null(), name, inputs)?;
    }
    required(out.is_null(), "out", inputs)?;
    // SAFETY: non-null caller storage holds len initialized aligned values per input;
    // each range fits one allocation and is no larger than isize::MAX bytes, even for len zero.
    let [spectrum, x, y, z] = pointers.map(|p| unsafe { core::slice::from_raw_parts(p, len) });
    let value = ricemath_thinfilm::color::tristimulus(spectrum, x, y, z)
        .map_err(|e| fault_of(&e, inputs))?;
    // SAFETY: null was rejected; the caller provides three aligned writable output values.
    unsafe {
        out.cast::<[T; 3]>().write(value);
    }
    Ok(())
}
macro_rules! tristimulus_export {
    ($name:ident, $t:ty) => {
        /// Tristimulus [X, Y, Z], three values with Y = 100 for a perfect reflector.
        /// # Safety
        /// Non-null inputs hold len initialized aligned values within one allocation,
        /// with byte size at most `isize::MAX`, including when len is zero.
        /// Non-null out holds three aligned writable values and may alias inputs.
        /// Detail is null or aligned writable storage disjoint from other arguments.
        /// No pointed-to memory may be concurrently modified.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            spectrum: *const $t,
            x_weights: *const $t,
            y_weights: *const $t,
            z_weights: *const $t,
            len: usize,
            out: *mut $t,
            detail: *mut RmThinfilmErrorDetail,
        ) -> i32 {
            let result =
                invoke(|| tristimulus_call([spectrum, x_weights, y_weights, z_weights], len, out));
            finish(result, detail)
        }
    };
}
tristimulus_export!(rm_thinfilm_tristimulus, f64);
tristimulus_export!(rm_thinfilm_tristimulus_f32, f32);
export!("Ideal single-layer antireflection index, dimensionless.", rm_thinfilm_ideal_ar_index, rm_thinfilm_ideal_ar_index_f32, quarterwave::ideal_ar_index, (ambient: T, substrate: T) -> T);
export!("Quarter-wave antireflection reflectance, dimensionless.", rm_thinfilm_quarter_wave_ar_reflectance, rm_thinfilm_quarter_wave_ar_reflectance_f32, quarterwave::quarter_wave_ar_reflectance, (ambient: T, film: T, substrate: T) -> T);
export!("V-coat thicknesses [outer, inner], two values in the wavelength unit.", rm_thinfilm_v_coat_thicknesses, rm_thinfilm_v_coat_thicknesses_f32, quarterwave::v_coat_thicknesses, (ambient: T, outer: T, inner: T, substrate: T, wavelength: T) -> Out2);
export!("Ellipsometric ratio rho from psi and delta, dimensionless; angles in radians.", rm_thinfilm_rho_from_angles, rm_thinfilm_rho_from_angles_f32, ellipsometry::rho_from_angles, (psi: T, delta: T) -> Complex);
export!("Ellipsometric N, S, C values, three dimensionless values; angles in radians.", rm_thinfilm_ellipsometric_nsc, rm_thinfilm_ellipsometric_nsc_f32, ellipsometry::ellipsometric_nsc, (psi: T, delta: T) -> Out3);
export!("Pseudo dielectric function from psi and delta, dimensionless; angles in radians.", rm_thinfilm_pseudo_dielectric_from_angles, rm_thinfilm_pseudo_dielectric_from_angles_f32, ellipsometry::pseudo_dielectric_from_angles, (psi: T, delta: T, ambient: T, angle: T) -> Complex);
fn with_layers<T: Float, R>(
    layers: (*const RmThinfilmLayer<T>, usize),
    inputs: &[&str],
    call: impl FnOnce(&[Layer<T>]) -> Result<R, Error>,
) -> Result<R, Fault> {
    let (layers, len) = layers;
    required(layers.is_null(), "layers", inputs)?;
    if len > RM_THINFILM_MAX_LAYERS {
        return Err(Fault {
            code: 1025,
            field: "layers_len",
            reason: "must be at most 64",
            expected: Some(64),
            found: u64::try_from(len).ok(),
        });
    }
    let mut buffer = [Layer {
        index: Complex {
            re: T::ONE,
            im: T::ZERO,
        },
        thickness: T::ZERO,
    }; RM_THINFILM_MAX_LAYERS];
    let target = buffer
        .get_mut(..len)
        .ok_or_else(|| Fault::new(1025, "layers_len", "must be at most 64"))?;
    // SAFETY: non-null caller storage holds len initialized aligned layers; len is at most 64.
    let source = unsafe { core::slice::from_raw_parts(layers, len) };
    for (dst, src) in target.iter_mut().zip(source) {
        *dst = (*src).into();
    }
    call(target).map_err(|e| fault_of(&e, inputs))
}
fn incoherent_call<T: Float>(
    pol: i32,
    ambient: T,
    layers: (*const RmThinfilmLayer<T>, usize),
    tail: [T; 3],
    out: *mut T,
    call: impl FnOnce(Polarization, T, &[Layer<T>], T, T, T) -> Result<T, Error>,
) -> Result<(), Fault> {
    let inputs = &[
        "polarization",
        "ambient",
        "layers",
        "layers_len",
        "exit",
        "wavelength",
        "angle",
        "out",
    ];
    required(layers.0.is_null(), "layers", inputs)?;
    required(out.is_null(), "out", inputs)?;
    let pol = polarization(pol)
        .ok_or_else(|| Fault::new(257, "polarization", "the code is not 0 or 1"))?;
    let value = with_layers(layers, inputs, |l| {
        call(pol, ambient, l, tail[0], tail[1], tail[2])
    })?;
    // SAFETY: null was rejected; the caller provides an aligned writable result.
    unsafe {
        out.write(value);
    }
    Ok(())
}
macro_rules! incoherent_export {
    ($name:ident, $t:ty, $core:ident) => {
        /// Incoherent stack power result, dimensionless; thickness and wavelength share a unit, angle in radians.
        /// # Safety
        /// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
        /// Out holds one writable result. Inputs may alias out; memory must not be concurrently modified.
        /// Detail is null or aligned writable storage disjoint from every other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            polarization: i32,
            ambient: $t,
            layers: *const RmThinfilmLayer<$t>,
            layers_len: usize,
            exit: $t,
            wavelength: $t,
            angle: $t,
            out: *mut $t,
            detail: *mut RmThinfilmErrorDetail,
        ) -> i32 {
            let result = invoke(|| {
                incoherent_call(
                    polarization,
                    ambient,
                    (layers, layers_len),
                    [exit, wavelength, angle],
                    out,
                    ricemath_thinfilm::incoherent::$core,
                )
            });
            finish(result, detail)
        }
    };
}
incoherent_export!(
    rm_thinfilm_incoherent_stack_reflectance,
    f64,
    incoherent_stack_reflectance
);
incoherent_export!(
    rm_thinfilm_incoherent_stack_reflectance_f32,
    f32,
    incoherent_stack_reflectance
);
incoherent_export!(
    rm_thinfilm_incoherent_stack_transmittance,
    f64,
    incoherent_stack_transmittance
);
incoherent_export!(
    rm_thinfilm_incoherent_stack_transmittance_f32,
    f32,
    incoherent_stack_transmittance
);
incoherent_export!(
    rm_thinfilm_incoherent_stack_absorptance,
    f64,
    incoherent_stack_absorptance
);
incoherent_export!(
    rm_thinfilm_incoherent_stack_absorptance_f32,
    f32,
    incoherent_stack_absorptance
);
macro_rules! stack_more_export {
    ($name:ident, $t:ty, $core:ident, $out:ty, $($x:ident: $xt:ty),*) => {
        /// Coherent stack result, dimensionless; thickness and wavelength share a unit, angle in radians.
        /// # Safety
        /// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
        /// Substrate holds one aligned initialized complex value; out holds one writable result.
        /// Inputs may alias out; memory must not be concurrently modified.
        /// Detail is null or aligned writable storage disjoint from every other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            polarization: i32,
            ambient: $t,
            layers: *const RmThinfilmLayer<$t>,
            layers_len: usize,
            substrate: *const RmThinfilmComplex<$t>,
            wavelength: $t,
            angle: $t,
            $($x: $xt,)*
            out: *mut $out,
            detail: *mut RmThinfilmErrorDetail,
        ) -> i32 {
            let result = invoke(|| {
                stack_call(
                    polarization,
                    ambient,
                    (layers, layers_len),
                    substrate,
                    (wavelength, angle),
                    out,
                    |p, a, l, s, w, g| ricemath_thinfilm::stack::$core(p, a, l, s, w, g, $($x),*),
                )
            });
            finish(result, detail)
        }
    };
}
stack_more_export!(rm_thinfilm_stack_layer_absorptance, f64, stack_layer_absorptance, f64, layer: usize);
stack_more_export!(rm_thinfilm_stack_layer_absorptance_f32, f32, stack_layer_absorptance, f32, layer: usize);
stack_more_export!(rm_thinfilm_stack_flux_at, f64, stack_flux_at, f64, layer: usize, depth: f64);
stack_more_export!(rm_thinfilm_stack_flux_at_f32, f32, stack_flux_at, f32, layer: usize, depth: f32);
stack_more_export!(rm_thinfilm_stack_absorption_density, f64, stack_absorption_density, f64, layer: usize, depth: f64);
stack_more_export!(rm_thinfilm_stack_absorption_density_f32, f32, stack_absorption_density, f32, layer: usize, depth: f32);
fn layer_absorptances_call<T: Float>(
    pol: i32,
    ambient: T,
    layers: (*const RmThinfilmLayer<T>, usize),
    substrate: *const RmThinfilmComplex<T>,
    wave_angle: (T, T),
    out: *mut T,
) -> Result<(), Fault> {
    let inputs = &[
        "polarization",
        "ambient",
        "layers",
        "layers_len",
        "substrate",
        "wavelength",
        "angle",
        "out",
    ];
    required(out.is_null(), "out", inputs)?;
    let mut unit = ();
    stack_call(
        pol,
        ambient,
        layers,
        substrate,
        wave_angle,
        &raw mut unit,
        |p, a, l, s, w, g| {
            // SAFETY: null was rejected; the caller provides one writable value per layer.
            let target = unsafe { core::slice::from_raw_parts_mut(out, l.len()) };
            ricemath_thinfilm::stack::stack_layer_absorptances(p, a, l, s, w, g, target)
        },
    )
}
/// Absorptance of each layer, dimensionless; one value per layer is written to out.
/// # Safety
/// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
/// Substrate holds one aligned initialized complex value; out holds `layers_len` writable values.
/// Memory must not be concurrently modified. Detail is null or aligned writable storage
/// disjoint from every other argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_stack_layer_absorptances(
    polarization: i32,
    ambient: f64,
    layers: *const RmThinfilmLayer<f64>,
    layers_len: usize,
    substrate: *const RmThinfilmComplex<f64>,
    wavelength: f64,
    angle: f64,
    out: *mut f64,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    finish(
        invoke(|| {
            layer_absorptances_call(
                polarization,
                ambient,
                (layers, layers_len),
                substrate,
                (wavelength, angle),
                out,
            )
        }),
        detail,
    )
}
/// Absorptance of each layer, dimensionless; one value per layer is written to out.
/// # Safety
/// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
/// Substrate holds one aligned initialized complex value; out holds `layers_len` writable values.
/// Memory must not be concurrently modified. Detail is null or aligned writable storage
/// disjoint from every other argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_stack_layer_absorptances_f32(
    polarization: i32,
    ambient: f32,
    layers: *const RmThinfilmLayer<f32>,
    layers_len: usize,
    substrate: *const RmThinfilmComplex<f32>,
    wavelength: f32,
    angle: f32,
    out: *mut f32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    finish(
        invoke(|| {
            layer_absorptances_call(
                polarization,
                ambient,
                (layers, layers_len),
                substrate,
                (wavelength, angle),
                out,
            )
        }),
        detail,
    )
}
fn ellipsometric_stack_call<T: Float>(
    ambient: T,
    layers: (*const RmThinfilmLayer<T>, usize),
    substrate: *const RmThinfilmComplex<T>,
    wave_angle: (T, T),
    out: *mut T,
) -> Result<(), Fault> {
    let inputs = &[
        "ambient",
        "layers",
        "layers_len",
        "substrate",
        "wavelength",
        "angle",
        "out",
    ];
    required(layers.0.is_null(), "layers", inputs)?;
    required(substrate.is_null(), "substrate", inputs)?;
    required(out.is_null(), "out", inputs)?;
    // SAFETY: null was rejected; the caller provides an aligned initialized substrate.
    let substrate = unsafe { substrate.read() }.into();
    let value = with_layers(layers, inputs, |l| {
        ricemath_thinfilm::ellipsometry::stack_ellipsometric_angles(
            ambient,
            l,
            substrate,
            wave_angle.0,
            wave_angle.1,
        )
    })?;
    // SAFETY: null was rejected; the caller provides two aligned writable values.
    unsafe {
        out.cast::<[T; 2]>().write(value);
    }
    Ok(())
}
/// Ellipsometric angles [psi, delta] of a stack, two values in radians.
/// # Safety
/// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
/// Substrate holds one aligned initialized complex value; out holds two writable values.
/// Memory must not be concurrently modified. Detail is null or aligned writable storage
/// disjoint from every other argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_stack_ellipsometric_angles(
    ambient: f64,
    layers: *const RmThinfilmLayer<f64>,
    layers_len: usize,
    substrate: *const RmThinfilmComplex<f64>,
    wavelength: f64,
    angle: f64,
    out: *mut f64,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    finish(
        invoke(|| {
            ellipsometric_stack_call(
                ambient,
                (layers, layers_len),
                substrate,
                (wavelength, angle),
                out,
            )
        }),
        detail,
    )
}
/// Ellipsometric angles [psi, delta] of a stack, two values in radians.
/// # Safety
/// Non-null layers hold `layers_len` aligned initialized layers (at most 64 are read).
/// Substrate holds one aligned initialized complex value; out holds two writable values.
/// Memory must not be concurrently modified. Detail is null or aligned writable storage
/// disjoint from every other argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_thinfilm_stack_ellipsometric_angles_f32(
    ambient: f32,
    layers: *const RmThinfilmLayer<f32>,
    layers_len: usize,
    substrate: *const RmThinfilmComplex<f32>,
    wavelength: f32,
    angle: f32,
    out: *mut f32,
    detail: *mut RmThinfilmErrorDetail,
) -> i32 {
    finish(
        invoke(|| {
            ellipsometric_stack_call(
                ambient,
                (layers, layers_len),
                substrate,
                (wavelength, angle),
                out,
            )
        }),
        detail,
    )
}
export!("Total internal reflection phase shifts [s, p], two values in radians.", rm_thinfilm_tir_phase_shifts, rm_thinfilm_tir_phase_shifts_f32, angles::tir_phase_shifts, (incident: T, transmitted: T, angle: T) -> Out2);
export!("Total internal reflection phase difference in radians.", rm_thinfilm_tir_phase_difference, rm_thinfilm_tir_phase_difference_f32, angles::tir_phase_difference, (incident: T, transmitted: T, angle: T) -> T);
export!("Evanescent penetration depth in the wavelength unit.", rm_thinfilm_penetration_depth, rm_thinfilm_penetration_depth_f32, angles::penetration_depth, (incident: T, transmitted: T, angle: T, wavelength: T) -> T);
export!("CIE XYZ from CIELAB, three values.", rm_thinfilm_xyz_from_cielab, rm_thinfilm_xyz_from_cielab_f32, color::xyz_from_cielab, (lab: In3, white: In3) -> Out3);
export!("`CIELCh` from CIELAB, three values.", rm_thinfilm_cielch, rm_thinfilm_cielch_f32, color::cielch, (lab: In3) -> Out3);
export!("CIE 1976 colour difference, dimensionless.", rm_thinfilm_delta_e76, rm_thinfilm_delta_e76_f32, color::delta_e76, (lab1: In3, lab2: In3) -> T);
export!("CIEDE2000 colour difference, dimensionless.", rm_thinfilm_delta_e2000, rm_thinfilm_delta_e2000_f32, color::delta_e2000, (lab1: In3, lab2: In3) -> T);
export!("Rough interface reflection amplitude, dimensionless; lengths share a unit.", rm_thinfilm_rough_reflection, rm_thinfilm_rough_reflection_f32, interface::rough_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T) -> Complex);
export!("Debye-Waller reflection amplitude, dimensionless; lengths share a unit.", rm_thinfilm_debye_waller_reflection, rm_thinfilm_debye_waller_reflection_f32, interface::debye_waller_reflection, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T) -> Complex);
export!("Rough interface transmission amplitude, dimensionless; lengths share a unit.", rm_thinfilm_rough_transmission, rm_thinfilm_rough_transmission_f32, interface::rough_transmission, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T) -> Complex);
export!("Rough interface reflectance, dimensionless; lengths share a unit.", rm_thinfilm_rough_interface_reflectance, rm_thinfilm_rough_interface_reflectance_f32, interface::rough_interface_reflectance, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T, wavelength: T, roughness: T) -> T);
export!("Film phase thickness, dimensionless; lengths share a unit, angle in radians.", rm_thinfilm_film_phase_thickness, rm_thinfilm_film_phase_thickness_f32, film::film_phase_thickness, (ambient: T, film: Layer, wavelength: T, angle: T) -> Complex);
export!("Film extremum wavelength in the film length unit; angle in radians.", rm_thinfilm_film_extremum_wavelength, rm_thinfilm_film_extremum_wavelength_f32, film::film_extremum_wavelength, (ambient: T, film_index: T, thickness: T, angle: T, order: T) -> T);
export!("Film thickness from two fringe wavelengths, in the wavelength unit; angle in radians.", rm_thinfilm_film_thickness_from_fringes, rm_thinfilm_film_thickness_from_fringes_f32, film::film_thickness_from_fringes, (ambient: T, film_index: T, angle: T, wavelength_1: T, wavelength_2: T) -> T);

/// Extract the low-byte error kind from a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_thinfilm_error_kind(code: i32) -> i32 {
    code & 255
}
/// Static nul-terminated name of the error kind in a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_thinfilm_error_kind_name(code: i32) -> *const c_char {
    match rm_thinfilm_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        RM_THINFILM_BAD_STD_DEV => c"bad_std_dev",
        RM_THINFILM_BAD_CORRELATION => c"bad_correlation",
        RM_THINFILM_UNAVAILABLE => c"unavailable",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Static nul-terminated core library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_thinfilm_version() -> *const c_char {
    static VERSION: [u8; ricemath_thinfilm::VERSION.len() + 1] = const {
        let mut source = ricemath_thinfilm::VERSION.as_bytes();
        let mut bytes = [0; ricemath_thinfilm::VERSION.len() + 1];
        let mut remaining: &mut [u8] = &mut bytes;
        while let (Some((src, rest)), Some((dst, tail))) =
            (source.split_first(), remaining.split_first_mut())
        {
            *dst = *src;
            source = rest;
            remaining = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem, ptr};
    use ricemath_thinfilm::{angles, interface};
    macro_rules! call {
        ($f:ident($($a:expr),*)) => {{
            // SAFETY: test pointers refer to live, aligned values, or are null for rejection.
            unsafe { $f($($a),*, ptr::null_mut()) }
        }};
    }
    macro_rules! complex_bits {
        ($z:ident; $f:ident($($a:expr),*) => $expected:expr) => {{
            assert_eq!(call!($f($($a),*, &raw mut $z)), 0);
            let expected = $expected?;
            assert_eq!($z.re.to_bits(), expected.re.to_bits());
            assert_eq!($z.im.to_bits(), expected.im.to_bits());
        }};
    }
    macro_rules! scalar_bits {
        ($v:ident; $f:ident($($a:expr),*) => $expected:expr) => {{
            assert_eq!(call!($f($($a),*, &raw mut $v)), 0);
            assert_eq!($v.to_bits(), $expected?.to_bits());
        }};
    }
    macro_rules! detail_call {
        ($d:ident; $f:ident($($arg:expr),*)) => {{
            // SAFETY: distinct live aligned output and detail, or null for rejection.
            unsafe { $f($($arg),*, &raw mut $d) }
        }};
    }
    macro_rules! failure {
        ($d:ident, $v:ident, $z:ident, $air:ident, $t:ty; $code:expr, $field:expr, $reason:expr; $f:ident($($arg:expr),*)) => {{
            $d = dirty_detail();
            assert_eq!(detail_call!($d; $f($($arg),*)), $code);
            assert_detail(&$d, $code, $field, $reason);
            assert_eq!(call!($f($($arg),*)), $code);
            assert_eq!($v.to_bits(), { let marker: $t = 42.0; marker.to_bits() });
            assert_eq!($z.re.to_bits(), $air.re.to_bits());
            assert_eq!($z.im.to_bits(), $air.im.to_bits());
        }};
    }
    macro_rules! array_bits {
        ($v:ident; $f:ident($($a:expr),*) => $expected:expr) => {{
            assert_eq!(call!($f($($a),*, $v.as_mut_ptr())), 0);
            let expected = $expected?;
            for (actual, expected) in $v.iter().zip(expected) { assert_eq!(actual.to_bits(), expected.to_bits()); }
        }};
    }
    macro_rules! remaining_precision {
        ($test:ident, $t:ty; $film_reflection:ident, $film_transmission:ident, $film_reflectance:ident, $film_transmittance:ident, $stack_reflection:ident, $stack_transmission:ident, $stack_reflectance:ident, $stack_transmittance:ident, $stack_absorptance:ident, $internal_transmittance:ident, $cascade_reflectance:ident, $cascade_transmittance:ident, $slab_reflectance:ident, $slab_transmittance:ident, $ellipsometric_angles:ident, $pseudo_dielectric:ident, $tristimulus:ident, $chromaticity:ident, $cielab:ident, $quarter_wave_thickness:ident, $bragg_reflectance:ident, $bragg_bandwidth:ident) => {
            mod $test {
                use super::*;
                use ricemath_thinfilm::{film, stack, incoherent, ellipsometry, color, quarterwave};
                #[test]
                fn remaining_values() -> Result<(), Error> {
                    let substrate = RmThinfilmComplex::<$t> { re: 1.5, im: 0.0 };
                    let film = RmThinfilmLayer { index: RmThinfilmComplex { re: 1.38, im: 0.0 }, thickness: 99.6 };
                    let layers = [RmThinfilmLayer { index: RmThinfilmComplex { re: 2.4, im: 0.0 }, thickness: 57.3 }, film];
                    let core_layers = layers.map(Layer::from);
                    let slab = RmThinfilmLayer { index: substrate, thickness: 1000.0 };
                    let absorbing = RmThinfilmLayer { index: RmThinfilmComplex { re: 1.5, im: 0.001 }, thickness: 1000.0 };
                    let mut z = substrate;
                    let mut v: $t = 42.0;
                    for (code, pol) in [(0, Polarization::S), (1, Polarization::P)] {
                        complex_bits!(z; $film_reflection(code, 1.0, &raw const film, &raw const substrate, 550.0, 0.3) => film::film_reflection(pol, 1.0, film.into(), substrate.into(), 550.0, 0.3));
                        complex_bits!(z; $film_transmission(code, 1.0, &raw const film, &raw const substrate, 550.0, 0.3) => film::film_transmission(pol, 1.0, film.into(), substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $film_reflectance(code, 1.0, &raw const film, &raw const substrate, 550.0, 0.3) => film::film_reflectance(pol, 1.0, film.into(), substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $film_transmittance(code, 1.0, &raw const film, &raw const substrate, 550.0, 0.3) => film::film_transmittance(pol, 1.0, film.into(), substrate.into(), 550.0, 0.3));
                        complex_bits!(z; $stack_reflection(code, 1.0, layers.as_ptr(), 2, &raw const substrate, 550.0, 0.3) => stack::stack_reflection(pol, 1.0, &core_layers, substrate.into(), 550.0, 0.3));
                        complex_bits!(z; $stack_transmission(code, 1.0, layers.as_ptr(), 2, &raw const substrate, 550.0, 0.3) => stack::stack_transmission(pol, 1.0, &core_layers, substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $stack_reflectance(code, 1.0, layers.as_ptr(), 2, &raw const substrate, 550.0, 0.3) => stack::stack_reflectance(pol, 1.0, &core_layers, substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $stack_transmittance(code, 1.0, layers.as_ptr(), 2, &raw const substrate, 550.0, 0.3) => stack::stack_transmittance(pol, 1.0, &core_layers, substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $stack_absorptance(code, 1.0, layers.as_ptr(), 2, &raw const substrate, 550.0, 0.3) => stack::stack_absorptance(pol, 1.0, &core_layers, substrate.into(), 550.0, 0.3));
                        scalar_bits!(v; $slab_reflectance(code, 1.0, &raw const slab, 1.0, 550.0, 0.3) => incoherent::slab_reflectance(pol, 1.0, slab.into(), 1.0, 550.0, 0.3));
                        scalar_bits!(v; $slab_transmittance(code, 1.0, &raw const slab, 1.0, 550.0, 0.3) => incoherent::slab_transmittance(pol, 1.0, slab.into(), 1.0, 550.0, 0.3));
                    }
                    scalar_bits!(v; $internal_transmittance(&raw const absorbing, 0.0, 550.0) => incoherent::internal_transmittance(absorbing.into(), 0.0, 550.0));
                    scalar_bits!(v; $cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9) => incoherent::cascade_reflectance::<$t>(0.04, 0.96, 0.04, 0.96, 0.04, 0.9));
                    scalar_bits!(v; $cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9) => incoherent::cascade_transmittance::<$t>(0.96, 0.04, 0.04, 0.96, 0.9));
                    let air = Complex::real(1.0);
                    let rp: RmThinfilmComplex<$t> = interface::fresnel_reflection(Polarization::P, air, substrate.into(), 0.5)?.into();
                    let rs: RmThinfilmComplex<$t> = interface::fresnel_reflection(Polarization::S, air, substrate.into(), 0.5)?.into();
                    let mut pair: [$t; 2] = [42.0; 2];
                    let mut triple: [$t; 3] = [42.0; 3];
                    array_bits!(pair; $ellipsometric_angles(&raw const rp, &raw const rs) => ellipsometry::ellipsometric_angles(rp.into(), rs.into()));
                    complex_bits!(z; $pseudo_dielectric(&raw const rp, &raw const rs, 1.0, (5236.0 / 10000.0)) => ellipsometry::pseudo_dielectric(rp.into(), rs.into(), 1.0, (5236.0 / 10000.0)));
                    let spectrum: [$t; 5] = [1.0; 5];
                    let weights: [$t; 5] = [0.1, 0.2, 0.3, 0.2, 0.1];
                    array_bits!(triple; $tristimulus(spectrum.as_ptr(), weights.as_ptr(), weights.as_ptr(), weights.as_ptr(), 5) => color::tristimulus(&spectrum, &weights, &weights, &weights));
                    let xyz: [$t; 3] = [0.3, 0.4, 0.3];
                    let white: [$t; 3] = [0.9505, 1.0, 1.089];
                    array_bits!(pair; $chromaticity(xyz.as_ptr()) => color::chromaticity(xyz));
                    array_bits!(triple; $cielab(xyz.as_ptr(), white.as_ptr()) => color::cielab(xyz, white));
                    scalar_bits!(v; $quarter_wave_thickness(1.38, 550.0, 0.0) => quarterwave::quarter_wave_thickness::<$t>(1.38, 550.0, 0.0));
                    scalar_bits!(v; $bragg_reflectance(2.4, 1.38, 5, 1.0, 1.5) => quarterwave::bragg_reflectance::<$t>(2.4, 1.38, 5, 1.0, 1.5));
                    scalar_bits!(v; $bragg_bandwidth(2.4, 1.38) => quarterwave::bragg_bandwidth::<$t>(2.4, 1.38));
                    Ok(())
                }
                #[test]
                fn remaining_errors() {
                    let air = RmThinfilmComplex::<$t> { re: 1.0, im: 0.0 };
                    let layer = RmThinfilmLayer { index: air, thickness: 0.0 };
                    let bad = RmThinfilmLayer { thickness: -1.0, ..layer };
                    let layers = [layer; 65];
                    let mut v: $t = 42.0;
                    let mut z = air;
                    let mut d;
                    d = dirty_detail();
                    assert_eq!(detail_call!(d; $stack_reflectance(0, 1.0, layers.as_ptr(), 65, &raw const air, 550.0, 0.3, &raw mut v)), 1025);
                    assert_eq!((d.code, d.set, d.expected, d.found), (1025, 3, 64, 65));
                    text(&d.field, "layers_len"); text(&d.reason, "must be at most 64");
                    assert_eq!(call!($stack_reflectance(0, 1.0, layers.as_ptr(), 65, &raw const air, 550.0, 0.3, &raw mut v)), 1025);
                    failure!(d, v, z, air, $t; 771, "layers", "the pointer is null"; $stack_reflectance(0, 1.0, ptr::null(), 0, &raw const air, 550.0, 0.3, &raw mut v));
                    failure!(d, v, z, air, $t; 769, "layers", "must be at least 0"; $stack_reflectance(0, 1.0, &raw const bad, 1, &raw const air, 550.0, 0.3, &raw mut v));
                    failure!(d, v, z, air, $t; 1537, "angle", "must be finite and in [0, pi/2)"; $film_reflection(0, 1.0, &raw const layer, &raw const air, 550.0, 2.0, &raw mut z));
                    failure!(d, v, z, air, $t; 257, "polarization", "the code is not 0 or 1"; $film_reflection(7, 1.0, &raw const layer, &raw const air, 550.0, 0.3, &raw mut z));
                    failure!(d, v, z, air, $t; 771, "film", "the pointer is null"; $film_reflectance(0, 1.0, ptr::null(), &raw const air, 550.0, 0.3, &raw mut v));
                    let samples: [$t; 3] = [0.0; 3];
                    let mut out: [$t; 3] = [42.0; 3];
                    for (len, weights, code, field, reason) in [(0, samples.as_ptr(), 257, "spectrum", "must not be empty"), (3, ptr::null(), 1027, "z_weights", "the pointer is null")] {
                        assert_eq!(detail_call!(d; $tristimulus(samples.as_ptr(), samples.as_ptr(), samples.as_ptr(), weights, len, out.as_mut_ptr())), code);
                        assert_detail(&d, code, field, reason);
                        assert_eq!(call!($tristimulus(samples.as_ptr(), samples.as_ptr(), samples.as_ptr(), weights, len, out.as_mut_ptr())), code);
                        assert_eq!(out.map(<$t>::to_bits), { let marker: $t = 42.0; [marker; 3] }.map(<$t>::to_bits));
                    }
                    assert_eq!(detail_call!(d; $chromaticity(samples.as_ptr(), out.as_mut_ptr())), 2);
                    assert_detail(&d, 2, "", "X + Y + Z is 0");
                    assert_eq!(call!($chromaticity(samples.as_ptr(), out.as_mut_ptr())), 2);
                    assert_eq!(out.map(<$t>::to_bits), { let marker: $t = 42.0; [marker; 3] }.map(<$t>::to_bits));
                    assert_eq!(call!($stack_reflectance(0, 1.0, &raw const layer, 0, &raw const air, 550.0, 0.3, &raw mut v)), 0);
                }
            }
        };
    }
    remaining_precision!(remaining_double, f64; rm_thinfilm_film_reflection, rm_thinfilm_film_transmission, rm_thinfilm_film_reflectance, rm_thinfilm_film_transmittance, rm_thinfilm_stack_reflection, rm_thinfilm_stack_transmission, rm_thinfilm_stack_reflectance, rm_thinfilm_stack_transmittance, rm_thinfilm_stack_absorptance, rm_thinfilm_internal_transmittance, rm_thinfilm_cascade_reflectance, rm_thinfilm_cascade_transmittance, rm_thinfilm_slab_reflectance, rm_thinfilm_slab_transmittance, rm_thinfilm_ellipsometric_angles, rm_thinfilm_pseudo_dielectric, rm_thinfilm_tristimulus, rm_thinfilm_chromaticity, rm_thinfilm_cielab, rm_thinfilm_quarter_wave_thickness, rm_thinfilm_bragg_reflectance, rm_thinfilm_bragg_bandwidth);
    remaining_precision!(remaining_single, f32; rm_thinfilm_film_reflection_f32, rm_thinfilm_film_transmission_f32, rm_thinfilm_film_reflectance_f32, rm_thinfilm_film_transmittance_f32, rm_thinfilm_stack_reflection_f32, rm_thinfilm_stack_transmission_f32, rm_thinfilm_stack_reflectance_f32, rm_thinfilm_stack_transmittance_f32, rm_thinfilm_stack_absorptance_f32, rm_thinfilm_internal_transmittance_f32, rm_thinfilm_cascade_reflectance_f32, rm_thinfilm_cascade_transmittance_f32, rm_thinfilm_slab_reflectance_f32, rm_thinfilm_slab_transmittance_f32, rm_thinfilm_ellipsometric_angles_f32, rm_thinfilm_pseudo_dielectric_f32, rm_thinfilm_tristimulus_f32, rm_thinfilm_chromaticity_f32, rm_thinfilm_cielab_f32, rm_thinfilm_quarter_wave_thickness_f32, rm_thinfilm_bragg_reflectance_f32, rm_thinfilm_bragg_bandwidth_f32);
    macro_rules! precision {
        ($test:ident $t:ty; $normal:ident, $reflection:ident, $transmission:ident,
         $reflectance:ident, $transmittance:ident, $brewster:ident, $critical:ident, $refraction:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn values() -> Result<(), Error> {
                    let air: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.0, im: 0.0 };
                    let glass: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.5, im: 0.0 };
                    let absorbing: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.5, im: 0.01 };
                    let a = &raw const air;
                    let b = &raw const glass;
                    let mut z = air;
                    let marker: $t = 42.0;
                    let mut v = marker;
                    complex_bits!(z; $normal(&raw const absorbing, 0.5) => interface::normal_index(absorbing.into(), 0.5));
                    for (code, pol) in [(0, Polarization::S), (1, Polarization::P)] {
                        for xi in [0.0, 0.5] {
                            complex_bits!(z; $reflection(code, a, b, xi) => interface::fresnel_reflection(pol, air.into(), glass.into(), xi));
                            complex_bits!(z; $transmission(code, a, b, xi) => interface::fresnel_transmission(pol, air.into(), glass.into(), xi));
                            scalar_bits!(v; $reflectance(code, a, b, xi) => interface::interface_reflectance(pol, air.into(), glass.into(), xi));
                            scalar_bits!(v; $transmittance(code, a, b, xi) => interface::interface_transmittance(pol, air.into(), glass.into(), xi));
                        }
                    }
                    scalar_bits!(v; $brewster(1.0, 1.5) => angles::brewster_angle::<$t>(1.0, 1.5));
                    scalar_bits!(v; $critical(1.5, 1.0) => angles::critical_angle::<$t>(1.5, 1.0));
                    scalar_bits!(v; $refraction(1.0, 1.5, 0.5) => angles::refraction_angle::<$t>(1.0, 1.5, 0.5));
                    assert_eq!(call!($reflection(0, a, b, 0.0, &raw mut z)), 0);
                    let s = z;
                    assert_eq!(call!($reflection(1, a, b, 0.0, &raw mut z)), 0);
                    assert_eq!(z.re.to_bits(), (-s.re).to_bits());
                    assert_eq!(z.im.to_bits() << 1, s.im.to_bits() << 1);
                    Ok(())
                }
                #[test]
                fn error_details() {
                    let air = RmThinfilmComplex::<$t> { re: 1.0, im: 0.0 };
                    let bad = RmThinfilmComplex::<$t> { re: 0.0, im: 0.0 };
                    let mut v: $t = 42.0;
                    let mut z = air;
                    let mut d;
                    failure!(d, v, z, air, $t; 769, "angle", "must be at least 0 and less than pi/2";
                        $refraction(1.0, 1.5, 2.0, &raw mut v));
                    failure!(d, v, z, air, $t; 2, "", "no total internal reflection"; $critical(1.0, 1.5, &raw mut v));
                    failure!(d, v, z, air, $t; 513, "incident", "must be greater than 0";
                        $reflection(0, &raw const bad, &raw const air, 0.0, &raw mut z));
                    failure!(d, v, z, air, $t; 257, "polarization", "the code is not 0 or 1";
                        $reflection(2, &raw const air, &raw const air, 0.0, &raw mut z));
                    failure!(d, v, z, air, $t; 515, "incident", "the pointer is null";
                        $reflection(0, ptr::null(), &raw const air, 0.0, &raw mut z));
                    failure!(d, v, z, air, $t; 771, "out", "the pointer is null"; $brewster(1.0, 1.5, ptr::null_mut()));
                    // SAFETY: output and detail are distinct live aligned values.
                    assert_eq!(unsafe { $brewster(1.0, 1.5, &raw mut v, &raw mut d) }, 0);
                    assert_detail(&d, 0, "", "");
                }
                #[cfg(feature = "std")]
                #[test]
                fn concurrent_details() {
                    std::thread::scope(|scope| {
                        for (code, field) in [(769, "angle"), (2, ""), (257, "polarization"), (771, "out")] {
                            scope.spawn(move || {
                                let mut d = dirty_detail();
                                let mut out: $t = 42.0;
                                let z = RmThinfilmComplex { re: 1.0, im: 0.0 };
                                let status = match code {
                                    769 => detail_call!(d; $refraction(1.0, 1.5, 2.0, &raw mut out)),
                                    2 => detail_call!(d; $critical(1.0, 1.5, &raw mut out)),
                                    257 => detail_call!(d; $reflectance(
                                        2,
                                        &raw const z,
                                        &raw const z,
                                        0.0,
                                        &raw mut out
                                    )),
                                    _ => detail_call!(d; $brewster(1.0, 1.5, ptr::null_mut())),
                                };
                                assert_eq!(status, code);
                                assert_eq!(d.code, code);
                                text(&d.field, field);
                            });
                        }
                    });
                }
                #[test]
                fn errors() {
                    let air: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.0, im: 0.0 };
                    let glass: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.5, im: 0.0 };
                    let absorbing: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 1.5, im: 0.01 };
                    let marker: $t = 42.0;
                    let mut v = marker;
                    let a = &raw const air;
                    let b = &raw const glass;
                    let mut z = glass;
                    assert_eq!(call!($critical(1.0, 1.5, &raw mut v)), 2);
                    assert_eq!(v.to_bits(), marker.to_bits());
                    let bad: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 0.0, im: 0.0 };
                    for (pol, ni, xi, status) in [
                        (0, &raw const bad, 0.0, 513),
                        (0, a, -1.0, 1025),
                        (2, a, 0.0, 257),
                        (0, ptr::null(), 0.0, 515),
                    ] {
                        assert_eq!(call!($reflection(pol, ni, b, xi, &raw mut z)), status);
                        assert_eq!(z.re.to_bits(), glass.re.to_bits());
                        assert_eq!(z.im.to_bits(), glass.im.to_bits());
                    }
                    assert_eq!(call!($refraction(1.0, 1.5, 2.0, &raw mut v)), 769);
                    assert_eq!(v.to_bits(), marker.to_bits());
                    assert_eq!(call!($brewster(1.0, 1.5, ptr::null_mut())), 771);
                    assert_eq!(
                        call!($reflection(2, a, ptr::null(), 0.0, ptr::null_mut())),
                        771
                    );
                    let layer = RmThinfilmLayer {
                        index: absorbing,
                        thickness: 3.0,
                    };
                    let roundtrip: RmThinfilmLayer<$t> = Layer::from(layer).into();
                    assert_eq!(roundtrip.index.re.to_bits(), layer.index.re.to_bits());
                    assert_eq!(roundtrip.index.im.to_bits(), layer.index.im.to_bits());
                    assert_eq!(roundtrip.thickness.to_bits(), layer.thickness.to_bits());
                }
            }
        };
    }
    precision!(double f64;
        rm_thinfilm_normal_index, rm_thinfilm_fresnel_reflection, rm_thinfilm_fresnel_transmission, rm_thinfilm_interface_reflectance, rm_thinfilm_interface_transmittance, rm_thinfilm_brewster_angle, rm_thinfilm_critical_angle, rm_thinfilm_refraction_angle
    );
    precision!(single f32;
        rm_thinfilm_normal_index_f32, rm_thinfilm_fresnel_reflection_f32, rm_thinfilm_fresnel_transmission_f32, rm_thinfilm_interface_reflectance_f32, rm_thinfilm_interface_transmittance_f32, rm_thinfilm_brewster_angle_f32, rm_thinfilm_critical_angle_f32, rm_thinfilm_refraction_angle_f32
    );
    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        let unknown = Error::InvalidInput {
            name: "other",
            reason: "r",
        };
        assert_eq!(error_code(&unknown, &["index"]), 1);
        assert_eq!(polarization(2), None);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (513, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(rm_thinfilm_error_kind(code), code & 255);
            // SAFETY: the function returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_thinfilm_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the function returns a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_thinfilm_version()) };
        assert_eq!(version.to_bytes(), ricemath_thinfilm::VERSION.as_bytes());
        macro_rules! layout {
            ($ty:ty, $field:ident, $size:expr, $offset:expr) => {
                assert_eq!(mem::size_of::<$ty>(), $size);
                assert_eq!(mem::offset_of!($ty, $field), $offset);
            };
        }
        layout!(RmThinfilmComplex<f64>, im, 16, 8);
        layout!(RmThinfilmComplex<f32>, im, 8, 4);
        layout!(RmThinfilmLayer<f64>, thickness, 24, 16);
        layout!(RmThinfilmLayer<f32>, thickness, 12, 8);
    }
    fn dirty_detail() -> RmThinfilmErrorDetail {
        RmThinfilmErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn text(bytes: &[c_char], expected: &str) {
        let (prefix, tail) = bytes.split_at(expected.len());
        assert!(
            prefix
                .iter()
                .zip(expected.bytes())
                .all(|(a, b)| a.to_ne_bytes() == [b])
        );
        assert!(tail.iter().all(|b| *b == 0));
    }
    fn assert_detail(d: &RmThinfilmErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        text(&d.field, field);
        text(&d.reason, reason);
    }
    #[test]
    fn detail_layout_and_faults() {
        assert_eq!(size_of::<RmThinfilmErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:expr),*) => { $(assert_eq!(mem::offset_of!(RmThinfilmErrorDetail, $field), $offset);)* };
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
        for (name, reason, inputs, code) in [
            (
                "tangential_index",
                "must be at least 0",
                &[
                    "polarization",
                    "incident",
                    "transmitted",
                    "tangential_index",
                    "out",
                ][..],
                1025,
            ),
            ("front_transmittance_back", "r", &["x"][..], 1),
        ] {
            assert_detail(
                &fault_of(&Error::InvalidInput { name, reason }, inputs).detail(),
                code,
                name,
                reason,
            );
        }
        let reason = "the reflection series does not converge";
        assert_detail(
            &fault_of(&Error::NoValue { reason }, &[]).detail(),
            2,
            "",
            reason,
        );
        let fault = Fault {
            code: 1,
            field: "",
            reason: "",
            expected: Some(64),
            found: Some(0),
        };
        let d = fault.detail();
        assert_eq!((d.set, d.expected, d.found, d.index), (3, 64, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
    }
    #[test]
    fn text_boundaries() {
        for (source, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: source,
                reason: source,
                expected: None,
                found: None,
            }
            .detail();
            text(&d.field, expected);
            text(&d.reason, source);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_details() {
        let mut d = dirty_detail();
        let result = invoke(|| std::panic::resume_unwind(Box::new(())));
        assert_eq!(finish(result, &raw mut d), 4);
        assert_detail(&d, 4, "", "the library had an internal error");
    }
}
