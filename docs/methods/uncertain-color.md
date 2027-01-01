# Uncertainty of colour values

The starting definition is independent first-order propagation:
`variance(f_j) = sum_i (partial_i f_j * std_dev_i)^2`.
Linearize each output as `f_j(x + dx) = f_j(x) + sum_i partial_i f_j dx_i`.
Independent, centered input errors remove the cross terms on taking the variance.
The square root gives each marginal standard deviation. Output components can still
be correlated because they share inputs; these forms do not return that covariance.
Do not treat these outputs as independent inputs to another colour transform.

Precision: the nominal result is evaluated by the existing plain function in the
requested precision. Only derivatives and their sum of squares use f64. An output
standard deviation that overflows the requested precision is unavailable.

For fixed arrays the guarded central difference uses the existing plain function.
With `r1=f(x+h)`, `r2=f(x+h/2)`, `l1=f(x-h)`, `l2=f(x-h/2)`, and `v=f(x)`,
Taylor expansion gives right slope `(4*r2-3*v-r1)/h` and left slope
`(3*v-4*l2+l1)/h`, both with second-order truncation error.
The wide centered slope is `(r1-l1)/(2*h)` and the narrow one `(r2-l2)/h`.
Their extrapolation `(4*narrow-wide)/3` cancels the quadratic error term.
The implementation checks agreement of both sides and step widths, with a rounding
noise allowance, reducing h by four up to eight times. At an actual domain boundary
it instead checks two second-order one-sided estimates and extrapolates them.
A corner, seam or divergent slope returns an unavailable error. Exact inputs are
not perturbed. Crossing the domain within two input standard deviations gives a warning.
This is a local linear approximation; large uncertainties require caller Monte Carlo.

## chromaticity_u

The starting map is [`chromaticity`](color.md#chromaticity), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## cielab_u

The starting map is [`cielab`](color.md#cielab), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## cielch_u

The starting map is [`cielch`](color.md#cielch), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## delta_e2000_u

The starting map is [`delta_e2000`](color.md#delta_e2000), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## delta_e76_u

The starting map is [`delta_e76`](color.md#delta_e76), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## tristimulus_u

Write `W=sum(y_i)` and `S_j=sum(s_i*w_ji)` so `F_j=100*S_j/W`.
Differentiating gives `dF_j/ds_i=100*w_ji/W`,
`dF_j/dw_ji=100*s_i/W`, and the denominator contribution
`dF_j/dy_i=-100*S_j/W^2`. For the Y output the direct and denominator
contributions are the derivative of the same input: add them before squaring.
Apply the independent variance rule in a single pass over measured input slices.
Caller workspace holds four nominal slices for the original plain evaluation.
This uses no allocation and accepts any nonzero number of samples.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

## xyz_from_cielab_u

The starting map is [`xyz_from_cielab`](color.md#xyz_from_cielab), evaluated without changes.
Apply the local slope construction above to each measured real input component,
then the independent variance rule to each output component. All real fields,
including the white point where present, are measured independently.

Validation: `tests/uncertain_color.rs` checks 4000 fixed-seed samples,
nominal bit identity and domain or nonsmooth cases. No reference table is added.

