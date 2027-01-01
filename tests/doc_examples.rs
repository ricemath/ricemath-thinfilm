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

const README_BASE: &str = "https://github.com/ricemath/ricemath-thinfilm/blob/main/";

#[test]
fn readme_task_groups_have_indexed_guides() -> std::io::Result<()> {
    // Given README guide links, when browsing the index, then each has a guide page in the index.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = include_str!("../README.md");
    let marker = format!("]({README_BASE}docs/guide/");
    let tasks = readme
        .split("## Functions")
        .nth(1)
        .and_then(|section| section.split("\n### ").next())
        .unwrap_or("");
    assert_ne!(tasks, "");
    let mut count = 0;
    for link in tasks.split(&marker).skip(1) {
        let page = link.split(')').next().unwrap_or("");
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(
            page == "index.md" || index.contains(page),
            "guide missing from index: {page}"
        );
        count += 1;
    }
    assert!(count >= 7, "guide links: {count}");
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
    // Given README and guide links, when resolved, then targets are repository files.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    for path in guide_paths()? {
        let is_readme = path.ends_with("README.md");
        let text = std::fs::read_to_string(&path)?;
        // The Languages line and the footer is fixed text of the page check: its pages may be absent here.
        let text: String = text
            .lines()
            .filter(|line| {
                !(line.starts_with("**Languages:**")
                    || line.starts_with("**[justanyone.com]")
                    || line.starts_with("Copyright (c)"))
            })
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or("");
            let canonical = if is_readme {
                // A page link is absolute, or a `#` link inside the page.
                if target.starts_with('#') {
                    continue;
                }
                if !target.starts_with(README_BASE) {
                    assert!(target.starts_with("https://"), "relative link: {target}");
                    continue;
                }
                let file = target[README_BASE.len()..].split('#').next().unwrap_or("");
                root.join(file).canonicalize()?
            } else {
                assert!(!target.contains("://"), "non-repository link: {target}");
                let file = target.split('#').next().unwrap_or("");
                let resolved = if file.is_empty() {
                    path.clone()
                } else {
                    path.with_file_name(file)
                };
                resolved.canonicalize()?
            };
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

/// One README example: the section, the number of the Rust block in it, the call text and the
/// output that the call gives.
type ExampleCase = (&'static str, usize, String, String);

// Each case keeps the call text (from `stringify!`) and the printed result of the same call.
macro_rules! case {
    ($name:literal, $block:literal, $call:expr, |$v:ident| $show:expr) => {
        ($name, $block, stringify!($call).to_string(), {
            let $v = $call;
            $show
        })
    };
}

fn readme_cases_0() -> Vec<ExampleCase> {
    use ricemath_thinfilm::*;
    vec![
        case!(
            "qs1",
            0,
            film_reflectance(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.38), 99.6),
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("Reflectance: {:.4}", v.unwrap())
        ),
        case!("qs2", 1, brewster_angle(1.0_f64, -1.5), |v| format!(
            "Error: {}",
            v.unwrap_err()
        )),
        case!(
            "brewster_angle",
            1,
            brewster_angle(1.0_f64, 1.5),
            |v| format!("{v:?}")
        ),
        case!(
            "critical_angle",
            1,
            critical_angle(1.5_f64, 1.0),
            |v| format!("{v:?}")
        ),
        case!(
            "refraction_angle",
            1,
            refraction_angle(1.0_f64, 1.5, 0.5),
            |v| format!("{v:?}")
        ),
        case!(
            "tristimulus",
            1,
            tristimulus(
                &[0.5_f64, 0.6, 0.7],
                &[0.2, 0.5, 0.3],
                &[0.1, 0.8, 0.1],
                &[0.9, 0.1, 0.0]
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "chromaticity",
            1,
            chromaticity([41.2_f64, 21.3, 1.9]),
            |v| format!("{v:?}")
        ),
        case!(
            "cielab",
            1,
            cielab([41.2_f64, 21.3, 1.9], [95.0, 100.0, 108.9]),
            |v| format!("{v:?}")
        ),
        case!(
            "ellipsometric_angles",
            1,
            ellipsometric_angles(Complex::new(0.2_f64, 0.05), Complex::new(-0.4, 0.1)),
            |v| format!("{v:?}")
        ),
    ]
}

fn readme_cases_1() -> Vec<ExampleCase> {
    use ricemath_thinfilm::*;
    vec![
        case!(
            "pseudo_dielectric",
            1,
            pseudo_dielectric(
                Complex::new(0.2_f64, 0.05),
                Complex::new(-0.4, 0.1),
                1.0,
                1.1
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "film_reflection",
            1,
            film_reflection(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.38), 99.6),
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "film_transmission",
            1,
            film_transmission(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.38), 99.6),
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "film_reflectance",
            1,
            film_reflectance(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.38), 99.6),
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "film_transmittance",
            1,
            film_transmittance(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.38), 99.6),
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
    ]
}

fn readme_cases_2() -> Vec<ExampleCase> {
    use ricemath_thinfilm::*;
    vec![
        case!(
            "stack_reflection",
            1,
            stack_reflection(
                Polarization::S,
                1.0_f64,
                &[
                    Layer::new(Complex::real(2.35), 58.5),
                    Layer::new(Complex::real(1.38), 99.6)
                ],
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "stack_transmission",
            1,
            stack_transmission(
                Polarization::S,
                1.0_f64,
                &[
                    Layer::new(Complex::real(2.35), 58.5),
                    Layer::new(Complex::real(1.38), 99.6)
                ],
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "stack_reflectance",
            1,
            stack_reflectance(
                Polarization::S,
                1.0_f64,
                &[
                    Layer::new(Complex::real(2.35), 58.5),
                    Layer::new(Complex::real(1.38), 99.6)
                ],
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "stack_transmittance",
            1,
            stack_transmittance(
                Polarization::S,
                1.0_f64,
                &[
                    Layer::new(Complex::real(2.35), 58.5),
                    Layer::new(Complex::real(1.38), 99.6)
                ],
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
    ]
}

fn readme_cases_3() -> Vec<ExampleCase> {
    use ricemath_thinfilm::*;
    vec![
        case!(
            "stack_absorptance",
            1,
            stack_absorptance(
                Polarization::S,
                1.0_f64,
                &[
                    Layer::new(Complex::real(2.35), 58.5),
                    Layer::new(Complex::real(1.38), 99.6)
                ],
                Complex::real(1.52),
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "normal_index",
            1,
            normal_index(Complex::real(1.5_f64), 0.5),
            |v| format!("{v:?}")
        ),
        case!(
            "fresnel_reflection",
            1,
            fresnel_reflection(
                Polarization::P,
                Complex::real(1.0_f64),
                Complex::real(1.5),
                0.5
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "fresnel_transmission",
            1,
            fresnel_transmission(
                Polarization::P,
                Complex::real(1.0_f64),
                Complex::real(1.5),
                0.5
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "interface_reflectance",
            1,
            interface_reflectance(
                Polarization::P,
                Complex::real(1.0_f64),
                Complex::real(1.5),
                0.5
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "interface_transmittance",
            1,
            interface_transmittance(
                Polarization::P,
                Complex::real(1.0_f64),
                Complex::real(1.5),
                0.5
            ),
            |v| format!("{v:?}")
        ),
    ]
}

fn readme_cases_4() -> Vec<ExampleCase> {
    use ricemath_thinfilm::*;
    vec![
        case!(
            "internal_transmittance",
            1,
            internal_transmittance(Layer::new(Complex::new(1.5_f64, 0.001), 1000.0), 0.0, 550.0),
            |v| format!("{v:?}")
        ),
        case!(
            "cascade_reflectance",
            1,
            cascade_reflectance(0.04_f64, 0.96, 0.04, 0.96, 0.04, 0.9),
            |v| format!("{v:?}")
        ),
        case!(
            "cascade_transmittance",
            1,
            cascade_transmittance(0.96_f64, 0.04, 0.04, 0.96, 0.9),
            |v| format!("{v:?}")
        ),
        case!(
            "slab_reflectance",
            1,
            slab_reflectance(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.5), 1.0e6),
                1.0,
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "slab_transmittance",
            1,
            slab_transmittance(
                Polarization::S,
                1.0_f64,
                Layer::new(Complex::real(1.5), 1.0e6),
                1.0,
                550.0,
                0.0
            ),
            |v| format!("{v:?}")
        ),
        case!(
            "quarter_wave_thickness",
            1,
            quarter_wave_thickness(1.38_f64, 550.0, 0.0),
            |v| format!("{v:?}")
        ),
        case!(
            "bragg_reflectance",
            1,
            bragg_reflectance(2.35_f64, 1.38, 4, 1.0, 1.52),
            |v| format!("{v:?}")
        ),
        case!(
            "bragg_bandwidth",
            1,
            bragg_bandwidth(2.35_f64, 1.38),
            |v| format!("{v:?}")
        ),
    ]
}

fn readme_cases() -> Vec<ExampleCase> {
    let mut all = Vec::new();
    all.extend(readme_cases_0());
    all.extend(readme_cases_1());
    all.extend(readme_cases_2());
    all.extend(readme_cases_3());
    all.extend(readme_cases_4());
    all
}

/// The Rust and text blocks of one README section: `(rust, text)` pairs.
fn example_blocks(section: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut rest = section;
    while let Some((_, after)) = rest.split_once("```rust\n") {
        let (code, after_code) = after.split_once("```").unwrap_or((after, ""));
        let text = after_code
            .split_once("```text\n")
            .and_then(|(between, text)| {
                // The text block must follow the Rust block directly.
                between.trim().is_empty().then_some(text)
            })
            .and_then(|text| text.split_once("```"))
            .map_or("", |(text, _)| text);
        pairs.push((code.to_string(), text.trim_end().to_string()));
        rest = after_code;
    }
    pairs
}

fn readme_section<'a>(readme: &'a str, name: &str) -> &'a str {
    let heading = if name.starts_with("qs") {
        "\n## Quick start\n".to_string()
    } else {
        format!("\n### `{name}`\n")
    };
    let rest = readme.split_once(&heading).map_or("", |(_, rest)| rest);
    rest.split("\n## ")
        .next()
        .unwrap_or("")
        .split("\n### ")
        .next()
        .unwrap_or("")
}

#[test]
fn readme_examples_run_and_give_the_printed_result() {
    // Given the README examples, when each block is extracted and its call is run, then the
    // printed result equals the text block after it.
    let readme = include_str!("../README.md");
    // A call that is split over lines gets a trailing comma, which is not part of the call.
    let compact = |text: &str| {
        let joined = text.split_whitespace().collect::<String>();
        joined.replace(",)", ")").replace(",]", "]")
    };
    let mut faults = Vec::new();
    let cases = readme_cases();
    assert_eq!(cases.len(), 32);
    for (name, block, call, output) in cases {
        let section = readme_section(readme, name);
        let Some((code, printed)) = example_blocks(section).into_iter().nth(block) else {
            faults.push(format!("{name}\tno example block"));
            continue;
        };
        if !compact(&code).contains(&compact(&call)) {
            faults.push(format!("{name}\tthe block does not hold the call: {call}"));
        }
        if printed != output {
            faults.push(format!("{name}\tprinted: {printed}\tactual: {output}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn readme_has_one_example_in_each_function_section() {
    // Given the README, when the function sections are read, then each has one Rust example.
    let readme = include_str!("../README.md");
    let sections: Vec<&str> = readme
        .split("\n### `")
        .skip(1)
        .map(|s| s.split("\n## ").next().unwrap_or(s))
        .collect();
    assert_eq!(sections.len(), 30);
    for section in sections {
        let name = section.split('`').next().unwrap_or("");
        assert_eq!(section.matches("```rust\n").count(), 2, "{name}");
        assert_eq!(section.matches("```text\n").count(), 1, "{name}");
        for label in [
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
            "- **In plain words:**",
        ] {
            assert!(section.contains(label), "{name}: {label}");
        }
    }
}

#[test]
fn readme_explains_tasks_inputs_and_validation() {
    // Given the README, when read in order, then the sections follow the page order.
    let readme = include_str!("../README.md");
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut remaining = readme;
    for heading in headings {
        remaining = remaining.split_once(heading).map_or("", |(_, rest)| rest);
        assert!(
            !remaining.is_empty(),
            "missing or misplaced heading: {heading}"
        );
    }
    assert!(readme.contains("no unit"));
    assert!(readme.contains("Error::InvalidInput"));
    assert!(readme.contains("Error::NoValue"));
    let number_types = readme
        .split_once("**Number types.**")
        .and_then(|(_, rest)| rest.split_once("\n\n"))
        .map_or("", |(text, _)| text);
    for example in [
        "brewster_angle(1.0_f64, 1.5)",
        "quarter_wave_thickness(1.5_f32, 600.0, 0.0)",
        "brewster_angle_u(Measured::new(1.0_f64, 0.01), Measured::new(1.5, 0.01))?",
        "quarter_wave_ar_reflectance_ratio(1, (3, 2), 4)",
    ] {
        assert!(
            number_types.contains(example),
            "missing number-form example: {example}"
        );
    }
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

#[test]
fn numbers_with_an_uncertainty_block_1() {
    use ricemath_thinfilm::{Complex, Layer, Polarization, film_reflectance};
    let glass = Complex::real(1.5_f64);
    let film = Layer::new(Complex::real(1.38), 100.0);
    let r = film_reflectance(Polarization::S, 1.0, film, glass, 550.0, 0.0).unwrap();
    println!("R = {r:.6}");
}

#[test]
fn numbers_with_an_uncertainty_block_2() {
    use ricemath_thinfilm::uncertain::{Measured, film_reflectance_u};
    use ricemath_thinfilm::{Complex, Layer, Polarization};
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let glass = Complex::new_u(m(1.5, 0.0), m(0.0, 0.0));
    let film = Layer::new_u(Complex::new_u(m(1.38, 0.0), m(0.0, 0.0)), m(100.0, 2.0));
    let r = film_reflectance_u(
        Polarization::S,
        m(1.0, 0.0),
        film,
        glass,
        m(550.0, 0.0),
        m(0.0, 0.0),
    )
    .unwrap();
    println!("R = {:.6} +/- {:.6}", r.value, r.std_dev);
}

#[test]
fn numbers_with_an_uncertainty_block_3() {
    use ricemath_thinfilm::uncertain::{Measured, brewster_angle_u};
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = brewster_angle_u(m(1.0, 0.001), m(0.001, 0.001)).unwrap();
    println!("{:.6} +/- {:.6}", r.value, r.std_dev);
    println!("{}", r.warning.unwrap());
}
