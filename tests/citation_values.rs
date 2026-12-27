//! Numeric checks of the derivations of the register (docs/bibliography): each test uses an
//! independent plain-number form of the printed equations and compares the code with it.

use ricemath_thinfilm::ellipsometry::pseudo_dielectric_from_angles;
use ricemath_thinfilm::film::{film_reflection, film_transmission};
use ricemath_thinfilm::interface::debye_waller_reflection;
use ricemath_thinfilm::quarterwave::v_coat_thicknesses;
use ricemath_thinfilm::stack::{stack_absorption_density, stack_flux_at};
use ricemath_thinfilm::{
    Complex, Layer, Polarization, ellipsometric_angles, fresnel_reflection, fresnel_transmission,
    interface_reflectance, interface_transmittance, pseudo_dielectric,
};

fn close(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol * (1.0 + b.abs()),
        "{a} differs from {b}"
    );
}

fn close_c(a: Complex<f64>, b: Complex<f64>, tol: f64) {
    close(a.re, b.re, tol);
    close(a.im, b.im, tol);
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

#[test]
fn fresnel_equations_of_the_derivation() {
    // ni = 1, nt = 1.5, angle 30 degrees: xi = 0.5, qi = sqrt(0.75), qt = sqrt(2.25 - 0.25).
    let (ni, nt, xi) = (1.0_f64, 1.5_f64, 0.5_f64);
    let qi = (ni * ni - xi * xi).sqrt();
    let qt = (nt * nt - xi * xi).sqrt();
    let rs = (qi - qt) / (qi + qt);
    let ts = 2.0 * qi / (qi + qt);
    let d = nt * nt * qi + ni * ni * qt;
    let rp = (nt * nt * qi - ni * ni * qt) / d;
    let tp = 2.0 * ni * nt * qi / d;
    let (i, t) = (c(ni, 0.0), c(nt, 0.0));
    let r_of = |p| fresnel_reflection(p, i, t, xi).unwrap();
    let t_of = |p| fresnel_transmission(p, i, t, xi).unwrap();
    close_c(r_of(Polarization::S), c(rs, 0.0), 1e-14);
    close_c(r_of(Polarization::P), c(rp, 0.0), 1e-14);
    close_c(t_of(Polarization::S), c(ts, 0.0), 1e-14);
    close_c(t_of(Polarization::P), c(tp, 0.0), 1e-14);
    // R + T = 1 for a real incident index (power balance of the derivation).
    for p in [Polarization::S, Polarization::P] {
        let r = interface_reflectance(p, i, t, xi).unwrap();
        let tt = interface_transmittance(p, i, t, xi).unwrap();
        close(r + tt, 1.0, 1e-14);
    }
    close(
        interface_reflectance(Polarization::S, i, t, xi).unwrap(),
        rs * rs,
        1e-14,
    );
}

#[test]
fn film_is_the_sum_of_all_passes() {
    let (n0, wl, angle) = (1.0_f64, 550.0_f64, 0.5_f64);
    let film = Layer::new(c(1.46, 0.02), 300.0);
    let sub = c(3.5, 0.1);
    let xi = n0 * angle.sin();
    for p in [Polarization::S, Polarization::P] {
        let n_amb = c(n0, 0.0);
        let r01 = fresnel_reflection(p, n_amb, film.index, xi).unwrap();
        let t01 = fresnel_transmission(p, n_amb, film.index, xi).unwrap();
        let r10 = fresnel_reflection(p, film.index, n_amb, xi).unwrap();
        let t10 = fresnel_transmission(p, film.index, n_amb, xi).unwrap();
        let r12 = fresnel_reflection(p, film.index, sub, xi).unwrap();
        let t12 = fresnel_transmission(p, film.index, sub, xi).unwrap();
        let q = (film.index * film.index - c(xi * xi, 0.0)).sqrt();
        let beta = c(2.0 * core::f64::consts::PI * film.thickness / wl, 0.0) * q;
        let e1 = c(-beta.im, beta.re).exp_like();
        let e2 = e1 * e1;
        let ratio = r10 * r12 * e2;
        let mut term = c(1.0, 0.0);
        let mut sum = c(0.0, 0.0);
        for _ in 0..200 {
            sum = sum + term;
            term = term * ratio;
        }
        close_c(
            film_reflection(p, n0, film, sub, wl, angle).unwrap(),
            r01 + t01 * t10 * r12 * e2 * sum,
            1e-12,
        );
        close_c(
            film_transmission(p, n0, film, sub, wl, angle).unwrap(),
            t01 * t12 * e1 * sum,
            1e-12,
        );
    }
}

/// `exp(z)` for the test only, from `cis`: exp(a + i b) = exp(a) cis(b).
trait ExpLike {
    fn exp_like(self) -> Self;
}

impl ExpLike for Complex<f64> {
    fn exp_like(self) -> Self {
        let k = self.re.exp();
        let u = c(self.im, 0.0).cis();
        c(k * u.re, k * u.im)
    }
}

#[test]
fn absorption_density_is_minus_the_flux_derivative() {
    let layers = [
        Layer::new(c(2.1, 0.05), 90.0),
        Layer::new(c(1.46, 0.01), 150.0),
    ];
    let sub = c(3.5, 0.2);
    let (wl, angle, h) = (550.0_f64, 0.4_f64, 1e-3_f64);
    for p in [Polarization::S, Polarization::P] {
        for (layer, depth) in [(0_usize, 40.0_f64), (1, 70.0)] {
            let n = |z| stack_flux_at(p, 1.0, &layers, sub, wl, angle, layer, z).unwrap();
            let slope = -(n(depth + h) - n(depth - h)) / (2.0 * h);
            let got =
                stack_absorption_density(p, 1.0, &layers, sub, wl, angle, layer, depth).unwrap();
            assert!(got > 0.0);
            close(got / slope, 1.0, 1e-6);
        }
    }
}

#[test]
fn debye_waller_is_the_mean_of_the_phase() {
    let (wl, s) = (500.0_f64, 10.0_f64);
    let (inc, tra) = (c(1.0, 0.0), c(1.5, 0.0));
    let r = fresnel_reflection(Polarization::S, inc, tra, 0.0).unwrap();
    let k1 = 2.0 * core::f64::consts::PI / wl;
    // Gaussian mean of exp(2 i k1 z) by a sum over +-8 s.
    let steps = 4000_i32;
    let (mut w_sum, mut re, mut im) = (0.0, 0.0, 0.0);
    for j in -steps..=steps {
        let z = 8.0 * s * f64::from(j) / f64::from(steps);
        let w = (-z * z / (2.0 * s * s)).exp();
        w_sum += w;
        re += w * (2.0 * k1 * z).cos();
        im += w * (2.0 * k1 * z).sin();
    }
    let mean = c(re / w_sum, im / w_sum);
    let got = debye_waller_reflection(Polarization::S, inc, tra, 0.0, wl, s).unwrap();
    close_c(got, r * mean, 1e-9);
    close(mean.re, (-2.0 * k1 * k1 * s * s).exp(), 1e-9);
}

#[test]
fn pseudo_dielectric_inverts_the_two_phase_model() {
    let eps = c(12.0, 3.0);
    let n_s = eps.sqrt();
    let (n0, phi) = (1.0_f64, 1.2_f64);
    let xi = n0 * phi.sin();
    let (amb, r_p, r_s);
    amb = c(n0, 0.0);
    r_p = fresnel_reflection(Polarization::P, amb, n_s, xi).unwrap();
    r_s = fresnel_reflection(Polarization::S, amb, n_s, xi).unwrap();
    close_c(pseudo_dielectric(r_p, r_s, n0, phi).unwrap(), eps, 1e-10);
    let [psi, delta] = ellipsometric_angles(r_p, r_s).unwrap();
    close_c(
        pseudo_dielectric_from_angles(psi, delta, n0, phi).unwrap(),
        eps,
        1e-10,
    );
}

#[test]
fn v_coat_gives_zero_reflectance() {
    let wl = 550.0_f64;
    // (ambient, outer, inner, substrate): ambient < substrate, and ambient > substrate.
    for (p, o, i, s) in [(1.0_f64, 1.38_f64, 1.7_f64, 2.0_f64), (2.0, 1.2, 1.6, 1.0)] {
        let [d1, d2] = v_coat_thicknesses(p, o, i, s, wl).unwrap();
        let ph = |n: f64, d: f64| 2.0 * core::f64::consts::PI * n * d / wl;
        let admittance = |y: Complex<f64>, n: f64, phase: f64| {
            let t = phase.tan();
            let top = y + c(0.0, n * t);
            let bottom = c(n, 0.0) + y * c(0.0, t);
            c(n, 0.0) * top / bottom
        };
        let y = admittance(c(s, 0.0), i, ph(i, d2));
        let y = admittance(y, o, ph(o, d1));
        let r = (c(p, 0.0) - y) / (c(p, 0.0) + y);
        assert!(r.norm_sqr() < 1e-24, "reflectance {}", r.norm_sqr());
    }
}
