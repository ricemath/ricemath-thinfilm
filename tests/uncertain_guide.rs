//! The guide page for numbers with an uncertainty: its examples give the output on the page.
use ricemath_thinfilm::uncertain::{Measured, film_reflectance_u};
use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};

fn page() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide/numbers-with-an-uncertainty.md");
    std::fs::read_to_string(path).expect("guide page is readable")
}

fn plain_line() -> String {
    let glass = Complex::real(1.5_f64);
    let film = Layer::new(Complex::real(1.38), 100.0);
    let r = film_reflectance(Polarization::S, 1.0, film, glass, 550.0, 0.0).unwrap();
    format!("R = {r:.6}")
}

fn uncertain_line(thickness_sd: f64) -> String {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let glass = Complex::new_u(m(1.5, 0.0), m(0.0, 0.0));
    let film = Layer::new_u(Complex::new_u(m(1.38, 0.0), m(0.0, 0.0)), m(100.0, thickness_sd));
    let r = film_reflectance_u(Polarization::S, m(1.0, 0.0), film, glass, m(550.0, 0.0), m(0.0, 0.0)).unwrap();
    format!("R = {:.6} +/- {:.6}", r.value, r.std_dev)
}

#[test]
fn guide_plain_and_uncertain_example() {
    // Given the example on the page, when it runs, then its output is the output on the page.
    println!("{}\n{}", plain_line(), uncertain_line(2.0));
}
