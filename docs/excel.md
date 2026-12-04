# Excel add-in

## Status

The Office.js add-in in `excel/` is implemented and private. Nothing is published to
AppSource or npm. The XLL chain follows as separate work. The add-in uses the
[WebAssembly wrapper](wasm.md) and namespace `THINFILM`.

## Functions

Every function uses double precision (`f64`) only. Write `=THINFILM.<ID>(...)` in a cell.
Arguments in the table are in formula order. All numeric inputs must be finite.
Refractive indices, amplitudes and power fractions are dimensionless. Passive indices
use `n + i k`, with `n > 0` and `k >= 0`. Thickness, depth, roughness and vacuum wavelength
use the same caller length unit; angles are radians. No material or CIE tables are included.

A complex range contains `re, im`; a layer contains `n, k, thickness`. Ranges flatten
row by row, so either a row or a column may supply these small records. A layer list
contains consecutive triples, with the first layer nearest the ambient. A triple is
three cells in its named order. Use cell ranges or Excel array constants such as
`{1.5,0}`. The formulas below use English Excel separators; other locales may differ.

Complex results spill into one row `re, im`. Other vector results spill into one row:
XYZ, x/y, L*/a*/b*, L*/C*/h, s/p phase shifts, psi/delta, N/C/S, or outer/inner
thickness, as appropriate. `STACK_LAYER_ABSORPTANCES` spills one column in layer order.
Leave adjacent cells free for spilled results. Scalar functions return a single cell.
The Rust column names the underlying free function in `ricemath_thinfilm`.

| Excel name | Arguments, units and ranges (in order) | Rust function |
|---|---|---|
| `THINFILM.BREWSTER_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, dimensionless, finite and greater than 0. | `brewster_angle` |
| `THINFILM.CRITICAL_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, greater than 0 and less than incident. | `critical_angle` |
| `THINFILM.REFRACTION_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, dimensionless, finite and greater than 0.<br>`angle`: Angle of incidence from the normal in radians, in [0, pi/2). | `refraction_angle` |
| `THINFILM.TIR_PHASE_SHIFTS` | `incident`: Index of the incident medium, dimensionless, greater than the transmitted index.<br>`transmitted`: Index of the transmitted medium, dimensionless, greater than 0.<br>`angle`: Angle of incidence from the normal in radians, above the critical angle, below pi/2. | `tir_phase_shifts` |
| `THINFILM.TIR_PHASE_DIFFERENCE` | `incident`: Finite dimensionless index > transmitted > 0.<br>`transmitted`: Dimensionless finite index > 0.<br>`angle`: Finite radians above critical angle and below pi/2. | `tir_phase_difference` |
| `THINFILM.PENETRATION_DEPTH` | `incident`: Finite dimensionless index > transmitted > 0.<br>`transmitted`: Dimensionless finite index > 0.<br>`angle`: Finite radians above critical angle and below pi/2.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit. | `penetration_depth` |
| `THINFILM.TRISTIMULUS` | `spectrum`: Nonempty finite dimensionless range, flattened row by row.<br>`x_weights`: Finite weights matching spectrum length; units cancel.<br>`y_weights`: Finite weights matching spectrum length; nonzero sum; units cancel.<br>`z_weights`: Finite weights matching spectrum length; units cancel. | `tristimulus` |
| `THINFILM.CHROMATICITY` | `xyz`: Finite X, Y, Z range with nonzero sum; common scale. | `chromaticity` |
| `THINFILM.CIELAB` | `xyz`: Finite nonnegative X, Y, Z range on the white scale.<br>`white`: Finite positive Xn, Yn, Zn range on the XYZ scale. | `cielab` |
| `THINFILM.XYZ_FROM_CIELAB` | `lab`: Finite dimensionless L*, a*, b* range.<br>`white`: Finite positive Xn, Yn, Zn range on the XYZ scale. | `xyz_from_cielab` |
| `THINFILM.CIELCH` | `lab`: Finite dimensionless L*, a*, b* range. | `cielch` |
| `THINFILM.DELTA_E76` | `lab1`: Finite dimensionless L*, a*, b* range.<br>`lab2`: Finite dimensionless L*, a*, b* range. | `delta_e76` |
| `THINFILM.DELTA_E2000` | `lab1`: Finite dimensionless L*, a*, b* range.<br>`lab2`: Finite dimensionless L*, a*, b* range. | `delta_e2000` |
| `THINFILM.NORMAL_INDEX` | `index`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `normal_index` |
| `THINFILM.FRESNEL_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `fresnel_reflection` |
| `THINFILM.FRESNEL_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `fresnel_transmission` |
| `THINFILM.INTERFACE_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `interface_reflectance` |
| `THINFILM.INTERFACE_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `interface_transmittance` |
| `THINFILM.ROUGH_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rough_reflection` |
| `THINFILM.DEBYE_WALLER_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `debye_waller_reflection` |
| `THINFILM.ROUGH_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rough_transmission` |
| `THINFILM.ROUGH_INTERFACE_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rough_interface_reflectance` |
| `THINFILM.FILM_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `film_reflection` |
| `THINFILM.FILM_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `film_transmission` |
| `THINFILM.FILM_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `film_reflectance` |
| `THINFILM.FILM_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `film_transmittance` |
| `THINFILM.FILM_PHASE_THICKNESS` | `ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `film_phase_thickness` |
| `THINFILM.FILM_EXTREMUM_WAVELENGTH` | `ambient`: Dimensionless finite lossless index > 0.<br>`film_index`: Dimensionless finite lossless index > 0.<br>`thickness`: Finite thickness > 0, in the wavelength unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians.<br>`order`: Finite whole interference order >= 1. | `film_extremum_wavelength` |
| `THINFILM.FILM_THICKNESS_FROM_FRINGES` | `ambient`: Dimensionless finite lossless index > 0.<br>`film_index`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in [0, pi/2) radians.<br>`wavelength_1`: Finite vacuum wavelength > 0, in the thickness unit.<br>`wavelength_2`: Finite vacuum wavelength > 0, different from wavelength_1. | `film_thickness_from_fringes` |
| `THINFILM.INTERNAL_TRANSMITTANCE` | `layer`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit. | `internal_transmittance` |
| `THINFILM.CASCADE_REFLECTANCE` | `front_reflectance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_transmittance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_reflectance_back`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_transmittance_back`: Dimensionless finite energy-flux fraction in [0, 1].<br>`back_reflectance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`internal`: Dimensionless finite energy-flux fraction in [0, 1]. | `cascade_reflectance` |
| `THINFILM.CASCADE_TRANSMITTANCE` | `front_transmittance`: Dimensionless finite flux fraction in [0, 1].<br>`front_reflectance_back`: Dimensionless finite flux fraction in [0, 1].<br>`back_reflectance`: Dimensionless finite flux fraction in [0, 1].<br>`back_transmittance`: Dimensionless finite flux fraction in [0, 1].<br>`internal`: Dimensionless finite flux fraction in [0, 1]. | `cascade_transmittance` |
| `THINFILM.SLAB_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`slab`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `slab_reflectance` |
| `THINFILM.SLAB_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`slab`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `slab_transmittance` |
| `THINFILM.INCOHERENT_STACK_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `incoherent_stack_reflectance` |
| `THINFILM.INCOHERENT_STACK_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `incoherent_stack_transmittance` |
| `THINFILM.INCOHERENT_STACK_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `incoherent_stack_absorptance` |
| `THINFILM.QUARTER_WAVE_THICKNESS` | `index`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`tangential_index`: Dimensionless finite tangential index >= 0 and < index. | `quarter_wave_thickness` |
| `THINFILM.BRAGG_REFLECTANCE` | `high`: Dimensionless finite lossless index > 0.<br>`low`: Dimensionless finite lossless index > 0.<br>`pairs`: Dimensionless whole pair count in [0, 4294967295].<br>`ambient`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `bragg_reflectance` |
| `THINFILM.IDEAL_AR_INDEX` | `ambient`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `ideal_ar_index` |
| `THINFILM.QUARTER_WAVE_AR_REFLECTANCE` | `ambient`: Dimensionless finite lossless index > 0.<br>`film`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `quarter_wave_ar_reflectance` |
| `THINFILM.V_COAT_THICKNESSES` | `ambient`: Dimensionless finite lossless index > 0.<br>`outer`: Dimensionless finite lossless index > 0.<br>`inner`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit. | `v_coat_thicknesses` |
| `THINFILM.BRAGG_BANDWIDTH` | `high`: Dimensionless finite lossless index > 0.<br>`low`: Dimensionless finite lossless index > 0. | `bragg_bandwidth` |
| `THINFILM.STACK_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_reflection` |
| `THINFILM.STACK_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_transmission` |
| `THINFILM.STACK_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_reflectance` |
| `THINFILM.STACK_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_transmittance` |
| `THINFILM.STACK_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_absorptance` |
| `THINFILM.STACK_LAYER_ABSORPTANCES` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_layer_absorptances` |
| `THINFILM.STACK_LAYER_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count). | `stack_layer_absorptance` |
| `THINFILM.STACK_FLUX_AT` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count).<br>`depth`: Finite depth from layer top in the thickness unit, in [0, thickness]. | `stack_flux_at` |
| `THINFILM.STACK_ABSORPTION_DENSITY` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count).<br>`depth`: Finite depth from layer top in the thickness unit, in [0, thickness]. | `stack_absorption_density` |
| `THINFILM.ELLIPSOMETRIC_ANGLES` | `r_p`: Range re, im, dimensionless finite parts and nonzero modulus.<br>`r_s`: Range re, im, dimensionless finite parts. Nonzero modulus. | `ellipsometric_angles` |
| `THINFILM.PSEUDO_DIELECTRIC` | `r_p`: Range re, im, dimensionless finite parts.<br>`r_s`: Range re, im, dimensionless finite parts. Nonzero modulus.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in radians, in (0, pi/2). | `pseudo_dielectric` |
| `THINFILM.STACK_ELLIPSOMETRIC_ANGLES` | `ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `stack_ellipsometric_angles` |
| `THINFILM.RHO_FROM_ANGLES` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians. | `rho_from_angles` |
| `THINFILM.ELLIPSOMETRIC_NSC` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians. | `ellipsometric_nsc` |
| `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in radians, in (0, pi/2). | `pseudo_dielectric_from_angles` |

Positive indices are lossless where stated. `CRITICAL_ANGLE` needs incident > transmitted;
`REFRACTION_ANGLE` has no real result under total internal reflection. TIR functions need
an angle strictly above the critical angle and below pi/2. `QUARTER_WAVE_THICKNESS`
needs tangential_index < index. Cascades need a positive multiple-reflection denominator:
front_reflectance_back * back_reflectance * internal^2 < 1. Ellipsometric inversion
has no value at a zero denominator. Valid numeric inputs can therefore still give `#NUM!`.
The [Rust specifications](../spec/) describe the complete numeric domains.

## Errors

| Condition | Cell | Hover message |
|---|---|---|
| Core invalid input, including nonfinite/out-of-range values | `#NUM!` | `invalid input "<field>": <reason>` |
| Core has no value, including an undefined or nonfinite result | `#NUM!` | `no value: <reason>` |
| Malformed range, invalid polarization or other wrapper failure | `#VALUE!` | Wrapper error message, including its reason |

Hover over the error cell to see the custom message. The runtime installs a
`CustomFunctions.Error` factory; outside Excel the default error's name holds the cell code.
For example, a negative incident index names `incident`, while a two-cell XYZ range
reports that three values were expected. `#N/A` is supported by the factory but no current
numeric-error mapping emits it. Exceptions unrelated to `ThinfilmError` propagate;
an engine that has not loaded is a runtime initialization error.

## How it works

`excel/manifest.xml` declares the namespace and a shared runtime with a long lifetime.
The page `excel/src/functions.html` loads Office.js and `register.js`. On `Office.onReady`,
registration fetches `thinfilm.wasm`, loads the wrapper, calls `setEngine`, installs the
Excel error factory, then associates each ID with its function.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`
by `node excel/tools/addin.mjs functions-json`. Its check mode rejects stale metadata;
do not hand-edit the generated file. The build emits JavaScript from erasable TypeScript
and copies the page, metadata, manifest, wrapper and built wasm into the output tree.
The TypeScript functions reshape ranges and dispatch to `module.f64`; they do not
reimplement optics. The Rust bits pass through the wasm wrapper unchanged. Transcendental
math uses `libm`; the core is allocation-free and can build without `std`. The wasm
boundary owns its buffers, and JavaScript reshapes the returned values for Excel.

## Build and sideload

Owner steps (not performed as sideload operations by the gate):

1. Install the host tools shown below, and ensure their `node_modules/.bin` directory is
   on `PATH`. Use Node 22 with type stripping and a Rust toolchain with
   `wasm32-unknown-unknown` available.
2. Build the Rust module and copy it to the location the add-in build expects:

   ```sh
   nice -n 10 cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm -j 2
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm target/wasm/thinfilm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a
   locally trusted certificate. The manifest URLs are placeholders for sideloading;
   preserve the `excel/src/` and `excel/generated/` paths. Confirm the page, metadata,
   wrapper and `excel/src/thinfilm.wasm` are reachable. A build without the wasm file
   reports a skip; supply it before sideloading.
4. In Excel with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support, use
   Insert > Add-ins > Upload My Add-in and select `target/excel/dist/excel/manifest.xml`.
   Host availability and upload UI can depend on the Excel installation and tenant.
5. Enter a formula from the example. Check its value and hover over the error cells.
   The online `office-addin-manifest validate` is an owner check, separate from the
   gate's local manifest check. With that tool installed, run
   `office-addin-manifest validate target/excel/dist/excel/manifest.xml` before distribution.

These steps do not publish the add-in. The gate builds assets and checks local resources;
it does not start an HTTPS server, open Excel, sideload, or run the online validator.

## Lint and tests

Install development tools in a host prefix, outside the package (no runtime dependency):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` overrides this prefix for the gate and ESLint. The gate never runs
`npm install`. Run `tools/gate.sh` from the repository root; a successful run ends in
`GATE GREEN`. Its Excel steps are:

- Check generated `functions.json` against JSDoc.
- Run `tsc --strict --noEmit` for the source and, with Node types installed, the tests.
- Run ESLint with typescript-eslint strict rules and `prettier --check excel`.
- Check manifest XML, namespace, versions and local resource paths.
- Run every `excel/tests/*.test.ts` under Node over the built wasm and generated Rust
  fixture results: dispatch, numeric fixture replay, errors, metadata, manifest and docs.
- Build the add-in into `target/excel/dist`.

Missing host tools or wasm prerequisites produce explicit skip messages. Install the
host tools and build wasm for full validation. The earlier gate steps build the wasm
module and fixture replay inputs when the target is available. No Excel host is needed
for Node tests. The documentation tests run the example, compare its output by document
line number, compare the embedded source byte for byte, and check every function ID.
They also alter each output line in memory to prove a mismatch names the changed line.

Run just the documentation tests after building wasm:

```sh
RICEMATH_THINFILM_WASM="$PWD/target/wasm/thinfilm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

TypeScript lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`
on the smallest applicable line. This example needs no exceptions. Prettier checks the
example; the gate's ESLint targets source and tests. The example is erasable TypeScript and runs directly under Node type stripping.

## Example

The executable source is [excel/examples/example.ts](../excel/examples/example.ts).
It loads the wasm path from its first argument and prints five formulas from different
modules, followed by two error cells. All lengths in the film and thickness formulas
are nanometres. Array entries in the printed result represent adjacent spilled cells.
The last column prints the hover message for error cells. Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/thinfilm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (12 significant digits; arrays spill across columns) | Hover message
=THINFILM.BREWSTER_ANGLE(1,1.5) | 0.982793723247
=THINFILM.INTERFACE_REFLECTANCE(0,{1,0},{1.5,0},0) | 0.0400000000000
=THINFILM.FILM_REFLECTANCE(0,1,{1.38,0,100},{1.5,0},550,0) | 0.0141113261041
=THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0) | 99.6376811594
=THINFILM.CHROMATICITY({20,30,50}) | 0.200000000000, 0.300000000000
=THINFILM.BREWSTER_ANGLE(-1,1.5) | #NUM! | invalid input "incident": must be greater than 0
=THINFILM.CHROMATICITY({20,30}) | #VALUE! | bad_call: expected 3 values
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/thinfilm.js";
import { setEngine } from "../src/engine.ts";
import {
  brewsterAngle,
  chromaticity,
  filmReflectance,
  interfaceReflectance,
  quarterWaveThickness,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number | number[][]): void {
  try {
    const result = calculate();
    const values = typeof result === "number" ? [result] : result.flat();
    console.log(`${formula} | ${values.map((value): string => value.toPrecision(12)).join(", ")}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    console.log(`${formula} | ${error.name} | ${error.message}`);
  }
}

console.log(
  "Formula | Result (12 significant digits; arrays spill across columns) | Hover message",
);
cell("=THINFILM.BREWSTER_ANGLE(1,1.5)", (): number => brewsterAngle(1, 1.5));
cell("=THINFILM.INTERFACE_REFLECTANCE(0,{1,0},{1.5,0},0)", (): number =>
  interfaceReflectance(0, [[1, 0]], [[1.5, 0]], 0),
);
cell("=THINFILM.FILM_REFLECTANCE(0,1,{1.38,0,100},{1.5,0},550,0)", (): number =>
  filmReflectance(0, 1, [[1.38, 0, 100]], [[1.5, 0]], 550, 0),
);
cell("=THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0)", (): number =>
  quarterWaveThickness(1.38, 550, 0),
);
cell("=THINFILM.CHROMATICITY({20,30,50})", (): number[][] => chromaticity([[20, 30, 50]]));
cell("=THINFILM.BREWSTER_ANGLE(-1,1.5)", (): number => brewsterAngle(-1, 1.5));
cell("=THINFILM.CHROMATICITY({20,30})", (): number[][] => chromaticity([[20, 30]]));
```
