//! probe
use ricemath_thinfilm::Complex;

fn vals64() -> Vec<f64> {
    let q = f64::MAX * 0.25;
    let mut v = vec![0.0, -0.0, 1.0, -1.0, q, -q, f64::MAX, -f64::MAX, 5e-324, -5e-324, 3.0, q * 0.5];
    v.push(f64::from_bits(q.to_bits() - 1));
    v.push(f64::from_bits(q.to_bits() - 3));
    v.push(q * 0.7);
    v.push(f64::MIN_POSITIVE);
    v.push(1e-300);
    v
}

fn vals32() -> Vec<f32> {
    let q = f32::MAX * 0.25;
    let mut v = vec![0.0, -0.0, 1.0, -1.0, q, -q, f32::MAX, -f32::MAX, 1e-45, -1e-45, 3.0, q * 0.5];
    v.push(f32::from_bits(q.to_bits() - 1));
    v.push(f32::from_bits(q.to_bits() - 3));
    v.push(q * 0.7);
    v.push(f32::MIN_POSITIVE);
    v.push(1e-38);
    v
}

#[test]
fn probe() {
    let mut out = String::new();
    for &x in &vals64() {
        for &y in &vals64() {
            let z = Complex::new(x, y).sqrt();
            out.push_str(&format!("{x:e} {y:e} {} {}\n", z.re.to_bits(), z.im.to_bits()));
        }
    }
    for &x in &vals32() {
        for &y in &vals32() {
            let z = Complex::new(x, y).sqrt();
            out.push_str(&format!("{x:e} {y:e} {} {}\n", z.re.to_bits(), z.im.to_bits()));
        }
    }
    std::fs::write("target/probe_sqrt_mut.txt", out).unwrap();
}
