# Methods: incoherent layers

A thick layer adds powers, not amplitudes. All values are real numbers in [0, 1] for R, T and
the internal transmittance A. `Layer` has a complex index and a thickness d; xi = n0 sin(a);
q = `normal_index`.

## internal_transmittance

Calculates A = exp(-4 pi d Im(q) / lambda) for one pass through a layer. Derivation: the field
varies as exp(i 2 pi q z / lambda), so its amplitude falls as exp(-2 pi Im(q) d / lambda); the
power is the square, exp(-4 pi Im(q) d / lambda). Steps: q from `normal_index`, one `exp`.

## cascade_reflectance

Calculates the reflectance of a slab from the power coefficients of its two faces:
Rf, Tf (front, from outside), Rf', Tf' (front, from inside), Rb (back, from inside), A.
Equation: R = Rf + Tf Tf' Rb A^2 / (1 - Rf' Rb A^2).
Steps: den = 1 - Rf' Rb A^2; if den > 0 the result; else `NoValue` ("the reflection series
does not converge").
Derivation: the light that enters crosses the slab (A), reflects at the back (Rb), crosses again
(A) and then leaves through the front (Tf') or reflects back (Rf'). With no phase relation the
powers add: R = Rf + Tf (A Rb A) Tf' (1 + Rf' Rb A^2 + (Rf' Rb A^2)^2 + ...). The geometric
series has the sum 1/(1 - Rf' Rb A^2) when Rf' Rb A^2 < 1.

## cascade_transmittance

Calculates T = Tf Tb A / (1 - Rf' Rb A^2), with Tb the transmittance of the back face. The same
series as `cascade_reflectance`: the light goes through the front (Tf), crosses (A), leaves
through the back (Tb), and each internal round trip multiplies by Rf' Rb A^2. `NoValue` when
the denominator is not above 0.

## slab_reflectance

Calculates the reflectance of one slab in a medium. The five face values come from the Fresnel
coefficients of the interfaces ambient|slab, slab|ambient and slab|exit (`interface_reflectance`
and `interface_transmittance` for the polarization, at xi), A from `internal_transmittance`,
and the result is `cascade_reflectance` of them. Errors: invalid inputs; `NoValue` from the
cascade or from a zero incident flux.

## slab_transmittance

The same terms, and the result is `cascade_transmittance`.

## incoherent_stack_reflectance

Calculates R of a stack of incoherent layers, from the last layer to the first. Start: the
back face of the last layer is the interface (last layer index, exit medium) with R_b and T_b.
For each layer from the last to the first, with the medium above it (the ambient for the first
layer): the front values (above to layer, layer to above), A of the layer, then
R_b := `cascade_reflectance` and T_b := `cascade_transmittance` of the layer and the stack
below. The result is R_b after the first layer. With no layers it is the interface of the
ambient and the exit medium. Errors: invalid inputs; `NoValue` when a series does not converge.

## incoherent_stack_transmittance

The same loop, the result is T_b after the first layer.

## incoherent_stack_absorptance

Calculates 1 - R - T of the stack (energy balance), checked finite.
