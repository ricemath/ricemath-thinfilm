# Methods: complex numbers

`Complex<T>` holds `re` and `im` of the float type T. No function here checks for errors; a
non-finite part gives a non-finite result.

## Complex::new

Builds the number re + i im from two parts. Constant function; no calculation.

## Complex::real

Builds re + i 0.

## Complex::conj

Calculates re - i im: the sign of `im` changes, `re` stays.

## Complex::norm_sqr

Calculates re^2 + im^2, with two products and one sum (no square root).

## Complex::abs

Calculates the modulus sqrt(re^2 + im^2) as `hypot(re, im)`, which avoids overflow and
underflow of the squares.

## Complex::scale

Calculates (re s) + i (im s) for a real s: two products.

## Complex::sqrt

Calculates the principal square root (real part >= 0, or imaginary part with the sign of the
input imaginary part for a negative real input).

Steps. With x = re and y = im: if x = 0 and y = 0 the result is 0 + i y. If max(|x|, |y|) is
larger than MAX/4, the code uses m = hypot(x/4, y/4), real = x/4 and a final factor 2, else
m = hypot(x, y), real = x and factor 1. For x >= 0: t = sqrt((m + real)/2) times factor, and
the result is t + i y/(2t). For x < 0: t = sqrt((m - real)/2) times factor, the real part is
|y|/(2t) and the imaginary part is t with the sign of y.

Derivation. Let (a + i b)^2 = x + i y. Then a^2 - b^2 = x and 2 a b = y. The modulus gives
a^2 + b^2 = m with m = |z|. Adding and subtracting: a^2 = (m + x)/2, b^2 = (m - x)/2. For
x >= 0 take a = sqrt((m + x)/2) (no cancellation) and b = y/(2a). For x < 0 take
b = sqrt((m - x)/2) with the sign of y, and a = |y|/(2|b|). The scaling by 1/4 and the factor 2
keep m inside the float range: sqrt(m/4 + x/4 over 2)*2 equals the unscaled value.

## Complex::cis

Calculates exp(i z) for z = re + i im: exp(i z) = exp(-im) (cos(re) + i sin(re)).
Steps: e = exp(-im); the result is (e cos(re), e sin(re)). Derivation: Euler's formula
exp(i x) = cos x + i sin x applied to exp(i re) exp(-im).

## Complex::is_finite

True when `re` and `im` are both finite (not infinite, not NaN).
