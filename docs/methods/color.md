# Methods: colour

The colour functions cite free works: Y. Ohno (NIST, 2000) for `tristimulus`, `chromaticity` and `delta_e76` (Eqs. 1 to 4 and 6); G. Sharma and H. J. Trussell (1997) for `cielab`, `xyz_from_cielab` and `cielch` (Eqs. 11, 14, 19 and 20), with the exact fractions 216/24389 and 24389/27 from W3C, CSS Color Module Level 4; and G. Sharma, W. Wu and E. N. Dalal (2005) for `delta_e2000`. The sections say what the code does. No table of a paid standard is in the crate: the weights are inputs. The white point of the examples is D65 (95.0456, 100, 108.9058) from CSS Color Module Level 4.

## tristimulus

Calculates [X, Y, Z] of a sampled spectrum S_i with weight lists x_i, y_i, z_i of the same
length (each weight is the colour-matching value times the light source times the step).

Equation: X = k sum S_i x_i, Y = k sum S_i y_i, Z = k sum S_i z_i, with k = 100 / sum y_i.
Steps: the spectrum must not be empty; all lists must have its length and finite values; one
loop adds the four sums in order; `NoValue` when sum y_i is 0 (absolute value not above 0);
each result is checked finite. A perfect reflector (S_i = 1) gives Y = 100.

## chromaticity

Calculates [x, y] = [X/(X+Y+Z), Y/(X+Y+Z)]. Inputs finite; `NoValue` when the sum is 0.

## cielab

Calculates [L*, a*, b*] from XYZ and a white [Xn, Yn, Zn]. XYZ must be >= 0 and the white > 0.

Equations, with t = X/Xn, Y/Yn, Z/Zn, d = 216/24389, f(t) = cbrt(t) for t > d else
(841/108) t + 4/29:
L* = 116 cbrt(Yr) - 16 for Yr > d, else (24389/27) Yr; a* = 500 (f(Xr) - f(Yr));
b* = 200 (f(Yr) - f(Zr)).
Steps: the differences f(Xr) - f(Yr) and f(Yr) - f(Zr) are computed as (t1 - t2)(841/108)
when both ratios are <= d (the constants 4/29 cancel), else as f(t1) - f(t2).  The constants are the exact fractions that the code uses.

## xyz_from_cielab

The inverse of `cielab`. Steps: fy = (L* + 16)/116, fx = fy + a*/500, fz = fy - b*/200;
inverse f(v) = v^3 for v > 6/29 else 3 (6/29)^2 (v - 4/29); each is multiplied by the white.
Inputs finite, white > 0; results checked finite.

## cielch

Calculates [L*, C*, h] with C* = hypot(a*, b*) and h = atan2(b*, a*), moved to [0, 2 pi) by
adding 2 pi when negative. h is in radians. Inputs finite.

## delta_e76

Calculates the Euclidean distance of two Lab values: hypot(hypot(dL, da), db).

## delta_e2000

Calculates the CIEDE2000 colour difference of two Lab values. Steps, all in radians:
1. Cm = mean of the two chromas; G = (1 - sqrt(Cm^7 / (Cm^7 + 25^7)))/2; a'_i = a_i (1 + G).
2. C'_i = hypot(a'_i, b_i); h'_i = atan2(b_i, a'_i) in [0, 2 pi).
3. dh' = h'2 - h'1 moved into [-pi, pi]; set to 0 when C'1 C'2 is 0;
   dH' = 2 sqrt(C'1 C'2) sin(dh'/2).
4. Mean hue h'm: the sum of the hues when C'1 C'2 is 0; half of the sum when the hues are
   within pi; else half of the sum plus or minus pi, by the sum below or above 2 pi.
5. T = 1 - 0.17 cos(h'm - 30 deg) + 0.24 cos(2 h'm) + 0.32 cos(3 h'm + 6 deg)
   - 0.20 cos(4 h'm - 63 deg).
6. dtheta = 30 deg exp(-((h'm in degrees - 275)/25)^2); Rc = 2 sqrt(C'm^7/(C'm^7 + 25^7)).
7. SL = 1 + 0.015 (Lm - 50)^2 / sqrt(20 + (Lm - 50)^2); SC = 1 + 0.045 C'm;
   SH = 1 + 0.015 C'm T; RT = -sin(2 dtheta) Rc.
8. Result = sqrt(max(0, (dL/SL)^2 + (dC'/SC)^2 + (dH'/SH)^2 + RT (dC'/SC)(dH'/SH))).
Parametric weights kL, kC, kH are 1. The constants are the ones in the code. The
paper of Sharma, Wu and Dalal gives the same formula with test data; nobody read it for this
register (`read: none`).
