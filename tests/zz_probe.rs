//! Probe.
#[test]
fn probe() {
    use ricemath_thinfilm::uncertain::{Measured, brewster_angle_u};
    use ricemath_thinfilm::*;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    println!("F64 {:?}", brewster_angle(1.0_f64, 2.0));
    println!("F32 {:?}", brewster_angle(1.0_f32, 2.0));
    println!("RATIO {:?}", brewster_angle_ratio(1_i32, 2_i32));
    println!("Q {:?}", quarter_wave_ar_reflectance_ratio(1_i32, 2_i64, 4_u64));
    let r = brewster_angle_u(m(1.0, 0.001), m(2.0, 0.001)).unwrap();
    println!("U {:.6} +/- {:.6}", r.value, r.std_dev);
}
