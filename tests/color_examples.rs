//! Examples of the colour functions with the D65 white point 95.0456, 100, 108.9058
//! (CSS Color Module Level 4). The printed values are the results of the library.

use ricemath_thinfilm::color::{cielab, xyz_from_cielab};

#[test]
fn print_examples() {
    let w = [95.0456_f64, 100.0, 108.9058];
    println!("A {:?}", cielab([95.0_f64, 100.0, 109.0], w));
    println!("B {:?}", xyz_from_cielab([50.0_f64, 20.0, -30.0], w));
}
