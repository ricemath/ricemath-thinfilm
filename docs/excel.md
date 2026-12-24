# ricemath-thinfilm, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

This page is for people who use the library from Excel. You type a formula in a cell, for example `=THINFILM.BREWSTER_ANGLE(1,1.5)`. All names start with `THINFILM.`.

## Install

Excel has two ways to load the library. Pick one. Load only one at a time, because both use the same names.

- **Office add-in** (folder `excel/`). It works in Excel for the web, on Mac and on Windows. It needs Excel with the CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 features. It runs the library as a WebAssembly module, and a small web server on your computer gives Excel the files. Choose it if you do not use Windows desktop Excel.
- **XLL** (folder `excel-xll/`). It works only in 64-bit Excel for Windows desktop. It needs no web server. Choose it if you use Windows desktop Excel and want the simpler set-up. The page [Excel XLL](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel-xll.md) has its build and install steps in full.

Neither way is in a package registry or in AppSource. Build from a checkout of the repository. You need a Rust toolchain.

**Office add-in, steps:**

1. Build the WebAssembly module and the add-in files:

   ```sh
   cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-thinfilm-wasm -j 2
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_thinfilm_wasm.wasm target/wasm/thinfilm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve the folder `target/excel/dist` over HTTPS at `localhost:3000`, with a certificate that your computer trusts.
3. In Excel, choose Insert > Add-ins > Upload My Add-in. Select `target/excel/dist/excel/manifest.xml`.
4. Type a formula from the Quick start in a cell.

**XLL, steps:** build `ricemath_thinfilm.xll` as the [Excel XLL](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel-xll.md) page says. Copy it to a folder that stays. If you downloaded it, right-click it, choose Properties, tick Unblock and choose OK. In Excel choose File > Options > Add-ins, Manage Excel Add-ins, Go, Browse. Select the file and tick its box. The XLL is not signed, so Windows can show a warning.

**There is no import line.** The names `THINFILM.<NAME>` exist in each cell after Excel loads the add-in. The formulas here use English separators (a comma between arguments). Other languages of Excel may need a semicolon.

## Quick start

A formula with a result. The Brewster angle between air (index 1) and glass (index 1.5) is about 0.98 radians (56.3 degrees). The line shows the formula, then `|`, then the value in the cell:

```text
=THINFILM.BREWSTER_ANGLE(1,1.5) | 0.982793723247
```

A formula with an error. A negative index is not allowed, so the cell shows `#NUM!`. In the Office add-in, hover over the cell to read the message:

```text
=THINFILM.BREWSTER_ANGLE(-1,1.5) | #NUM! | invalid input "incident": must be greater than 0
```

A formula with a range. An array constant such as `{1.38,0,100}` is one argument: a layer of index 1.38 (k = 0) and 100 nm thick. Here the layer is on glass of index 1.5. The light has 550 nm, S polarization and a straight path. The result is the share of the light that the coating reflects:

```text
=THINFILM.FILM_REFLECTANCE(0,1,{1.38,0,100},{1.5,0},550,0) | 0.0141113261041
```

## Functions

Every function works in double precision (`f64`) only. The page has 58 functions. Each name in the index links to its section.

**How to read the inputs:**

- A *number* is one cell or a typed number.
- A *range of cells* is read row by row. A complex number is two cells: `re, im` (the real part, then the imaginary part). A layer is three cells: `n, k, thickness`. For a stack, one layer is one row, from the ambient side.
- Indices are dimensionless numbers. A passive material has `n > 0` and `k >= 0`.
- Thickness, depth, roughness and wavelength use one length unit that you choose (for example nanometres). Angles are in radians.
- The polarization is `0` for S light and `1` for P light.
- All numbers must be finite. The library holds no material table and no colour table. You give them.

A result of several numbers spills into the cells next to the formula. Leave those cells free.

| Excel name | Rust function | Section |
|---|---|---|
| `THINFILM.BREWSTER_ANGLE` | `brewster_angle` | [BREWSTER_ANGLE](#thinfilmbrewster_angle) |
| `THINFILM.CRITICAL_ANGLE` | `critical_angle` | [CRITICAL_ANGLE](#thinfilmcritical_angle) |
| `THINFILM.REFRACTION_ANGLE` | `refraction_angle` | [REFRACTION_ANGLE](#thinfilmrefraction_angle) |
| `THINFILM.TIR_PHASE_SHIFTS` | `tir_phase_shifts` | [TIR_PHASE_SHIFTS](#thinfilmtir_phase_shifts) |
| `THINFILM.TIR_PHASE_DIFFERENCE` | `tir_phase_difference` | [TIR_PHASE_DIFFERENCE](#thinfilmtir_phase_difference) |
| `THINFILM.PENETRATION_DEPTH` | `penetration_depth` | [PENETRATION_DEPTH](#thinfilmpenetration_depth) |
| `THINFILM.TRISTIMULUS` | `tristimulus` | [TRISTIMULUS](#thinfilmtristimulus) |
| `THINFILM.CHROMATICITY` | `chromaticity` | [CHROMATICITY](#thinfilmchromaticity) |
| `THINFILM.CIELAB` | `cielab` | [CIELAB](#thinfilmcielab) |
| `THINFILM.XYZ_FROM_CIELAB` | `xyz_from_cielab` | [XYZ_FROM_CIELAB](#thinfilmxyz_from_cielab) |
| `THINFILM.CIELCH` | `cielch` | [CIELCH](#thinfilmcielch) |
| `THINFILM.DELTA_E76` | `delta_e76` | [DELTA_E76](#thinfilmdelta_e76) |
| `THINFILM.DELTA_E2000` | `delta_e2000` | [DELTA_E2000](#thinfilmdelta_e2000) |
| `THINFILM.NORMAL_INDEX` | `normal_index` | [NORMAL_INDEX](#thinfilmnormal_index) |
| `THINFILM.FRESNEL_REFLECTION` | `fresnel_reflection` | [FRESNEL_REFLECTION](#thinfilmfresnel_reflection) |
| `THINFILM.FRESNEL_TRANSMISSION` | `fresnel_transmission` | [FRESNEL_TRANSMISSION](#thinfilmfresnel_transmission) |
| `THINFILM.INTERFACE_REFLECTANCE` | `interface_reflectance` | [INTERFACE_REFLECTANCE](#thinfilminterface_reflectance) |
| `THINFILM.INTERFACE_TRANSMITTANCE` | `interface_transmittance` | [INTERFACE_TRANSMITTANCE](#thinfilminterface_transmittance) |
| `THINFILM.ROUGH_REFLECTION` | `rough_reflection` | [ROUGH_REFLECTION](#thinfilmrough_reflection) |
| `THINFILM.DEBYE_WALLER_REFLECTION` | `debye_waller_reflection` | [DEBYE_WALLER_REFLECTION](#thinfilmdebye_waller_reflection) |
| `THINFILM.ROUGH_TRANSMISSION` | `rough_transmission` | [ROUGH_TRANSMISSION](#thinfilmrough_transmission) |
| `THINFILM.ROUGH_INTERFACE_REFLECTANCE` | `rough_interface_reflectance` | [ROUGH_INTERFACE_REFLECTANCE](#thinfilmrough_interface_reflectance) |
| `THINFILM.FILM_REFLECTION` | `film_reflection` | [FILM_REFLECTION](#thinfilmfilm_reflection) |
| `THINFILM.FILM_TRANSMISSION` | `film_transmission` | [FILM_TRANSMISSION](#thinfilmfilm_transmission) |
| `THINFILM.FILM_REFLECTANCE` | `film_reflectance` | [FILM_REFLECTANCE](#thinfilmfilm_reflectance) |
| `THINFILM.FILM_TRANSMITTANCE` | `film_transmittance` | [FILM_TRANSMITTANCE](#thinfilmfilm_transmittance) |
| `THINFILM.FILM_PHASE_THICKNESS` | `film_phase_thickness` | [FILM_PHASE_THICKNESS](#thinfilmfilm_phase_thickness) |
| `THINFILM.FILM_EXTREMUM_WAVELENGTH` | `film_extremum_wavelength` | [FILM_EXTREMUM_WAVELENGTH](#thinfilmfilm_extremum_wavelength) |
| `THINFILM.FILM_THICKNESS_FROM_FRINGES` | `film_thickness_from_fringes` | [FILM_THICKNESS_FROM_FRINGES](#thinfilmfilm_thickness_from_fringes) |
| `THINFILM.INTERNAL_TRANSMITTANCE` | `internal_transmittance` | [INTERNAL_TRANSMITTANCE](#thinfilminternal_transmittance) |
| `THINFILM.CASCADE_REFLECTANCE` | `cascade_reflectance` | [CASCADE_REFLECTANCE](#thinfilmcascade_reflectance) |
| `THINFILM.CASCADE_TRANSMITTANCE` | `cascade_transmittance` | [CASCADE_TRANSMITTANCE](#thinfilmcascade_transmittance) |
| `THINFILM.SLAB_REFLECTANCE` | `slab_reflectance` | [SLAB_REFLECTANCE](#thinfilmslab_reflectance) |
| `THINFILM.SLAB_TRANSMITTANCE` | `slab_transmittance` | [SLAB_TRANSMITTANCE](#thinfilmslab_transmittance) |
| `THINFILM.INCOHERENT_STACK_REFLECTANCE` | `incoherent_stack_reflectance` | [INCOHERENT_STACK_REFLECTANCE](#thinfilmincoherent_stack_reflectance) |
| `THINFILM.INCOHERENT_STACK_TRANSMITTANCE` | `incoherent_stack_transmittance` | [INCOHERENT_STACK_TRANSMITTANCE](#thinfilmincoherent_stack_transmittance) |
| `THINFILM.INCOHERENT_STACK_ABSORPTANCE` | `incoherent_stack_absorptance` | [INCOHERENT_STACK_ABSORPTANCE](#thinfilmincoherent_stack_absorptance) |
| `THINFILM.QUARTER_WAVE_THICKNESS` | `quarter_wave_thickness` | [QUARTER_WAVE_THICKNESS](#thinfilmquarter_wave_thickness) |
| `THINFILM.BRAGG_REFLECTANCE` | `bragg_reflectance` | [BRAGG_REFLECTANCE](#thinfilmbragg_reflectance) |
| `THINFILM.IDEAL_AR_INDEX` | `ideal_ar_index` | [IDEAL_AR_INDEX](#thinfilmideal_ar_index) |
| `THINFILM.QUARTER_WAVE_AR_REFLECTANCE` | `quarter_wave_ar_reflectance` | [QUARTER_WAVE_AR_REFLECTANCE](#thinfilmquarter_wave_ar_reflectance) |
| `THINFILM.V_COAT_THICKNESSES` | `v_coat_thicknesses` | [V_COAT_THICKNESSES](#thinfilmv_coat_thicknesses) |
| `THINFILM.BRAGG_BANDWIDTH` | `bragg_bandwidth` | [BRAGG_BANDWIDTH](#thinfilmbragg_bandwidth) |
| `THINFILM.STACK_REFLECTION` | `stack_reflection` | [STACK_REFLECTION](#thinfilmstack_reflection) |
| `THINFILM.STACK_TRANSMISSION` | `stack_transmission` | [STACK_TRANSMISSION](#thinfilmstack_transmission) |
| `THINFILM.STACK_REFLECTANCE` | `stack_reflectance` | [STACK_REFLECTANCE](#thinfilmstack_reflectance) |
| `THINFILM.STACK_TRANSMITTANCE` | `stack_transmittance` | [STACK_TRANSMITTANCE](#thinfilmstack_transmittance) |
| `THINFILM.STACK_ABSORPTANCE` | `stack_absorptance` | [STACK_ABSORPTANCE](#thinfilmstack_absorptance) |
| `THINFILM.STACK_LAYER_ABSORPTANCES` | `stack_layer_absorptances` | [STACK_LAYER_ABSORPTANCES](#thinfilmstack_layer_absorptances) |
| `THINFILM.STACK_LAYER_ABSORPTANCE` | `stack_layer_absorptance` | [STACK_LAYER_ABSORPTANCE](#thinfilmstack_layer_absorptance) |
| `THINFILM.STACK_FLUX_AT` | `stack_flux_at` | [STACK_FLUX_AT](#thinfilmstack_flux_at) |
| `THINFILM.STACK_ABSORPTION_DENSITY` | `stack_absorption_density` | [STACK_ABSORPTION_DENSITY](#thinfilmstack_absorption_density) |
| `THINFILM.ELLIPSOMETRIC_ANGLES` | `ellipsometric_angles` | [ELLIPSOMETRIC_ANGLES](#thinfilmellipsometric_angles) |
| `THINFILM.PSEUDO_DIELECTRIC` | `pseudo_dielectric` | [PSEUDO_DIELECTRIC](#thinfilmpseudo_dielectric) |
| `THINFILM.STACK_ELLIPSOMETRIC_ANGLES` | `stack_ellipsometric_angles` | [STACK_ELLIPSOMETRIC_ANGLES](#thinfilmstack_ellipsometric_angles) |
| `THINFILM.RHO_FROM_ANGLES` | `rho_from_angles` | [RHO_FROM_ANGLES](#thinfilmrho_from_angles) |
| `THINFILM.ELLIPSOMETRIC_NSC` | `ellipsometric_nsc` | [ELLIPSOMETRIC_NSC](#thinfilmellipsometric_nsc) |
| `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES` | `pseudo_dielectric_from_angles` | [PSEUDO_DIELECTRIC_FROM_ANGLES](#thinfilmpseudo_dielectric_from_angles) |

### `THINFILM.BREWSTER_ANGLE`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

- **Call:** `=THINFILM.BREWSTER_ANGLE(incident, transmitted)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Index of the incident medium, dimensionless, finite and greater than 0. |
  | `transmitted` | number | none | Index of the transmitted medium, dimensionless, finite and greater than 0. |

- **Result:** Angle from the normal in radians, in (0, pi/2).
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.BREWSTER_ANGLE(1,1.5) | 0.982793723247
  ```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `THINFILM.CRITICAL_ANGLE`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

- **Call:** `=THINFILM.CRITICAL_ANGLE(incident, transmitted)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Index of the incident medium, dimensionless, finite and greater than 0. |
  | `transmitted` | number | none | Index of the transmitted medium, greater than 0 and less than incident. |

- **Result:** Angle from the normal in radians, in (0, pi/2).
- **Errors:** `#NUM!`: An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CRITICAL_ANGLE(1.5,1) | 0.729727656227
  ```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `THINFILM.REFRACTION_ANGLE`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

- **Call:** `=THINFILM.REFRACTION_ANGLE(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Index of the incident medium, dimensionless, finite and greater than 0. |
  | `transmitted` | number | none | Index of the transmitted medium, dimensionless, finite and greater than 0. |
  | `angle` | number | radians | Angle of incidence from the normal in radians, in [0, pi/2). |

- **Result:** Angle of refraction from the normal in radians.
- **Errors:** `#NUM!`: An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.REFRACTION_ANGLE(1,1.5,0.5) | 0.325325285223
  ```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `THINFILM.TIR_PHASE_SHIFTS`

**In plain words:** Phase shifts of total internal reflection, as a one-row array in the order s, p.

- **Call:** `=THINFILM.TIR_PHASE_SHIFTS(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Index of the incident medium, dimensionless, greater than the transmitted index. |
  | `transmitted` | number | none | Index of the transmitted medium, dimensionless, greater than 0. |
  | `angle` | number | radians | Angle of incidence from the normal in radians, above the critical angle, below pi/2. |

- **Result:** One row with the phase shift of s and of p, in radians. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.TIR_PHASE_SHIFTS(1.5,1,0.8) | -0.726594863660, -1.41522678372
  ```

- **Method:** The add-in calls the library function `tir_phase_shifts`. The Rust specification gives its formula.

### `THINFILM.TIR_PHASE_DIFFERENCE`

**In plain words:** Total-reflection p-minus-s phase difference.

- **Call:** `=THINFILM.TIR_PHASE_DIFFERENCE(incident, transmitted, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Finite dimensionless index > transmitted > 0. |
  | `transmitted` | number | none | Dimensionless finite index > 0. |
  | `angle` | number | radians | Finite radians above critical angle and below pi/2. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.TIR_PHASE_DIFFERENCE(1.5,1,0.8) | -0.688631920062
  ```

- **Method:** The add-in calls the library function `tir_phase_difference`. The Rust specification gives its formula.

### `THINFILM.PENETRATION_DEPTH`

**In plain words:** Evanescent field 1/e penetration depth.

- **Call:** `=THINFILM.PENETRATION_DEPTH(incident, transmitted, angle, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `incident` | number | none | Finite dimensionless index > transmitted > 0. |
  | `transmitted` | number | none | Dimensionless finite index > 0. |
  | `angle` | number | radians | Finite radians above critical angle and below pi/2. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.PENETRATION_DEPTH(1.5,1,0.8,550) | 220.323725888
  ```

- **Method:** The add-in calls the library function `penetration_depth`. The Rust specification gives its formula.

### `THINFILM.TRISTIMULUS`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

- **Call:** `=THINFILM.TRISTIMULUS(spectrum, x_weights, y_weights, z_weights)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `spectrum` | range of cells | none | Nonempty finite dimensionless range, flattened row by row. |
  | `x_weights` | range of cells | none | Finite weights matching spectrum length; units cancel. |
  | `y_weights` | range of cells | none | Finite weights matching spectrum length; nonzero sum; units cancel. |
  | `z_weights` | range of cells | none | Finite weights matching spectrum length; units cancel. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.TRISTIMULUS({0.5,0.5,0.5},{10,20,30},{20,30,40},{5,5,5}) | 33.3333333333, 50.0000000000, 8.33333333333
  ```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `THINFILM.CHROMATICITY`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

- **Call:** `=THINFILM.CHROMATICITY(xyz)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `xyz` | range of cells | none | Finite X, Y, Z range with nonzero sum; common scale. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: A value is not finite. X + Y + Z is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CHROMATICITY({20,30,50}) | 0.200000000000, 0.300000000000
  ```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `THINFILM.CIELAB`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

- **Call:** `=THINFILM.CIELAB(xyz, white)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `xyz` | range of cells | none | Finite nonnegative X, Y, Z range on the white scale. |
  | `white` | range of cells | none | Finite positive Xn, Yn, Zn range on the XYZ scale. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CIELAB({20,30,50},{95,100,108}) | 61.6542222095, -37.2723004116, -20.8330377707
  ```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `THINFILM.XYZ_FROM_CIELAB`

**In plain words:** Convert CIELAB back to XYZ.

- **Call:** `=THINFILM.XYZ_FROM_CIELAB(lab, white)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab` | range of cells | none | Finite dimensionless L*, a*, b* range. |
  | `white` | range of cells | none | Finite positive Xn, Yn, Zn range on the XYZ scale. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.XYZ_FROM_CIELAB({50,10,10},{95,100,108}) | 19.4085553586, 18.4186518512, 15.0952135594
  ```

- **Method:** The add-in calls the library function `xyz_from_cielab`. The Rust specification gives its formula.

### `THINFILM.CIELCH`

**In plain words:** Convert CIELAB to cylindrical coordinates.

- **Call:** `=THINFILM.CIELCH(lab)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab` | range of cells | none | Finite dimensionless L*, a*, b* range. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CIELCH({50,10,10}) | 50.0000000000, 14.1421356237, 0.785398163397
  ```

- **Method:** The add-in calls the library function `cielch`. The Rust specification gives its formula.

### `THINFILM.DELTA_E76`

**In plain words:** Colour difference with a common reference white.

- **Call:** `=THINFILM.DELTA_E76(lab1, lab2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab1` | range of cells | none | Finite dimensionless L*, a*, b* range. |
  | `lab2` | range of cells | none | Finite dimensionless L*, a*, b* range. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.DELTA_E76({50,10,10},{52,12,9}) | 3.00000000000
  ```

- **Method:** The add-in calls the library function `delta_e76`. The Rust specification gives its formula.

### `THINFILM.DELTA_E2000`

**In plain words:** Colour difference with a common reference white.

- **Call:** `=THINFILM.DELTA_E2000(lab1, lab2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `lab1` | range of cells | none | Finite dimensionless L*, a*, b* range. |
  | `lab2` | range of cells | none | Finite dimensionless L*, a*, b* range. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.DELTA_E2000({50,10,10},{52,12,9}) | 2.95831017567
  ```

- **Method:** The add-in calls the library function `delta_e2000`. The Rust specification gives its formula.

### `THINFILM.NORMAL_INDEX`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

- **Call:** `=THINFILM.NORMAL_INDEX(index, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `index` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. The result is not finite. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.NORMAL_INDEX({1.5,0},0.5) | 1.41421356237, 0.00000000000
  ```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `THINFILM.FRESNEL_REFLECTION`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

- **Call:** `=THINFILM.FRESNEL_REFLECTION(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FRESNEL_REFLECTION(0,{1,0},{1.5,0},0) | -0.200000000000, 0.00000000000
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `THINFILM.FRESNEL_TRANSMISSION`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

- **Call:** `=THINFILM.FRESNEL_TRANSMISSION(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FRESNEL_TRANSMISSION(0,{1,0},{1.5,0},0) | 0.800000000000, 0.00000000000
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `THINFILM.INTERFACE_REFLECTANCE`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

- **Call:** `=THINFILM.INTERFACE_REFLECTANCE(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INTERFACE_REFLECTANCE(0,{1,0},{1.5,0},0) | 0.0400000000000
  ```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `THINFILM.INTERFACE_TRANSMITTANCE`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

- **Call:** `=THINFILM.INTERFACE_TRANSMITTANCE(polarization, incident, transmitted, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INTERFACE_TRANSMITTANCE(0,{1,0},{1.5,0},0) | 0.960000000000
  ```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### `THINFILM.ROUGH_REFLECTION`

**In plain words:** Rough reflection.

- **Call:** `=THINFILM.ROUGH_REFLECTION(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `roughness` | number | length (same unit as the thicknesses) | Finite RMS roughness >= 0, in the wavelength unit. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.ROUGH_REFLECTION(0,{1,0},{1.5,0},0,550,2) | -0.199687027937, 0.00000000000
  ```

- **Method:** The add-in calls the library function `rough_reflection`. The Rust specification gives its formula.

### `THINFILM.DEBYE_WALLER_REFLECTION`

**In plain words:** Debye waller reflection.

- **Call:** `=THINFILM.DEBYE_WALLER_REFLECTION(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `roughness` | number | length (same unit as the thicknesses) | Finite RMS roughness >= 0, in the wavelength unit. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.DEBYE_WALLER_REFLECTION(0,{1,0},{1.5,0},0,550,2) | -0.199791297503, 0.00000000000
  ```

- **Method:** The add-in calls the library function `debye_waller_reflection`. The Rust specification gives its formula.

### `THINFILM.ROUGH_TRANSMISSION`

**In plain words:** Rough transmission.

- **Call:** `=THINFILM.ROUGH_TRANSMISSION(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `roughness` | number | length (same unit as the thicknesses) | Finite RMS roughness >= 0, in the wavelength unit. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.ROUGH_TRANSMISSION(0,{1,0},{1.5,0},0,550,2) | 0.800052204570, 0.00000000000
  ```

- **Method:** The add-in calls the library function `rough_transmission`. The Rust specification gives its formula.

### `THINFILM.ROUGH_INTERFACE_REFLECTANCE`

**In plain words:** Rough interface reflectance.

- **Call:** `=THINFILM.ROUGH_INTERFACE_REFLECTANCE(polarization, incident, transmitted, tangential_index, wavelength, roughness)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `incident` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `transmitted` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `roughness` | number | length (same unit as the thicknesses) | Finite RMS roughness >= 0, in the wavelength unit. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.ROUGH_INTERFACE_REFLECTANCE(0,{1,0},{1.5,0},0,550,2) | 0.0398749091263
  ```

- **Method:** The add-in calls the library function `rough_interface_reflectance`. The Rust specification gives its formula.

### `THINFILM.FILM_REFLECTION`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

- **Call:** `=THINFILM.FILM_REFLECTION(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `substrate` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_REFLECTION(0,1,{1.38,0,100},{1.5,0},550,0) | -0.118790172664, 0.000470087828716
  ```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `THINFILM.FILM_TRANSMISSION`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

- **Call:** `=THINFILM.FILM_TRANSMISSION(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `substrate` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_TRANSMISSION(0,1,{1.38,0,100},{1.5,0},550,0) | -0.00469279359533, 0.810701605783
  ```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `THINFILM.FILM_REFLECTANCE`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

- **Call:** `=THINFILM.FILM_REFLECTANCE(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `substrate` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_REFLECTANCE(0,1,{1.38,0,100},{1.5,0},550,0) | 0.0141113261041
  ```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `THINFILM.FILM_TRANSMITTANCE`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

- **Call:** `=THINFILM.FILM_TRANSMITTANCE(polarization, ambient, film, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `substrate` | range of cells | none | Dimensionless n, k range, finite n > 0 and k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_TRANSMITTANCE(0,1,{1.38,0,100},{1.5,0},550,0) | 0.985888673896
  ```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `THINFILM.FILM_PHASE_THICKNESS`

**In plain words:** Complex phase thickness of one film.

- **Call:** `=THINFILM.FILM_PHASE_THICKNESS(ambient, film, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_PHASE_THICKNESS(1,{1.38,0,100},550,0) | 1.57650831344, 0.00000000000
  ```

- **Method:** The add-in calls the library function `film_phase_thickness`. The Rust specification gives its formula.

### `THINFILM.FILM_EXTREMUM_WAVELENGTH`

**In plain words:** Wavelength of a nondispersive film extremum.

- **Call:** `=THINFILM.FILM_EXTREMUM_WAVELENGTH(ambient, film_index, thickness, angle, order)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film_index` | number | none | Dimensionless finite lossless index > 0. |
  | `thickness` | number | length (same unit as the thicknesses) | Finite thickness > 0, in the wavelength unit. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |
  | `order` | number | none | Finite whole interference order >= 1. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_EXTREMUM_WAVELENGTH(1,1.38,550,0,1) | 3036.00000000
  ```

- **Method:** The add-in calls the library function `film_extremum_wavelength`. The Rust specification gives its formula.

### `THINFILM.FILM_THICKNESS_FROM_FRINGES`

**In plain words:** Thickness from adjacent extrema of the same kind.

- **Call:** `=THINFILM.FILM_THICKNESS_FROM_FRINGES(ambient, film_index, angle, wavelength_1, wavelength_2)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film_index` | number | none | Dimensionless finite lossless index > 0. |
  | `angle` | number | radians | Finite incidence angle in [0, pi/2) radians. |
  | `wavelength_1` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |
  | `wavelength_2` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, different from wavelength_1. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.FILM_THICKNESS_FROM_FRINGES(1,1.38,0,600,500) | 1086.95652174
  ```

- **Method:** The add-in calls the library function `film_thickness_from_fringes`. The Rust specification gives its formula.

### `THINFILM.INTERNAL_TRANSMITTANCE`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

- **Call:** `=THINFILM.INTERNAL_TRANSMITTANCE(layer, tangential_index, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `layer` | range of cells | none | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness unit. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INTERNAL_TRANSMITTANCE({1.5,0.001,1000},0,550) | 0.977411091182
  ```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `THINFILM.CASCADE_REFLECTANCE`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

- **Call:** `=THINFILM.CASCADE_REFLECTANCE(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `front_reflectance` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |
  | `front_transmittance` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |
  | `front_reflectance_back` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |
  | `front_transmittance_back` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |
  | `back_reflectance` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |
  | `internal` | number | none | Dimensionless finite energy-flux fraction in [0, 1]. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is not finite or is outside 0 to 1. The result is not finite. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CASCADE_REFLECTANCE(0.04,0.96,0.04,0.96,0.04,0.9) | 0.0698985885708
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `THINFILM.CASCADE_TRANSMITTANCE`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

- **Call:** `=THINFILM.CASCADE_TRANSMITTANCE(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `front_transmittance` | number | none | Dimensionless finite flux fraction in [0, 1]. |
  | `front_reflectance_back` | number | none | Dimensionless finite flux fraction in [0, 1]. |
  | `back_reflectance` | number | none | Dimensionless finite flux fraction in [0, 1]. |
  | `back_transmittance` | number | none | Dimensionless finite flux fraction in [0, 1]. |
  | `internal` | number | none | Dimensionless finite flux fraction in [0, 1]. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is not finite or is outside 0 to 1. The result is not finite. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.CASCADE_TRANSMITTANCE(0.96,0.04,0.04,0.96,0.9) | 0.830516349189
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `THINFILM.SLAB_REFLECTANCE`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

- **Call:** `=THINFILM.SLAB_REFLECTANCE(polarization, ambient, slab, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `slab` | range of cells | length (same unit as the thicknesses) | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit. |
  | `exit` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.SLAB_REFLECTANCE(0,1,{1.5,0.001,1000},1,550,0) | 0.0752715822466
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `THINFILM.SLAB_TRANSMITTANCE`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

- **Call:** `=THINFILM.SLAB_TRANSMITTANCE(polarization, ambient, slab, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `slab` | range of cells | length (same unit as the thicknesses) | Range n, k, thickness; finite n > 0, k >= 0, thickness >= 0, in the wavelength length unit. |
  | `exit` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.SLAB_TRANSMITTANCE(0,1,{1.5,0.001,1000},1,550,0) | 0.902161166449
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `THINFILM.INCOHERENT_STACK_REFLECTANCE`

**In plain words:** Incoherent stack flux with interference averaged out.

- **Call:** `=THINFILM.INCOHERENT_STACK_REFLECTANCE(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `exit` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INCOHERENT_STACK_REFLECTANCE(0,1,{1.5,0.001,1000},1,550,0) | 0.0752715822466
  ```

- **Method:** The add-in calls the library function `incoherent_stack_reflectance`. The Rust specification gives its formula.

### `THINFILM.INCOHERENT_STACK_TRANSMITTANCE`

**In plain words:** Incoherent stack flux with interference averaged out.

- **Call:** `=THINFILM.INCOHERENT_STACK_TRANSMITTANCE(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `exit` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INCOHERENT_STACK_TRANSMITTANCE(0,1,{1.5,0.001,1000},1,550,0) | 0.902161166449
  ```

- **Method:** The add-in calls the library function `incoherent_stack_transmittance`. The Rust specification gives its formula.

### `THINFILM.INCOHERENT_STACK_ABSORPTANCE`

**In plain words:** Incoherent stack flux with interference averaged out.

- **Call:** `=THINFILM.INCOHERENT_STACK_ABSORPTANCE(polarization, ambient, layers, exit, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `exit` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.INCOHERENT_STACK_ABSORPTANCE(0,1,{1.5,0.001,1000},1,550,0) | 0.0225672513049
  ```

- **Method:** The add-in calls the library function `incoherent_stack_absorptance`. The Rust specification gives its formula.

### `THINFILM.QUARTER_WAVE_THICKNESS`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

- **Call:** `=THINFILM.QUARTER_WAVE_THICKNESS(index, wavelength, tangential_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `index` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `tangential_index` | number | none | Dimensionless finite tangential index >= 0 and < index. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.QUARTER_WAVE_THICKNESS(1.38,550,0) | 99.6376811594
  ```

- **Method:** It divides the wavelength by four times the normal index.

### `THINFILM.BRAGG_REFLECTANCE`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

- **Call:** `=THINFILM.BRAGG_REFLECTANCE(high, low, pairs, ambient, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `high` | number | none | Dimensionless finite lossless index > 0. |
  | `low` | number | none | Dimensionless finite lossless index > 0. |
  | `pairs` | number | none | Dimensionless whole pair count in [0, 4294967295]. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `substrate` | number | none | Dimensionless finite lossless index > 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.BRAGG_REFLECTANCE(2.3,1.45,5,1,1.5) | 0.973899640907
  ```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `THINFILM.IDEAL_AR_INDEX`

**In plain words:** Ideal quarter-wave AR film index at normal incidence.

- **Call:** `=THINFILM.IDEAL_AR_INDEX(ambient, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `substrate` | number | none | Dimensionless finite lossless index > 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.IDEAL_AR_INDEX(1,1.5) | 1.22474487139
  ```

- **Method:** The add-in calls the library function `ideal_ar_index`. The Rust specification gives its formula.

### `THINFILM.QUARTER_WAVE_AR_REFLECTANCE`

**In plain words:** Quarter-wave AR reflectance at normal incidence.

- **Call:** `=THINFILM.QUARTER_WAVE_AR_REFLECTANCE(ambient, film, substrate)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `film` | number | none | Dimensionless finite lossless index > 0. |
  | `substrate` | number | none | Dimensionless finite lossless index > 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.QUARTER_WAVE_AR_REFLECTANCE(1,1.38,1.5) | 0.0141104586418
  ```

- **Method:** The add-in calls the library function `quarter_wave_ar_reflectance`. The Rust specification gives its formula.

### `THINFILM.V_COAT_THICKNESSES`

**In plain words:** Design two lossless layers at normal incidence.

- **Call:** `=THINFILM.V_COAT_THICKNESSES(ambient, outer, inner, substrate, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `outer` | number | none | Dimensionless finite lossless index > 0. |
  | `inner` | number | none | Dimensionless finite lossless index > 0. |
  | `substrate` | number | none | Dimensionless finite lossless index > 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.V_COAT_THICKNESSES(1,1.38,1.9,2.2,550) | 85.2614738915, 41.3124674374
  ```

- **Method:** The add-in calls the library function `v_coat_thicknesses`. The Rust specification gives its formula.

### `THINFILM.BRAGG_BANDWIDTH`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

- **Call:** `=THINFILM.BRAGG_BANDWIDTH(high, low)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `high` | number | none | Dimensionless finite lossless index > 0. |
  | `low` | number | none | Dimensionless finite lossless index > 0. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.BRAGG_BANDWIDTH(2.3,1.45) | 0.291131189650
  ```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### `THINFILM.STACK_REFLECTION`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

- **Call:** `=THINFILM.STACK_REFLECTION(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_REFLECTION(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | -0.551978462633, -0.00673678996743
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `THINFILM.STACK_TRANSMISSION`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

- **Call:** `=THINFILM.STACK_TRANSMISSION(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_TRANSMISSION(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | -0.625505372916, 0.0801856808263
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `THINFILM.STACK_REFLECTANCE`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

- **Call:** `=THINFILM.STACK_REFLECTANCE(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_REFLECTANCE(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | 0.304725607550
  ```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `THINFILM.STACK_TRANSMITTANCE`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

- **Call:** `=THINFILM.STACK_TRANSMITTANCE(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_TRANSMITTANCE(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | 0.596530072434
  ```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `THINFILM.STACK_ABSORPTANCE`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

- **Call:** `=THINFILM.STACK_ABSORPTANCE(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside the limits above. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_ABSORPTANCE(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | 0.0987443200160
  ```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `THINFILM.STACK_LAYER_ABSORPTANCES`

**In plain words:** Coherent stack response.

- **Call:** `=THINFILM.STACK_LAYER_ABSORPTANCES(polarization, ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_LAYER_ABSORPTANCES(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0) | 0.0987443200160, 0.00000000000
  ```

- **Method:** The add-in calls the library function `stack_layer_absorptances`. The Rust specification gives its formula.

### `THINFILM.STACK_LAYER_ABSORPTANCE`

**In plain words:** Absorbed flux fraction in one coherent layer.

- **Call:** `=THINFILM.STACK_LAYER_ABSORPTANCE(polarization, ambient, layers, substrate, wavelength, angle, layer)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |
  | `layer` | number | none | Zero-based dimensionless whole layer index in [0, layer count). |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_LAYER_ABSORPTANCE(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0,0) | 0.0987443200160
  ```

- **Method:** The add-in calls the library function `stack_layer_absorptance`. The Rust specification gives its formula.

### `THINFILM.STACK_FLUX_AT`

**In plain words:** Coherent stack layer flux fraction.

- **Call:** `=THINFILM.STACK_FLUX_AT(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |
  | `layer` | number | none | Zero-based dimensionless whole layer index in [0, layer count). |
  | `depth` | number | length (same unit as the thicknesses) | Finite depth from layer top in the thickness unit, in [0, thickness]. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_FLUX_AT(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0,0,10) | 0.684951481380
  ```

- **Method:** The add-in calls the library function `stack_flux_at`. The Rust specification gives its formula.

### `THINFILM.STACK_ABSORPTION_DENSITY`

**In plain words:** Coherent stack layer absorption density.

- **Call:** `=THINFILM.STACK_ABSORPTION_DENSITY(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `polarization` | number | none | Dimensionless enum integer: 0 = S, 1 = P. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |
  | `layer` | number | none | Zero-based dimensionless whole layer index in [0, layer count). |
  | `depth` | number | length (same unit as the thicknesses) | Finite depth from layer top in the thickness unit, in [0, thickness]. |

- **Result:** A number.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_ABSORPTION_DENSITY(0,1,{2.2,0.1,60;1.4,0,95},{1.5,0},550,0,0,10) | 0.00108526760666
  ```

- **Method:** The add-in calls the library function `stack_absorption_density`. The Rust specification gives its formula.

### `THINFILM.ELLIPSOMETRIC_ANGLES`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

- **Call:** `=THINFILM.ELLIPSOMETRIC_ANGLES(r_p, r_s)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `r_p` | range of cells | none | Range re, im, dimensionless finite parts and nonzero modulus. |
  | `r_s` | range of cells | none | Range re, im, dimensionless finite parts. Nonzero modulus. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.ELLIPSOMETRIC_ANGLES({0.3,0.1},{-0.5,0.2}) | 0.530969602742, -2.43933572208
  ```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `THINFILM.PSEUDO_DIELECTRIC`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

- **Call:** `=THINFILM.PSEUDO_DIELECTRIC(r_p, r_s, ambient, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `r_p` | range of cells | none | Range re, im, dimensionless finite parts. |
  | `r_s` | range of cells | none | Range re, im, dimensionless finite parts. Nonzero modulus. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `angle` | number | radians | Finite incidence angle in radians, in (0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.PSEUDO_DIELECTRIC({0.3,0.1},{-0.5,0.2},1,1) | -0.541901638014, 8.49576542322
  ```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `THINFILM.STACK_ELLIPSOMETRIC_ANGLES`

**In plain words:** Ellipsometric angles of a coherent stack.

- **Call:** `=THINFILM.STACK_ELLIPSOMETRIC_ANGLES(ambient, layers, substrate, wavelength, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `layers` | range of cells | length (same unit as the thicknesses) | Range of n, k, thickness triples in row order from ambient; finite n > 0, k >= 0, thickness >= 0 in the wavelength length unit; empty allowed. |
  | `substrate` | range of cells | none | Range n, k; dimensionless finite n > 0, k >= 0. |
  | `wavelength` | number | length (same unit as the thicknesses) | Finite vacuum wavelength > 0, in the thickness length unit. |
  | `angle` | number | radians | Finite incidence angle in radians, in [0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.STACK_ELLIPSOMETRIC_ANGLES(1,{1.38,0,100},{1.5,0},550,1) | 0.160950816292, -0.369133816720
  ```

- **Method:** The add-in calls the library function `stack_ellipsometric_angles`. The Rust specification gives its formula.

### `THINFILM.RHO_FROM_ANGLES`

**In plain words:** Complex reflection ratio from measured angles.

- **Call:** `=THINFILM.RHO_FROM_ANGLES(psi, delta)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | number | radians | Finite psi in radians, in [0, pi/2). |
  | `delta` | number | radians | Finite delta in radians. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.RHO_FROM_ANGLES(0.5,1) | 0.295168494964, 0.459697694132
  ```

- **Method:** The add-in calls the library function `rho_from_angles`. The Rust specification gives its formula.

### `THINFILM.ELLIPSOMETRIC_NSC`

**In plain words:** Normalized ellipsometric N, C, S values.

- **Call:** `=THINFILM.ELLIPSOMETRIC_NSC(psi, delta)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | number | radians | Finite psi in radians, in [0, pi/2). |
  | `delta` | number | radians | Finite delta in radians. |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.ELLIPSOMETRIC_NSC(0.5,1) | 0.540302305868, 0.454648713413, 0.708073418274
  ```

- **Method:** The add-in calls the library function `ellipsometric_nsc`. The Rust specification gives its formula.

### `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES`

**In plain words:** Two-phase pseudo dielectric function from measured angles.

- **Call:** `=THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES(psi, delta, ambient, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `psi` | number | radians | Finite psi in radians, in [0, pi/2). |
  | `delta` | number | radians | Finite delta in radians. |
  | `ambient` | number | none | Dimensionless finite lossless index > 0. |
  | `angle` | number | radians | Finite incidence angle in radians, in (0, pi/2). |

- **Result:** A number. The result spills into several cells. Leave the cells next to the formula empty.
- **Errors:** `#NUM!`: An input is outside its limits, or the result has no value. Correct the input that the Inputs table limits. `#VALUE!`: a range has the wrong shape or length, or a code (for example the polarization) is not allowed. Correct the range.
- **Example:**

  ```text
  =THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES(0.5,1,1,1) | 0.538081143951, -0.621028874435
  ```

- **Method:** The add-in calls the library function `pseudo_dielectric_from_angles`. The Rust specification gives its formula.

## Uncertainty

This section is for a user who has measured inputs with a standard deviation. The plain functions above do not change. Existing formulas do not change.

A formula with the suffix `_U` has the same name as the plain function and `_U` at the end. The plain name cannot work for this, because one cell holds one number. A `_U` formula returns a row of three cells for each output: the value, the standard deviation (`std_dev`) and a note.

- The arguments are the plain arguments in the same order. After them come one standard deviation for each measured input, in the same order. The polarization, the pair count and the order are exact: they have no standard deviation.
- A standard deviation has the unit of its input. For a temperature it is a difference. A standard deviation of 0 is an exact input. An empty standard deviation cell counts as 0.
- The value has the same bits as the value of the plain formula.
- The note cell is empty. If the input, plus or minus 2 standard deviations, leaves its range, the note has the `near_limit` warning with the name of the input. The result is complete and is not a failure.
- An output that is not available has `#N/A` in the first two cells and the reason in the note cell. The other outputs are normal.
- A standard deviation that is negative, infinite or not a number gives the same error as other bad input. The message names the standard deviation.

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
| `THINFILM.BREWSTER_ANGLE_U` | `THINFILM.BREWSTER_ANGLE` | incident_std_dev, transmitted_std_dev | 1 |
| `THINFILM.CRITICAL_ANGLE_U` | `THINFILM.CRITICAL_ANGLE` | incident_std_dev, transmitted_std_dev | 1 |
| `THINFILM.REFRACTION_ANGLE_U` | `THINFILM.REFRACTION_ANGLE` | incident_std_dev, transmitted_std_dev, angle_std_dev | 1 |
| `THINFILM.TIR_PHASE_SHIFTS_U` | `THINFILM.TIR_PHASE_SHIFTS` | incident_std_dev, transmitted_std_dev, angle_std_dev | 2 |
| `THINFILM.TIR_PHASE_DIFFERENCE_U` | `THINFILM.TIR_PHASE_DIFFERENCE` | incident_std_dev, transmitted_std_dev, angle_std_dev | 1 |
| `THINFILM.PENETRATION_DEPTH_U` | `THINFILM.PENETRATION_DEPTH` | incident_std_dev, transmitted_std_dev, angle_std_dev, wavelength_std_dev | 1 |
| `THINFILM.NORMAL_INDEX_U` | `THINFILM.NORMAL_INDEX` | index_std_dev, tangential_index_std_dev | 2 |
| `THINFILM.FRESNEL_REFLECTION_U` | `THINFILM.FRESNEL_REFLECTION` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev | 2 |
| `THINFILM.FRESNEL_TRANSMISSION_U` | `THINFILM.FRESNEL_TRANSMISSION` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev | 2 |
| `THINFILM.INTERFACE_REFLECTANCE_U` | `THINFILM.INTERFACE_REFLECTANCE` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev | 1 |
| `THINFILM.INTERFACE_TRANSMITTANCE_U` | `THINFILM.INTERFACE_TRANSMITTANCE` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev | 1 |
| `THINFILM.ROUGH_REFLECTION_U` | `THINFILM.ROUGH_REFLECTION` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev, wavelength_std_dev, roughness_std_dev | 2 |
| `THINFILM.DEBYE_WALLER_REFLECTION_U` | `THINFILM.DEBYE_WALLER_REFLECTION` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev, wavelength_std_dev, roughness_std_dev | 2 |
| `THINFILM.ROUGH_TRANSMISSION_U` | `THINFILM.ROUGH_TRANSMISSION` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev, wavelength_std_dev, roughness_std_dev | 2 |
| `THINFILM.ROUGH_INTERFACE_REFLECTANCE_U` | `THINFILM.ROUGH_INTERFACE_REFLECTANCE` | incident_std_dev, transmitted_std_dev, tangential_index_std_dev, wavelength_std_dev, roughness_std_dev | 1 |
| `THINFILM.FILM_REFLECTION_U` | `THINFILM.FILM_REFLECTION` | ambient_std_dev, film_std_dev, substrate_std_dev, wavelength_std_dev, angle_std_dev | 2 |
| `THINFILM.FILM_TRANSMISSION_U` | `THINFILM.FILM_TRANSMISSION` | ambient_std_dev, film_std_dev, substrate_std_dev, wavelength_std_dev, angle_std_dev | 2 |
| `THINFILM.FILM_REFLECTANCE_U` | `THINFILM.FILM_REFLECTANCE` | ambient_std_dev, film_std_dev, substrate_std_dev, wavelength_std_dev, angle_std_dev | 1 |
| `THINFILM.FILM_TRANSMITTANCE_U` | `THINFILM.FILM_TRANSMITTANCE` | ambient_std_dev, film_std_dev, substrate_std_dev, wavelength_std_dev, angle_std_dev | 1 |
| `THINFILM.FILM_PHASE_THICKNESS_U` | `THINFILM.FILM_PHASE_THICKNESS` | ambient_std_dev, film_std_dev, wavelength_std_dev, angle_std_dev | 2 |
| `THINFILM.FILM_EXTREMUM_WAVELENGTH_U` | `THINFILM.FILM_EXTREMUM_WAVELENGTH` | ambient_std_dev, film_index_std_dev, thickness_std_dev, angle_std_dev | 1 |
| `THINFILM.FILM_THICKNESS_FROM_FRINGES_U` | `THINFILM.FILM_THICKNESS_FROM_FRINGES` | ambient_std_dev, film_index_std_dev, angle_std_dev, wavelength_1_std_dev, wavelength_2_std_dev | 1 |
| `THINFILM.INTERNAL_TRANSMITTANCE_U` | `THINFILM.INTERNAL_TRANSMITTANCE` | layer_std_dev, tangential_index_std_dev, wavelength_std_dev | 1 |
| `THINFILM.CASCADE_REFLECTANCE_U` | `THINFILM.CASCADE_REFLECTANCE` | front_reflectance_std_dev, front_transmittance_std_dev, front_reflectance_back_std_dev, front_transmittance_back_std_dev, back_reflectance_std_dev, internal_std_dev | 1 |
| `THINFILM.CASCADE_TRANSMITTANCE_U` | `THINFILM.CASCADE_TRANSMITTANCE` | front_transmittance_std_dev, front_reflectance_back_std_dev, back_reflectance_std_dev, back_transmittance_std_dev, internal_std_dev | 1 |
| `THINFILM.SLAB_REFLECTANCE_U` | `THINFILM.SLAB_REFLECTANCE` | ambient_std_dev, slab_std_dev, exit_std_dev, wavelength_std_dev, angle_std_dev | 1 |
| `THINFILM.SLAB_TRANSMITTANCE_U` | `THINFILM.SLAB_TRANSMITTANCE` | ambient_std_dev, slab_std_dev, exit_std_dev, wavelength_std_dev, angle_std_dev | 1 |
| `THINFILM.QUARTER_WAVE_THICKNESS_U` | `THINFILM.QUARTER_WAVE_THICKNESS` | index_std_dev, wavelength_std_dev, tangential_index_std_dev | 1 |
| `THINFILM.BRAGG_REFLECTANCE_U` | `THINFILM.BRAGG_REFLECTANCE` | high_std_dev, low_std_dev, ambient_std_dev, substrate_std_dev | 1 |
| `THINFILM.IDEAL_AR_INDEX_U` | `THINFILM.IDEAL_AR_INDEX` | ambient_std_dev, substrate_std_dev | 1 |
| `THINFILM.QUARTER_WAVE_AR_REFLECTANCE_U` | `THINFILM.QUARTER_WAVE_AR_REFLECTANCE` | ambient_std_dev, film_std_dev, substrate_std_dev | 1 |
| `THINFILM.V_COAT_THICKNESSES_U` | `THINFILM.V_COAT_THICKNESSES` | ambient_std_dev, outer_std_dev, inner_std_dev, substrate_std_dev, wavelength_std_dev | 2 |
| `THINFILM.BRAGG_BANDWIDTH_U` | `THINFILM.BRAGG_BANDWIDTH` | high_std_dev, low_std_dev | 1 |
| `THINFILM.ELLIPSOMETRIC_ANGLES_U` | `THINFILM.ELLIPSOMETRIC_ANGLES` | r_p_std_dev, r_s_std_dev | 2 |
| `THINFILM.PSEUDO_DIELECTRIC_U` | `THINFILM.PSEUDO_DIELECTRIC` | r_p_std_dev, r_s_std_dev, ambient_std_dev, angle_std_dev | 2 |
| `THINFILM.RHO_FROM_ANGLES_U` | `THINFILM.RHO_FROM_ANGLES` | psi_std_dev, delta_std_dev | 2 |
| `THINFILM.ELLIPSOMETRIC_NSC_U` | `THINFILM.ELLIPSOMETRIC_NSC` | psi_std_dev, delta_std_dev | 3 |
| `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES_U` | `THINFILM.PSEUDO_DIELECTRIC_FROM_ANGLES` | psi_std_dev, delta_std_dev, ambient_std_dev, angle_std_dev | 2 |

<!-- END _U TABLE -->

## Errors

| Cell shows | Cause | What to do |
|---|---|---|
| `#NUM!` | An input is out of its limits, a range has the wrong length, or the result has no value (for example the critical angle when the light goes into a denser medium). | Read the Errors line of the function. Correct the input. |
| `#VALUE!` | A range has the wrong shape, a cell is not a number, or the polarization or a count is not a whole number in its range. | Check the ranges and the codes. |

In the Office add-in, hover over the cell to read the message, for example `invalid input "incident": must be greater than 0`. The XLL shows only the error code. Valid numbers can still give `#NUM!`, for example when no result exists at that angle.

## Number types

Excel gives the library numbers of double precision (`f64`, about 15 to 16 digits). This page has no single-precision (`f32`) function. The examples show 12 significant digits.

## Accuracy

The results of the library were compared with the mpmath library at 60 digits, and with numpy. For `f64`, the largest error that was found is 46.499 units of `eps * scale`, where `eps` is 2^-52. The allowed limit is 16 units. The Excel add-in passes the numbers through unchanged, so it gives the same results. A test of this page replays each example through the add-in code and compares the printed values. The [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json) lists every function.

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

- **0.1.2 (2026-12-14):** a plain-language section for each function (this page).
- **0.1.1 (2026-12-09):** the Excel pages are in the repository. Both ways, the Office add-in and the XLL, are in no package registry. Build them from a checkout.
- **0.1.0 (2026-12-08):** the first release of the Rust library on crates.io. It had no Excel part.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues). The page [Excel XLL](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel-xll.md) has the details of the XLL route.

## Technical notes

This part is for people who build or change the add-in.

### Status

The Office.js add-in in `excel/` is implemented and private. Nothing is published to
AppSource or npm. The XLL chain follows as separate work. The add-in uses the
[WebAssembly wrapper](wasm.md) and namespace `THINFILM`.

### How it works

`excel/manifest.xml` declares the namespace and a shared runtime with a long lifetime.
The page `excel/src/functions.html` loads Office.js and `register.js`. On `Office.onReady`,
registration fetches `thinfilm.wasm`, loads the wrapper, calls `setEngine`, installs the
Excel error factory, then associates each ID with its function.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`
by `node excel/tools/addin.mjs functions-json`; do not hand-edit it.
The build emits JavaScript and copies the runtime assets into the output tree.
The functions reshape ranges and dispatch to `module.f64`. The Rust bits pass through
unchanged; transcendental math uses `libm`.

### Build and sideload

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
   preserve the generated paths and ensure `excel/src/thinfilm.wasm` is present.
4. In Excel with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support, use
   Insert > Add-ins > Upload My Add-in and select `target/excel/dist/excel/manifest.xml`.
5. Enter a formula from the example. Check its value and hover over the error cells.
   The online `office-addin-manifest validate` is an owner check, separate from the
   gate's local manifest check. With that tool installed, run
   `office-addin-manifest validate target/excel/dist/excel/manifest.xml` before distribution.

### Lint and tests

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

Missing prerequisites produce skip messages. Earlier gate steps build wasm and replay
inputs when the target is available. Node tests need no Excel host. Documentation tests
check output with line diagnostics, embedded source, every ID, and altered output lines.

TypeScript lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`
on the smallest applicable line. Prettier checks the example; ESLint targets source and tests.

### Example

[example.ts](../excel/examples/example.ts) takes the wasm path as its first argument.
Lengths below are nanometres; array results spill across cells. Run from the repository root:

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
