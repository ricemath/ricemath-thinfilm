//! scratch
use ricemath_thinfilm::film::film_reflectance;
use ricemath_thinfilm::interface::interface_reflectance;
use ricemath_thinfilm::{Complex, Layer, Polarization};
#[test]
fn scratch() {
    let sub = Complex::new(1.52_f64, 0.0);
    for ang in [0.0, 0.2, 0.5] {
        for n in [1.0, 1.38, 1.52, 2.0] {
            for p in [Polarization::S, Polarization::P] {
                let l = Layer::new(Complex::new(n, 0.0), 0.0);
                let f = film_reflectance(p, 1.0, l, sub, 550.0, ang).unwrap();
                let i = interface_reflectance(p, Complex::new(1.0, 0.0), sub, ang).unwrap();
                println!("ang {ang} n {n} {p:?} film {f} iface {i}");
            }
        }
    }
}
