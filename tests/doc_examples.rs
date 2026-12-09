//! Executable README and guide examples, with documentation acceptance checks.

#[cfg(test)]
mod common;

fn guide_paths() -> std::io::Result<Vec<std::path::PathBuf>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
    Ok(paths)
}

#[test]
fn readme_task_groups_have_indexed_guides() -> std::io::Result<()> {
    // Given README task groups, when browsing the index, then each has a guide and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = include_str!("../README.md");
    let tasks = readme
        .split("## What you can calculate")
        .nth(1)
        .and_then(|section| section.split("## Find a function").next())
        .unwrap_or("");
    assert_ne!(tasks, "");
    for link in tasks
        .lines()
        .filter(|line| line.starts_with("- ["))
        .flat_map(|line| line.split("](docs/guide/").skip(1))
    {
        let page = link.split(')').next().unwrap_or("");
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(index.contains(page), "guide missing from index: {page}");
    }
    let questions = index
        .split("## Which function do I need?")
        .nth(1)
        .unwrap_or("");
    for synonym in [
        "TE",
        "TM",
        "Airy",
        "thick plate",
        "psi",
        "Snell",
        "XYZ",
        "Bragg",
    ] {
        assert!(
            questions.contains(synonym),
            "missing question synonym: {synonym}"
        );
    }
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() -> std::io::Result<()> {
    // Given README and guide links, when resolved relative to each page, then targets are repo files.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    for path in guide_paths()? {
        let text = std::fs::read_to_string(&path)?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or("");
            assert!(!target.contains("://"), "non-repository link: {target}");
            let file = target.split('#').next().unwrap_or("");
            let resolved = if file.is_empty() {
                path.clone()
            } else {
                path.with_file_name(file)
            };
            let canonical = resolved.canonicalize()?;
            assert!(
                canonical.starts_with(&root) && canonical.is_file(),
                "{target}"
            );
        }
    }
    Ok(())
}

#[test]
fn guide_rust_blocks_have_executable_tests() -> std::io::Result<()> {
    // Given guide Rust blocks, when examples change, then each body remains in its named Rust test.
    let tests = include_str!("doc_examples.rs");
    for path in guide_paths()? {
        if path.ends_with("README.md") {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let page = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("")
            .replace('-', "_");
        for (number, block) in text.split("```rust\n").skip(1).enumerate() {
            let body = block.split("```").next().unwrap_or("");
            let name = format!("fn {page}_block_{}()", number + 1);
            let example = tests
                .split(&name)
                .nth(1)
                .and_then(|rest| rest.split("\n#[test]").next())
                .unwrap_or("");
            let compact = |source: &str| {
                source
                    .split_whitespace()
                    .collect::<String>()
                    .replace(",}", "}")
                    .replace(",)", ")")
            };
            assert!(
                compact(example).contains(&compact(body)),
                "missing example: {name}"
            );
        }
    }
    Ok(())
}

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
        "## Install",
        "## Example",
        "## What you can calculate",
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
    println!("rad: {brewster:.6}, {critical:.6}, {refracted:.6}");
    assert!(brewster < critical && refracted > incidence);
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
    println!("psi {psi:.6}, delta {delta:.6}, <eps> {eps:?}");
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

#[test]
fn cie_tristimulus_chromaticity_and_cielab_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{chromaticity, cielab, tristimulus};
    // Artificial weights from the rustdoc example, not a CIE table or an illuminant.
    let spectrum = [1.0_f64]; // dimensionless perfect reflector
    let x_weights = [2.0];
    let y_weights = [4.0];
    let z_weights = [1.0];
    let xyz = tristimulus(&spectrum, &x_weights, &y_weights, &z_weights)?;
    let white = tristimulus(&[1.0], &x_weights, &y_weights, &z_weights)?;
    let [x, y] = chromaticity(xyz)?;
    let lab = cielab(xyz, white)?;
    assert_eq!(
        xyz.map(f64::to_bits),
        [50.0_f64, 100.0, 25.0].map(f64::to_bits)
    );
    assert!(x >= 0.0 && y >= 0.0 && x + y <= 1.0);
    assert_eq!(
        lab.map(f64::to_bits),
        [100.0_f64, 0.0, 0.0].map(f64::to_bits)
    );
    Ok(())
}

#[test]
fn quarter_wave_coatings_and_bragg_mirrors_block_1() -> Result<(), ricemath_thinfilm::Error> {
    use ricemath_thinfilm::{Complex, Layer, Polarization, stack_reflectance};
    use ricemath_thinfilm::{bragg_bandwidth, bragg_reflectance, quarter_wave_thickness};
    let wavelength = 600.0_f64; // vacuum wavelength in nm
    let high = 2.0; // lossless indices, dimensionless
    let low = 1.5;
    let d_high = quarter_wave_thickness(high, wavelength, 0.0)?; // xi = 0
    let d_low = quarter_wave_thickness(low, wavelength, 0.0)?;
    let layers = [
        Layer::new(Complex::real(high), d_high), // faces ambient
        Layer::new(Complex::real(low), d_low),
    ];
    let mirror = bragg_reflectance(high, low, 1, 1.0, 1.5)?;
    let explicit = stack_reflectance(
        Polarization::S,
        1.0,
        &layers,
        Complex::real(1.5),
        wavelength,
        0.0,
    )?;
    let bandwidth = bragg_bandwidth(high, low)?;
    assert!((mirror - explicit).abs() < 1e-14);
    assert_eq!(d_low.to_bits(), 100.0_f64.to_bits());
    assert!(bandwidth > 0.0);
    Ok(())
}
