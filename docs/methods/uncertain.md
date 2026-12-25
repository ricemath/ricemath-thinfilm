# Methods: first-order uncertainty

Each `_propagate` function returns the nominal value, the gradient over the real input components in signature order and the standard deviation. Each `_u` function takes `Measured` inputs and returns the value, the standard deviation and an optional warning. The computation uses f64 and is converted to the float type of the caller. The nominal value always comes from the plain function.

## Measured::new

Builds a measured input from a value and a standard deviation. `BadStdDev` when the standard
deviation is not finite or is below 0. The value is not checked here; the function that receives
it checks it.

## Measured::exact

Builds a measured input with the standard deviation 0. No check.

## Measured::value

Returns the stored nominal value.

## Measured::std_dev

Returns the stored standard deviation.

## Complex::new_u

Builds a complex number whose real and imaginary parts are `Measured` values. No calculation.

## Layer::new_u

Builds a layer from a complex index of `Measured` parts and a `Measured` thickness. No calculation.

## quarter_wave_thickness_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: d = x1 / (4 sqrt((x0 - x2)(x0 + x2))) with x = (index, wavelength, tangential_index).
Warnings: Warning `near_limit` when an input is within two standard deviations of 0, or when (index - tangential_index)(index + tangential_index) is.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## bragg_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: R = tanh(g)^2, g = pairs ln(high/low) + (1/2) ln(substrate/ambient); for pairs = 0, R = ((ambient - substrate)/(ambient + substrate))^2. `pairs` is exact and not differentiated.
Warnings: Warning when an index is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## ideal_ar_index_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: n = sqrt(ambient) sqrt(substrate).
Warnings: Warning when an index is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## quarter_wave_ar_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: m = sqrt(ambient) sqrt(substrate), h = sqrt(m^2 + film^2), R = (((m - film)/h)((m + film)/h))^2.
Warnings: Warning when an index is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## bragg_bandwidth_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: w = (4/pi) atan2(|high - low|, 2 sqrt(high) sqrt(low)). The slope of |high - low| is the sign of the difference.
Warnings: Warning `high` when |high - low| is within two standard deviations of 0 (the slope jumps there; the larger of the two one-sided deviations is used). Also near 0 for an index.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## rho_from_angles_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: rho = tan(psi) e^{i delta} (the same `rho_of` expression as the plain function), for the inputs (psi, delta).
Warnings: Warning when psi is within two standard deviations of 0 or of pi/2.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## ellipsometric_nsc_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: N = cos(2 psi), S = sin(2 psi) cos(delta), C = sin(2 psi) sin(delta); three outputs, each with its own gradient over (psi, delta).
Warnings: Warning when psi is within two standard deviations of 0 or of pi/2.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## ellipsometric_angles_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: psi = atan2(|r_p|, |r_s|), delta = atan2(Im z, Re z) with z = r_p conj(r_s); inputs (r_p.re, r_p.im, r_s.re, r_s.im).
Warnings: Warning `r_p` or `r_s` when a modulus is within two standard deviations of 0; warning `delta` when Re z < 0 and Im z is within two standard deviations of 0 (the branch cut).
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## pseudo_dielectric_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: eps = sin(angle)^2 (1 + tan(angle)^2 ((1 - rho)/(1 + rho))^2) ambient^2 with rho = r_p / r_s, for the inputs (r_p.re, r_p.im, r_s.re, r_s.im, ambient, angle); the expression is `eps_of` of the code.
Warnings: Warning when ambient or angle is near 0, angle near pi/2, r_s near 0 or r_p + r_s near 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## pseudo_dielectric_from_angles_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: rho = tan(psi) e^{i delta}, then the pseudo dielectric function of `pseudo_dielectric` with that rho; inputs (psi, delta, ambient, angle).

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## v_coat_thicknesses_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the two thicknesses of `v_coat_thicknesses`, differentiated step by step with forward mode (the same sign tests and atan2 forms); inputs (ambient, outer, inner, substrate, wavelength).
Warnings: Each thickness has its own result; one can be `Unavailable` when its slope is not finite.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## v_coat_thicknesses_u

Calls the same routine as `v_coat_thicknesses_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `v_coat_thicknesses_propagate`; the inputs are `Measured` values.

## brewster_angle_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: theta = atan(b/a) with a = incident, b = transmitted; slopes [-b/(a^2 + b^2), a/(a^2 + b^2)].
Warnings: Warning when an input is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## brewster_angle_u

Calls the same routine as `brewster_angle_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `brewster_angle_propagate`; the inputs are `Measured` values.

## critical_angle_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: theta = asin(b/a), n = b/a, h = sqrt(1 - n^2); slopes [-n/(a h), 1/(a h)].
Warnings: Warning near 0 and when a - b is within two standard deviations of 0 (the edge n = 1).
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## critical_angle_u

Calls the same routine as `critical_angle_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `critical_angle_propagate`; the inputs are `Measured` values.

## refraction_angle_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: theta_t = asin(a sin(angle)/b), s = a sin(angle)/b, h = sqrt(1 - s^2); slopes [sin(angle)/(b h), -s/(b h), (a/b) cos(angle)/h].
Warnings: Warning near the limits and when b - a sin(angle) is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## refraction_angle_u

Calls the same routine as `refraction_angle_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `refraction_angle_propagate`; the inputs are `Measured` values.

## tir_phase_shifts_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: n = b/a, w = sqrt(sin^2(angle) - n^2); delta_s = -2 atan2(w, cos(angle)), delta_p = -2 atan2(w, n^2 cos(angle)); the S and the P phase each get a gradient over (incident, transmitted, angle).
Warnings: Warning near the limits of an input and when b - a sin(angle) is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## tir_phase_shifts_u

Calls the same routine as `tir_phase_shifts_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `tir_phase_shifts_propagate`; the inputs are `Measured` values.

## tir_phase_difference_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: delta_p - delta_s of `tir_phase_shifts`; the gradient is the difference of the two gradients.
Warnings: As tir_phase_shifts.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## tir_phase_difference_u

Calls the same routine as `tir_phase_difference_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `tir_phase_difference_propagate`; the inputs are `Measured` values.

## penetration_depth_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: depth = wavelength / (2 pi a w), w = sqrt(sin^2(angle) - (b/a)^2); inputs (incident, transmitted, angle, wavelength).
Warnings: As tir_phase_shifts.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## penetration_depth_u

Calls the same routine as `penetration_depth_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `penetration_depth_propagate`; the inputs are `Measured` values.

## film_phase_thickness_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: beta = 2 pi q(n) d / lambda with xi = ambient sin(angle) and q the complex normal index of the film; complex result, inputs (ambient, n.re, n.im, thickness, wavelength, angle).

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## film_extremum_wavelength_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: lambda = 4 d q / order, q = sqrt(n^2 - xi^2), xi = ambient sin(angle); `order` is exact.
Warnings: Warning when n^2 - xi^2 is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## film_thickness_from_fringes_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: d = l1 l2 / (2 q |l1 - l2|), q = sqrt(n^2 - xi^2); the slope of |l1 - l2| is the sign of the difference.
Warnings: Warning when n^2 - xi^2 is within two standard deviations of 0.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## internal_transmittance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: A = exp(-4 pi d Im(q) / lambda), q = complex normal index of the layer at xi; inputs (n.re, n.im, thickness, tangential_index, wavelength).

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## cascade_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: R = Rf + Tf Tf' Rb A^2 / (1 - Rf' Rb A^2) of the six inputs (the plain `cascade_reflectance` equation).

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## cascade_transmittance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: T = Tf Tb A / (1 - Rf' Rb A^2) of the five inputs.

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## slab_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: `cascade_reflectance` of the face values (ambient|slab, slab|ambient, slab|exit) and the internal transmittance A, all as dual numbers of the seven inputs (ambient, n.re, n.im, thickness, exit, wavelength, angle).

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## slab_transmittance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: `cascade_transmittance` of the same face values.

Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## normal_index_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: q = sqrt(n^2 - xi^2) (the complex normal index of `normal_index`), inputs (n.re, n.im, xi).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## normal_index_u

Calls the same routine as `normal_index_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `normal_index_propagate`; the inputs are `Measured` values.

## fresnel_reflection_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the Fresnel reflection amplitude of `fresnel_reflection` for S or P, differentiated with complex forward mode; inputs (n1.re, n1.im, n2.re, n2.im, xi).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## fresnel_reflection_u

Calls the same routine as `fresnel_reflection_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `fresnel_reflection_propagate`; the inputs are `Measured` values.

## fresnel_transmission_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the Fresnel transmission amplitude of `fresnel_transmission` for S or P, differentiated with complex forward mode; inputs (n1.re, n1.im, n2.re, n2.im, xi).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## fresnel_transmission_u

Calls the same routine as `fresnel_transmission_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `fresnel_transmission_propagate`; the inputs are `Measured` values.

## interface_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: |r|^2 of the Fresnel reflection amplitude; inputs (n1.re, n1.im, n2.re, n2.im, xi).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## interface_reflectance_u

Calls the same routine as `interface_reflectance_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `interface_reflectance_propagate`; the inputs are `Measured` values.

## interface_transmittance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the flux-weighted |t|^2 of `interface_transmittance`; inputs (n1.re, n1.im, n2.re, n2.im, xi).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## interface_transmittance_u

Calls the same routine as `interface_transmittance_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `interface_transmittance_propagate`; the inputs are `Measured` values.

## rough_reflection_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the reflection amplitude of `rough_reflection` (Fresnel amplitude times the roughness factor of the plain function); inputs (n1.re, n1.im, n2.re, n2.im, xi, wavelength, roughness).
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## rough_reflection_u

Calls the same routine as `rough_reflection_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `rough_reflection_propagate`; the inputs are `Measured` values.

## debye_waller_reflection_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the reflection amplitude of `debye_waller_reflection`; inputs as rough_reflection.
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## debye_waller_reflection_u

Calls the same routine as `debye_waller_reflection_propagate` with `correlation = None` and keeps the `output`
(value, std_dev and the warning). The routine runs with the flag `full` = false: a nonfinite
slope of an input with standard deviation 0 does not make the result `Unavailable`. Formula and
checks are those of `debye_waller_reflection_propagate`; the inputs are `Measured` values.

## rough_transmission_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: the transmission amplitude of `rough_transmission`; inputs as rough_reflection.
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.

## rough_interface_reflectance_propagate

Calculates the nominal result and its standard deviation for the inputs in the order of the
signature (`pairs` or `order` first or last as the signature says; it is exact). Nominal value:
the plain function, called first, so it checks the inputs and returns its errors. Gradient g:
forward-mode derivative of the formula below (exact rules of calculus, no step size).
Formula: |r|^2 of `rough_reflection`; inputs as rough_reflection.
Warnings: A nonfinite or limit case is reported in the `warning` field of the result when the code sets it.
Standard deviation (first-order law): u = sqrt(g^T C g), C = diag(sd) R diag(sd), with R the
correlation (identity when `None`). R must be symmetric with diagonal 1 and entries in [-1, 1];
it is factored R = L L^T (Cholesky, a zero pivot allowed with a zero residual column, tolerance
64 eps), so u = hypot over j of (sum_i g_i sd_i L_ij). Derivation: Taylor f(x + e) = f(x) +
g.e to first order, and E[(g.e)^2] = g^T C g. Errors: `BadStdDev` for a negative or nonfinite
standard deviation, `BadCorrelation` for a bad matrix, `Unavailable` when a gradient or the
result is nonfinite. This form tests every input (`full`), also one with sd = 0.
