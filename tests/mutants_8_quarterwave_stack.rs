//! Probe.

use ricemath_thinfilm::color::{cielab, xyz_from_cielab};

#[test]
fn probe() {
    let mut exact = Vec::new();
    for w in 1..=2000_u16 {
        let white = [f32::from(w) / 8.0; 3];
        let xyz = xyz_from_cielab([8.0_f32, 0.0, 0.0], white).unwrap();
        let l = cielab(xyz, white).unwrap()[0];
        if l.to_bits() == 8.0_f32.to_bits() {
            exact.push(w);
        }
    }
    println!("{} {:?}", exact.len(), &exact[..exact.len().min(40)]);
}
