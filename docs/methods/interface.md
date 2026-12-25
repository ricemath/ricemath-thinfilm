# Methods: one interface

Media have complex indices. xi is the tangential index (n sin(angle) of the incident medium,
real). The normal index of a medium is q = sqrt(n^2 - xi^2).
The named source of all Fresnel functions (Born and Wolf) was not read: their equations have
no locator and these functions are in the gap list.

## normal_index

Calculates q = sqrt(n^2 - xi^2) = sqrt((n - xi)(n + xi)) of a complex index n. Steps: the
product of (n.re - xi, n.im) and (n.re + xi, n.im) goes through `Complex::sqrt`; the sign
changes when Im q < 0, or when Im q is not 0 and Re q < 0. So Im q >= 0 (decay, not growth) and
a pure evanescent wave has Re q = 0. This is a definition of the branch. The input check is `check_index` and the finite check of the result.

## fresnel_reflection

Calculates the complex amplitude reflection coefficient from medium i to medium t.
S: r = (qi - qt) / (qi + qt). P: r = (nt^2 qi - ni^2 qt) / (nt^2 qi + ni^2 qt).
Steps: both normal indices, then the division of complex numbers (`Complex::div`).

## fresnel_transmission

Calculates the amplitude transmission coefficient. S: t = 2 qi / (qi + qt).
P: t = 2 ni nt qi / (nt^2 qi + ni^2 qt).

## interface_reflectance

Calculates R = |r|^2 of `fresnel_reflection`.

## interface_transmittance

Calculates T = |t|^2 F(t)/F(i), the flux ratio: F = Re q for S and F = Re(n conj(q)/conj(n))
for P. `NoValue` when the incident flux is not above 0.

## rough_reflection

Calculates r times a roughness factor, rms roughness s, wavenumbers k_j = 2 pi q_j / lambda:
r exp(-2 k1 k2 s^2) in the code written as r times cis of (Im e, -Re e) with e = -2 s^2 k1 k2
(one complex exponent). With s = 0 the factor is 1 and the result is `fresnel_reflection`.
The factor with k1 k2 is the form of Nevot and Croce (nobody read the paper for this register).

## debye_waller_reflection

Same as `rough_reflection` with the exponent -2 s^2 k1^2 (the Debye-Waller form).

## rough_transmission

Calculates t times exp(s^2 (k1 - k2)^2 / 2) as a complex exponent; s = 0 gives
`fresnel_transmission`.

## rough_interface_reflectance

Calculates |rough_reflection|^2, checked finite.
