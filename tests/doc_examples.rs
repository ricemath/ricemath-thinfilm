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

#[test]
fn brewster_critical_and_refraction_angles_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{brewster_angle, critical_angle, refraction_angle};
    let glass = 1.5_f64; // n1: incident index, dimensionless
    let air = 1.0; // n2: transmitted index, dimensionless
    let incidence = 30.0_f64.to_radians(); // radians
    let brewster = brewster_angle(glass, air)?;
    let critical = critical_angle(glass, air)?;
    let refracted = refraction_angle(glass, air, incidence)?;
    println!("Brewster {:.4} deg", brewster.to_degrees());
    println!("critical {:.4} deg", critical.to_degrees());
    println!("refracted {:.4} deg", refracted.to_degrees());
    assert!(brewster < critical && refracted > incidence);
    Ok(())
}

#[test]
fn brewster_critical_and_refraction_angles_block_2() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Error, refraction_angle};
    let steep = 60.0_f64.to_radians(); // above the critical angle of glass to air
    match refraction_angle(1.5, 1.0, steep) {
        Ok(angle) => println!("refracted {angle} rad"),
        Err(Error::NoValue { reason }) => println!("no refracted ray: {reason}"),
        Err(other) => return Err(other),
    }
    Ok(())
}

#[test]
fn ellipsometric_angles_and_pseudo_dielectric_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Complex, Polarization, fresnel_reflection};
    use ricemath_thinfilm::{ellipsometric_angles, pseudo_dielectric};
    let air = Complex::real(1.0_f64);
    let substrate = Complex::new(3.9, 0.02); // index n + i k
    let angle = 70.0_f64.to_radians(); // angle of incidence in radians
    let xi = air.re * angle.sin();
    let r_p = fresnel_reflection(Polarization::P, air, substrate, xi)?;
    let r_s = fresnel_reflection(Polarization::S, air, substrate, xi)?;
    let [psi, delta] = ellipsometric_angles(r_p, r_s)?;
    let eps = pseudo_dielectric(r_p, r_s, air.re, angle)?;
    println!(
        "psi = {:.4} deg, delta = {:.4} deg",
        psi.to_degrees(),
        delta.to_degrees()
    );
    println!("<eps> = {:.6} + {:.6} i", eps.re, eps.im);
    // For a bare substrate <eps> = N^2.
    assert!((eps.re - (3.9 * 3.9 - 0.02 * 0.02)).abs() < 1e-9);
    Ok(())
}

#[test]
fn film_and_multilayer_reflectance_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
    use ricemath_thinfilm::{stack_absorptance, stack_reflectance, stack_transmittance};
    let glass = Complex::real(1.5_f64); // substrate index, dimensionless
    let film = Layer::new(Complex::real(1.38), 100.0); // index, thickness in nm
    let wavelength = 550.0; // vacuum wavelength in nm
    let angle = 0.0; // angle of incidence in radians
    let one = film_reflectance(Polarization::S, 1.0, film, glass, wavelength, angle)?;
    // The first layer of the slice faces the ambient medium.
    let layers = [film, Layer::new(Complex::real(2.1), 65.0)];
    let r = stack_reflectance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
    let t = stack_transmittance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
    let a = stack_absorptance(Polarization::S, 1.0, &layers, glass, wavelength, angle)?;
    println!("film R = {one:.6}; stack R = {r:.6}, T = {t:.6}, A = {a:.2e}");
    assert!(a.abs() < 1e-14);
    Ok(())
}

#[test]
fn fresnel_coefficients_and_interface_reflectance_block_1() -> Result<(), ricemath_thinfilm::Error>
{
    use ricemath_thinfilm::{
        Complex, Polarization, interface_reflectance, interface_transmittance,
    };
    let air = Complex::real(1.0_f64); // index, dimensionless
    let glass = Complex::real(1.5); // index, dimensionless
    let angle = 45.0_f64.to_radians(); // from the normal, in radians
    let xi = air.re * angle.sin(); // tangential index n0 sin(theta0)
    let r = interface_reflectance(Polarization::S, air, glass, xi)?;
    let t = interface_transmittance(Polarization::S, air, glass, xi)?;
    println!("R_s = {r:.6}, T_s = {t:.6}");
    assert!((r + t - 1.0).abs() < 1e-15);
    Ok(())
}

#[test]
fn incoherent_thick_slab_transmittance_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Complex, Layer, Polarization};
    use ricemath_thinfilm::{internal_transmittance, slab_reflectance, slab_transmittance};
    // Index n + i k; thickness 1 mm written in nm, like the wavelength.
    let slab = Layer::new(Complex::new(1.5_f64, 1e-6), 1.0e6);
    let wavelength = 550.0; // nm
    let angle = 0.0; // radians
    let t = slab_transmittance(Polarization::S, 1.0, slab, 1.0, wavelength, angle)?;
    let r = slab_reflectance(Polarization::S, 1.0, slab, 1.0, wavelength, angle)?;
    let a = internal_transmittance(slab, 0.0, wavelength)?; // xi = 0 at normal incidence
    println!("T = {t:.6}, R = {r:.6}, single pass = {a:.6}");
    assert!(t < a && t + r < 1.0);
    Ok(())
}
