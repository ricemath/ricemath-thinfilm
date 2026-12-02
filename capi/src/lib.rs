//! Stateless C interface. Outputs are written only on success; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_thinfilm::{Complex, Error, Layer, Polarization};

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
fn invoke<R>(inputs: &[&str], call: impl FnOnce() -> Result<R, Error>) -> Result<R, i32> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call))
        .map_err(|_| RM_THINFILM_PANIC)?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| error_code(&e, inputs))
}

macro_rules! abi {
    (@type $t:ty, T) => { $t };
    (@type $t:ty, Pol) => { i32 };
    (@type $t:ty, u32) => { u32 };
    (@type $t:ty, Complex) => { *const RmThinfilmComplex<$t> };
    (@type $t:ty, Layer) => { *const RmThinfilmLayer<$t> };
    (@out $t:ty, T) => { $t };
    (@out $t:ty, Complex) => { RmThinfilmComplex<$t> };
    (@null Complex, $a:ident) => { $a.is_null() };
    (@null Layer, $a:ident) => { $a.is_null() };
    (@null $kind:ident, $a:ident) => { false };
    (@pol Pol, $a:ident, $inputs:ident) => {
        let Some($a) = polarization($a) else {
            return argument_code(RM_THINFILM_INVALID_INPUT, stringify!($a), $inputs);
        };
    };
    (@pol $kind:ident, $a:ident, $inputs:ident) => {};
    (@read Complex, $a:ident) => {
        // SAFETY: null was rejected; the caller guarantees a valid aligned input.
        let $a = Complex::from(unsafe { $a.read() });
    };
    (@read Layer, $a:ident) => {
        // SAFETY: null was rejected; the caller guarantees a valid aligned input.
        let $a = Layer::from(unsafe { $a.read() });
    };
    (@read $kind:ident, $a:ident) => {};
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
        /// No pointed-to memory may be concurrently modified during this call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!(@type $t, $kind),)* out: *mut abi!(@out $t, $out)) -> i32 {
            let inputs = &[$(stringify!($a),)* "out"];
            $(if abi!(@null $kind, $a) {
                return argument_code(RM_THINFILM_NULL_POINTER, stringify!($a), inputs);
            })*
            if out.is_null() { return argument_code(RM_THINFILM_NULL_POINTER, "out", inputs); }
            $(abi!(@pol $kind, $a, inputs);)*
            $(abi!(@read $kind, $a);)*
            match invoke(inputs, || ricemath_thinfilm::$module::$core($($a),*)) {
                Ok(value) => {
                    // SAFETY: null was rejected; the caller guarantees writable aligned output.
                    unsafe { out.write(value.into()); }
                    RM_THINFILM_OK
                }
                Err(code) => code,
            }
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
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    use ricemath_thinfilm::{angles, interface};

    macro_rules! call {
        ($f:ident($($a:expr),*)) => {{
            // SAFETY: test pointers refer to live, aligned values, or are null for rejection.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! complex_bits {
                    ($z:ident, $f:ident($($a:expr),*), $expected:expr) => {{
                        assert_eq!(call!($f($($a),*, &raw mut $z)), 0);
                        let expected = $expected?;
                        assert_eq!($z.re.to_bits(), expected.re.to_bits());
                        assert_eq!($z.im.to_bits(), expected.im.to_bits());
                    }};
                }
    macro_rules! scalar_bits {
                    ($v:ident, $f:ident($($a:expr),*), $expected:expr) => {{
                        assert_eq!(call!($f($($a),*, &raw mut $v)), 0);
                        assert_eq!($v.to_bits(), $expected?.to_bits());
                    }};
                }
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
                    complex_bits!(
                        z,
                        $normal(&raw const absorbing, 0.5),
                        interface::normal_index(absorbing.into(), 0.5)
                    );
                    for (code, pol) in [(0, Polarization::S), (1, Polarization::P)] {
                        for xi in [0.0, 0.5] {
                            complex_bits!(
                                z,
                                $reflection(code, a, b, xi),
                                interface::fresnel_reflection(pol, air.into(), glass.into(), xi)
                            );
                            complex_bits!(
                                z,
                                $transmission(code, a, b, xi),
                                interface::fresnel_transmission(pol, air.into(), glass.into(), xi)
                            );
                            scalar_bits!(
                                v,
                                $reflectance(code, a, b, xi),
                                interface::interface_reflectance(pol, air.into(), glass.into(), xi)
                            );
                            scalar_bits!(
                                v,
                                $transmittance(code, a, b, xi),
                                interface::interface_transmittance(
                                    pol,
                                    air.into(),
                                    glass.into(),
                                    xi
                                )
                            );
                        }
                    }
                    scalar_bits!(
                        v,
                        $brewster(1.0, 1.5),
                        angles::brewster_angle::<$t>(1.0, 1.5)
                    );
                    scalar_bits!(
                        v,
                        $critical(1.5, 1.0),
                        angles::critical_angle::<$t>(1.5, 1.0)
                    );
                    scalar_bits!(
                        v,
                        $refraction(1.0, 1.5, 0.5),
                        angles::refraction_angle::<$t>(1.0, 1.5, 0.5)
                    );
                    assert_eq!(call!($reflection(0, a, b, 0.0, &raw mut z)), 0);
                    let s = z;
                    assert_eq!(call!($reflection(1, a, b, 0.0, &raw mut z)), 0);
                    assert_eq!(z.re.to_bits(), (-s.re).to_bits());
                    assert_eq!(z.im.to_bits() << 1, s.im.to_bits() << 1);
                    Ok(())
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
                    let mut z;
                    assert_eq!(call!($critical(1.0, 1.5, &raw mut v)), 2);
                    assert_eq!(v.to_bits(), marker.to_bits());
                    let bad: RmThinfilmComplex<$t> = RmThinfilmComplex { re: 0.0, im: 0.0 };
                    z = glass;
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
        rm_thinfilm_normal_index,
        rm_thinfilm_fresnel_reflection,
        rm_thinfilm_fresnel_transmission,
        rm_thinfilm_interface_reflectance,
        rm_thinfilm_interface_transmittance,
        rm_thinfilm_brewster_angle,
        rm_thinfilm_critical_angle,
        rm_thinfilm_refraction_angle
    );
    precision!(single f32;
        rm_thinfilm_normal_index_f32,
        rm_thinfilm_fresnel_reflection_f32,
        rm_thinfilm_fresnel_transmission_f32,
        rm_thinfilm_interface_reflectance_f32,
        rm_thinfilm_interface_transmittance_f32,
        rm_thinfilm_brewster_angle_f32,
        rm_thinfilm_critical_angle_f32,
        rm_thinfilm_refraction_angle_f32
    );

    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "r"
                },
                &["index"]
            ),
            1
        );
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
                assert_eq!(size_of::<$ty>(), $size);
                assert_eq!(offset_of!($ty, $field), $offset);
            };
        }
        layout!(RmThinfilmComplex<f64>, im, 16, 8);
        layout!(RmThinfilmComplex<f32>, im, 8, 4);
        layout!(RmThinfilmLayer<f64>, thickness, 24, 16);
        layout!(RmThinfilmLayer<f32>, thickness, 12, 8);
    }
}
