# Methods: angles

Real indices n1 (`incident`) and n2 (`transmitted`), both finite and above 0. Angles are in
radians, measured from the surface normal. Every result goes through the finite check; an
infinite or NaN result is an error.

## brewster_angle

Calculates the angle at which the P reflection of a boundary between two clear media is 0.

Equation: theta_B = atan(n2 / n1). The code computes `atan2(n2, n1)`.

Steps: check n1 > 0 and n2 > 0, then one `atan2`. There is no branch and no series.
Range: the result is in (0, pi/2). Errors: an input that is not finite or not above 0.

Derivation. Start from two equations: Snell's law n1 sin(a) = n2 sin(b), and the P Fresnel
amplitude, which is 0 when n2 cos(a) = n1 cos(b). Square the second and replace sin(b) with
n1 sin(a) / n2:
n2^2 (1 - s^2) = n1^2 - n1^4 s^2 / n2^2, with s = sin(a).
Multiply by n2^2 and collect: s^2 (n1^4 - n2^4) = n2^2 (n1^2 - n2^2).
For n1 different from n2 this gives s^2 = n2^2 / (n1^2 + n2^2), so tan(a) = n2 / n1.
For n1 = n2 there is no reflection at any angle, and the formula gives pi/4.

## critical_angle

Calculates the smallest angle of incidence with total internal reflection, for n2 < n1.

Equation: theta_c = asin(n2 / n1) = atan2(n2, sqrt(n1^2 - n2^2)).

Steps: check both indices; if n2 >= n1 the function returns `NoValue` ("no total internal
reflection"). It forms gap = sqrt((n1 - n2)(n1 + n2)). When gap is finite and above 0, the
result is `atan2(n2, gap)`. Otherwise (overflow or underflow of the product, or n2 so near n1
that the product is 0) it uses ratio = n2/n1 and scaled_gap = sqrt(((n1 - n2)/n1)(1 + ratio)),
and the result is `atan2(ratio, scaled_gap)`, the same value in a scaled form.

Derivation. Snell's law n1 sin(a) = n2 sin(b) with b = pi/2 gives sin(a) = n2/n1. With
cos(a) = sqrt(1 - sin^2(a)) = sqrt(n1^2 - n2^2)/n1, the angle is atan2(n2, sqrt(n1^2 - n2^2)).
Errors: invalid index; `NoValue` for n2 >= n1.

## refraction_angle

Calculates the angle in medium 2 for the angle of incidence `angle` in medium 1.

Equation: sin(b) = n1 sin(a) / n2 (Snell's law); b = atan2(s, sqrt((1 - s)(1 + s))) with
s = n1 sin(a) / n2.

Steps: check the indices and 0 <= angle < pi/2; s = n1 sin(a)/n2; if s > 1 the function
returns `NoValue` ("total internal reflection"); else one `atan2`. The product (1 - s)(1 + s)
is used for 1 - s^2 to keep the digits when s is near 1.
Derivation: asin(s) = atan2(s, sqrt(1 - s^2)) for |s| < 1.

## tir_phase_shifts

Calculates the phase shifts [delta_s, delta_p] of the reflection amplitude beyond the
critical angle.

Equations, with n = n2/n1 and w = sqrt(sin^2(a) - n^2):
delta_s = -2 atan2(w, cos(a)), delta_p = -2 atan2(w, n^2 cos(a)).

Steps: check indices and angle; `NoValue` when n2 >= n1, and `NoValue` when
sin^2(a) - n^2 <= 0 (not beyond the critical angle); then two `atan2` calls. Both results
must be finite.

Derivation. Start from the Fresnel amplitudes r_s = (q1 - q2)/(q1 + q2) and
r_p = (n2^2 q1 - n1^2 q2)/(n2^2 q1 + n1^2 q2), with q = sqrt(n^2 - xi^2) and
xi = n1 sin(a). Beyond the critical angle q2 = i n1 w (taking the branch with Im q2 >= 0),
q1 = n1 cos(a). Divide by n1: r_s = (cos(a) - i w)/(cos(a) + i w). The two terms are complex
conjugates, so |r_s| = 1 and arg(r_s) = -2 atan2(w, cos(a)). For P, divide numerator and denominator by n1^3, with
n = n2/n1: r_p = (n^2 cos(a) - i w)/(n^2 cos(a) + i w), so arg(r_p) = -2 atan2(w, n^2 cos(a)).

## tir_phase_difference

Calculates delta_p - delta_s of `tir_phase_shifts`. Steps: call `tir_phase_shifts` (same
errors), subtract, check finite. Definition of the phase difference used in the TIR
retardance.

## penetration_depth

Calculates the depth at which the field amplitude of the evanescent wave falls to 1/e.

Equation: d = lambda / (2 pi n1 sqrt(sin^2(a) - (n2/n1)^2)).

Steps: check indices, angle, wavelength > 0; `NoValue` when n2 >= n1 or when
sin^2(a) - (n2/n1)^2 <= 0; one division.
Derivation. The field in medium 2 varies as exp(i 2 pi q2 z / lambda). Beyond the critical
angle q2 = i n1 w (see tir_phase_shifts), so the amplitude is exp(-2 pi n1 w z / lambda),
which is 1/e at z = lambda / (2 pi n1 w). The intensity falls to 1/e at half this depth;
this function gives the amplitude depth.
