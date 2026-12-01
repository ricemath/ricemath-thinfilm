//! Executable README examples and documentation acceptance checks.

#[cfg(test)]
mod common;

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
    // All lengths below are in nanometres; the incidence angle is in radians.
    let ambient = 1.0_f64;
    let substrate = Complex::real(1.5);
    let film = Layer::new(Complex::real(1.0), 0.0);
    let wavelength = 550.0;
    let angle = 0.0;
    let reflectance =
        film_reflectance(Polarization::S, ambient, film, substrate, wavelength, angle)?;
    assert!((reflectance - 0.04).abs() < 1e-15);
    Ok(())
}

#[test]
fn readme_explains_tasks_inputs_and_validation() {
    // Given the README, when read in order, then task and API guidance precede validation.
    let readme = include_str!("../README.md");
    let headings = [
        "## What you can compute",
        "## Install and compute film reflectance",
        "## Find a function",
        "## Handle errors and choose input types",
        "## Check accuracy and validation",
        "## Citations and licence",
    ];
    let mut remaining = readme;
    for heading in headings {
        remaining = remaining.split_once(heading).map_or("", |(_, rest)| rest);
        assert!(
            !remaining.is_empty(),
            "missing or misplaced heading: {heading}"
        );
    }
    assert!(readme.contains("dimensionless"));
    assert!(readme.contains("Error::InvalidInput"));
    assert!(readme.contains("Error::NoValue"));
    assert!(readme.contains("read: none"));
}
