//! Replay all value fixtures through the C boundary and compare with the Rust core.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_thinfilm::{Complex, Error, Float, Layer, Polarization};
    use ricemath_thinfilm_capi::{
        self as c, RmThinfilmComplex, RmThinfilmErrorDetail as Detail, RmThinfilmLayer,
    };
    use std::collections::BTreeMap;
    use std::time::Instant;

    trait Output: Sized {
        fn marker() -> Self;
        fn bits(&self) -> Vec<u64>;
    }
    macro_rules! scalar {
        ($t:ty, $marker:expr) => {
            impl Output for $t {
                fn marker() -> Self {
                    Self::from_bits($marker)
                }
                fn bits(&self) -> Vec<u64> {
                    vec![u64::from(self.to_bits())]
                }
            }
        };
    }
    scalar!(f64, 0x7ff4_dead_beef_0001);
    scalar!(f32, 0x7fa0_beef);
    impl<T: Output> Output for Complex<T> {
        fn marker() -> Self {
            Self {
                re: T::marker(),
                im: T::marker(),
            }
        }
        fn bits(&self) -> Vec<u64> {
            [self.re.bits(), self.im.bits()].concat()
        }
    }
    impl<T: Output> Output for RmThinfilmComplex<T> {
        fn marker() -> Self {
            Self {
                re: T::marker(),
                im: T::marker(),
            }
        }
        fn bits(&self) -> Vec<u64> {
            [self.re.bits(), self.im.bits()].concat()
        }
    }
    impl<T: Output, const N: usize> Output for [T; N] {
        fn marker() -> Self {
            core::array::from_fn(|_| T::marker())
        }
        fn bits(&self) -> Vec<u64> {
            self.iter().flat_map(Output::bits).collect()
        }
    }
    struct Arguments<'a, T> {
        values: &'a [T],
        variant: &'a str,
    }
    impl<'a, T: Float> Arguments<'a, T> {
        fn take<const N: usize>(&mut self) -> [T; N] {
            let (head, tail) = self.values.split_at(N);
            self.values = tail;
            core::array::from_fn(|i| head[i])
        }
        fn number(&mut self) -> T {
            self.take::<1>()[0]
        }
        fn complex(&mut self) -> Complex<T> {
            let [re, im] = self.take();
            Complex::new(re, im)
        }
        fn layer(&mut self) -> Layer<T> {
            Layer::new(self.complex(), self.number())
        }
        fn layers(&mut self) -> (Vec<Layer<T>>, Vec<RmThinfilmLayer<T>>) {
            let n = (self.values.len() - 4) / 3;
            let core: Vec<_> = (0..n).map(|_| self.layer()).collect();
            let abi = core.iter().copied().map(Into::into).collect();
            (core, abi)
        }
        fn quarters(&mut self) -> [&'a [T]; 4] {
            let n = self.values.len() / 4;
            let values = self.values;
            self.values = &[];
            core::array::from_fn(|i| &values[i * n..(i + 1) * n])
        }
        fn polarization(&self) -> Polarization {
            match self.variant.split('.').next() {
                Some("s") => Polarization::S,
                Some("p") => Polarization::P,
                _ => panic!("missing polarization: {}", self.variant),
            }
        }
    }
    fn detail(fill: i32) -> Detail {
        Detail {
            code: fill,
            set: u32::from(fill != 0),
            expected: u64::from(fill != 0),
            found: u64::from(fill != 0),
            index: u64::from(fill != 0),
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [core::ffi::c_char::from(fill != 0); 32],
            reason: [core::ffi::c_char::from(fill != 0); 128],
        }
    }
    fn same_detail(a: &Detail, b: &Detail) -> bool {
        (
            a.code,
            a.set,
            a.expected,
            a.found,
            a.index,
            a.expected_value.to_bits(),
            a.found_value.to_bits(),
            a.field,
            a.reason,
        ) == (
            b.code,
            b.set,
            b.expected,
            b.found,
            b.index,
            b.expected_value.to_bits(),
            b.found_value.to_bits(),
            b.field,
            b.reason,
        )
    }
    fn compare(
        expected: Result<Vec<u64>, Error>,
        variant: &str,
        error: &str,
        inputs: &[&str],
        marker: &[u64],
        mut call: impl FnMut(*mut Detail) -> (i32, Vec<u64>),
    ) -> bool {
        let mut d = detail(73);
        let (code, actual) = call(&raw mut d);
        match expected {
            Ok(bits) => {
                let part = variant.rsplit('.').next().unwrap();
                let position = match part {
                    "-" | "s" | "p" | "re" | "psi" | "x" | "l" => 0,
                    "im" | "delta" | "y" | "a" => 1,
                    "z" | "b" => 2,
                    _ => usize::MAX,
                };
                error == "-"
                    && position < bits.len()
                    && code == 0
                    && actual == bits
                    && same_detail(&d, &detail(0))
            }
            Err(e) => {
                let expected_code = c::error_code(&e, inputs);
                let fixture_agrees = match error.strip_prefix("InvalidInput:") {
                    Some(name) => inputs.iter().position(|&v| v == name).is_some_and(|i| {
                        code & 255 == 1 && usize::try_from(code >> 8).ok() == Some(i + 1)
                    }),
                    None => error == "NoValue" && code == 2,
                };
                let (null_code, null_output) = call(ptr::null_mut());
                code == expected_code
                    && fixture_agrees
                    && actual == marker
                    && null_code == code
                    && null_output == marker
                    && same_detail(&d, &c::fault_of(&e, inputs).detail())
            }
        }
    }
    #[derive(Clone, Copy)]
    enum Mode<'a> {
        Replay,
        Null(&'a str, bool),
        Polarization(i32),
    }
    fn input_pointer<T>(p: *const T, name: &str, mode: Mode<'_>) -> *const T {
        if matches!(mode, Mode::Null(field, _) if field == name) {
            ptr::null()
        } else {
            p
        }
    }
    fn length(n: usize, mode: Mode<'_>) -> usize {
        if matches!(mode, Mode::Null(_, true)) {
            0
        } else {
            n
        }
    }
    fn boundary(
        inputs: &[&str],
        marker: &[u64],
        mode: Mode<'_>,
        mut call: impl FnMut(*mut Detail) -> (i32, Vec<u64>),
    ) -> bool {
        let (field, reason, kind) = match mode {
            Mode::Null(field, _) => (field, "the pointer is null", 3),
            Mode::Polarization(_) => ("polarization", "the code is not 0 or 1", 1),
            Mode::Replay => return false,
        };
        let position = inputs.iter().position(|&name| name == field).unwrap() + 1;
        let code = kind + 256 * i32::try_from(position).unwrap();
        let mut expected = detail(0);
        expected.code = code;
        for (dst, byte) in expected.field.iter_mut().zip(field.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
        for (dst, byte) in expected.reason.iter_mut().zip(reason.bytes()) {
            *dst = core::ffi::c_char::from_ne_bytes([byte]);
        }
        let mut d = detail(73);
        let (actual, output) = call(&raw mut d);
        let (without_detail, other) = call(ptr::null_mut());
        actual == code
            && without_detail == code
            && output == marker
            && other == marker
            && same_detail(&d, &expected)
    }
    // All 30 contracts reject NaN and infinity. Arrays use every field; slices use their last item.
    fn layout(
        n: usize,
        args: &[(&'static str, &str)],
    ) -> (Vec<(usize, &'static str)>, Vec<&'static str>) {
        let (mut fields, mut pointers, mut offset) = (Vec::new(), Vec::new(), 0);
        for &(name, kind) in args {
            let width = match kind {
                "Pol" => 0,
                "Complex" => 2,
                "Layer" | "In3" => 3,
                "Stack" => n - 5,
                "Spectrum" => n,
                _ => 1,
            };
            match kind {
                "Pol" | "Count" => (),
                "Stack" => fields.extend((offset + width - 3..offset + width).map(|i| (i, name))),
                "Spectrum" => {
                    for (i, field) in ["spectrum", "x_weights", "y_weights", "z_weights"]
                        .into_iter()
                        .enumerate()
                    {
                        fields.push((offset + (i + 1) * (n / 4) - 1, field));
                        pointers.push(field);
                    }
                }
                _ => fields.extend((offset..offset + width).map(|i| (i, name))),
            }
            if matches!(kind, "Complex" | "Layer" | "In3" | "Stack") {
                pointers.push(name);
            }
            offset += width;
        }
        pointers.push("out");
        (fields, pointers)
    }
    macro_rules! replay {
    (@read $a:ident, T) => { $a.number() };
    (@read $a:ident, Complex) => { $a.complex() };
    (@read $a:ident, Layer) => { $a.layer() };
    (@read $a:ident, Stack) => { $a.layers() };
    (@read $a:ident, In3) => { $a.take::<3>() };
    (@read $a:ident, Spectrum) => { $a.quarters() };
    (@read $a:ident, Pol) => { $a.polarization() };
    (@read $a:ident, Count) => { $a.number().to_f64().to_string().parse::<u32>().unwrap() };
    (@core Stack, $v:ident) => { &$v.0 };
    (@core $kind:ident, $v:ident) => { $v };
    (@c $mode:ident, Pol, $v:ident) => { if let Mode::Polarization(code) = $mode { code } else { match $v { Polarization::S => 0, Polarization::P => 1 } } };
    (@c $mode:ident, Complex, $v:ident) => { input_pointer(ptr::from_ref(&RmThinfilmComplex::from($v)), stringify!($v), $mode) };
    (@c $mode:ident, Layer, $v:ident) => { input_pointer(ptr::from_ref(&RmThinfilmLayer::from($v)), stringify!($v), $mode) };
    (@c $mode:ident, In3, $v:ident) => { input_pointer($v.as_ptr(), stringify!($v), $mode) };
    (@c $mode:ident, $kind:ident, $v:ident) => { $v };
    (@type $t:ty, Complex) => { RmThinfilmComplex<$t> };
    (@type $t:ty, Out2) => { [$t; 2] };
    (@type $t:ty, Out3) => { [$t; 3] };
    (@type $t:ty, T) => { $t };
    (@ptr Out2, $out:ident) => { $out.as_mut_ptr() };
    (@ptr Out3, $out:ident) => { $out.as_mut_ptr() };
    (@ptr $kind:ident, $out:ident) => { &raw mut $out };
    (@args $mode:ident, $meta:tt [$($core:expr,)*] [$($abi:expr,)*] [$($names:expr,)*]; $v:ident: Stack $(, $a:ident: $kind:ident)*) => {
        replay!(@args $mode, $meta [$($core,)* &$v.0,] [$($abi,)* input_pointer($v.1.as_ptr(), "layers", $mode), length($v.1.len(), $mode),] [$($names,)* stringify!($v), "layers_len",]; $($a: $kind),*)
    };
    (@args $mode:ident, $meta:tt [$($core:expr,)*] [$($abi:expr,)*] [$($names:expr,)*]; $v:ident: Spectrum) => {
        replay!(@args $mode, $meta [$($core,)* $v[0], $v[1], $v[2], $v[3],] [$($abi,)* input_pointer($v[0].as_ptr(), "spectrum", $mode), input_pointer($v[1].as_ptr(), "x_weights", $mode), input_pointer($v[2].as_ptr(), "y_weights", $mode), input_pointer($v[3].as_ptr(), "z_weights", $mode), length($v[0].len(), $mode),] [$($names,)* "spectrum", "x_weights", "y_weights", "z_weights", "len",];)
    };
    (@args $mode:ident, $meta:tt [$($core:expr,)*] [$($abi:expr,)*] [$($names:expr,)*]; $v:ident: $kind:ident $(, $a:ident: $rest:ident)*) => {
        replay!(@args $mode, $meta [$($core,)* replay!(@core $kind, $v),] [$($abi,)* replay!(@c $mode, $kind, $v),] [$($names,)* stringify!($v),]; $($a: $rest),*)
    };
    (@args $mode:ident, ($t:ty, $module:ident::$function:ident, $c:ident, $out:ident, $variant:ident, $error:ident) [$($core:expr,)*] [$($abi:expr,)*] [$($names:expr,)*];) => {{
        let expected = ricemath_thinfilm::$module::$function($($core),*).map(|v| v.bits());
        let marker = <replay!(@type $t, $out)>::marker().bits();
        let mut call = |d| {
            let mut output = <replay!(@type $t, $out)>::marker();
            // SAFETY: all pointers reference live aligned storage; output and detail are disjoint.
            let code = unsafe { c::$c($($abi,)* if matches!($mode, Mode::Null("out", _)) { ptr::null_mut() } else { replay!(@ptr $out, output) }, d) };
            (code, output.bits())
        };
        match $mode {
            Mode::Replay => compare(expected, $variant, $error, &[$($names,)* "out"], &marker, &mut call),
            _ => boundary(&[$($names,)* "out"], &marker, $mode, &mut call),
        }
    }};
    (@suite $suite:ident, $t:ty, $file:literal, $rows:literal, $errors:literal; $($module:ident::$function:ident, $c:ident, ($($a:ident: $kind:ident),*) -> $out:ident;)*) => {
        mod $suite {
            use super::*;
            fn dispatch(function: &str, variant: &str, values: &[$t], error: &str) -> bool {
                dispatch_mode(function, variant, values, error, Mode::Replay)
            }
            fn dispatch_mode(function: &str, variant: &str, values: &[$t], error: &str, mode: Mode<'_>) -> bool {
                let mut args = Arguments { values, variant };
                match function {
                    $(stringify!($function) => {
                        $(let $a = replay!(@read args, $kind);)*
                        assert!(args.values.is_empty(), "unused arguments: {function}");
                        replay!(@args mode, ($t, $module::$function, $c, $out, variant, error) [] [] []; $($a: $kind),*)
                    },)*
                    _ => false,
                }
            }
            fn valid_rows() -> BTreeMap<&'static str, (&'static str, Vec<$t>)> {
                let mut rows = BTreeMap::new();
                for line in include_str!($file).lines().filter(|l| !l.starts_with('#')).skip(1) {
                    let row: Vec<_> = line.split('\t').collect();
                    if row[3] == "-" {
                        rows.entry(row[0]).or_insert_with(|| {
                            let mut values: Vec<$t> = row[2].split(';').map(|s| <$t>::from_f64(s.parse().unwrap())).collect();
                            // The first stack fixture is empty: extend it by two zero-thickness substrate layers to check its fields.
                            if row[0].starts_with("stack_") && values.len() == 5 {
                                let layer = [values[1], values[2], <$t>::ZERO];
                                values.splice(1..1, layer.into_iter().cycle().take(6));
                            }
                            // Duplicate the one-sample fixture so a slice check must reach beyond its first item.
                            if row[0] == "tristimulus" { values = values.into_iter().flat_map(|v| [v, v]).collect(); }
                            (row[1], values)
                        });
                    }
                }
                rows
            }
            fn arguments(function: &str, n: usize) -> (Vec<(usize, &'static str)>, Vec<&'static str>) {
                match function {
                    $(stringify!($function) => layout(n, &[$((stringify!($a), stringify!($kind))),*]),)*
                    _ => unreachable!(),
                }
            }
            #[test]
            fn input_checks() {
                let start = Instant::now();
                let rows = valid_rows();
                assert_eq!(rows.len(), 30);
                let mut checks = 0;
                for (function, (variant, values)) in rows {
                    assert!(dispatch(function, variant, &values, "-"), "{function} valid baseline");
                    for (index, field) in arguments(function, values.len()).0 {
                        for bad in [<$t>::NAN, <$t>::INFINITY] {
                            let mut changed = values.clone(); changed[index] = bad;
                            assert!(dispatch(function, variant, &changed, &format!("InvalidInput:{field}")), "{function} {field} index={index} value={bad}");
                            checks += 1;
                        }
                    }
                }
                assert_eq!(checks, 328);
                println!("{}: {checks} input checks, {:.6} seconds", $file, start.elapsed().as_secs_f64());
            }
            #[test]
            fn null_and_polarization_checks() {
                let start = Instant::now();
                let mut checks = 0;
                for (function, (variant, values)) in valid_rows() {
                    for field in arguments(function, values.len()).1 {
                        assert!(dispatch_mode(function, variant, &values, "-", Mode::Null(field, false)), "{function} null {field}");
                        checks += 1;
                    }
                    if function.starts_with("stack_") || function == "tristimulus" {
                        let field = if function == "tristimulus" { "spectrum" } else { "layers" };
                        assert!(dispatch_mode(function, variant, &values, "-", Mode::Null(field, true)), "{function} null {field} length zero");
                        checks += 1;
                    }
                    if matches!(variant, "s" | "p") || variant.starts_with("s.") || variant.starts_with("p.") {
                        for code in [-1, 2] {
                            assert!(dispatch_mode(function, variant, &values, "-", Mode::Polarization(code)), "{function} polarization={code}");
                            checks += 1;
                        }
                    }
                }
                assert_eq!(checks, 107);
                println!("{}: {checks} null/polarization checks (each with and without detail), {:.6} seconds", $file, start.elapsed().as_secs_f64());
            }
            #[test]
            fn all_rows_match_core() {
                let start = Instant::now();
                let mut lines = include_str!($file).lines().filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|&s| s == name).unwrap();
                let [cf, cv, ca, ce] = ["function", "variant", "args", "error"].map(col);
                let mut counts = BTreeMap::<&str, usize>::new();
                let (mut rows, mut errors) = (0, 0);
                let mut failures = Vec::new();
                for line in lines {
                    let row: Vec<_> = line.split('\t').collect();
                    assert_eq!(row.len(), columns.len());
                    let (function, variant, args, error) = (row[cf], row[cv], row[ca], row[ce]);
                    let values: Vec<$t> = args.split(';').filter(|&s| s != "-").map(|s| <$t>::from_f64(s.parse::<f64>().unwrap())).collect();
                    rows += 1;
                    errors += usize::from(error != "-");
                    *counts.entry(function).or_default() += 1;
                    if !dispatch(function, variant, &values, error) {
                        failures.push(format!("{} {function} variant={variant} args={args}", $file));
                    }
                }
                println!("{}: {rows} rows, {errors} error rows, {:.3} seconds", $file, start.elapsed().as_secs_f64());
                assert_eq!((rows, errors), ($rows, $errors));
                assert_eq!(counts.len(), 30);
                $(assert!(counts.get(stringify!($function)).is_some_and(|&n| n > 0));)*
                assert!(failures.is_empty(), "{} failed rows:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            }
        }
    };
    ($($module:ident::$function:ident, $c64:ident, $c32:ident, ($($a:ident: $kind:ident),*) -> $out:ident;)*) => {
        replay!(@suite binary64, f64, "../../tests/fixtures/values.tsv", 3523, 506; $($module::$function, $c64, ($($a: $kind),*) -> $out;)*);
        replay!(@suite binary32, f32, "../../tests/fixtures/values_f32.tsv", 3435, 510; $($module::$function, $c32, ($($a: $kind),*) -> $out;)*);
    };
}
    replay! {
        interface::normal_index, rm_thinfilm_normal_index, rm_thinfilm_normal_index_f32, (index: Complex, tangential_index: T) -> Complex;
        interface::fresnel_reflection, rm_thinfilm_fresnel_reflection, rm_thinfilm_fresnel_reflection_f32, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> Complex;
        interface::fresnel_transmission, rm_thinfilm_fresnel_transmission, rm_thinfilm_fresnel_transmission_f32, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> Complex;
        interface::interface_reflectance, rm_thinfilm_interface_reflectance, rm_thinfilm_interface_reflectance_f32, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> T;
        interface::interface_transmittance, rm_thinfilm_interface_transmittance, rm_thinfilm_interface_transmittance_f32, (polarization: Pol, incident: Complex, transmitted: Complex, tangential_index: T) -> T;
        angles::brewster_angle, rm_thinfilm_brewster_angle, rm_thinfilm_brewster_angle_f32, (incident: T, transmitted: T) -> T;
        angles::critical_angle, rm_thinfilm_critical_angle, rm_thinfilm_critical_angle_f32, (incident: T, transmitted: T) -> T;
        angles::refraction_angle, rm_thinfilm_refraction_angle, rm_thinfilm_refraction_angle_f32, (incident: T, transmitted: T, angle: T) -> T;
        film::film_reflection, rm_thinfilm_film_reflection, rm_thinfilm_film_reflection_f32, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> Complex;
        film::film_transmission, rm_thinfilm_film_transmission, rm_thinfilm_film_transmission_f32, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> Complex;
        film::film_reflectance, rm_thinfilm_film_reflectance, rm_thinfilm_film_reflectance_f32, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> T;
        film::film_transmittance, rm_thinfilm_film_transmittance, rm_thinfilm_film_transmittance_f32, (polarization: Pol, ambient: T, film: Layer, substrate: Complex, wavelength: T, angle: T) -> T;
        incoherent::internal_transmittance, rm_thinfilm_internal_transmittance, rm_thinfilm_internal_transmittance_f32, (layer: Layer, tangential_index: T, wavelength: T) -> T;
        incoherent::cascade_reflectance, rm_thinfilm_cascade_reflectance, rm_thinfilm_cascade_reflectance_f32, (front_reflectance: T, front_transmittance: T, front_reflectance_back: T, front_transmittance_back: T, back_reflectance: T, internal: T) -> T;
        incoherent::cascade_transmittance, rm_thinfilm_cascade_transmittance, rm_thinfilm_cascade_transmittance_f32, (front_transmittance: T, front_reflectance_back: T, back_reflectance: T, back_transmittance: T, internal: T) -> T;
        incoherent::slab_reflectance, rm_thinfilm_slab_reflectance, rm_thinfilm_slab_reflectance_f32, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T) -> T;
        incoherent::slab_transmittance, rm_thinfilm_slab_transmittance, rm_thinfilm_slab_transmittance_f32, (polarization: Pol, ambient: T, slab: Layer, exit: T, wavelength: T, angle: T) -> T;
        ellipsometry::pseudo_dielectric, rm_thinfilm_pseudo_dielectric, rm_thinfilm_pseudo_dielectric_f32, (r_p: Complex, r_s: Complex, ambient: T, angle: T) -> Complex;
        quarterwave::quarter_wave_thickness, rm_thinfilm_quarter_wave_thickness, rm_thinfilm_quarter_wave_thickness_f32, (index: T, wavelength: T, tangential_index: T) -> T;
        quarterwave::bragg_reflectance, rm_thinfilm_bragg_reflectance, rm_thinfilm_bragg_reflectance_f32, (high: T, low: T, pairs: Count, ambient: T, substrate: T) -> T;
        quarterwave::bragg_bandwidth, rm_thinfilm_bragg_bandwidth, rm_thinfilm_bragg_bandwidth_f32, (high: T, low: T) -> T;
        ellipsometry::ellipsometric_angles, rm_thinfilm_ellipsometric_angles, rm_thinfilm_ellipsometric_angles_f32, (r_p: Complex, r_s: Complex) -> Out2;
        color::chromaticity, rm_thinfilm_chromaticity, rm_thinfilm_chromaticity_f32, (xyz: In3) -> Out2;
        color::cielab, rm_thinfilm_cielab, rm_thinfilm_cielab_f32, (xyz: In3, white: In3) -> Out3;
        stack::stack_reflection, rm_thinfilm_stack_reflection, rm_thinfilm_stack_reflection_f32, (polarization: Pol, ambient: T, layers: Stack, substrate: Complex, wavelength: T, angle: T) -> Complex;
        stack::stack_transmission, rm_thinfilm_stack_transmission, rm_thinfilm_stack_transmission_f32, (polarization: Pol, ambient: T, layers: Stack, substrate: Complex, wavelength: T, angle: T) -> Complex;
        stack::stack_reflectance, rm_thinfilm_stack_reflectance, rm_thinfilm_stack_reflectance_f32, (polarization: Pol, ambient: T, layers: Stack, substrate: Complex, wavelength: T, angle: T) -> T;
        stack::stack_transmittance, rm_thinfilm_stack_transmittance, rm_thinfilm_stack_transmittance_f32, (polarization: Pol, ambient: T, layers: Stack, substrate: Complex, wavelength: T, angle: T) -> T;
        stack::stack_absorptance, rm_thinfilm_stack_absorptance, rm_thinfilm_stack_absorptance_f32, (polarization: Pol, ambient: T, layers: Stack, substrate: Complex, wavelength: T, angle: T) -> T;
        color::tristimulus, rm_thinfilm_tristimulus, rm_thinfilm_tristimulus_f32, (spectrum: Spectrum) -> Out3;
    }
}
