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
sides have the same tangential factor exp(i 2 pi xi x / lambda) (Snell's law), so it drops out of
every equation below. The time factor is exp(-i omega t); the branch of q with Im q >= 0 is the
decaying one (`normal_index`). From curl E = i omega mu H, the tangential part of the second
field of a wave that goes in +z is proportional to q, and to -q for a wave that goes in -z.
S (E along y): the amplitudes are 1 (incident), r (reflected), t (transmitted). The tangential
H is proportional to q E. Then (2) gives 1 + r = t for E and qi (1 - r) = qt t for H. Put
t = 1 + r into the second equation: qi - qi r = qt + qt r, so r = (qi - qt)/(qi + qt) and
t = 1 + r = 2 qi/(qi + qt).
P (H along y): the amplitudes of H are 1, h_r, h_t. The tangential E_x is proportional to
q H_y / n^2 (eps = n^2). Then (2) gives 1 + h_r = h_t and (qi/ni^2)(1 - h_r) = (qt/nt^2) h_t.
Put h_t = 1 + h_r: qi nt^2 (1 - h_r) = qt ni^2 (1 + h_r), so
h_r = (nt^2 qi - ni^2 qt)/(nt^2 qi + ni^2 qt), which is the `r` of the code (the ratio of the H
amplitudes; this is the sign rule of the code), and h_t = 1 + h_r = 2 nt^2 qi/(nt^2 qi + ni^2 qt).
The code `t` for P is the ratio of the E amplitudes, E = H (1/n) in the units where the wave
impedance of vacuum is 1: t = h_t ni/nt = 2 ni nt qi/(nt^2 qi + ni^2 qt).
Check: for xi = 0 (q = n) S and P both give (ni - nt)/(ni + nt), as they must. The test
`tests/citation_values.rs` compares the code with these printed equations.

## fresnel_transmission

Calculates the amplitude transmission coefficient. S: t = 2 qi / (qi + qt).
P: t = 2 ni nt qi / (nt^2 qi + ni^2 qt).

Derivation. The starting equations and the steps are those of `fresnel_reflection`: for S,
t = 1 + r = 2 qi/(qi + qt); for P, t = h_t ni/nt with h_t = 2 nt^2 qi/(nt^2 qi + ni^2 qt), so
t = 2 ni nt qi/(nt^2 qi + ni^2 qt).

## interface_reflectance

Calculates R = |r|^2 of `fresnel_reflection`.

Derivation. The power reflectance is the ratio of the normal part of the Poynting vector of the
reflected wave to that of the incident wave. Both are in the same real medium, with the same q
and amplitude phases, so the ratio is |r|^2 (the flux of one wave in a medium is proportional to
the square of its amplitude, with the same factor for the incident and the reflected wave).

## interface_transmittance

Calculates T = |t|^2 F(t)/F(i), the flux ratio: F = Re q for S and F = Re(n conj(q)/conj(n))
for P. `NoValue` when the incident flux is not above 0.

Derivation. The normal part of the time-averaged Poynting vector of a plane wave is
(1/2) Re(E_tangential conj(H_tangential)) (the two fields that are tangential in the plane z = 0).
For S, H is proportional to q E, so the flux is proportional to Re(q) |E|^2. For P, E_x is
proportional to (q/n^2) H_y, so the flux is proportional to Re(q/n^2) |h|^2 with the H
amplitude h. Since Re(q/n^2) = Re(n conj(q)/conj(n)) / |n|^2 (the real part of a number and of its
conjugate are equal, and 1/n^2 = conj(n)^2/|n|^4), and |t|^2 = |h_t|^2 |ni|^2/|nt|^2 (see
`fresnel_reflection`), the flux of the transmitted wave over the flux of the incident wave is
|t|^2 F(t)/F(i) for both polarizations. For a real incident index the net flux on the incident
side is F(i)(1 - |r|^2) (the cross terms of incident and reflected wave are imaginary for real
qi and do not carry power), and the continuity of the tangential fields makes it equal to the
flux that leaves, so R + T = 1. The test in `tests/citation_values.rs` checks R + T = 1 for a
lossless S and P case.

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
