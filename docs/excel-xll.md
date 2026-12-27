# Excel XLL

The XLL calls the C static library from Excel.

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is private
and not published. The add-in is never code-signed. The build has no signing
step or certificate placeholder.

### Build

Build the C static library from the repository root with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-thinfilm-capi
```

### Install and unblock

Do these steps by hand on your computer in Windows after building or receiving
the XLL. You decide whether to trust the file.

1. Copy `ricemath_thinfilm.xll` to a trusted folder that will remain available.
2. For a downloaded file, right-click the XLL, choose **Properties**, tick
   **Unblock**, and select **Apply**, then **OK**. Do this before adding it
   to Excel. If Unblock is absent, the file may already be unblocked.
3. In 64-bit Excel for Windows, open **File > Options > Add-ins**.
   Select **Excel Add-ins** in Manage, choose **Go**, then **Browse**.
4. Select the XLL in the trusted folder and enable its checkbox. Keep the
   Office.js THINFILM add-in unloaded when using the XLL.
5. Enter a formula from the example below. Use the argument separators
   required by the Excel locale.

Windows SmartScreen or Excel may warn about an unsigned add-in. This XLL is
never signed; there is no certificate to install and no signing step
to perform. Follow the organization's trust policy; unblocking does not
supply a signature or bypass an administrator's add-in restrictions.

## Which route

Use the [Office.js add-in](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) where supported on Excel for the web,
Mac and Windows. It uses the WebAssembly wrapper and a web server.
The XLL calls the C static library on Windows desktop, needs no web server,
and is intended to be faster on large sheets by avoiding that wrapper.
No comparative speed benchmark is claimed.

Both routes register the same names, `THINFILM.<ID>`. Load only one route
at a time to avoid name conflicts.

## Functions

All UDFs use double precision (f64). The table lists the Excel name, arguments
in formula order and the C function in [the C API](c-api.md).
Arguments and results are finite unless a documented error is returned.
Indices, amplitudes and power fractions are dimensionless. A passive complex
index is `n + i k`, with `n > 0` and `k >= 0`. Thickness, vacuum wavelength,
depth and roughness use one caller length unit. Angles are radians from the
normal; hue is also radians. No material, illuminant or colour-matching tables
are included.

Ranges flatten row by row. A complex input has two cells `re, im`; a layer
has three cells `n, k, thickness`. Layers start nearest the ambient; at most
64 layers are accepted. Spectrum and weight ranges have equal lengths, at most
1024 cells each. Complex results return one row `re, im`; other vector
results also return one row (including the layer absorptances, in layer order).
Leave adjacent cells free for these array results.

The numeric polarization enum is `0 = S, 1 = P`; it must be an
integer. Layer selection is zero-based; Bragg pair counts are integers from
0 through 4294967295. The units stated here apply throughout the table.

| Excel name | Arguments, units and ranges (in order) | C function |
|---|---|---|
| `THINFILM.NORMAL_INDEX` | `index`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `rm_thinfilm_normal_index` |
| `THINFILM.FRESNEL_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `rm_thinfilm_fresnel_reflection` |
| `THINFILM.FRESNEL_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `rm_thinfilm_fresnel_transmission` |
| `THINFILM.INTERFACE_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `rm_thinfilm_interface_reflectance` |
| `THINFILM.INTERFACE_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0. | `rm_thinfilm_interface_transmittance` |
| `THINFILM.BREWSTER_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, dimensionless, finite and greater than 0. | `rm_thinfilm_brewster_angle` |
| `THINFILM.CRITICAL_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, greater than 0 and less than incident. | `rm_thinfilm_critical_angle` |
| `THINFILM.REFRACTION_ANGLE` | `incident`: Index of the incident medium, dimensionless, finite and greater than 0.<br>`transmitted`: Index of the transmitted medium, dimensionless, finite and greater than 0.<br>`angle`: Angle of incidence from the normal in radians, in [0, pi/2). | `rm_thinfilm_refraction_angle` |
| `THINFILM.FILM_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `rm_thinfilm_film_reflection` |
| `THINFILM.FILM_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `rm_thinfilm_film_transmission` |
| `THINFILM.FILM_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `rm_thinfilm_film_reflectance` |
| `THINFILM.FILM_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`substrate`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `rm_thinfilm_film_transmittance` |
| `THINFILM.INTERNAL_TRANSMITTANCE` | `layer`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit. | `rm_thinfilm_internal_transmittance` |
| `THINFILM.CASCADE_REFLECTANCE` | `front_reflectance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_transmittance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_reflectance_back`: Dimensionless finite energy-flux fraction in [0, 1].<br>`front_transmittance_back`: Dimensionless finite energy-flux fraction in [0, 1].<br>`back_reflectance`: Dimensionless finite energy-flux fraction in [0, 1].<br>`internal`: Dimensionless finite energy-flux fraction in [0, 1]. | `rm_thinfilm_cascade_reflectance` |
| `THINFILM.CASCADE_TRANSMITTANCE` | `front_transmittance`: Dimensionless finite flux fraction in [0, 1].<br>`front_reflectance_back`: Dimensionless finite flux fraction in [0, 1].<br>`back_reflectance`: Dimensionless finite flux fraction in [0, 1].<br>`back_transmittance`: Dimensionless finite flux fraction in [0, 1].<br>`internal`: Dimensionless finite flux fraction in [0, 1]. | `rm_thinfilm_cascade_transmittance` |
| `THINFILM.SLAB_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`slab`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_slab_reflectance` |
| `THINFILM.SLAB_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`slab`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_slab_transmittance` |
| `THINFILM.PSEUDO_DIELECTRIC` | `r_p`: Range re, im, dimensionless finite parts.<br>`r_s`: Range re, im, dimensionless finite parts. Nonzero modulus.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in radians, in (0, pi/2). | `rm_thinfilm_pseudo_dielectric` |
| `THINFILM.QUARTER_WAVE_THICKNESS` | `index`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`tangential_index`: Dimensionless finite tangential index >= 0 and < index. | `rm_thinfilm_quarter_wave_thickness` |
| `THINFILM.BRAGG_REFLECTANCE` | `high`: Dimensionless finite lossless index > 0.<br>`low`: Dimensionless finite lossless index > 0.<br>`pairs`: Dimensionless whole pair count in [0, 4294967295].<br>`ambient`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `rm_thinfilm_bragg_reflectance` |
| `THINFILM.BRAGG_BANDWIDTH` | `high`: Dimensionless finite lossless index > 0.<br>`low`: Dimensionless finite lossless index > 0. | `rm_thinfilm_bragg_bandwidth` |
| `THINFILM.ELLIPSOMETRIC_ANGLES` | `r_p`: Range re, im, dimensionless finite parts and nonzero modulus.<br>`r_s`: Range re, im, dimensionless finite parts. Nonzero modulus. | `rm_thinfilm_ellipsometric_angles` |
| `THINFILM.CHROMATICITY` | `xyz`: Finite X, Y, Z range with nonzero sum; common scale. | `rm_thinfilm_chromaticity` |
| `THINFILM.CIELAB` | `xyz`: Finite nonnegative X, Y, Z range on the white scale.<br>`white`: Finite positive Xn, Yn, Zn range on the XYZ scale. | `rm_thinfilm_cielab` |
| `THINFILM.STACK_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_reflection` |
| `THINFILM.STACK_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_transmission` |
| `THINFILM.STACK_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_reflectance` |
| `THINFILM.STACK_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_transmittance` |
| `THINFILM.STACK_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_absorptance` |
| `THINFILM.TRISTIMULUS` | `spectrum`: Nonempty finite dimensionless range, flattened row by row.<br>`x_weights`: Finite weights matching spectrum length; units cancel.<br>`y_weights`: Finite weights matching spectrum length; nonzero sum; units cancel.<br>`z_weights`: Finite weights matching spectrum length; units cancel. | `rm_thinfilm_tristimulus` |
| `THINFILM.TIR_PHASE_SHIFTS` | `incident`: Index of the incident medium, dimensionless, greater than the transmitted index.<br>`transmitted`: Index of the transmitted medium, dimensionless, greater than 0.<br>`angle`: Angle of incidence from the normal in radians, above the critical angle, below pi/2. | `rm_thinfilm_tir_phase_shifts` |
| `THINFILM.TIR_PHASE_DIFFERENCE` | `incident`: Finite dimensionless index > transmitted > 0.<br>`transmitted`: Dimensionless finite index > 0.<br>`angle`: Finite radians above critical angle and below pi/2. | `rm_thinfilm_tir_phase_difference` |
| `THINFILM.PENETRATION_DEPTH` | `incident`: Finite dimensionless index > transmitted > 0.<br>`transmitted`: Dimensionless finite index > 0.<br>`angle`: Finite radians above critical angle and below pi/2.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit. | `rm_thinfilm_penetration_depth` |
| `THINFILM.XYZ_FROM_CIELAB` | `lab`: Finite dimensionless L*, a*, b* range.<br>`white`: Finite positive Xn, Yn, Zn range on the XYZ scale. | `rm_thinfilm_xyz_from_cielab` |
| `THINFILM.CIELCH` | `lab`: Finite dimensionless L*, a*, b* range. | `rm_thinfilm_cielch` |
| `THINFILM.DELTA_E76` | `lab1`: Finite dimensionless L*, a*, b* range.<br>`lab2`: Finite dimensionless L*, a*, b* range. | `rm_thinfilm_delta_e76` |
| `THINFILM.DELTA_E2000` | `lab1`: Finite dimensionless L*, a*, b* range.<br>`lab2`: Finite dimensionless L*, a*, b* range. | `rm_thinfilm_delta_e2000` |
| `THINFILM.STACK_ELLIPSOMETRIC_ANGLES` | `ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_ellipsometric_angles` |
| `THINFILM.RHO_FROM_ANGLES` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians. | `rm_thinfilm_rho_from_angles` |
| `THINFILM.ELLIPSOMETRIC_NSC` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians. | `rm_thinfilm_ellipsometric_nsc` |
| `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES` | `psi`: Finite psi in radians, in [0, pi/2).<br>`delta`: Finite delta in radians.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in radians, in (0, pi/2). | `rm_thinfilm_pseudo_dielectric_from_angles` |
| `THINFILM.FILM_PHASE_THICKNESS` | `ambient`: Dimensionless finite lossless index > 0.<br>`film`: Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians. | `rm_thinfilm_film_phase_thickness` |
| `THINFILM.FILM_EXTREMUM_WAVELENGTH` | `ambient`: Dimensionless finite lossless index > 0.<br>`film_index`: Dimensionless finite lossless index > 0.<br>`thickness`: Finite thickness > 0, in the wavelength unit.<br>`angle`: Finite incidence angle in [0, pi/2) radians.<br>`order`: Finite whole interference order >= 1. | `rm_thinfilm_film_extremum_wavelength` |
| `THINFILM.FILM_THICKNESS_FROM_FRINGES` | `ambient`: Dimensionless finite lossless index > 0.<br>`film_index`: Dimensionless finite lossless index > 0.<br>`angle`: Finite incidence angle in [0, pi/2) radians.<br>`wavelength_1`: Finite vacuum wavelength > 0, in the thickness unit.<br>`wavelength_2`: Finite vacuum wavelength > 0, different from wavelength_1. | `rm_thinfilm_film_thickness_from_fringes` |
| `THINFILM.INCOHERENT_STACK_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_incoherent_stack_reflectance` |
| `THINFILM.INCOHERENT_STACK_TRANSMITTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_incoherent_stack_transmittance` |
| `THINFILM.INCOHERENT_STACK_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`exit`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_incoherent_stack_absorptance` |
| `THINFILM.IDEAL_AR_INDEX` | `ambient`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `rm_thinfilm_ideal_ar_index` |
| `THINFILM.QUARTER_WAVE_AR_REFLECTANCE` | `ambient`: Dimensionless finite lossless index > 0.<br>`film`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0. | `rm_thinfilm_quarter_wave_ar_reflectance` |
| `THINFILM.V_COAT_THICKNESSES` | `ambient`: Dimensionless finite lossless index > 0.<br>`outer`: Dimensionless finite lossless index > 0.<br>`inner`: Dimensionless finite lossless index > 0.<br>`substrate`: Dimensionless finite lossless index > 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit. | `rm_thinfilm_v_coat_thicknesses` |
| `THINFILM.STACK_LAYER_ABSORPTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count). | `rm_thinfilm_stack_layer_absorptance` |
| `THINFILM.STACK_LAYER_ABSORPTANCES` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2). | `rm_thinfilm_stack_layer_absorptances` |
| `THINFILM.STACK_FLUX_AT` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count).<br>`depth`: Finite depth from layer top in the thickness unit, in [0, thickness]. | `rm_thinfilm_stack_flux_at` |
| `THINFILM.STACK_ABSORPTION_DENSITY` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`ambient`: Dimensionless finite lossless index > 0.<br>`layers`: Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed.<br>`substrate`: Range n, k; dimensionless finite n > 0, k >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness length unit.<br>`angle`: Finite incidence angle in radians, in [0, pi/2).<br>`layer`: Zero-based dimensionless whole layer index in [0, layer count).<br>`depth`: Finite depth from layer top in the thickness unit, in [0, thickness]. | `rm_thinfilm_stack_absorption_density` |
| `THINFILM.ROUGH_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rm_thinfilm_rough_reflection` |
| `THINFILM.DEBYE_WALLER_REFLECTION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rm_thinfilm_debye_waller_reflection` |
| `THINFILM.ROUGH_TRANSMISSION` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rm_thinfilm_rough_transmission` |
| `THINFILM.ROUGH_INTERFACE_REFLECTANCE` | `polarization`: Dimensionless enum integer: 0 = S, 1 = P.<br>`incident`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`transmitted`: Dimensionless n, k range, finite n > 0 and k >= 0.<br>`tangential_index`: Dimensionless finite tangential index >= 0.<br>`wavelength`: Finite vacuum wavelength > 0, in the thickness unit.<br>`roughness`: Finite RMS roughness >= 0, in the wavelength unit. | `rm_thinfilm_rough_interface_reflectance` |

## Uncertainty

This section is for a user who has measured inputs with a standard deviation. The plain functions above do not change. Existing formulas do not change.

A formula with the suffix `_U` has the same name as the plain function and `_U` at the end. The arguments are cells or ranges. A complex number is a range of two cells and a layer is a range of three cells; its standard deviations are a range of the same size. The plain name cannot work for this, because one cell holds one number. A `_U` formula returns a row of three cells for each output: the value, the standard deviation (`std_dev`) and a note.

- The arguments are the plain arguments in the same order. After them come one standard deviation for each measured input, in the same order. The polarization, the pair count and the order are exact: they have no standard deviation.
- A standard deviation has the unit of its input. For a temperature it is a difference. A standard deviation of 0 is an exact input. An empty standard deviation cell counts as 0.
- The value has the same bits as the value of the plain formula.
- The note cell is empty. If the input, plus or minus 2 standard deviations, leaves its range, the note has the `near_limit` warning with the name of the input. The result is complete and is not a failure.
- An output that is not available has `#N/A` in the first two cells and the reason in the note cell. The other outputs are normal.
- A standard deviation that is negative, infinite or not a number gives `#NUM!`. Excel cannot show a reason text for a cell error in an XLL; the add-in of the same functions in `docs/excel.md` shows the message that names the standard deviation.

Plain formula and `_U` formula side by side (the index of air is 1, the index of glass is 1.5, each with a standard deviation of 0.001):

```text
=THINFILM.BREWSTER_ANGLE(1,1.5)
=THINFILM.BREWSTER_ANGLE_U(1,1.5,0.001,0.001)
```

The plain formula gives one number, 0.982793723247. The `_U` formula gives one row: 0.982793723247, 0.000554700196 and an empty note.

Every function of the table below has a plain function with the same name without `_U`. The functions that the add-in has and that have no `_U` form are the stack, incoherent stack, colour and tristimulus functions. The uncertainty scope of the library does not include them. Every function that the scope includes is in the add-in, so no function is missing.

<!-- BEGIN _U TABLE (tools/excel/gen_uncertain.py) -->

| Excel name | Plain function | Arguments after the plain ones | Result rows |
|---|---|---|---|
| `THINFILM.BREWSTER_ANGLE_U` | `THINFILM.BREWSTER_ANGLE` | incident_sd, transmitted_sd | 1 |
| `THINFILM.CRITICAL_ANGLE_U` | `THINFILM.CRITICAL_ANGLE` | incident_sd, transmitted_sd | 1 |
| `THINFILM.REFRACTION_ANGLE_U` | `THINFILM.REFRACTION_ANGLE` | incident_sd, transmitted_sd, angle_sd | 1 |
| `THINFILM.TIR_PHASE_SHIFTS_U` | `THINFILM.TIR_PHASE_SHIFTS` | incident_sd, transmitted_sd, angle_sd | 2 |
| `THINFILM.TIR_PHASE_DIFFERENCE_U` | `THINFILM.TIR_PHASE_DIFFERENCE` | incident_sd, transmitted_sd, angle_sd | 1 |
| `THINFILM.PENETRATION_DEPTH_U` | `THINFILM.PENETRATION_DEPTH` | incident_sd, transmitted_sd, angle_sd, wavelength_sd | 1 |
| `THINFILM.NORMAL_INDEX_U` | `THINFILM.NORMAL_INDEX` | index_sd, tangential_index_sd | 2 |
| `THINFILM.FRESNEL_REFLECTION_U` | `THINFILM.FRESNEL_REFLECTION` | incident_sd, transmitted_sd, tangential_index_sd | 2 |
| `THINFILM.FRESNEL_TRANSMISSION_U` | `THINFILM.FRESNEL_TRANSMISSION` | incident_sd, transmitted_sd, tangential_index_sd | 2 |
| `THINFILM.INTERFACE_REFLECTANCE_U` | `THINFILM.INTERFACE_REFLECTANCE` | incident_sd, transmitted_sd, tangential_index_sd | 1 |
| `THINFILM.INTERFACE_TRANSMITTANCE_U` | `THINFILM.INTERFACE_TRANSMITTANCE` | incident_sd, transmitted_sd, tangential_index_sd | 1 |
| `THINFILM.ROUGH_REFLECTION_U` | `THINFILM.ROUGH_REFLECTION` | incident_sd, transmitted_sd, tangential_index_sd, wavelength_sd, roughness_sd | 2 |
| `THINFILM.DEBYE_WALLER_REFLECTION_U` | `THINFILM.DEBYE_WALLER_REFLECTION` | incident_sd, transmitted_sd, tangential_index_sd, wavelength_sd, roughness_sd | 2 |
| `THINFILM.ROUGH_TRANSMISSION_U` | `THINFILM.ROUGH_TRANSMISSION` | incident_sd, transmitted_sd, tangential_index_sd, wavelength_sd, roughness_sd | 2 |
| `THINFILM.ROUGH_INTERFACE_REFLECTANCE_U` | `THINFILM.ROUGH_INTERFACE_REFLECTANCE` | incident_sd, transmitted_sd, tangential_index_sd, wavelength_sd, roughness_sd | 1 |
| `THINFILM.FILM_REFLECTION_U` | `THINFILM.FILM_REFLECTION` | ambient_sd, film_sd, substrate_sd, wavelength_sd, angle_sd | 2 |
| `THINFILM.FILM_TRANSMISSION_U` | `THINFILM.FILM_TRANSMISSION` | ambient_sd, film_sd, substrate_sd, wavelength_sd, angle_sd | 2 |
| `THINFILM.FILM_REFLECTANCE_U` | `THINFILM.FILM_REFLECTANCE` | ambient_sd, film_sd, substrate_sd, wavelength_sd, angle_sd | 1 |
| `THINFILM.FILM_TRANSMITTANCE_U` | `THINFILM.FILM_TRANSMITTANCE` | ambient_sd, film_sd, substrate_sd, wavelength_sd, angle_sd | 1 |
| `THINFILM.FILM_PHASE_THICKNESS_U` | `THINFILM.FILM_PHASE_THICKNESS` | ambient_sd, film_sd, wavelength_sd, angle_sd | 2 |
| `THINFILM.FILM_EXTREMUM_WAVELENGTH_U` | `THINFILM.FILM_EXTREMUM_WAVELENGTH` | ambient_sd, film_index_sd, thickness_sd, angle_sd | 1 |
| `THINFILM.FILM_THICKNESS_FROM_FRINGES_U` | `THINFILM.FILM_THICKNESS_FROM_FRINGES` | ambient_sd, film_index_sd, angle_sd, wavelength_1_sd, wavelength_2_sd | 1 |
| `THINFILM.INTERNAL_TRANSMITTANCE_U` | `THINFILM.INTERNAL_TRANSMITTANCE` | layer_sd, tangential_index_sd, wavelength_sd | 1 |
| `THINFILM.CASCADE_REFLECTANCE_U` | `THINFILM.CASCADE_REFLECTANCE` | front_reflectance_sd, front_transmittance_sd, front_reflectance_back_sd, front_transmittance_back_sd, back_reflectance_sd, internal_sd | 1 |
| `THINFILM.CASCADE_TRANSMITTANCE_U` | `THINFILM.CASCADE_TRANSMITTANCE` | front_transmittance_sd, front_reflectance_back_sd, back_reflectance_sd, back_transmittance_sd, internal_sd | 1 |
| `THINFILM.SLAB_REFLECTANCE_U` | `THINFILM.SLAB_REFLECTANCE` | ambient_sd, slab_sd, exit_sd, wavelength_sd, angle_sd | 1 |
| `THINFILM.SLAB_TRANSMITTANCE_U` | `THINFILM.SLAB_TRANSMITTANCE` | ambient_sd, slab_sd, exit_sd, wavelength_sd, angle_sd | 1 |
| `THINFILM.QUARTER_WAVE_THICKNESS_U` | `THINFILM.QUARTER_WAVE_THICKNESS` | index_sd, wavelength_sd, tangential_index_sd | 1 |
| `THINFILM.BRAGG_REFLECTANCE_U` | `THINFILM.BRAGG_REFLECTANCE` | high_sd, low_sd, ambient_sd, substrate_sd | 1 |
| `THINFILM.IDEAL_AR_INDEX_U` | `THINFILM.IDEAL_AR_INDEX` | ambient_sd, substrate_sd | 1 |
| `THINFILM.QUARTER_WAVE_AR_REFLECTANCE_U` | `THINFILM.QUARTER_WAVE_AR_REFLECTANCE` | ambient_sd, film_sd, substrate_sd | 1 |
| `THINFILM.V_COAT_THICKNESSES_U` | `THINFILM.V_COAT_THICKNESSES` | ambient_sd, outer_sd, inner_sd, substrate_sd, wavelength_sd | 2 |
| `THINFILM.BRAGG_BANDWIDTH_U` | `THINFILM.BRAGG_BANDWIDTH` | high_sd, low_sd | 1 |
| `THINFILM.ELLIPSOMETRIC_ANGLES_U` | `THINFILM.ELLIPSOMETRIC_ANGLES` | r_p_sd, r_s_sd | 2 |
| `THINFILM.PSEUDO_DIELECTRIC_U` | `THINFILM.PSEUDO_DIELECTRIC` | r_p_sd, r_s_sd, ambient_sd, angle_sd | 2 |
| `THINFILM.RHO_FROM_ANGLES_U` | `THINFILM.RHO_FROM_ANGLES` | psi_sd, delta_sd | 2 |
| `THINFILM.ELLIPSOMETRIC_NSC_U` | `THINFILM.ELLIPSOMETRIC_NSC` | psi_sd, delta_sd | 3 |
| `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES_U` | `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES` | psi_sd, delta_sd, ambient_sd, angle_sd | 2 |

<!-- END _U TABLE -->

## Errors

`#NUM!` means invalid numeric input or an undefined optical result
(`InvalidInput` or `NoValue` in the core). Examples include a negative
index, fractional enum or pair count, wrong range length, nonnumeric range
cells, and an undefined critical angle. A failure to coerce a range also
returns `#NUM!`.

`#VALUE!` covers other C boundary failures, including a captured panic.
Excel itself may reject an invalid formula or a scalar it cannot convert
before calling a UDF. The XLL returns Excel error cells; it does not attach
the Office.js hover messages. Correct the input domain using the function
specification linked from the C API guide.

## Example

These examples show three successful UDF results from the angles,
quarter-wave and colour modules, then a `#NUM!` case. Numeric output uses
12 significant digits (`%.12g`, omitting trailing zeros). Lengths are
nanometres in the quarter-wave example; the first result is radians.
The chromaticity result occupies two adjacent cells. These are English
Excel formula separators.

<!-- expected output of the XLL harness example -->
```text
=THINFILM.BREWSTER_ANGLE(1,1.5) | 0.982793723247
=THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0) | 99.6376811594
=THINFILM.CHROMATICITY({20,30,50}) | 0.2, 0.3
=THINFILM.BREWSTER_ANGLE(-1,1.5) | #NUM!
```

## Technical notes

### Build checks

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline, locked Cargo builds with two jobs. Its XLL steps use
mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and wine.

The gate links `excel-xll/src/xll.c` with that static library and its native
Windows libraries as a shared library with `-static-libgcc -shared`.
The add-in output is `target/xll/ricemath_thinfilm.xll`; the test executable
is `target/xll/harness.exe`. The native libraries are obtained with
`cargo rustc -- --print native-static-libs` as specified in the gate.
No SDK download or signing tool is part of the build.

### The declarations

`excel-xll/src/xll_abi.h` contains the project's own interface declarations
for the public Excel C API reference, under the repository's MIT OR Apache-2.0
licence. No Microsoft SDK file is in the tree or fetched by the build.
The declarations describe only the interface used here; they do not include
an SDK implementation.

The compile-time size checks pin the Windows x64 layout: 8-byte pointers,
2-byte XCHAR, XLOPER12's type at byte offset 24, and total size 32 bytes.
They prevent a build with a different layout. Registration uses
length-prefixed UTF-16 strings and the thread-safe type suffix; the harness
checks registration text, arity and lifecycle calls.

### Lint and tests

The gate's gcc flags are:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the Windows target and
mingw system headers. cppcheck uses `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr` and `--std=c11`.
Allowed exception syntax is `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`; the harness include uses the first form because the gate names its source files explicitly.

The gate compiles `excel-xll/tests/harness.c` and `replay.c`;
`harness.c` includes `docs_checks.h` so its document checks run in the same
executable without changing the gate. The harness loads the XLL, registers
every UDF through its Excel callback, replays all registered f64 fixture
results against the native C API stream bit for bit, and checks error cells
and array release. The f32 rows are counted as skipped because Excel uses
f64. It also checks every registered name occurs once in the document table
and compares the example below with calls through the exported UDFs.
A missing document, name or example block fails; a changed example line
prints the first differing line and fails.

Run the harness from the repository root, as the gate does:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-thinfilm-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_thinfilm.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated wine prefix is `target/xll/wine`; DLL overrides disable
`mscoree` and `mshtml`. No installed Excel is needed for the harness.
The gate's last line on success is `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.
