# Methods: quarter-wave design

Lossless real media. Wavelength and thickness share one length unit. The module doc of src/quarterwave.rs lists the input checks.

## quarter_wave_thickness

Calculates the thickness d of a layer with a quarter-wave phase thickness.
Starting equation (from docs/methods/film.md): beta = 2 pi q d / lambda, with the normal index
q = sqrt(n^2 - xi^2). A quarter wave means beta = pi/2.
Derivation: 2 pi q d / lambda = pi/2, so d = lambda / (4 q). With q^2 = (n - xi)(n + xi):
d = lambda / (4 sqrt((n - xi)(n + xi))).
Steps in the code: check `index` and `wavelength` above 0 and `tangential_index` at least 0;
`NoValue` when `tangential_index >= index`; c = sqrt((index - xi)(index + xi));
d = wavelength / (c (2 * 2)); the result is checked finite. The factored form keeps the digits
when index and xi are near equal.

## bragg_reflectance

Calculates the reflectance R of a Bragg mirror (H L)^pairs at normal incidence and at the design
wavelength (every layer a quarter wave), high index H next to the ambient, lossless real media.
Starting equations: (1) a quarter-wave layer of index n with the input admittance Y2 behind it has
the input admittance Y = n^2 / Y2 (at beta = pi/2 the Airy sum of docs/methods/film.md gives
r = (n0 n2 - n1^2) / (n0 n2 + n1^2) = (n0 - n1^2/n2) / (n0 + n1^2/n2) for one film; the same
result holds when n2 is replaced by an effective admittance Y2, because the layers behind a
layer act on it only through the reflection at its rear face); (2) R = ((n0 - Y)/(n0 + Y))^2.
Derivation: the layer next to the substrate (L) gives Y = low^2 / substrate; the layer H before
it gives Y = high^2 substrate / low^2. Each pair multiplies by (high/low)^2, so
Y = (high/low)^(2 pairs) substrate. With g = (1/2) ln(Y / ambient) = pairs ln(high/low) +
(1/2) ln(substrate/ambient): (ambient - Y)/(ambient + Y) = (1 - e^{2g})/(1 + e^{2g}) = -tanh(g),
so R = tanh(g)^2.
Steps in the code: check the four indices above 0. For `pairs` = 0 there are no layers: with
scale = max(ambient, substrate), a = ambient/scale, s = substrate/scale, R = ((a - s)/(a + s))^2.
Else g as above, r = tanh(g), R = r * r, checked finite. The tanh form does not overflow for
2000 pairs, where the power (high/low)^(2 pairs) does.

## ideal_ar_index

Calculates the index of a quarter-wave film that gives zero reflectance between ambient and
substrate.
Derivation: for a quarter-wave film at normal incidence the Airy sum of docs/methods/film.md
gives r = (n0 ns - n1^2) / (n0 ns + n1^2) (see `bragg_reflectance`). r = 0 needs
n1^2 = n0 ns, so n1 = sqrt(n0 ns).
Steps: check `ambient` and `substrate` above 0; result sqrt(ambient) * sqrt(substrate), checked
finite (the product of the two roots does not overflow where ambient * substrate would).

## quarter_wave_ar_reflectance

Calculates the reflectance of one quarter-wave film (index `film`) between `ambient` and
`substrate` at normal incidence.
Derivation: r = (n0 ns - nf^2) / (n0 ns + nf^2) as in `ideal_ar_index`, so R = r^2.
Steps: m = sqrt(ambient) sqrt(substrate) (so m^2 = n0 ns); h = hypot(m, film); then
((m - film)/h) * ((m + film)/h) = (m^2 - nf^2)/(m^2 + nf^2) = r; R = r * r, checked finite.
Inputs above 0, else `InvalidInput`.

## bragg_bandwidth

Calculates the full width of the high-reflectance band of a quarter-wave mirror in
g = lambda0 / lambda, for the indices `high` and `low`.
Starting equations: the characteristic matrix of a layer M = [[cos d, i sin d / n], [i n sin d,
cos d]] with d the phase thickness; the pair (H L) repeated gives a band gap where
|tr(M_H M_L) / 2| > 1. Here tr/2 = cos dH cos dL - (1/2)(rho + 1/rho) sin dH sin dL, rho = high/low.
Derivation: for quarter waves at g = 1, dH = dL = d = pi g / 2. The band edge is tr/2 = -1:
1 - sin^2 d (1 + (rho + 1/rho)/2) = -1, so sin^2 d = 4 rho / (1 + rho)^2 and
cos d = +-|high - low| / (high + low) = +-x. The two edges are d = pi/2 -+ asin(x), so
g = 1 -+ (2/pi) asin(x). The width is (4/pi) asin(x).
Steps in the code: asin(x) with x = |high - low|/(high + low) loses accuracy near x = 1, so the
code uses asin(x) = atan2(|high - low|, 2 sqrt(high) sqrt(low)) (cos = 2 sqrt(high low)/(high +
low)); width = (4/pi) * atan2(|high - low|, 2 (sqrt(high) sqrt(low))), checked finite.

## v_coat_thicknesses

Calculates the two quarter-wave-family thicknesses [outer, inner] of a V coating that gives zero
reflectance at one wavelength, for the indices ambient, outer, inner, substrate.
What the code does: m = sqrt(ambient) sqrt(substrate); a = substrate - ambient; b = inner - m;
c = m - outer; e = outer sqrt(substrate) - inner sqrt(ambient). When all four indices are equal the
result is (wavelength/2)/outer/2 for both. Else no solution (`NoValue`) unless b and c have the
same sign, a is not 0, and a and e do not have opposite signs. Then sa, sb, sc, se are the
square roots of |a|, |b| (inner + m), |c| (m + outer), |e| (outer sqrt(substrate) + inner
sqrt(ambient)); phase p1 = atan2(outer sa sb, se sc), p2 = atan2(inner sa sc, se sb);
thickness = p / (2 pi n) lambda for each layer, checked finite.
No source is named and no derivation of these closed forms from the zero-reflectance condition
is written here, so the function stays in the gap list.
