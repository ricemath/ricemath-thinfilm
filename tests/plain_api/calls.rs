//! Three normal input points for each plain numeric function, for both float types.
use ricemath_thinfilm::{
    Complex, Layer, Polarization, angles, color, ellipsometry, film, incoherent, interface,
    quarterwave, stack,
};
use std::collections::BTreeMap;

macro_rules! pin {
    (($pins:ident, $ty:ty, $point:ident), $name:literal, scalar, $call:expr) => {{
        let value = $call.unwrap_or_else(|error| panic!("{}: {error}", $name));
        $pins.insert(
            format!("BITS\t{}/{}/{}", $name, stringify!($ty), $point),
            format!("{:x}", value.to_bits()),
        );
    }};
    (($pins:ident, $ty:ty, $point:ident), $name:literal, complex, $call:expr) => {{
        let value = $call.unwrap_or_else(|error| panic!("{}: {error}", $name));
        $pins.insert(
            format!("BITS\t{}/{}/{}", $name, stringify!($ty), $point),
            format!("{:x},{:x}", value.re.to_bits(), value.im.to_bits()),
        );
    }};
    (($pins:ident, $ty:ty, $point:ident), $name:literal, array, $call:expr) => {{
        let value = $call.unwrap_or_else(|error| panic!("{}: {error}", $name));
        $pins.insert(
            format!("BITS\t{}/{}/{}", $name, stringify!($ty), $point),
            value
                .iter()
                .map(|v| format!("{:x}", v.to_bits()))
                .collect::<Vec<_>>()
                .join(","),
        );
    }};
}

macro_rules! run {
    ($pins:ident, $ty:ty) => {
        for point in 0_u16..3 {
            let x: $ty = <$ty>::from(point) * 0.025;
            pin!(
                ($pins, $ty, point),
                "brewster_angle",
                scalar,
                angles::brewster_angle(1.8 + x, 1.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "critical_angle",
                scalar,
                angles::critical_angle(1.8 + x, 1.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "refraction_angle",
                scalar,
                angles::refraction_angle(1.2 + x, 1.0 + x, 0.2 + x)
            );
            pin!(
                ($pins, $ty, point),
                "tir_phase_shifts",
                array,
                angles::tir_phase_shifts(1.8 + x, 1.0 + x, 1.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "tir_phase_difference",
                scalar,
                angles::tir_phase_difference(1.8 + x, 1.0 + x, 1.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "penetration_depth",
                scalar,
                angles::penetration_depth(1.8 + x, 1.0 + x, 1.0 + x, 550.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "tristimulus",
                array,
                color::tristimulus(
                    &[0.3 + x, 0.5, 0.7],
                    &[0.2, 0.4, 0.3],
                    &[0.3, 0.5, 0.2],
                    &[0.4, 0.2, 0.3]
                )
            );
            pin!(
                ($pins, $ty, point),
                "chromaticity",
                array,
                color::chromaticity([0.3 + x, 0.4 + x, 0.2 + x])
            );
            pin!(
                ($pins, $ty, point),
                "cielab",
                array,
                color::cielab([0.3 + x, 0.4 + x, 0.2 + x], [0.95, 1.0, 1.09])
            );
            pin!(
                ($pins, $ty, point),
                "xyz_from_cielab",
                array,
                color::xyz_from_cielab([50.0 + x, 10.0 + x, -5.0], [0.95, 1.0, 1.09])
            );
            pin!(
                ($pins, $ty, point),
                "cielch",
                array,
                color::cielch([50.0 + x, 10.0 + x, -5.0])
            );
            pin!(
                ($pins, $ty, point),
                "delta_e76",
                scalar,
                color::delta_e76([50.0 + x, 10.0, -5.0], [55.0, 5.0 + x, 3.0])
            );
            pin!(
                ($pins, $ty, point),
                "delta_e2000",
                scalar,
                color::delta_e2000([50.0 + x, 10.0, -5.0], [55.0, 5.0 + x, 3.0])
            );
            pin!(
                ($pins, $ty, point),
                "ellipsometric_angles",
                array,
                ellipsometry::ellipsometric_angles(
                    Complex::new(0.2 + x, 0.1),
                    Complex::new(-0.3 - x, 0.05)
                )
            );
            pin!(
                ($pins, $ty, point),
                "pseudo_dielectric",
                complex,
                ellipsometry::pseudo_dielectric(
                    Complex::new(0.2 + x, 0.1),
                    Complex::new(-0.3 - x, 0.05),
                    1.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_ellipsometric_angles",
                array,
                ellipsometry::stack_ellipsometric_angles(
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "rho_from_angles",
                complex,
                ellipsometry::rho_from_angles(0.4 + x, 0.6 + x)
            );
            pin!(
                ($pins, $ty, point),
                "ellipsometric_nsc",
                array,
                ellipsometry::ellipsometric_nsc(0.4 + x, 0.6 + x)
            );
            pin!(
                ($pins, $ty, point),
                "pseudo_dielectric_from_angles",
                complex,
                ellipsometry::pseudo_dielectric_from_angles(0.4 + x, 0.6 + x, 1.0 + x, 0.2 + x)
            );
            pin!(
                ($pins, $ty, point),
                "film_reflection",
                complex,
                film::film_reflection(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "film_transmission",
                complex,
                film::film_transmission(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "film_reflectance",
                scalar,
                film::film_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "film_transmittance",
                scalar,
                film::film_transmittance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "film_phase_thickness",
                complex,
                film::film_phase_thickness(
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "film_extremum_wavelength",
                scalar,
                film::film_extremum_wavelength(1.0 + x, 2.0 + x, 100.0 + x, 0.2 + x, 2.0)
            );
            pin!(
                ($pins, $ty, point),
                "film_thickness_from_fringes",
                scalar,
                film::film_thickness_from_fringes(1.0 + x, 2.0 + x, 0.2 + x, 450.0 + x, 650.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "internal_transmittance",
                scalar,
                incoherent::internal_transmittance(
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    0.3 + x,
                    550.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "cascade_reflectance",
                scalar,
                incoherent::cascade_reflectance(
                    0.2 + x,
                    0.7 - x,
                    0.2 + x,
                    0.7 - x,
                    0.2 + x,
                    0.8 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "cascade_transmittance",
                scalar,
                incoherent::cascade_transmittance(0.7 - x, 0.2 + x, 0.2 + x, 0.7 - x, 0.8 + x)
            );
            pin!(
                ($pins, $ty, point),
                "slab_reflectance",
                scalar,
                incoherent::slab_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    1.0 + x,
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "slab_transmittance",
                scalar,
                incoherent::slab_transmittance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x),
                    1.0 + x,
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "incoherent_stack_reflectance",
                scalar,
                incoherent::incoherent_stack_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    1.0 + x,
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "incoherent_stack_transmittance",
                scalar,
                incoherent::incoherent_stack_transmittance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    1.0 + x,
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "incoherent_stack_absorptance",
                scalar,
                incoherent::incoherent_stack_absorptance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    1.0 + x,
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "normal_index",
                complex,
                interface::normal_index(Complex::new(2.0 + x, 0.1 + x), 0.3 + x)
            );
            pin!(
                ($pins, $ty, point),
                "fresnel_reflection",
                complex,
                interface::fresnel_reflection(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "fresnel_transmission",
                complex,
                interface::fresnel_transmission(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "interface_reflectance",
                scalar,
                interface::interface_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "interface_transmittance",
                scalar,
                interface::interface_transmittance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "rough_reflection",
                complex,
                interface::rough_reflection(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x,
                    550.0 + x,
                    5.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "debye_waller_reflection",
                complex,
                interface::debye_waller_reflection(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x,
                    550.0 + x,
                    5.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "rough_transmission",
                complex,
                interface::rough_transmission(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x,
                    550.0 + x,
                    5.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "rough_interface_reflectance",
                scalar,
                interface::rough_interface_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    Complex::new(1.8 + x, 0.0),
                    Complex::new(1.4 + x, 0.1 + x),
                    0.3 + x,
                    550.0 + x,
                    5.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "quarter_wave_thickness",
                scalar,
                quarterwave::quarter_wave_thickness(2.0 + x, 550.0 + x, 0.3 + x)
            );
            pin!(
                ($pins, $ty, point),
                "bragg_reflectance",
                scalar,
                quarterwave::bragg_reflectance(2.1 + x, 1.4 + x, 4, 1.0 + x, 1.5 + x)
            );
            pin!(
                ($pins, $ty, point),
                "ideal_ar_index",
                scalar,
                quarterwave::ideal_ar_index(1.0 + x, 1.5 + x)
            );
            pin!(
                ($pins, $ty, point),
                "quarter_wave_ar_reflectance",
                scalar,
                quarterwave::quarter_wave_ar_reflectance(1.0 + x, 2.0 + x, 1.5 + x)
            );
            pin!(
                ($pins, $ty, point),
                "v_coat_thicknesses",
                array,
                quarterwave::v_coat_thicknesses(1.0 + x, 2.2 + x, 1.38 + x, 4.0 + x, 550.0 + x)
            );
            pin!(
                ($pins, $ty, point),
                "bragg_bandwidth",
                scalar,
                quarterwave::bragg_bandwidth(2.1 + x, 1.4 + x)
            );
            pin!(
                ($pins, $ty, point),
                "stack_reflection",
                complex,
                stack::stack_reflection(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_transmission",
                complex,
                stack::stack_transmission(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_reflectance",
                scalar,
                stack::stack_reflectance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_transmittance",
                scalar,
                stack::stack_transmittance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_absorptance",
                scalar,
                stack::stack_absorptance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_layer_absorptance",
                scalar,
                stack::stack_layer_absorptance(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x,
                    0
                )
            );
            pin!(($pins, $ty, point), "stack_layer_absorptances", array, {
                let mut out = [0.0];
                stack::stack_layer_absorptances(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x,
                    &mut out,
                )
                .map(|()| out)
            });
            pin!(
                ($pins, $ty, point),
                "stack_flux_at",
                scalar,
                stack::stack_flux_at(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x,
                    0,
                    20.0 + x
                )
            );
            pin!(
                ($pins, $ty, point),
                "stack_absorption_density",
                scalar,
                stack::stack_absorption_density(
                    [Polarization::S, Polarization::P, Polarization::S][usize::from(point)],
                    1.0 + x,
                    &[Layer::new(Complex::new(2.0 + x, 0.05), 100.0 + x)],
                    Complex::new(1.5 + x, 0.1 + x),
                    550.0 + x,
                    0.2 + x,
                    0,
                    20.0 + x
                )
            );
        }
    };
}

macro_rules! helpers {
    ($pins:ident, $ty:ty) => {
        for point in 0_u16..3 {
            let x: $ty = <$ty>::from(point) * 0.025;
            let z = Complex::new(1.5 + x, 0.2 + x);
            pin!(
                ($pins, $ty, point),
                "Complex::new",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(z)
            );
            pin!(
                ($pins, $ty, point),
                "Complex::real",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(Complex::real(x))
            );
            pin!(
                ($pins, $ty, point),
                "Complex::conj",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(z.conj())
            );
            pin!(
                ($pins, $ty, point),
                "Complex::norm_sqr",
                scalar,
                Ok::<_, ricemath_thinfilm::Error>(z.norm_sqr())
            );
            pin!(
                ($pins, $ty, point),
                "Complex::abs",
                scalar,
                Ok::<_, ricemath_thinfilm::Error>(z.abs())
            );
            pin!(
                ($pins, $ty, point),
                "Complex::scale",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(z.scale(2.0 + x))
            );
            pin!(
                ($pins, $ty, point),
                "Complex::sqrt",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(z.sqrt())
            );
            pin!(
                ($pins, $ty, point),
                "Complex::cis",
                complex,
                Ok::<_, ricemath_thinfilm::Error>(z.cis())
            );
            let layer = Layer::new(z, 100.0 + x);
            pin!(
                ($pins, $ty, point),
                "Layer::new",
                array,
                Ok::<_, ricemath_thinfilm::Error>([
                    layer.index.re,
                    layer.index.im,
                    layer.thickness
                ])
            );
            float_helpers!($pins, $ty, point, x);
        }
    };
}

macro_rules! float_helpers {
    ($pins:ident, $ty:ty, $point:ident, $x:ident) => {
        for (name, value) in [
            ("abs", <$ty as ricemath_thinfilm::Float>::abs(-1.0 - $x)),
            ("min", <$ty as ricemath_thinfilm::Float>::min(1.0 + $x, 2.0)),
            ("max", <$ty as ricemath_thinfilm::Float>::max(1.0 + $x, 2.0)),
            ("sqrt", <$ty as ricemath_thinfilm::Float>::sqrt(1.0 + $x)),
            ("cbrt", <$ty as ricemath_thinfilm::Float>::cbrt(1.0 + $x)),
            ("exp", <$ty as ricemath_thinfilm::Float>::exp(1.0 + $x)),
            ("ln", <$ty as ricemath_thinfilm::Float>::ln(1.0 + $x)),
            ("sin", <$ty as ricemath_thinfilm::Float>::sin(1.0 + $x)),
            ("cos", <$ty as ricemath_thinfilm::Float>::cos(1.0 + $x)),
            ("tanh", <$ty as ricemath_thinfilm::Float>::tanh(1.0 + $x)),
            ("asin", <$ty as ricemath_thinfilm::Float>::asin(0.5 + $x)),
            (
                "atan2",
                <$ty as ricemath_thinfilm::Float>::atan2(1.0 + $x, 2.0),
            ),
            (
                "hypot",
                <$ty as ricemath_thinfilm::Float>::hypot(1.0 + $x, 2.0),
            ),
            (
                "from_f64",
                <$ty as ricemath_thinfilm::Float>::from_f64(1.5 + f64::from($point) * 0.025),
            ),
        ] {
            $pins.insert(
                format!("BITS\tFloat::{}/{}/{}", name, stringify!($ty), $point),
                format!("{:x}", value.to_bits()),
            );
        }
        let converted = <$ty as ricemath_thinfilm::Float>::to_f64(1.0 + $x);
        $pins.insert(
            format!("BITS\tFloat::to_f64/{}/{}", stringify!($ty), $point),
            format!("{:x}", converted.to_bits()),
        );
    };
}

pub(super) fn results(pins: &mut BTreeMap<String, String>) {
    run!(pins, f64);
    run!(pins, f32);
    helpers!(pins, f64);
    helpers!(pins, f32);
}
