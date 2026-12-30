//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_thinfilm::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The two polarizations, each law holds for both.
const BOTH: [Polarization; 2] = [Polarization::S, Polarization::P];

#[test]
fn refraction_obeys_snell_law() {
    law(
        11,
        [(1.0, 1.5), (1.6, 3.0), (0.0, 1.4)],
        |[low, high, angle]| {
            let out = angles::refraction_angle(low, high, angle).unwrap();
            close(
                "n sin",
                high * out.sin(),
                low * angle.sin().max(1e-300),
                1e-12,
            );
        },
    );
}

#[test]
fn critical_angle_is_the_grazing_refraction_limit() {
    law(12, [(1.5, 3.0), (1.0, 1.4)], |[dense, rare]| {
        let critical = angles::critical_angle(dense, rare).unwrap();
        close("sin critical", critical.sin(), rare / dense, 1e-12);
    });
}

#[test]
fn brewster_angle_has_no_p_reflection() {
    law(14, [(1.0, 1.5), (1.6, 3.0)], |[low, high]| {
        let angle = angles::brewster_angle(low, high).unwrap();
        let r = interface::interface_reflectance(
            Polarization::P,
            Complex::real(low),
            Complex::real(high),
            low * angle.sin(),
        )
        .unwrap();
        assert!(r < 1e-24, "p reflectance {r:e} at the Brewster angle");
    });
}

#[test]
fn lossless_interface_keeps_energy() {
    law(
        15,
        [(1.0, 2.0), (1.0, 3.0), (0.0, 0.9)],
        |[n1, n2, tangential]| {
            for polarization in BOTH {
                let r = interface::interface_reflectance(
                    polarization,
                    Complex::real(n1),
                    Complex::real(n2),
                    tangential,
                )
                .unwrap();
                let t = interface::interface_transmittance(
                    polarization,
                    Complex::real(n1),
                    Complex::real(n2),
                    tangential,
                )
                .unwrap();
                close("R + T", r + t, 1.0, 1e-12);
            }
        },
    );
}

#[test]
fn interface_is_symmetric_in_reflectance() {
    // Swapping the two media at the same tangential index keeps R for a lossless interface.
    law(
        16,
        [(1.0, 2.0), (1.0, 3.0), (0.0, 0.9)],
        |[n1, n2, tangential]| {
            for polarization in BOTH {
                let a = interface::interface_reflectance(
                    polarization,
                    Complex::real(n1),
                    Complex::real(n2),
                    tangential,
                )
                .unwrap();
                let b = interface::interface_reflectance(
                    polarization,
                    Complex::real(n2),
                    Complex::real(n1),
                    tangential,
                )
                .unwrap();
                assert!((a - b).abs() <= 1e-12, "R {a:e} and {b:e}");
            }
        },
    );
}

#[test]
fn stack_keeps_energy_and_agrees_with_film() {
    law(
        17,
        [
            (1.5, 3.0),
            (0.0, 0.5),
            (10.0, 300.0),
            (1.2, 2.0),
            (400.0, 800.0),
            (0.0, 1.0),
        ],
        |[n, k, d, s, w, g]| {
            let layer = Layer::new(Complex::new(n, k), d);
            let substrate = Complex::real(s);
            for polarization in BOTH {
                let r =
                    stack::stack_reflectance(polarization, 1.0, &[layer], substrate, w, g).unwrap();
                let t = stack::stack_transmittance(polarization, 1.0, &[layer], substrate, w, g)
                    .unwrap();
                let a =
                    stack::stack_absorptance(polarization, 1.0, &[layer], substrate, w, g).unwrap();
                assert!((r + t + a - 1.0).abs() <= 1e-9, "R+T+A = {:e}", r + t + a);
                assert!(a >= -1e-9, "absorptance {a:e}");
                let f = film::film_reflectance(polarization, 1.0, layer, substrate, w, g).unwrap();
                close("film and stack", f, r, 1e-9);
            }
        },
    );
}

#[test]
fn lossless_film_with_zero_thickness_is_the_bare_interface() {
    law(
        18,
        [(1.5, 3.0), (1.2, 2.0), (400.0, 800.0), (0.0, 1.0)],
        |[n, s, w, g]| {
            let layer = Layer::new(Complex::real(n), 0.0);
            let film = film::film_reflectance(Polarization::S, 1.0, layer, Complex::real(s), w, g)
                .unwrap();
            let tangential = g.sin();
            let bare = interface::interface_reflectance(
                Polarization::S,
                Complex::real(1.0),
                Complex::real(s),
                tangential,
            )
            .unwrap();
            close("zero thickness", film, bare, 1e-9);
        },
    );
}

#[test]
fn incoherent_stack_keeps_energy() {
    law(
        19,
        [
            (1.5, 3.0),
            (0.0, 0.01),
            (1000.0, 100_000.0),
            (1.2, 2.0),
            (400.0, 800.0),
        ],
        |[n, k, d, s, w]| {
            let layer = Layer::new(Complex::new(n, k), d);
            for polarization in BOTH {
                let r = incoherent::incoherent_stack_reflectance(
                    polarization,
                    1.0,
                    &[layer],
                    s,
                    w,
                    0.3,
                )
                .unwrap();
                let t = incoherent::incoherent_stack_transmittance(
                    polarization,
                    1.0,
                    &[layer],
                    s,
                    w,
                    0.3,
                )
                .unwrap();
                let a = incoherent::incoherent_stack_absorptance(
                    polarization,
                    1.0,
                    &[layer],
                    s,
                    w,
                    0.3,
                )
                .unwrap();
                assert!((r + t + a - 1.0).abs() <= 1e-9, "R+T+A = {:e}", r + t + a);
            }
        },
    );
}

#[test]
fn internal_transmittance_falls_with_thickness() {
    law(
        20,
        [(1.5, 3.0), (0.001, 0.1), (10.0, 1000.0), (400.0, 800.0)],
        |[n, k, d, w]| {
            let thin =
                incoherent::internal_transmittance(Layer::new(Complex::new(n, k), d), 0.0, w)
                    .unwrap();
            let thick =
                incoherent::internal_transmittance(Layer::new(Complex::new(n, k), 2.0 * d), 0.0, w)
                    .unwrap();
            assert!(thick <= thin, "{thick:e} above {thin:e}");
            close("square law", thick, thin * thin, 1e-9);
        },
    );
}

#[test]
fn cielab_and_its_inverse_are_inverse_functions() {
    law(21, [(0.05, 1.0), (0.05, 1.0), (0.05, 1.0)], |[x, y, z]| {
        let white = [0.95, 1.0, 1.09];
        let lab = color::cielab([x, y, z], white).unwrap();
        let back = color::xyz_from_cielab(lab, white).unwrap();
        close("X", back[0], x, 1e-9);
        close("Y", back[1], y, 1e-9);
        close("Z", back[2], z, 1e-9);
    });
}

#[test]
fn colour_differences_are_symmetric_and_zero_on_equal_colours() {
    law(
        22,
        [
            (10.0, 90.0),
            (-60.0, 60.0),
            (-60.0, 60.0),
            (10.0, 90.0),
            (-60.0, 60.0),
            (-60.0, 60.0),
        ],
        |[l1, a1, b1, l2, a2, b2]| {
            let (p, q) = ([l1, a1, b1], [l2, a2, b2]);
            let d = color::delta_e76(p, q).unwrap();
            close("dE76 symmetry", d, color::delta_e76(q, p).unwrap(), 1e-12);
            assert!(color::delta_e76(p, p).unwrap() == 0.0);
            let d2 = color::delta_e2000(p, q).unwrap();
            close(
                "dE2000 symmetry",
                d2,
                color::delta_e2000(q, p).unwrap(),
                1e-9,
            );
            assert!(color::delta_e2000(p, p).unwrap().abs() <= 1e-12);
        },
    );
}

#[test]
fn chromaticity_sums_to_one_with_its_third_coordinate() {
    law(23, [(0.05, 1.0), (0.05, 1.0), (0.05, 1.0)], |[x, y, z]| {
        let c = color::chromaticity([x, y, z]).unwrap();
        close("x", c[0], x / (x + y + z), 1e-12);
        close(
            "scale law",
            color::chromaticity([2.0 * x, 2.0 * y, 2.0 * z]).unwrap()[1],
            c[1],
            1e-12,
        );
    });
}

#[test]
fn ellipsometric_angles_and_rho_are_inverse_functions() {
    law(24, [(0.05, 1.5), (-3.0, 3.0)], |[psi, delta]| {
        let rho = ellipsometry::rho_from_angles(psi, delta).unwrap();
        let back = ellipsometry::ellipsometric_angles(rho, Complex::real(1.0)).unwrap();
        close("psi", back[0], psi, 1e-9);
        assert!(
            (back[1] - delta).abs() <= 1e-9,
            "delta {} not {delta}",
            back[1]
        );
    });
}

#[test]
fn ideal_coating_index_removes_the_reflection() {
    law(25, [(1.0, 1.5), (1.6, 3.0)], |[ambient, substrate]| {
        let n = quarterwave::ideal_ar_index(ambient, substrate).unwrap();
        close("geometric mean", n, (ambient * substrate).sqrt(), 1e-12);
        let r = quarterwave::quarter_wave_ar_reflectance(ambient, n, substrate).unwrap();
        assert!(r.abs() <= 1e-20, "reflectance {r:e}");
    });
}

#[test]
fn more_bragg_pairs_reflect_more() {
    law(
        26,
        [(2.0, 3.0), (1.2, 1.8), (1.0, 1.5)],
        |[high, low, substrate]| {
            let mut last = 0.0;
            for pairs in 1..8 {
                let r = quarterwave::bragg_reflectance(high, low, pairs, 1.0, substrate).unwrap();
                assert!(r >= last && r <= 1.0, "pairs {pairs}: {r:e} after {last:e}");
                last = r;
            }
        },
    );
}

#[test]
fn quarter_wave_thickness_scales_with_wavelength() {
    law(
        27,
        [(1.2, 3.0), (400.0, 800.0), (0.0, 1.0), (1.5, 4.0)],
        |[n, w, g, scale]| {
            let d = quarterwave::quarter_wave_thickness(n, w, g).unwrap();
            let scaled = quarterwave::quarter_wave_thickness(n, scale * w, g).unwrap();
            close("scale law", scaled, scale * d, 1e-12);
        },
    );
}
