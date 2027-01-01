# C library

This package exposes the stateless thin-film C ABI. See [the C API page](../docs/c-api.md)
for building, linking, inputs and caller-owned error details.

<!-- number-types:start -->
## Number types

The plain C names use `double`. Names ending in `_f32` take and return `float`
(including float fields in structures). These existing forms use native f32 arithmetic.
A finite value above the float range cannot be represented: converting it to float
produces infinity, and checked optical functions reject it.

Names ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }` for each
real input. A zero denominator is an input error. For an exact formula the output
is a reduced `rm_ratio` with a positive denominator. If either output integer does
not fit int64_t, the call returns `no_value` and preserves the output buffer.
For other formulas each ratio is rounded once to double and the output has the
plain function's double layout, including complex fields and fixed output arrays.
An integral ratio that double cannot represent exactly is an input error.

Names ending in `_i64` take `int64_t` for each real input and return the same type
as `_ratio`. An `int32_t` enters this form without loss. These names are necessary
because C converts int64_t to double without a message, including above 2^53.
The integer 9007199254740993 is refused by rounded forms; exact formulas keep it
exact or return an error. Existing count and index parameters keep their types.
All forms use caller-owned error details and write outputs only on success.

```c
float single = 0.0f;
double integer = 0.0;
rm_ratio exact = {0, 1};
int32_t status = rm_thinfilm_ideal_ar_index_f32(1.0f, 4.0f, &single, NULL);
status |= rm_thinfilm_ideal_ar_index_i64(1, 4, &integer, NULL);
status |= rm_thinfilm_quarter_wave_ar_reflectance_ratio(
    (rm_ratio){1, 1}, (rm_ratio){2, 1}, (rm_ratio){4, 1}, &exact, NULL);
printf("%d %.1f %.1f %lld/%lld\n", (int)status, (double)single, integer,
       (long long)exact.num, (long long)exact.den);
```

```text
0 2.0 2.0 0/1
```

The following functions retain their existing double and float aggregate input
layouts. They have no ratio or integer form because those layouts contain floating
fields or slices; the present C binding cannot carry exact aggregate inputs:
`tristimulus`, `pseudo_dielectric`, `stack_ellipsometric_angles`, `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`, `film_phase_thickness`, `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`, `rough_reflection`, `debye_waller_reflection`, `rough_transmission`, `rough_interface_reflectance`, `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`, `stack_layer_absorptance`, `stack_flux_at`, `stack_absorption_density`.

Functions whose form is `-` in `docs/number-forms.tsv` have no new form.

These listed functions have no existing plain C binding, so their number forms are unavailable here: .

<!-- number-types:end -->
