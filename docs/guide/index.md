# Find a thin-film optics function

Choose a Rust thin-film optics function for Fresnel coefficients, Airy interference, incoherent slabs, ellipsometry, refraction, CIE colour or quarter-wave mirror design.

## What you can compute

These pages follow the task groups in the [README](../../README.md).

- [Compute Fresnel coefficients and interface reflectance](fresnel-coefficients-and-interface-reflectance.md): calculate complex r and t, power R and T, and the normal index at one interface.
- [Compute film and multilayer reflectance with the Airy formula](film-and-multilayer-reflectance.md): calculate coherent film or stack amplitudes, power fractions and total absorptance.
- [Compute incoherent thick-slab transmittance](incoherent-thick-slab-transmittance.md): calculate bare-plate R and T, internal attenuation or a two-surface intensity cascade.
- [Compute ellipsometric angles and the pseudo dielectric function](ellipsometric-angles-and-pseudo-dielectric.md): convert complex p and s reflection amplitudes to psi, delta and the two-phase pseudo dielectric function.
- [Compute Brewster, critical and refraction angles](brewster-critical-and-refraction-angles.md): calculate lossless-interface angles in radians using Brewster and Snell relations.
- [Compute CIE tristimulus values, chromaticity and CIELAB](cie-tristimulus-chromaticity-and-cielab.md): integrate caller-weighted spectra into XYZ and convert to xy or L*, a*, b*.
- [Design quarter-wave coatings and Bragg mirrors](quarter-wave-coatings-and-bragg-mirrors.md): size lossless layers and compute design-wavelength mirror reflectance and fractional band width.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): use measured inputs with a standard deviation and read the result with its `std_dev`. The plain calls do not change.

## Which function do I need?

| Question or search term | Functions | Page |
|---|---|---|
| How much does one boundary reflect? Fresnel, TE/s, TM/p, amplitude versus intensity? | `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`, `normal_index` | [Interface](fresnel-coefficients-and-interface-reflectance.md) |
| How does a thin coating interfere? Airy formula, multilayer R/T/A, absorption? | `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`; `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance` | [Film and stack](film-and-multilayer-reflectance.md) |
| How much light crosses a thick plate or window without interference? Internal attenuation, incoherent cascade? | `slab_reflectance`, `slab_transmittance`, `internal_transmittance`, `cascade_reflectance`, `cascade_transmittance` | [Incoherent slab](incoherent-thick-slab-transmittance.md) |
| How do I compute psi and delta, rho, or effective permittivity? Ellipsometry, Azzam and Bashara? | `ellipsometric_angles`, `pseudo_dielectric` | [Ellipsometry](ellipsometric-angles-and-pseudo-dielectric.md) |
| Where is p reflection zero? Brewster/polarizing angle, total internal reflection, Snell refraction? | `brewster_angle`, `critical_angle`, `refraction_angle` | [Angles](brewster-critical-and-refraction-angles.md) |
| What colour is the coating? CIE 15, XYZ tristimulus, xy chromaticity, CIELAB/Lab, reference white? | `tristimulus`, `chromaticity`, `cielab` | [Colour](cie-tristimulus-chromaticity-and-cielab.md) |
| How thick is a quarter-wave layer? Bragg mirror, dielectric reflector, stop band, Macleod? | `quarter_wave_thickness`, `bragg_reflectance`, `bragg_bandwidth` | [Quarter-wave design](quarter-wave-coatings-and-bragg-mirrors.md) |

All README task groups have pages. Each page gives inputs, units, errors, measured fixture errors and a runnable example. See [validation](../validation-report.json) for measurements and [the release scope](../../PLAN.md) for model limits.
