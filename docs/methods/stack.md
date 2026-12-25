# Methods: coherent stack

`layers[0]` is next to the ambient medium. Polarization S or P. Angles in radians in [0, pi/2). Wavelength and thickness share one length unit. A result that is not finite is `NoValue`. The helpers `coefficients`, `q_of`, `flux` and `power_transmittance` are those of src/interface.rs (docs/methods/interface.md).

## stack_reflection

Calculates the complex reflection amplitude r of a stack of layers between ambient and
substrate, for S or P polarization.
Equation (Airy recursion from the substrate up, the same step as `film_reflection` applied to each
layer): with g the amplitude of the part of the stack below, for a layer j with phase
beta = 2 pi q(n_j) d_j / lambda and the interface coefficients rj (medium before, layer):
g_new = (rj + g e^{2 i beta}) / (1 + rj g e^{2 i beta}).
Steps: xi = ambient sin(angle); start (g, tau) = Fresnel coefficients between the last layer
(or the ambient for an empty slice) and the substrate; for each layer from the last to the first:
beta, e1 = cis(beta), x = g e1^2, den = 1 + rj x, g = (rj + x)/den, tau = (tj tau e1)/den.
The result is g, checked finite. Invalid inputs: `InvalidInput`; angle in [0, pi/2).
The named source (Born and Wolf) was not read, so the recursion has no locator.

## stack_transmission

Calculates the complex transmission amplitude t of the stack: tau of the recursion in
`stack_reflection`, with the update tau = (tj tau e1)/den for each layer from the last to the
first. The result is checked finite. Same inputs and checks as `stack_reflection`.

## stack_reflectance

Calculates the power reflectance R = |r|^2 with r from `stack_reflection`: the norm of the
amplitude, checked finite.

## stack_transmittance

Calculates the power transmittance T: the amplitude t of `stack_transmission`, converted by the
crate-internal `power_transmittance` with the incident medium (real ambient), the substrate and
the tangential index xi (the ratio of the normal energy fluxes, as in `interface_transmittance`).
Light that enters an absorbing substrate counts in T.

## stack_absorptance

Calculates the fraction of light absorbed in the layers: A = (1 - R) - T, with R the norm of the
reflection amplitude and T from `power_transmittance` as in `stack_transmittance`. Checked finite.
This is the energy balance; light that enters an absorbing substrate counts in T, not in A.

## stack_layer_absorptance

Calculates the fraction of the incident power absorbed in layer number `layer` (0 is next to the
ambient). Definition: the net normal flux that enters the top of the layer minus the net flux
that leaves its bottom, divided by the incident flux.
Steps: run the recursion of `stack_reflection`; for the layer keep x = g e1^2, g, e1 and the
forward amplitude at its top, top = t/den (multiplied by (t e1)/den for each layer above).
incoming = flux of the real ambient at xi; `NoValue` when it is not above 0. With q = q(n) of the
layer: net_flux(F, B) = q.re (|F|^2 - |B|^2) + 2 q.im Im(B conj(F)) for S, and
w.re (|F|^2 - |B|^2) - 2 w.im Im(B conj(F)) with w = n conj(q) / conj(n) for P.
enters = net_flux(top, x top)/incoming; bottom = top e1; leaves = net_flux(bottom, g bottom)/incoming;
result = enters - leaves, checked finite. `InvalidInput` "layer" when `layer` is not less than the
number of layers.

## stack_layer_absorptances

Calculates the absorptance of every layer into `out`: the loop of `stack_layer_absorptance` over
j = 0 .. layers.len() - 1. The stack is checked first with the recursion of `stack_reflection`;
`InvalidInput` "out" unless `out.len()` equals the number of layers.

## stack_flux_at

Calculates the net normal energy flux at depth `depth` (from the top of layer `layer`) divided
by the incident flux. Definition: net_flux(F, B)/incoming of `stack_layer_absorptance` with the
forward amplitude F = top e^{i k depth} and the backward amplitude
B = g top e1 e^{i k (thickness - depth)}, k = 2 pi q / lambda (the backward wave is propagated
from the bottom, so no growing exponential occurs). `InvalidInput` "depth" unless
0 <= depth <= thickness of the layer; `InvalidInput` "layer" for a bad layer number.

## stack_absorption_density

Calculates the absorbed power per unit length at depth `depth` in layer `layer`, divided by the
incident flux. What the code computes: with k = 2 pi q / lambda, F and B as in `stack_flux_at`,
w = q (S) or n conj(q) / conj(n) (P), cross = Re(B conj(F)):
base = 2 k.im w.re (|F|^2 + |B|^2); interference = 4 k.re w.im cross;
density = (base + interference)/incoming for S and (base - interference)/incoming for P.
The code intends the negative depth derivative of the flux of `stack_flux_at`; that identity is
not derived here, so the function stays in the gap list.
