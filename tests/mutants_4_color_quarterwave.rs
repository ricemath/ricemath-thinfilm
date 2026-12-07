//! Scratch probe.
#[test]
fn probe() {
    let d3 = 216.0_f64 / 24_389.0;
    let c1 = 841.0_f64 / 108.0;
    let c2 = 4.0_f64 / 29.0;
    println!("cielab {} {}", libm::cbrt(d3).to_bits(), (d3 * c1 + c2).to_bits());
    let e = 6.0_f64 / 29.0;
    let k = 3.0 * (6.0 / 29.0) * (6.0 / 29.0);
    println!("inv {} {}", (e * e * e).to_bits(), (k * (e - c2)).to_bits());
    let p = core::f64::consts::PI;
    let h1 = libm::atan2(50.0, 0.0);
    let h2 = libm::atan2(-100.0, 0.0) + 2.0 * p;
    println!("dh {} {}", h2 - h1 == p, h1 - h2 == -p);
    for (a, b) in [(40.0_f64, 20.0_f64), (30.0, 10.0), (50.0, 5.0)] {
        let t = libm::atan2(b, a);
        let u = libm::atan2(-2.0 * b, 2.0 * a) + 2.0 * p;
        println!("hs {} {}", t + u == 2.0 * p, u - t > p);
    }
}
