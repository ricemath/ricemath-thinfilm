# Methods: ellipsometry

Angles psi and delta are in radians. rho = r_p / r_s = tan(psi) exp(i delta) is the ratio of
the complex reflection amplitudes.

## ellipsometric_angles

Calculates [psi, delta] of r_p and r_s.
Equations: psi = atan(|r_p| / |r_s|), delta = arg(r_p) - arg(r_s), which is the definition of rho.
Steps: both amplitudes finite; `NoValue` when either modulus is 0. mp = hypot of r_p,
ms = hypot of r_s; psi = atan2(mp, ms); unit values up = r_p/mp, us = r_s/ms;
w = up conj(us); delta = atan2(im w, re w), so delta is in (-pi, pi].

## pseudo_dielectric

Calculates the pseudo dielectric function of the two-phase model (one bare surface, no
layer) from r_p, r_s, the ambient index n0 and the angle phi.
Equation: eps = n0^2 sin^2(phi) (1 + tan^2(phi) ((1 - rho)/(1 + rho))^2).
Steps: finite amplitudes, n0 > 0, 0 < phi < pi/2; rho = r_p/r_s; g = (1 - rho)/(1 + rho);
eps = (1 + g^2 tan^2(phi)) (n0 sin(phi))^2; result checked finite. 

Derivation. For one interface with the ambient index n0, the angle phi and the sample index
eps^(1/2): qi = n0 cos(phi), qt = n0 q' with q' = sqrt(eps/n0^2 - sin^2 phi) (the normal index
over n0). Write c = cos phi, s = sin phi, eta = eps/n0^2 = q'^2 + s^2. From `fresnel_reflection`:
r_s = (c - q')/(c + q') and r_p = (eta c - q')/(eta c + q') (divide numerator and denominator
of the P formula by n0^3). With eta = q'^2 + s^2:
(eta c - q')(c + q') = (c^2 - q'^2)(s^2 - c q') and (eta c + q')(c - q') = (c^2 - q'^2)(s^2 + c q')
(expand and use c^2 + s^2 = 1), so for c^2 != q'^2
rho = r_p/r_s = (s^2 - c q')/(s^2 + c q') = (s tan(phi) - q')/(s tan(phi) + q').
Solve for q': rho (s tan(phi) + q') = s tan(phi) - q', so q' = s tan(phi) (1 - rho)/(1 + rho).
Then eps = n0^2 (q'^2 + s^2) = n0^2 sin^2(phi) (1 + tan^2(phi) ((1 - rho)/(1 + rho))^2), the
equation of the code. The result does not depend on the sign (the branch) of q' because only q'^2
enters. For rho = -1 the division is not finite and the code reports the error. The test in
`tests/citation_values.rs` forms rho from a chosen eps and checks that eps comes back.

## stack_ellipsometric_angles

Calculates [psi, delta] of a layer stack: `stack_reflection` for P, `stack_reflection` for S
(same ambient, layers, substrate, wavelength and angle), then `ellipsometric_angles`. The errors
are those of the three functions.

## rho_from_angles

Calculates rho = tan(psi) (cos(delta) + i sin(delta)) from psi in [0, pi/2) and finite delta.
Steps: tangent = sin(psi)/cos(psi); the result is (tangent cos(delta), tangent sin(delta)).
This is the definition of psi and delta turned around.

## ellipsometric_nsc

Calculates [N, S, C] = [cos(2 psi), sin(2 psi) cos(delta), sin(2 psi) sin(delta)] for psi in
[0, pi/2) and finite delta. N^2 + S^2 + C^2 = 1.

## pseudo_dielectric_from_angles

Calculates `pseudo_dielectric` for rho = `rho_from_angles` (psi, delta) and r_s = 1, so that
r_p = rho. Errors: those of the two functions.

Derivation. `rho_from_angles` gives rho = tan(psi) exp(i delta) (the definition of psi and
delta). With r_s = 1 the ratio r_p/r_s is r_p = rho, and the equation of `pseudo_dielectric`
uses only this ratio (see its derivation), so the result is
eps = n0^2 sin^2(phi) (1 + tan^2(phi) ((1 - rho)/(1 + rho))^2) with that rho.
