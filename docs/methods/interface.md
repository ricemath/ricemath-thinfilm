# Methods: one interface

Media have complex indices. xi is the tangential index (n sin(angle) of the incident medium,
real). The normal index of a medium is q = sqrt(n^2 - xi^2).
The Fresnel functions of this file are derived below from the continuity of the tangential fields;
the book of Born and Wolf is named as see-also only (nobody read it for this register).

## normal_index

Calculates q = sqrt(n^2 - xi^2) = sqrt((n - xi)(n + xi)) of a complex index n. Steps: the
product of (n.re - xi, n.im) and (n.re + xi, n.im) goes through `Complex::sqrt`; the sign
changes when Im q < 0, or when Im q is not 0 and Re q < 0. So Im q >= 0 (decay, not growth) and
a pure evanescent wave has Re q = 0. This is a definition of the branch. The input check is `check_index` and the finite check of the result.

## fresnel_reflection

Calculates the complex amplitude reflection coefficient from medium i to medium t.
S: r = (qi - qt) / (qi + qt). P: r = (nt^2 qi - ni^2 qt) / (nt^2 qi + ni^2 qt).
Steps: both normal indices, then the division of complex numbers (`Complex::div`).

Derivation. Starting equations: (1) a plane wave in a medium of index n has the phase
exp(i 2 pi (xi x + q z) / lambda) with q^2 = n^2 - xi^2 (the wave equation); (2) at the plane
z = 0 the tangential parts of E and of H are continuous (Maxwell, no surface current); (3) both
sides have the same tangential factor exp(i 2 pi xi x / lambda), which is why xi is common
(Snell's law) and drops out of every equation below. Time factor exp(-i omega t), so the branch
of q with Im q >= 0 is the decaying one (`normal_index`).
S (E along y, in no plane of incidence): E_y = Ei (1 + r) on the incident side, E_y = Et t on
the other side; from the equation curl E = i omega mu H the tangential H_x is proportional to
-q E_y (up to the same factor c1 on both sides, taken as 1 because mu is the same). Then
(2) gives 1 + r = t and qi (1 - r) = qt t. Put t = 1 + r into the second equation:
qi - qi r = qt + qt r, so r = (qi - qt)/(qi + qt) and t = 2 qi/(qi + qt).
P (H along y): H_y is continuous: 1 + r = t for the amplitudes of H. The tangential E_x is
proportional to q H_y / eps with eps = n^2, so (2) gives (qi/ni^2)(1 - r) = (qt/nt^2) t. With
t = 1 + r: qi nt^2 (1 - r) = qt ni^2 (1 + r), so r_H = (nt^2 qi - ni^2 qt)/(nt^2 qi + ni^2 qt)
for the H amplitude. The code uses the sign rule in which r is positive for the E parts that
the module doc defines; for the E amplitude the coefficient of the reflected wave changes its
sign twice in that rule (once by the direction of the E_x part of the reflected wave and once by
the choice of the positive x axis), and the code result is r_H as written above. For the
amplitude of t the factor between the H and E amplitude is ni/nt (E = H /(n) in the units of
the code), so t = 2 ni nt qi/(nt^2 qi + ni^2 qt) = (1 + r_H) ni/nt.
Check for normal incidence (xi = 0, q = n): S and P give r = (ni - nt)/(ni + nt) and the
two cases agree, as they must. The test `tests/citation_values.rs` compares both formulas
with the values from the printed equations.

## fresnel_transmission

Calculates the amplitude transmission coefficient. S: t = 2 qi / (qi + qt).
P: t = 2 ni nt qi / (nt^2 qi + ni^2 qt).

Derivation. The starting equations and the steps are those of `fresnel_reflection`. For S the
continuity 1 + r = t together with qi (1 - r) = qt t gives, after the sum of the two equations
(qi (1 + r) + qi (1 - r) = qi t + qt t), t = 2 qi/(qi + qt). For P: t = (1 + r_H) ni/nt with
1 + r_H = 2 nt^2 qi/(nt^2 qi + ni^2 qt), which gives t = 2 ni nt qi/(nt^2 qi + ni^2 qt).

## interface_reflectance

Calculates R = |r|^2 of `fresnel_reflection`.

Derivation. The power reflectance is the ratio of the normal part of the Poynting vector of the
reflected wave to that of the incident wave. Both are in the same real medium, with the same q
and amplitude phases, so the ratio is |r|^2 (the flux of one wave in a medium is proportional to
the square of its amplitude, with the same factor for the incident and the reflected wave).

## interface_transmittance

Calculates T = |t|^2 F(t)/F(i), the flux ratio: F = Re q for S and F = Re(n conj(q)/conj(n))
for P. `NoValue` when the incident flux is not above 0.

Derivation. The normal part of the time-averaged Poynting vector, S_z = (1/2) Re(E_x conj(H_y))
(or the same with E_y, H_x), of one plane wave is proportional to |amplitude|^2 times Re q for S.
For P, E_x = (q/n^2) H_y gives S_z proportional to |H|^2 Re(q/n^2) up to the positive factor;
the code writes this as Re(n conj(q)/conj(n)) times |E|^2 / |n|^2 with the amplitudes taken in
the units of `fresnel_transmission`, which is the same quantity because the amplitudes of t
are E amplitudes ratio ni/nt away from the H amplitudes (see `fresnel_reflection`). The flux of
the transmitted wave over the flux of the incident wave is then |t|^2 F(t)/F(i). With a real
incident index the flux of the incident and reflected wave is the same function, so
R + T = |r|^2 + |t|^2 F(t)/F(i) = 1 follows from the continuity of the net normal flux
(the cross terms between the incident and reflected waves are 0 for real qi). The test in
`tests/citation_values.rs` checks R + T = 1 for one lossless case and the printed formulas.

## rough_reflection

Calculates r times a roughness factor, rms roughness s, wavenumbers k_j = 2 pi q_j / lambda:
r exp(-2 k1 k2 s^2) in the code written as r times cis of (Im e, -Re e) with e = -2 s^2 k1 k2
(one complex exponent). With s = 0 the factor is 1 and the result is `fresnel_reflection`.
The factor with k1 k2 is the form of Nevot and Croce (nobody read the paper for this register).

## debye_waller_reflection

Same as `rough_reflection` with the exponent -2 s^2 k1^2 (the Debye-Waller form).

Derivation. A surface with the height z (Gaussian, mean 0, rms s) changes the path of the
reflected wave by the phase 2 k1 z, where k1 = 2 pi q1/lambda is the normal wave number in the
incident medium (one factor k1 for the way in and one for the way out at normal direction q1).
The mean field is r times the mean of exp(2 i k1 z). For a Gaussian z the mean of exp(i u z) is
exp(-u^2 s^2/2) (the characteristic function: integral of exp(i u z) exp(-z^2/(2 s^2)) /
(s sqrt(2 pi)) dz, completing the square). With u = 2 k1 this is exp(-2 k1^2 s^2). So
r_rough = r exp(-2 k1^2 s^2), which is the formula of the code. The two other roughness
functions (the factor k1 k2) are not derived here and stay in the gap list.

## rough_transmission

Calculates t times exp(s^2 (k1 - k2)^2 / 2) as a complex exponent; s = 0 gives
`fresnel_transmission`.

## rough_interface_reflectance

Calculates |rough_reflection|^2, checked finite.
