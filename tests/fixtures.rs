//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num};
use ricemath_thinfilm::Float;

const PLAN: [&str; 30] = [
    "bragg_bandwidth",
    "bragg_reflectance",
    "brewster_angle",
    "cascade_reflectance",
    "cascade_transmittance",
    "chromaticity",
    "cielab",
    "critical_angle",
    "ellipsometric_angles",
    "film_reflectance",
    "film_reflection",
    "film_transmission",
    "film_transmittance",
    "fresnel_reflection",
    "fresnel_transmission",
    "interface_reflectance",
    "interface_transmittance",
    "internal_transmittance",
    "normal_index",
    "pseudo_dielectric",
    "quarter_wave_thickness",
    "refraction_angle",
    "slab_reflectance",
    "slab_transmittance",
    "stack_absorptance",
    "stack_reflectance",
    "stack_reflection",
    "stack_transmission",
    "stack_transmittance",
    "tristimulus",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o) = (t.col("error"), t.col("o"));
        let (s, k) = (t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row of `variant` whose arguments equal `want` within a
/// relative 1e-6 (the f32 file holds the rounded arguments).
fn has_value(t: &Table, function: &str, variant: &str, want: &[f64]) -> bool {
    let (f, v, a, o) = (
        t.col("function"),
        t.col("variant"),
        t.col("args"),
        t.col("o"),
    );
    t.rows.iter().any(|r| {
        let got = common::args::<f64>(&r[a]);
        r[f] == function
            && r[v] == variant
            && r[o] != "-"
            && got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| (g - w).abs() <= 1e-6 * w.abs())
    })
}

/// The hard cases of `PLAN.md` have value rows in both files: a gold film of 3 um and a stack
/// with a gold layer of 3 um (the textbook transfer matrix overflows in f32), a quarter-wave
/// mirror of 100 pairs (the textbook power overflows in f32), a reflection coefficient of
/// 1e-25 (its square underflows in f32), a band width at a contrast of 1e6, a very dark
/// colour, and indices that differ by 2^-30.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        let film = [1.0, 0.97, 1.87, 3000.0, 1.5, 0.0, 550.0, 0.5];
        assert!(has_value(&t, "film_reflectance", "s", &film), "{n}");
        let stack = [
            1.0, 1.46, 0.0, 80.0, 0.97, 1.87, 3000.0, 1.46, 0.0, 80.0, 1.5, 0.0, 550.0, 0.0,
        ];
        assert!(has_value(&t, "stack_reflectance", "p", &stack), "{n}");
        let bragg = [2.3, 1.38, 100.0, 1.0, 1.52];
        assert!(has_value(&t, "bragg_reflectance", "-", &bragg), "{n}");
        let small = [1e-25, 1e-26, -0.8, 0.1];
        assert!(has_value(&t, "ellipsometric_angles", "psi", &small), "{n}");
        assert!(has_value(&t, "bragg_bandwidth", "-", &[1e3, 1e-3]), "{n}");
        // input chosen for the test, not a reference value (white point of no found source)
        let dark = [1e-30, 1e-30, 1e-30, 95.047, 100.0, 108.883];
        assert!(has_value(&t, "cielab", "l", &dark), "{n}");
        let near = [1.5, 0.0, 1.5 * (1.0 + 2f64.powi(-30)), 0.0, 1.05];
        assert!(has_value(&t, "fresnel_reflection", "p.re", &near), "{n}");
    }
}
