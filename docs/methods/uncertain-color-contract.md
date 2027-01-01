# Measured colour forms

Public functions: `chromaticity_u`, `cielab_u`, `xyz_from_cielab_u`, `cielch_u`,
`delta_e76_u`, `delta_e2000_u`, `tristimulus_u`, in `uncertain`.
They use `Measured<T>` and return `[Uncertain<T>; M]` (a scalar for colour differences).
Every real input component is independent, including all reference-white and weight values.
The nominal result calls the unchanged plain function in T, with bit-identical results.
The first-order independent variance rule and guarded numerical slopes are derived in
`docs/methods/uncertain-color.md`. Tristimulus uses analytic weighted-sum derivatives
with four nominal caller work slices. No allocation is used.
Plain invalid-input errors are retained. Nonsmooth slopes and nonfinite propagated deviations
are unavailable; domain crossings within two input deviations produce a warning.
Zero-deviation inputs are not varied, including exact corners.

Validation: `tests/uncertain_color.rs` checks fixed-seed Monte Carlo (4000 samples,
5 percent), analytic simple cases, f32 bit identity, exact corners, hue seams, domain
boundaries, invalid nominal inputs, near-limit warnings, and insufficient workspace.
`tests/uncertain_marks_2.rs` checks the eight uncertainty decisions in the number-form lists.
