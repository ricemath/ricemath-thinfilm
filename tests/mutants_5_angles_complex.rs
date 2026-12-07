//! probe
use ricemath_thinfilm::critical_angle;

#[test]
fn probe() {
    let mut out = String::new();
    for a in 1..=40u32 {
        for b in 1..a {
            let i = a as f32 * 0.25 + 1.0;
            let t = b as f32 * 0.25 + 1.0;
            if t >= i {
                continue;
            }
            let y = critical_angle(i, t).unwrap();
            let r = ((t as f64) / (i as f64)).asin() as f32;
            out.push_str(&format!("{a} {b} {} {}\n", y.to_bits(), r.to_bits()));
        }
    }
    std::fs::write("target/probe_mut.txt", out).unwrap();
}
