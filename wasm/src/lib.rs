//! Numbered WebAssembly calls over the Rust core; no mathematical formulas live here.
use core::{cell::RefCell, ffi::CStr};
use ricemath_thinfilm::{self as optics, Complex, Error, Float, Layer, Polarization};
use ricemath_thinfilm_capi as capi;
mod propagate;
use propagate::Precision;
/// Malformed call status.
pub const RM_THINFILM_WASM_BAD_CALL: i32 = 100;
macro_rules! names {
    ($($name:literal)*) => {
        /// Stable numerical function names without C prefix or precision suffix.
        pub const FUNCTION_NAMES: [&CStr; 58] = [$($name),*];
    };
}
names! {
    c"normal_index" c"fresnel_reflection" c"fresnel_transmission" c"interface_reflectance" c"interface_transmittance" c"brewster_angle" c"critical_angle" c"refraction_angle" c"film_reflection" c"film_transmission"
    c"film_reflectance" c"film_transmittance" c"internal_transmittance" c"cascade_reflectance" c"cascade_transmittance" c"slab_reflectance" c"slab_transmittance" c"pseudo_dielectric" c"quarter_wave_thickness" c"bragg_reflectance"
    c"bragg_bandwidth" c"ellipsometric_angles" c"chromaticity" c"cielab" c"stack_reflection" c"stack_transmission" c"stack_reflectance" c"stack_transmittance" c"stack_absorptance" c"tristimulus"
    c"tir_phase_shifts" c"tir_phase_difference" c"penetration_depth" c"xyz_from_cielab" c"cielch" c"delta_e76" c"delta_e2000" c"stack_ellipsometric_angles" c"rho_from_angles" c"ellipsometric_nsc"
    c"pseudo_dielectric_from_angles" c"film_phase_thickness" c"film_extremum_wavelength" c"film_thickness_from_fringes" c"incoherent_stack_reflectance" c"incoherent_stack_transmittance" c"incoherent_stack_absorptance" c"ideal_ar_index" c"quarter_wave_ar_reflectance" c"v_coat_thicknesses"
    c"stack_layer_absorptance" c"stack_layer_absorptances" c"stack_flux_at" c"stack_absorption_density" c"rough_reflection" c"debye_waller_reflection" c"rough_transmission" c"rough_interface_reflectance"

}
/// A malformed call or a core failure with C error details.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// Invalid number, count, or argument encoding.
    BadCall(&'static str),
    /// Core failure encoded by the C library.
    Core(capi::Fault),
}
fn bad() -> Fault {
    Fault::BadCall("invalid function number or argument list")
}
fn take<'a>(args: &mut &'a [f64], count: usize) -> Result<&'a [f64], Fault> {
    let values = args.get(..count).ok_or_else(bad)?;
    *args = args.get(count..).ok_or_else(bad)?;
    Ok(values)
}
fn scalar<T: Float>(args: &mut &[f64]) -> Result<T, Fault> {
    let (&value, rest) = args.split_first().ok_or_else(bad)?;
    *args = rest;
    Ok(T::from_f64(value))
}
fn complex<T: Float>(args: &mut &[f64]) -> Result<Complex<T>, Fault> {
    Ok(Complex::new(scalar(args)?, scalar(args)?))
}
fn triple<T: Float>(args: &mut &[f64]) -> Result<[T; 3], Fault> {
    Ok([scalar(args)?, scalar(args)?, scalar(args)?])
}
fn layer<T: Float>(args: &mut &[f64]) -> Result<Layer<T>, Fault> {
    Ok(Layer::new(complex(args)?, scalar(args)?))
}
fn pol(args: &mut &[f64]) -> Result<Polarization, Fault> {
    match scalar::<f64>(args)?.to_bits() {
        0 | 0x8000_0000_0000_0000 => Ok(Polarization::S),
        bits if bits == 1.0_f64.to_bits() => Ok(Polarization::P),
        _ => Err(Fault::Core(capi::fault_of(
            &Error::InvalidInput {
                name: "polarization",
                reason: "the code is not 0 or 1",
            },
            &["polarization"],
        ))),
    }
}
fn slice<T: Float>(args: &mut &[f64]) -> Result<Vec<T>, Fault> {
    let count = scalar::<f64>(args)?
        .to_string()
        .parse::<usize>()
        .map_err(|_| bad())?;
    Ok(take(args, count)?
        .iter()
        .copied()
        .map(T::from_f64)
        .collect())
}
fn scalar_result<T: Float>(value: T) -> [T; 1] {
    [value]
}
fn complex_result<T: Float>(value: Complex<T>) -> [T; 2] {
    [value.re, value.im]
}
fn array_result<T: Float, const N: usize>(value: [T; N]) -> [T; N] {
    value
}
macro_rules! dispatch {
    ($args:expr, $out:ident, $module:ident::$name:ident, ($($arg:ident: $read:path),*); $convert:ident) => {{
        $(let $arg = $read($args)?;)*
        if !$args.is_empty() { return Err(bad()); }
        let value = optics::$module::$name($($arg),*).map_err(|e| Fault::Core(capi::fault_of(&e, &[$(stringify!($arg)),*])))?;
        $out.extend($convert(value).map(Float::to_f64));
    }};
}
macro_rules! calls {
    ($($number:literal / $count:literal => $module:ident::$name:ident ($($arg:ident: $read:path),*); $convert:ident;)*) => {
        /// Execute one numbered call, replacing the result list.
        /// # Errors
        /// Returns `BadCall` for malformed lists or unavailable numbers, or a core failure.
        pub fn call<T: Float>(function: u32, mut args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > 16_777_216 { return Err(bad()); }
            match function {
                $($number => { if args.len() != $count { return Err(bad()); } dispatch!(&mut args, out, $module::$name, ($($arg: $read),*); $convert); })*
                29 => tristimulus::<T>(&mut args, out)?,
                24..=28 | 37 | 44..=46 | 50..=53 => stack_call::<T>(function, &mut args, out)?,
                _ => return Err(bad()),
            }
            Ok(())
        }
    };
}
calls! {
    0 / 3 => interface::normal_index (index: complex::<T>, tangential_index: scalar::<T>); complex_result;
    1 / 6 => interface::fresnel_reflection (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>); complex_result;
    2 / 6 => interface::fresnel_transmission (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>); complex_result;
    3 / 6 => interface::interface_reflectance (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>); scalar_result;
    4 / 6 => interface::interface_transmittance (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>); scalar_result;
    5 / 2 => angles::brewster_angle (incident: scalar::<T>, transmitted: scalar::<T>); scalar_result;
    6 / 2 => angles::critical_angle (incident: scalar::<T>, transmitted: scalar::<T>); scalar_result;
    7 / 3 => angles::refraction_angle (incident: scalar::<T>, transmitted: scalar::<T>, angle: scalar::<T>); scalar_result;
    8 / 9 => film::film_reflection (polarization: pol, ambient: scalar::<T>, film: layer::<T>, substrate: complex::<T>, wavelength: scalar::<T>, angle: scalar::<T>); complex_result;
    9 / 9 => film::film_transmission (polarization: pol, ambient: scalar::<T>, film: layer::<T>, substrate: complex::<T>, wavelength: scalar::<T>, angle: scalar::<T>); complex_result;
    10 / 9 => film::film_reflectance (polarization: pol, ambient: scalar::<T>, film: layer::<T>, substrate: complex::<T>, wavelength: scalar::<T>, angle: scalar::<T>); scalar_result;
    11 / 9 => film::film_transmittance (polarization: pol, ambient: scalar::<T>, film: layer::<T>, substrate: complex::<T>, wavelength: scalar::<T>, angle: scalar::<T>); scalar_result;
    12 / 5 => incoherent::internal_transmittance (layer: layer::<T>, tangential_index: scalar::<T>, wavelength: scalar::<T>); scalar_result;
    13 / 6 => incoherent::cascade_reflectance (front_reflectance: scalar::<T>, front_transmittance: scalar::<T>, front_reflectance_back: scalar::<T>, front_transmittance_back: scalar::<T>, back_reflectance: scalar::<T>, internal: scalar::<T>); scalar_result;
    14 / 5 => incoherent::cascade_transmittance (front_transmittance: scalar::<T>, front_reflectance_back: scalar::<T>, back_reflectance: scalar::<T>, back_transmittance: scalar::<T>, internal: scalar::<T>); scalar_result;
    15 / 8 => incoherent::slab_reflectance (polarization: pol, ambient: scalar::<T>, slab: layer::<T>, exit: scalar::<T>, wavelength: scalar::<T>, angle: scalar::<T>); scalar_result;
    16 / 8 => incoherent::slab_transmittance (polarization: pol, ambient: scalar::<T>, slab: layer::<T>, exit: scalar::<T>, wavelength: scalar::<T>, angle: scalar::<T>); scalar_result;
    17 / 6 => ellipsometry::pseudo_dielectric (r_p: complex::<T>, r_s: complex::<T>, ambient: scalar::<T>, angle: scalar::<T>); complex_result;
    18 / 3 => quarterwave::quarter_wave_thickness (index: scalar::<T>, wavelength: scalar::<T>, tangential_index: scalar::<T>); scalar_result;
    19 / 5 => quarterwave::bragg_reflectance (high: scalar::<T>, low: scalar::<T>, pairs: integer::<u32>, ambient: scalar::<T>, substrate: scalar::<T>); scalar_result;
    20 / 2 => quarterwave::bragg_bandwidth (high: scalar::<T>, low: scalar::<T>); scalar_result;
    21 / 4 => ellipsometry::ellipsometric_angles (r_p: complex::<T>, r_s: complex::<T>); array_result;
    22 / 3 => color::chromaticity (xyz: triple::<T>); array_result;
    23 / 6 => color::cielab (xyz: triple::<T>, white: triple::<T>); array_result;
    30 / 3 => angles::tir_phase_shifts (incident: scalar::<T>, transmitted: scalar::<T>, angle: scalar::<T>); array_result;
    31 / 3 => angles::tir_phase_difference (incident: scalar::<T>, transmitted: scalar::<T>, angle: scalar::<T>); scalar_result;
    32 / 4 => angles::penetration_depth (incident: scalar::<T>, transmitted: scalar::<T>, angle: scalar::<T>, wavelength: scalar::<T>); scalar_result;
    33 / 6 => color::xyz_from_cielab (lab: triple::<T>, white: triple::<T>); array_result;
    34 / 3 => color::cielch (lab: triple::<T>); array_result;
    35 / 6 => color::delta_e76 (lab1: triple::<T>, lab2: triple::<T>); scalar_result;
    36 / 6 => color::delta_e2000 (lab1: triple::<T>, lab2: triple::<T>); scalar_result;
    38 / 2 => ellipsometry::rho_from_angles (psi: scalar::<T>, delta: scalar::<T>); complex_result;
    39 / 2 => ellipsometry::ellipsometric_nsc (psi: scalar::<T>, delta: scalar::<T>); array_result;
    40 / 4 => ellipsometry::pseudo_dielectric_from_angles (psi: scalar::<T>, delta: scalar::<T>, ambient: scalar::<T>, angle: scalar::<T>); complex_result;
    41 / 6 => film::film_phase_thickness (ambient: scalar::<T>, film: layer::<T>, wavelength: scalar::<T>, angle: scalar::<T>); complex_result;
    42 / 5 => film::film_extremum_wavelength (ambient: scalar::<T>, film_index: scalar::<T>, thickness: scalar::<T>, angle: scalar::<T>, order: scalar::<T>); scalar_result;
    43 / 5 => film::film_thickness_from_fringes (ambient: scalar::<T>, film_index: scalar::<T>, angle: scalar::<T>, wavelength_1: scalar::<T>, wavelength_2: scalar::<T>); scalar_result;
    47 / 2 => quarterwave::ideal_ar_index (ambient: scalar::<T>, substrate: scalar::<T>); scalar_result;
    48 / 3 => quarterwave::quarter_wave_ar_reflectance (ambient: scalar::<T>, film: scalar::<T>, substrate: scalar::<T>); scalar_result;
    49 / 5 => quarterwave::v_coat_thicknesses (ambient: scalar::<T>, outer: scalar::<T>, inner: scalar::<T>, substrate: scalar::<T>, wavelength: scalar::<T>); array_result;
    54 / 8 => interface::rough_reflection (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>, wavelength: scalar::<T>, roughness: scalar::<T>); complex_result;
    55 / 8 => interface::debye_waller_reflection (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>, wavelength: scalar::<T>, roughness: scalar::<T>); complex_result;
    56 / 8 => interface::rough_transmission (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>, wavelength: scalar::<T>, roughness: scalar::<T>); complex_result;
    57 / 8 => interface::rough_interface_reflectance (polarization: pol, incident: complex::<T>, transmitted: complex::<T>, tangential_index: scalar::<T>, wavelength: scalar::<T>, roughness: scalar::<T>); scalar_result;
}
fn integer<I: core::str::FromStr>(args: &mut &[f64]) -> Result<I, Fault> {
    scalar::<f64>(args)?.to_string().parse().map_err(|_| bad())
}
fn layers<T: Float>(args: &mut &[f64]) -> Result<Vec<Layer<T>>, Fault> {
    let count = integer::<usize>(args)?;
    let mut values = take(args, count.checked_mul(3).ok_or_else(bad)?)?;
    (0..count).map(|_| layer(&mut values)).collect()
}
fn check_stack_count(function: u32, args: &[f64]) -> Result<(), Fault> {
    let prefix = if function == 37 { 1 } else { 2 };
    let mut count_args = args.get(prefix..).ok_or_else(bad)?;
    let count = integer::<usize>(&mut count_args)?;
    let suffix = match function {
        44..=46 => 3,
        50 => 5,
        52 | 53 => 6,
        _ => 4,
    };
    let expected = count
        .checked_mul(3)
        .and_then(|n| n.checked_add(prefix + 1 + suffix))
        .ok_or_else(bad)?;
    if args.len() != expected {
        return Err(bad());
    }
    Ok(())
}
fn stack_inputs(function: u32) -> &'static [&'static str] {
    if (44..=46).contains(&function) {
        &[
            "polarization",
            "ambient",
            "layers",
            "exit",
            "wavelength",
            "angle",
        ][..]
    } else if function == 37 {
        &["ambient", "layers", "substrate", "wavelength", "angle"][..]
    } else {
        &[
            "polarization",
            "ambient",
            "layers",
            "substrate",
            "wavelength",
            "angle",
            "layer",
            "depth",
        ][..]
    }
}
fn stack_call<T: Float>(function: u32, args: &mut &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    check_stack_count(function, args)?;
    let polarization = if function == 37 {
        Polarization::S
    } else {
        pol(args)?
    };
    let ambient = scalar::<T>(args)?;
    let layers = layers::<T>(args)?;
    let incoherent = (44..=46).contains(&function);
    let substrate = if incoherent {
        Complex::real(scalar::<T>(args)?)
    } else {
        complex::<T>(args)?
    };
    let wavelength = scalar::<T>(args)?;
    let angle = scalar::<T>(args)?;
    let layer = if matches!(function, 50 | 52 | 53) {
        integer::<usize>(args)?
    } else {
        0
    };
    let depth = if matches!(function, 52 | 53) {
        scalar::<T>(args)?
    } else {
        T::ZERO
    };
    if !args.is_empty() {
        return Err(bad());
    }
    let inputs = stack_inputs(function);
    let fault = |e| Fault::Core(capi::fault_of(&e, inputs));
    macro_rules! stack_value {
        ($module:ident::$name:ident; $convert:ident, $substrate:expr $(, $extra:expr)*) => {{
            let value = optics::$module::$name(polarization, ambient, &layers, $substrate, wavelength, angle $(, $extra)*).map_err(fault)?;
            out.extend($convert(value).map(Float::to_f64));
        }};
    }
    match function {
        24 => stack_value!(stack::stack_reflection; complex_result, substrate),
        25 => stack_value!(stack::stack_transmission; complex_result, substrate),
        26 => stack_value!(stack::stack_reflectance; scalar_result, substrate),
        27 => stack_value!(stack::stack_transmittance; scalar_result, substrate),
        28 => stack_value!(stack::stack_absorptance; scalar_result, substrate),
        37 => {
            let value = optics::ellipsometry::stack_ellipsometric_angles(
                ambient, &layers, substrate, wavelength, angle,
            )
            .map_err(fault)?;
            out.extend(value.map(Float::to_f64));
        }
        44 => stack_value!(incoherent::incoherent_stack_reflectance; scalar_result, substrate.re),
        45 => stack_value!(incoherent::incoherent_stack_transmittance; scalar_result, substrate.re),
        46 => stack_value!(incoherent::incoherent_stack_absorptance; scalar_result, substrate.re),
        50 => stack_value!(stack::stack_layer_absorptance; scalar_result, substrate, layer),
        51 => {
            let mut values = vec![T::ZERO; layers.len()];
            optics::stack::stack_layer_absorptances(
                polarization,
                ambient,
                &layers,
                substrate,
                wavelength,
                angle,
                &mut values,
            )
            .map_err(fault)?;
            out.extend(values.into_iter().map(Float::to_f64));
        }
        52 => stack_value!(stack::stack_flux_at; scalar_result, substrate, layer, depth),
        53 => stack_value!(stack::stack_absorption_density; scalar_result, substrate, layer, depth),
        _ => return Err(bad()),
    }
    Ok(())
}
fn tristimulus<T: Float>(args: &mut &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let spectrum = slice::<T>(args)?;
    let x_weights = slice::<T>(args)?;
    let y_weights = slice::<T>(args)?;
    let z_weights: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let value =
        optics::color::tristimulus(&spectrum, &x_weights, &y_weights, &z_weights).map_err(|e| {
            Fault::Core(capi::fault_of(
                &e,
                &["spectrum", "x_weights", "y_weights", "z_weights"],
            ))
        })?;
    out.extend(value.map(Float::to_f64));
    Ok(())
}
fn zero_detail() -> capi::RmThinfilmErrorDetail {
    capi::RmThinfilmErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
fn detail(fault: Fault) -> capi::RmThinfilmErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::BadCall(reason) => {
            let mut d = zero_detail();
            d.code = RM_THINFILM_WASM_BAD_CALL;
            for (dst, src) in d.reason.iter_mut().zip(reason.bytes()) {
                *dst = core::ffi::c_char::from_ne_bytes([src]);
            }
            d
        }
    }
}
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: capi::RmThinfilmErrorDetail,
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: zero_detail() });
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from((ptr as usize) & 0xffff_ffff).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            call::<T>(function, &s.args, &mut s.out)
        }));
        s.detail = match result {
            Ok(Ok(())) => zero_detail(),
            Ok(Err(f)) => detail(f),
            Err(_) => {
                let mut d = zero_detail();
                d.code = capi::RM_THINFILM_PANIC;
                d
            }
        };
        if s.detail.code != 0 {
            s.out.clear();
        }
        s.detail.code
    })
}
/// Allocate `count` f64 argument slots; zero on failure. Views must be reacquired after allocation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_thinfilm_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        s.out.clear();
        s.args.clear();
        s.detail = zero_detail();
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        if count > 16_777_216 || s.args.try_reserve(count).is_err() {
            s.detail = detail(bad());
            return 0;
        }
        s.args.resize(count, 0.0);
        address(s.args.as_ptr())
    })
}
/// Uncertain call. Arguments: the lead value (only for functions that have one), the nominal
/// values, then the standard deviations. Result: values, standard deviations, notes, then the
/// gradient row by row. Notes are `kind + 256 * (input position + 1)`.
fn propagate_call<T: Precision>(function: u32, s: &mut State) -> i32 {
    fn fail(s: &mut State, reason: &'static str) -> i32 {
        s.out.clear();
        s.detail = detail(Fault::BadCall(reason));
        s.detail.code
    }
    let Some(name) = FUNCTION_NAMES
        .get(usize::try_from(function).unwrap_or(usize::MAX))
        .and_then(|n| n.to_str().ok())
    else {
        return fail(s, "unknown function");
    };
    let Some((kind, n, m)) = propagate::lookup(name) else {
        return fail(s, "the function has no uncertain form");
    };
    let lead_count = usize::from(kind != 0);
    if s.args.len() != lead_count + 2 * n {
        return fail(s, "invalid argument count");
    }
    let lead = if kind == 0 {
        0.0
    } else {
        s.args.first().copied().unwrap_or(f64::NAN)
    };
    let whole = lead.is_finite() && lead.fract() == 0.0;
    if (kind == 2 && !(whole && (0.0..=4_294_967_295.0).contains(&lead)))
        || (kind == 1 && !(whole && lead.abs() < 2.0e9))
    {
        return fail(s, "invalid lead argument");
    }
    let Some(rest) = s.args.get(lead_count..) else {
        return fail(s, "invalid argument count");
    };
    let body: Vec<T> = rest.iter().map(|x| T::from_f64(*x)).collect();
    let (v, sd) = body.split_at(n);
    let mut ov = vec![T::from_f64(f64::NAN); m];
    let mut os = ov.clone();
    let mut on = vec![0_i32; m];
    let mut g = vec![T::from_f64(f64::NAN); m * n];
    s.detail = zero_detail();
    let detail_ptr = &raw mut s.detail;
    let call = propagate::Call {
        lead,
        v: v.as_ptr(),
        s: sd.as_ptr(),
        ov: ov.as_mut_ptr(),
        os: os.as_mut_ptr(),
        on: on.as_mut_ptr(),
        g: g.as_mut_ptr(),
        d: detail_ptr,
    };
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        // SAFETY: the buffers have the extents the table gives for this function.
        unsafe { propagate::go(name, &call) }
    }));
    let Ok(Some(code)) = result else {
        return fail(s, "the function has no uncertain form");
    };
    s.out.clear();
    if code != 0 {
        return code;
    }
    s.out.extend(ov.iter().map(|x| x.to_f64()));
    s.out.extend(os.iter().map(|x| x.to_f64()));
    s.out.extend(on.iter().map(|x| f64::from(*x)));
    s.out.extend(g.iter().map(|x| x.to_f64()));
    0
}
fn run_propagate<T: Precision>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| propagate_call::<T>(function, s))
}
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $out:ty => $body:expr) => {
        #[doc = concat!("Module ABI: `", stringify!($name), "`; see docs/wasm.md.")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $out { $body }
    };
}
export!( rm_thinfilm_wasm_call(function: u32) -> i32 => run::<f64>(function) );
export!( rm_thinfilm_wasm_call_f32(function: u32) -> i32 => run::<f32>(function) );
export!( rm_thinfilm_wasm_propagate(function: u32) -> i32 => run_propagate::<f64>(function) );
export!( rm_thinfilm_wasm_propagate_f32(function: u32) -> i32 => run_propagate::<f32>(function) );
export!( rm_thinfilm_wasm_note_text(note: i32) -> u32 => address(capi::rm_thinfilm_uncertain_note_text(note)) );
export!(rm_thinfilm_wasm_result_ptr() -> u32 => STATE.with_borrow(|s| address(s.out.as_ptr())));
export!(rm_thinfilm_wasm_result_len() -> u32 => STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0)));
export!(rm_thinfilm_wasm_error_ptr() -> u32 => STATE.with_borrow(|s| address(&raw const s.detail)));
export!(rm_thinfilm_wasm_function_count() -> u32 => u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0));
export!( rm_thinfilm_wasm_function_name(function: u32) -> u32 => FUNCTION_NAMES .get(usize::try_from(function).unwrap_or(usize::MAX)) .map_or(0, |s| address(s.as_ptr())) );
export!( rm_thinfilm_wasm_status_name(status: i32) -> u32 => if status == RM_THINFILM_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_thinfilm_error_kind_name(status)) } );
export!(rm_thinfilm_wasm_version() -> u32 => address(capi::rm_thinfilm_version()));
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! case {
        ($module:ident::$name:ident, [$($flat:expr),*], ($($arg:expr),*); $convert:ident) => {{
            let number = FUNCTION_NAMES.iter().position(|s| s.to_bytes() == stringify!($name).as_bytes()).unwrap();
            let direct = optics::$module::$name($($arg),*).unwrap();
            let expected = $convert(direct).map(Float::to_f64);
            let args = [$($flat),*];
            let mut out = vec![99.0];
            call::<T>(u32::try_from(number).unwrap(), &args, &mut out).unwrap();
            assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
            check_export::<T>(u32::try_from(number).unwrap(), &args, &expected);
            check_counts::<T>(u32::try_from(number).unwrap(), &args);
        }};
    }
    fn check_counts<T: Float>(number: u32, args: &[f64]) {
        if number != 29 {
            check_bad::<T>(number, &args[..args.len() - 1]);
            let mut extra = args.to_vec();
            extra.push(0.0);
            check_bad::<T>(number, &extra);
        }
    }
    fn check_bad<T: Float>(number: u32, args: &[f64]) {
        STATE.with_borrow_mut(|s| {
            s.args = args.to_vec();
            s.out = vec![42.0];
        });
        assert_eq!(run::<T>(number), RM_THINFILM_WASM_BAD_CALL);
        STATE.with_borrow(|s| assert_eq!(s.out.len(), 0));
    }
    fn check_export<T: Float>(number: u32, args: &[f64], expected: &[f64]) {
        rm_thinfilm_wasm_args(u32::try_from(args.len()).unwrap());
        STATE.with_borrow_mut(|s| s.args.copy_from_slice(args));
        let status = if T::MANTISSA_DIGITS == 24 {
            rm_thinfilm_wasm_call_f32(number)
        } else {
            rm_thinfilm_wasm_call(number)
        };
        assert_eq!(status, 0);
        STATE.with_borrow(|s| {
            assert_eq!(
                s.out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
            );
            assert_eq!(s.detail, zero_detail());
            assert_eq!(rm_thinfilm_wasm_result_ptr(), address(s.out.as_ptr()));
        });
        assert_eq!(
            rm_thinfilm_wasm_result_len(),
            u32::try_from(expected.len()).unwrap()
        );
    }
    fn cases<T: Float>() {
        let n = T::from_f64;
        case!( angles::brewster_angle, [1.51, 1.0], (n(1.51), n(1.0)); scalar_result);
        case!( angles::critical_angle, [1.51, 1.0], (n(1.51), n(1.0)); scalar_result);
        case!( angles::refraction_angle, [1.51, 1.0, 0.3], (n(1.51), n(1.0), n(0.3)) ; scalar_result);
        case!( angles::tir_phase_shifts, [1.51, 1.0, 0.9], (n(1.51), n(1.0), n(0.9)) ; array_result);
        case!( angles::tir_phase_difference, [1.51, 1.0, 0.9], (n(1.51), n(1.0), n(0.9)) ; scalar_result);
        case!( angles::penetration_depth, [1.51, 1.0, 0.9, 551.1], (n(1.51), n(1.0), n(0.9), n(551.1)) ; scalar_result);
        case!( color::tristimulus, [2.0, 0.4, 0.7, 2.0, 0.3, 0.6, 2.0, 0.4, 0.8, 0.2, 0.5], ( &[n(0.4), n(0.7)], &[n(0.3), n(0.6)], &[n(0.4), n(0.8)], &[n(0.2), n(0.5)] ) ; array_result);
        case!( color::chromaticity, [20.1, 30.2, 40.3], ([n(20.1), n(30.2), n(40.3)]) ; array_result);
        case!( color::cielab, [20.1, 30.2, 40.3, 95.1, 100.0, 108.9], ([n(20.1), n(30.2), n(40.3)], [n(95.1), n(100.0), n(108.9)]) ; array_result);
        case!( color::xyz_from_cielab, [52.1, 12.2, -3.3, 95.1, 100.0, 108.9], ([n(52.1), n(12.2), n(-3.3)], [n(95.1), n(100.0), n(108.9)]) ; array_result);
        case!( color::cielch, [52.1, 12.2, -3.3], ([n(52.1), n(12.2), n(-3.3)]) ; array_result);
        case!( color::delta_e76, [52.1, 12.2, -3.3, 51.2, 14.1, 2.3], ([n(52.1), n(12.2), n(-3.3)], [n(51.2), n(14.1), n(2.3)]) ; scalar_result);
        case!( color::delta_e2000, [52.1, 12.2, -3.3, 51.2, 14.1, 2.3], ([n(52.1), n(12.2), n(-3.3)], [n(51.2), n(14.1), n(2.3)]) ; scalar_result);
        cases_more::<T>();
        remaining_cases::<T>();
    }
    fn cases_more<T: Float>() {
        let n = T::from_f64;
        case!( interface::normal_index, [1.51, 0.02, 0.31], (Complex::new(n(1.51), n(0.02)), n(0.31)) ; complex_result);
        case!( interface::fresnel_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31) ) ; complex_result);
        case!( interface::fresnel_transmission, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31) ) ; complex_result);
        case!( interface::interface_reflectance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31) ) ; scalar_result);
        case!( interface::interface_transmittance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31) ) ; scalar_result);
        case!( interface::rough_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31), n(551.1), n(2.1) ) ; complex_result);
        case!( interface::debye_waller_reflection, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31), n(551.1), n(2.1) ) ; complex_result);
        case!( interface::rough_transmission, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31), n(551.1), n(2.1) ) ; complex_result);
        case!( interface::rough_interface_reflectance, [1.0, 1.51, 0.01, 1.0, 0.01, 0.31, 551.1, 2.1], ( Polarization::P, Complex::new(n(1.51), n(0.01)), Complex::new(n(1.0), n(0.01)), n(0.31), n(551.1), n(2.1) ) ; scalar_result);
        case!( film::film_reflection, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], ( Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)), Complex::new(n(1.52), n(0.01)), n(551.1), n(0.9) ) ; complex_result);
        case!( film::film_transmission, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], ( Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)), Complex::new(n(1.52), n(0.01)), n(551.1), n(0.9) ) ; complex_result);
        case!( film::film_reflectance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], ( Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)), Complex::new(n(1.52), n(0.01)), n(551.1), n(0.9) ) ; scalar_result);
        case!( film::film_transmittance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 0.01, 551.1, 0.9], ( Polarization::P, n(1.01), Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)), Complex::new(n(1.52), n(0.01)), n(551.1), n(0.9) ) ; scalar_result);
        case!( film::film_phase_thickness, [1.01, 1.61, 0.02, 99.1, 551.1, 0.9], ( n(1.01), Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)), n(551.1), n(0.9) ) ; complex_result);
        case!( film::film_extremum_wavelength, [1.01, 1.61, 99.1, 0.9, 2.0], (n(1.01), n(1.61), n(99.1), n(0.9), n(2.0)) ; scalar_result);
        case!( film::film_thickness_from_fringes, [1.01, 1.61, 0.9, 551.1, 451.2], (n(1.01), n(1.61), n(0.9), n(551.1), n(451.2)) ; scalar_result);
    }
    fn remaining_cases<T: Float>() {
        let n = T::from_f64;
        let film = Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1));
        case!(incoherent::internal_transmittance, [1.61, 0.02, 99.1, 0.31, 551.1], (film, n(0.31), n(551.1)); scalar_result);
        case!(incoherent::cascade_reflectance, [0.1, 0.8, 0.12, 0.7, 0.2, 0.9], (n(0.1), n(0.8), n(0.12), n(0.7), n(0.2), n(0.9)); scalar_result);
        case!(incoherent::cascade_transmittance, [0.8, 0.12, 0.2, 0.7, 0.9], (n(0.8), n(0.12), n(0.2), n(0.7), n(0.9)); scalar_result);
        case!(incoherent::slab_reflectance, [1.0, 1.01, 1.61, 0.02, 99.1, 1.52, 551.1, 0.3], (Polarization::P, n(1.01), film, n(1.52), n(551.1), n(0.3)); scalar_result);
        case!(incoherent::slab_transmittance, [0.0, 1.01, 1.61, 0.02, 99.1, 1.52, 551.1, 0.3], (Polarization::S, n(1.01), film, n(1.52), n(551.1), n(0.3)); scalar_result);
        case!(quarterwave::quarter_wave_thickness, [1.61, 551.1, 0.31], (n(1.61), n(551.1), n(0.31)); scalar_result);
        case!(quarterwave::bragg_reflectance, [2.1, 1.4, 7.0, 1.01, 1.52], (n(2.1), n(1.4), 7, n(1.01), n(1.52)); scalar_result);
        case!(quarterwave::bragg_bandwidth, [2.1, 1.4], (n(2.1), n(1.4)); scalar_result);
        case!(quarterwave::ideal_ar_index, [1.01, 1.52], (n(1.01), n(1.52)); scalar_result);
        case!(quarterwave::quarter_wave_ar_reflectance, [1.01, 1.3, 1.52], (n(1.01), n(1.3), n(1.52)); scalar_result);
        case!(quarterwave::v_coat_thicknesses, [1.0, 2.2, 1.38, 4.0, 551.1], (n(1.0), n(2.2), n(1.38), n(4.0), n(551.1)); array_result);
        let rp = Complex::new(n(0.2), n(0.1));
        let rs = Complex::new(n(-0.3), n(0.05));
        case!(ellipsometry::ellipsometric_angles, [0.2, 0.1, -0.3, 0.05], (rp, rs); array_result);
        case!(ellipsometry::pseudo_dielectric, [0.2, 0.1, -0.3, 0.05, 1.01, 0.9], (rp, rs, n(1.01), n(0.9)); complex_result);
        case!(ellipsometry::rho_from_angles, [0.6, -1.2], (n(0.6), n(-1.2)); complex_result);
        case!(ellipsometry::ellipsometric_nsc, [0.6, -1.2], (n(0.6), n(-1.2)); array_result);
        case!(ellipsometry::pseudo_dielectric_from_angles, [0.6, -1.2, 1.01, 0.9], (n(0.6), n(-1.2), n(1.01), n(0.9)); complex_result);
        stack_cases::<T>();
        stack_edges::<T>();
    }
    fn stack_cases<T: Float>() {
        let n = T::from_f64;
        let layers = [
            Layer::new(Complex::new(n(1.61), n(0.02)), n(99.1)),
            Layer::new(Complex::new(n(2.1), n(0.03)), n(71.2)),
        ];
        let substrate = Complex::new(n(1.52), n(0.01));
        macro_rules! stack_case {
            ($name:ident; $convert:ident) => {
                case!(stack::$name, [1.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9], (Polarization::P, n(1.01), &layers, substrate, n(551.1), n(0.9)); $convert);
            };
        }
        stack_case!(stack_reflection; complex_result);
        stack_case!(stack_transmission; complex_result);
        stack_case!(stack_reflectance; scalar_result);
        stack_case!(stack_transmittance; scalar_result);
        stack_case!(stack_absorptance; scalar_result);
        case!(stack::stack_layer_absorptance, [1.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9, 1.0], (Polarization::P, n(1.01), &layers, substrate, n(551.1), n(0.9), 1); scalar_result);
        case!(stack::stack_flux_at, [1.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9, 1.0, 23.4], (Polarization::P, n(1.01), &layers, substrate, n(551.1), n(0.9), 1, n(23.4)); scalar_result);
        case!(stack::stack_absorption_density, [1.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9, 1.0, 23.4], (Polarization::P, n(1.01), &layers, substrate, n(551.1), n(0.9), 1, n(23.4)); scalar_result);
        let mut expected = [T::ZERO; 2];
        optics::stack::stack_layer_absorptances(
            Polarization::P,
            n(1.01),
            &layers,
            substrate,
            n(551.1),
            n(0.9),
            &mut expected,
        )
        .unwrap();
        check_export::<T>(
            51,
            &[
                1.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9,
            ],
            &expected.map(Float::to_f64),
        );
        case!(ellipsometry::stack_ellipsometric_angles, [1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 0.01, 551.1, 0.9], (n(1.01), &layers, substrate, n(551.1), n(0.9)); array_result);
        macro_rules! incoherent_case {
            ($name:ident) => {
                case!(incoherent::$name, [0.0, 1.01, 2.0, 1.61, 0.02, 99.1, 2.1, 0.03, 71.2, 1.52, 551.1, 0.3], (Polarization::S, n(1.01), &layers, n(1.52), n(551.1), n(0.3)); scalar_result);
            };
        }
        incoherent_case!(incoherent_stack_reflectance);
        incoherent_case!(incoherent_stack_transmittance);
        incoherent_case!(incoherent_stack_absorptance);
    }
    fn stack_edges<T: Float>() {
        let n = T::from_f64;
        case!(stack::stack_reflectance, [0.0, 1.0, 0.0, 1.5, 0.0, 550.0, 0.3], (Polarization::S, n(1.0), &[], Complex::real(n(1.5)), n(550.0), n(0.3)); scalar_result);
        check_export::<T>(51, &[0.0, 1.0, 0.0, 1.5, 0.0, 550.0, 0.3], &[]);
        case!(quarterwave::bragg_reflectance, [2.1, 1.4, 4_294_967_295.0, 1.0, 1.5], (n(2.1), n(1.4), u32::MAX, n(1.0), n(1.5)); scalar_result);
        for value in [-1.0, 0.5, f64::NAN, f64::INFINITY, 1e100] {
            check_bad::<T>(19, &[2.1, 1.4, value, 1.0, 1.5]);
            check_bad::<T>(26, &[0.0, 1.0, value, 1.5, 0.0, 550.0, 0.3]);
            check_bad::<T>(50, &[0.0, 1.0, 0.0, 1.5, 0.0, 550.0, 0.3, value]);
        }
        check_bad::<T>(19, &[2.1, 1.4, 4_294_967_296.0, 1.0, 1.5]);
        check_bad::<T>(26, &[2.0, 1.0, 1.0]);
        check_bad::<T>(u32::MAX, &[]);
    }
    #[test]
    fn core_bits_f64() {
        cases::<f64>();
    }
    #[test]
    fn core_bits_f32() {
        cases::<f32>();
    }
    macro_rules! abi_tests {
        ($($name:ident => $body:block)*) => { $(#[test] fn $name() $body)* };
    }
    abi_tests! {
        signed_zero_polarization_is_s => {
            let args = [-0.0, 1.0, 0.0, 1.5, 0.0, 0.3];
            let expected = complex_result(optics::interface::fresnel_reflection(Polarization::S, Complex::new(1.0_f64, 0.0), Complex::new(1.5, 0.0), 0.3).unwrap());
            let mut out = Vec::new();
            call::<f64>(1, &args, &mut out).unwrap();
            assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.map(f64::to_bits));
        }
        malformed_calls_clear_results => { for (function, args) in [ (5, vec![1.0]), (5, vec![1.0, 1.5, 2.0]), (u32::MAX, vec![]), (12, vec![]), (29, vec![0.5]), (29, vec![99.0]), ] { STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![42.0]; }); assert_eq!(rm_thinfilm_wasm_call(function), 100); assert_eq!(rm_thinfilm_wasm_result_len(), 0); assert_eq!(rm_thinfilm_wasm_call_f32(function), 100); assert_eq!(rm_thinfilm_wasm_result_len(), 0); } assert_eq!(rm_thinfilm_wasm_args(16_777_217), 0); STATE.with_borrow(|s| { assert_eq!(s.detail.code, 100); assert_eq!(s.args.len(), 0); }); }
        core_errors_and_detail_clearing => { for (function, args, field, code) in [ (5, vec![-1.0, 1.5], "incident", 257), (23, vec![-1.0, 2.0, 3.0, 1.0, 1.0, 1.0], "xyz", 257), (0, vec![-1.0, 0.0, 0.0], "index", 257), (41, vec![-1.0, 1.5, 0.0, 10.0, 550.0, 0.0], "ambient", 257), (12, vec![1.5, 0.01, 10.0, 0.3, -1.0], "wavelength", 769), (19, vec![2.1, 1.4, 7.0, 1.0, -1.0], "substrate", 1281), (50, vec![1.0, 1.0, 0.0, 1.5, 0.0, 550.0, 0.3, 0.0], "layer", 1793), (17, vec![0.2, 0.1, -0.3, 0.05, -1.0, 0.9], "ambient", 769), (37, vec![-1.0, 0.0, 1.5, 0.0, 550.0, 0.3], "ambient", 257), (44, vec![1.0, 1.0, 0.0, -1.0, 550.0, 0.3], "exit", 1025), ] { STATE.with_borrow_mut(|s| { s.args = args; }); assert_eq!(run::<f64>(function), code); assert_eq!(run::<f32>(function), code); STATE.with_borrow(|s| { let bytes: Vec<u8> = s .detail .field .iter() .map(|c| c.to_ne_bytes()[0]) .take_while(|c| *c != 0) .collect(); assert_eq!(bytes, field.as_bytes()); assert_eq!(s.out.len(), 0); }); } STATE.with_borrow_mut(|s| { s.args = vec![1.0, 1.5]; }); assert_eq!(rm_thinfilm_wasm_call(5), 0); STATE.with_borrow(|s| { assert_eq!(s.detail, zero_detail()); }); assert_eq!(rm_thinfilm_wasm_call_f32(5), 0); }
        function_numbers_preserve_c_exports => { let source = include_str!("../../capi/src/lib.rs") .split("#[cfg(test)]") .next() .unwrap(); let exported: Vec<_> = source .match_indices("rm_thinfilm_") .filter_map(|(i, _)| { let tail = &source[i + 12..]; let end = tail.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')?; let name = &tail[..end]; (tail.get(end..)?.starts_with(',') && !name.ends_with("_f32")).then_some(name) }) .collect(); assert_eq!(exported.len(), 56); for (name, expected) in FUNCTION_NAMES.iter().zip(&exported[..30]) { assert_eq!(name.to_bytes(), expected.as_bytes()); } assert_eq!(rm_thinfilm_wasm_function_count(), 58); assert_eq!(rm_thinfilm_wasm_function_name(58), 0); }
    }
}
