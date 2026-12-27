# Methods: one film on a substrate

Symbols: ambient index n0 (real), film `Layer` (complex index n1, thickness d), complex
substrate index n2, wavelength lambda, angle a in [0, pi/2), polarization S or P.
xi = n0 sin(a) is the tangential index; q(n) = sqrt(n^2 - xi^2) is the normal index from
`normal_index`. beta = 2 pi q(n1) d / lambda is the phase thickness. The four amplitude and
power functions share one private routine.

## film_reflection

Calculates the complex reflection amplitude of the film.
Equation (Airy summation): r = (r01 + r12 e^{2 i beta}) / (1 + r01 r12 e^{2 i beta}).
Steps: check angle finite in [0, pi/2); r01, t01 = Fresnel coefficients (n0 to n1); r12, t12
(n1 to n2); beta as above; e1 = exp(i beta) from `Complex::cis`; x = r12 e1^2;
r = (r01 + x) / (1 + r01 x); result checked finite. The Fresnel coefficients are those of
`fresnel_reflection` and `fresnel_transmission`.

Derivation. Starting equations: the Fresnel coefficients of `fresnel_reflection` (r01, t01 for
ambient to film; r10, t10 for film to ambient; r12, t12 for film to substrate), and the phase
factor exp(i beta) of one pass through the film (`film_phase_thickness`). Write E = exp(2 i beta).
The light that leaves the film upwards is the sum of all passes: it is reflected at the first
interface (r01); or it enters (t01), goes down and is reflected at the second interface (r12 e^{i
beta} twice, so E), comes up and leaves (t10); or it makes k more round trips, each round trip
adds the factor r10 r12 E. So
r = r01 + t01 t10 r12 E (1 + r10 r12 E + (r10 r12 E)^2 + ...).
The series is geometric with the ratio r10 r12 E, and it converges when |r10 r12 E| < 1, which
holds for an absorbing film or an interface that is not perfect; the sum is
r = r01 + t01 t10 r12 E/(1 - r10 r12 E), and the analytic form is used for all inputs.
For S and for P of the code, r10 = -r01 (swap of qi and qt, or of ni^2 qi and nt^2 qt, changes the
sign of the numerator) and t01 t10 = 1 - r01^2 (S: 4 q0 q1/(q0 + q1)^2; P: 4 n0^2 n1^2 q0 q1/D^2 with
D = n1^2 q0 + n0^2 q1; and 1 - r01^2 = ((D)^2 - (n1^2 q0 - n0^2 q1)^2)/D^2 = 4 n1^2 q0 n0^2 q1/D^2).
Then r = r01 + (1 - r01^2) r12 E/(1 + r01 r12 E) =
(r01 + r01^2 r12 E + r12 E - r01^2 r12 E)/(1 + r01 r12 E) = (r01 + r12 E)/(1 + r01 r12 E).

## film_transmission

Calculates the complex transmission amplitude: t = t01 t12 e^{i beta} / (1 + r01 r12 e^{2 i beta}).
Same steps and checks as `film_reflection`.

Derivation. The light that enters the substrate goes through the film once (t01, exp(i beta),
t12) or makes k more round trips (each one the factor r10 r12 E, E = exp(2 i beta)):
t = t01 t12 e^{i beta} (1 + r10 r12 E + ...) = t01 t12 e^{i beta}/(1 - r10 r12 E), and with
r10 = -r01 (see `film_reflection`) this is t01 t12 e^{i beta}/(1 + r01 r12 E).

## film_reflectance

Calculates |r|^2 of `film_reflection`: the norm of the amplitude, checked finite.

Derivation. The ambient is lossless, so the power reflectance is |r|^2 (see
`interface_reflectance`), with r the sum of all passes of `film_reflection`.

## film_transmittance

Calculates the power transmittance: |t|^2 times the ratio of the energy flux of the substrate
to that of the ambient (`power_transmittance`, with the S flux Re q and the P flux
Re(n conj(q)/conj(n))). `NoValue` when the incident flux is 0.

Derivation. The transmitted wave in the substrate has the amplitude t of `film_transmission`.
The normal flux of a plane wave is its flux factor F (Re q for S, Re(n conj(q)/conj(n)) for P)
times |amplitude|^2 in the units of `interface_transmittance`; the substrate flux over the
ambient flux is then |t|^2 F(substrate)/F(ambient), the same step as for one interface. The
film has no net flux sink for a lossless film; an absorbing film takes the missing power.

## film_phase_thickness

Calculates beta = 2 pi q d / lambda as a complex number, with q = `normal_index` of the film
at xi = n0 sin(a). Derivation: a plane wave in the film has phase factor exp(i 2 pi q z/lambda)
for the normal coordinate z (the tangential part is the same on both sides), so across the
thickness d the phase is 2 pi q d / lambda. The imaginary part of beta is the absorption.

## film_extremum_wavelength

Calculates the wavelength of the m-th extremum of a transparent film: lambda = 4 q d / m,
with q = sqrt(n1^2 - xi^2) real. Input: `order` a whole number >= 1 (else invalid);
`NoValue` when n1^2 - xi^2 <= 0.
Derivation: the reflectance of a film has an extremum when the round trip phase 2 beta is a
multiple of pi, 2 (2 pi q d / lambda) = m pi, which gives lambda = 4 q d / m. Odd m and even m
are the two kinds of extremum; the function does not say which is a maximum. It assumes q does
not depend on lambda.

## film_thickness_from_fringes

Calculates d = lambda1 lambda2 / (2 q |lambda1 - lambda2|) for two neighbouring fringes.
Errors: the wavelengths must differ; `NoValue` when n1^2 - xi^2 <= 0.
Derivation: the order of a fringe is m = 2 q d / lambda (the round trip phase 4 pi q d /
lambda is 2 pi m). Two neighbouring fringes differ by one order, so
2 q d (1/lambda2 - 1/lambda1) = 1, which gives d = lambda1 lambda2 / (2 q (lambda1 - lambda2)).
q is the same at both wavelengths (no dispersion), and the fringes must be neighbours; the
function cannot check either.
