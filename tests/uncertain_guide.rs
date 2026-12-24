//! The guide page for numbers with an uncertainty: each example gives the output on the page.
use ricemath_thinfilm::uncertain::{Measured, brewster_angle_u, film_reflectance_u};
use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};

fn page() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/guide/numbers-with-an-uncertainty.md"
    );
    std::fs::read_to_string(path).expect("guide page is readable")
}

/// The text blocks of the page, in order.
fn text_blocks(page: &str) -> Vec<String> {
    page.split("```text\n")
        .skip(1)
        .map(|b| b.split("```").next().unwrap_or("").to_string())
        .collect()
}

#[test]
fn guide_plain_and_uncertain_output_matches_page() {
    // Given the worked example, when it runs, then its output equals the first text block.
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let glass = Complex::real(1.5_f64);
    let film = Layer::new(Complex::real(1.38), 100.0);
    let r = film_reflectance(Polarization::S, 1.0, film, glass, 550.0, 0.0).unwrap();
    let glass_u = Complex::new_u(m(1.5, 0.0), m(0.0, 0.0));
    let film_u = Layer::new_u(Complex::new_u(m(1.38, 0.0), m(0.0, 0.0)), m(100.0, 2.0));
    let u = film_reflectance_u(
        Polarization::S,
        m(1.0, 0.0),
        film_u,
        glass_u,
        m(550.0, 0.0),
        m(0.0, 0.0),
    )
    .unwrap();
    // The value of the uncertain result has the bits of the plain result.
    assert_eq!(u.value.to_bits(), r.to_bits());
    let out = format!("R = {r:.6}\nR = {:.6} +/- {:.6}\n", u.value, u.std_dev);
    assert_eq!(text_blocks(&page())[0], out);
}

#[test]
fn guide_warning_output_matches_page() {
    // Given an input within 2 std_dev of its limit, when called, then the warning names it.
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = brewster_angle_u(m(1.0, 0.001), m(0.001, 0.001)).unwrap();
    let out = format!(
        "{:.6} +/- {:.6}\n{}\n",
        r.value,
        r.std_dev,
        r.warning.unwrap()
    );
    assert_eq!(text_blocks(&page())[1], out);
}

#[test]
fn guide_puts_plain_call_first() {
    // Given the page, when read, then nothing changes without uncertainty is the second section.
    let page = page();
    let heads: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[0], "## Without uncertainty nothing changes");
    assert!(page.find("Plain call (Rust)").unwrap() < page.find("Uncertain call (Rust)").unwrap());
}
