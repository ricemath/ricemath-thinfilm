# pyrmaththinfilm

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

pyrmaththinfilm is the Python package of this library. You do not need to know Rust to use it. It gives you every function in double precision (`float`) and in single precision (names that end in `_f32`).

## Install

```sh
pip install pyrmaththinfilm
```

- The package needs Python 3.11 or later.
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

| Platform | Package | State |
|---|---|---|
| Linux, macOS, Windows | Wheels (abi3, Python 3.11 or later) | On PyPI |
| Any platform with Rust (for example FreeBSD, riscv64, ppc64le) | Source package (`.tar.gz`) | Not on PyPI yet |
| Free-threaded Python 3.14t | Wheel for 3.14t (no abi3) | Built by the release workflow; not on PyPI yet |
- Import the package in your program:

```python
import pyrmaththinfilm as thinfilm
```

Read the [install guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-notes.md). The [full Python documentation](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python.md) has the technical details.

## Quick start

This program gets a result. It prints the share of S-polarized light that a coating reflects, and the Brewster angle of a glass surface.

```python
import pyrmaththinfilm as thinfilm

glass = complex(1.5, 0.0)
film = thinfilm.Layer(complex(1.38, 0.0), 99.6)
s = thinfilm.Polarization.S
print(f"{thinfilm.film_reflectance(s, 1.0, film, glass, 550.0, 0.3):.6f}")
print(f"{thinfilm.brewster_angle(1.0, 1.5):.6f}")
```

```text
0.016403
0.982794
```

This program shows an error. The critical angle exists only when the first index is larger than the second. Here it is smaller, so the call has no result and raises `NoValueError`.

```python
import pyrmaththinfilm as thinfilm

try:
    thinfilm.critical_angle(1.0, 1.5)
except thinfilm.NoValueError as error:
    print(error.kind_name)
    print(error.reason)
```

```text
no_value
no total internal reflection
```

Thickness and wavelength use one length unit that you choose. Angles are in radians.

## Functions

Each function also has an `_f32` form for single precision. Click a name to read its section.

- Angles: [`brewster_angle`](#brewster_angle), [`critical_angle`](#critical_angle), [`refraction_angle`](#refraction_angle), [`tir_phase_shifts`](#tir_phase_shifts), [`tir_phase_difference`](#tir_phase_difference), [`penetration_depth`](#penetration_depth)
- Boundaries: [`normal_index`](#normal_index), [`fresnel_reflection`](#fresnel_reflection), [`fresnel_transmission`](#fresnel_transmission), [`interface_reflectance`](#interface_reflectance), [`interface_transmittance`](#interface_transmittance)
- Rough boundaries: [`rough_reflection`](#rough_reflection), [`debye_waller_reflection`](#debye_waller_reflection), [`rough_transmission`](#rough_transmission), [`rough_interface_reflectance`](#rough_interface_reflectance)
- Single film: [`film_reflection`](#film_reflection), [`film_transmission`](#film_transmission), [`film_reflectance`](#film_reflectance), [`film_transmittance`](#film_transmittance), [`film_phase_thickness`](#film_phase_thickness), [`film_extremum_wavelength`](#film_extremum_wavelength), [`film_thickness_from_fringes`](#film_thickness_from_fringes)
- Thick layers: [`internal_transmittance`](#internal_transmittance), [`cascade_reflectance`](#cascade_reflectance), [`cascade_transmittance`](#cascade_transmittance), [`slab_reflectance`](#slab_reflectance), [`slab_transmittance`](#slab_transmittance), [`incoherent_stack_reflectance`](#incoherent_stack_reflectance), [`incoherent_stack_transmittance`](#incoherent_stack_transmittance), [`incoherent_stack_absorptance`](#incoherent_stack_absorptance)
- Quarter-wave design: [`quarter_wave_thickness`](#quarter_wave_thickness), [`bragg_reflectance`](#bragg_reflectance), [`bragg_bandwidth`](#bragg_bandwidth), [`ideal_ar_index`](#ideal_ar_index), [`quarter_wave_ar_reflectance`](#quarter_wave_ar_reflectance), [`v_coat_thicknesses`](#v_coat_thicknesses)
- Multilayer stacks: [`stack_reflection`](#stack_reflection), [`stack_transmission`](#stack_transmission), [`stack_reflectance`](#stack_reflectance), [`stack_transmittance`](#stack_transmittance), [`stack_absorptance`](#stack_absorptance), [`stack_layer_absorptance`](#stack_layer_absorptance), [`stack_layer_absorptances`](#stack_layer_absorptances), [`stack_flux_at`](#stack_flux_at), [`stack_absorption_density`](#stack_absorption_density)
- Ellipsometry: [`ellipsometric_angles`](#ellipsometric_angles), [`pseudo_dielectric`](#pseudo_dielectric), [`stack_ellipsometric_angles`](#stack_ellipsometric_angles), [`rho_from_angles`](#rho_from_angles), [`ellipsometric_nsc`](#ellipsometric_nsc), [`pseudo_dielectric_from_angles`](#pseudo_dielectric_from_angles)
- Colour: [`tristimulus`](#tristimulus), [`chromaticity`](#chromaticity), [`cielab`](#cielab), [`xyz_from_cielab`](#xyz_from_cielab), [`cielch`](#cielch), [`delta_e76`](#delta_e76), [`delta_e2000`](#delta_e2000)

#### Angles

### `brewster_angle`

- **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.
- **Call:** `brewster_angle(incident: float, transmitted: float) -> float`
  - Single precision: `brewster_angle_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |

- **Result:** `float`, radians: above 0 and below pi/2.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.brewster_angle(1.0, 1.5)
  print(f"{result:.6f}")
  ```

  ```text
  0.982794
  ```

- **Method:** It takes the arctangent of the ratio of the two indices.

### `critical_angle`

- **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.
- **Call:** `critical_angle(incident: float, transmitted: float) -> float`
  - Single precision: `critical_angle_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. Less than `incident`. |

- **Result:** `float`, radians: above 0 and below pi/2.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.critical_angle(1.5, 1.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.729728
  ```

- **Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### `refraction_angle`

- **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.
- **Call:** `refraction_angle(incident: float, transmitted: float, angle: float) -> float`
  - Single precision: `refraction_angle_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float`, radians: the angle in the second medium.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.refraction_angle(1.0, 1.5, 0.5)
  print(f"{result:.6f}")
  ```

  ```text
  0.325325
  ```

- **Method:** It uses Snell's law, which links the two angles and the two indices.

### `tir_phase_shifts`

- **In plain words:** Tells you how much the phase of the light jumps when it is totally reflected inside a dense material. You need it to design prisms and polarization optics.
- **Call:** `tir_phase_shifts(incident: float, transmitted: float, angle: float) -> PhaseShifts`
  - Single precision: `tir_phase_shifts_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** A `PhaseShifts` with the phase shift of S light and of P light, in radians.
  - `PhaseShifts`: Two phase shifts. Fields: `s` (`float`, for S light) and `p` (`float`, for P light), in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError`: the angle is not beyond the critical angle, so there is no total reflection. Use a larger angle.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.tir_phase_shifts(1.5, 1.0, 0.9)
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  -1.169039 -1.958601
  ```

- **Method:** It uses the Fresnel phase of total internal reflection for each polarization.

### `tir_phase_difference`

- **In plain words:** Tells you the difference between the phase jumps of the two polarizations in total internal reflection. You need it to design a Fresnel rhomb.
- **Call:** `tir_phase_difference(incident: float, transmitted: float, angle: float) -> float`
  - Single precision: `tir_phase_difference_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float`, radians: the P phase shift minus the S phase shift.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError`: the angle is not beyond the critical angle, so there is no total reflection. Use a larger angle.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.tir_phase_difference(1.5, 1.0, 0.9)
  print(f"{result:.6f}")
  ```

  ```text
  -0.789562
  ```

- **Method:** It subtracts the S phase shift from the P phase shift of total internal reflection.

### `penetration_depth`

- **In plain words:** Tells you how deep the light reaches into the second material when it is totally reflected. You need it for sensors that use the light that leaks out of a prism.
- **Call:** `penetration_depth(incident: float, transmitted: float, angle: float, wavelength: float) -> float`
  - Single precision: `penetration_depth_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `incident` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `float` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |

- **Result:** `float`, in the length unit of `wavelength`: the depth where the wave field falls to 1/e.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError`: the angle is not beyond the critical angle, so there is no total reflection. Use a larger angle.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.penetration_depth(1.5, 1.0, 0.9, 550.0)
  print(f"{result:.6f}")
  ```

  ```text
  141.888463
  ```

- **Method:** It uses the decay length of the evanescent wave beyond the critical angle.

#### Boundaries

### `normal_index`

- **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.
- **Call:** `normal_index(index: complex | Complex, tangential_index: float) -> Complex`
  - Single precision: `normal_index_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `index` | `complex | Complex` | none | Complex refractive index of the medium. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `Complex`: the index of the wave along the normal.
  - `Complex`: A complex number. Fields: `re` (real part, `float`) and `im` (imaginary part, `float`). Use `complex(x)` to convert it.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The result is not finite." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.normal_index(complex(1.5, 0.0), 0.5)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  1.414214 0.000000
  ```

- **Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### `fresnel_reflection`

- **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.
- **Call:** `fresnel_reflection(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float) -> Complex`
  - Single precision: `fresnel_reflection_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `Complex`: the amplitude reflection coefficient.
  - `Polarization`: An `enum.IntEnum`: `Polarization.S` (0) and `Polarization.P` (1).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.fresnel_reflection(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0
  )
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  -0.200000 0.000000
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `fresnel_transmission`

- **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.
- **Call:** `fresnel_transmission(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float) -> Complex`
  - Single precision: `fresnel_transmission_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `Complex`: the amplitude transmission coefficient.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.fresnel_transmission(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0
  )
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.800000 0.000000
  ```

- **Method:** It uses the Fresnel formulas with the normal indices of the two media.

### `interface_reflectance`

- **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.
- **Call:** `interface_reflectance(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float) -> float`
  - Single precision: `interface_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `float` from 0 to 1: the share of power that is reflected.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.interface_reflectance(
      thinfilm.Polarization.P, complex(1.0, 0.0), complex(1.5, 0.0), 0.5
  )
  print(f"{result:.6f}")
  ```

  ```text
  0.025249
  ```

- **Method:** It takes the square of the size of the Fresnel reflection coefficient.

### `interface_transmittance`

- **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.
- **Call:** `interface_transmittance(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float) -> float`
  - Single precision: `interface_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `float` from 0 to 1: the share of power that goes through.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.interface_transmittance(
      thinfilm.Polarization.P, complex(1.0, 0.0), complex(1.5, 0.0), 0.5
  )
  print(f"{result:.6f}")
  ```

  ```text
  0.974751
  ```

- **Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

#### Rough boundaries

### `rough_reflection`

- **In plain words:** Tells you the size and phase of the light that a rough boundary reflects. You need it when a surface is not perfectly smooth.
- **Call:** `rough_reflection(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float, wavelength: float, roughness: float) -> Complex`
  - Single precision: `rough_reflection_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `float` | length unit you choose | Root-mean-square height of the rough surface. Use the same unit as the wavelength. | Finite, 0 or more. |

- **Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.rough_reflection(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0, 550.0, 2.0
  )
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  -0.199687 0.000000
  ```

- **Method:** It multiplies the smooth Fresnel coefficient by a roughness factor (Nevot-Croce).

### `debye_waller_reflection`

- **In plain words:** Tells you the size and phase of the light that a rough boundary reflects, with the simpler roughness model. You need it for a quick estimate.
- **Call:** `debye_waller_reflection(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float, wavelength: float, roughness: float) -> Complex`
  - Single precision: `debye_waller_reflection_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `float` | length unit you choose | Root-mean-square height of the rough surface. Use the same unit as the wavelength. | Finite, 0 or more. |

- **Result:** `Complex`: the amplitude reflection coefficient of the rough boundary.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.debye_waller_reflection(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0, 550.0, 2.0
  )
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  -0.199791 0.000000
  ```

- **Method:** It multiplies the smooth Fresnel coefficient by the Debye-Waller factor.

### `rough_transmission`

- **In plain words:** Tells you the size and phase of the light that goes through a rough boundary. You need it when a surface is not perfectly smooth.
- **Call:** `rough_transmission(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float, wavelength: float, roughness: float) -> Complex`
  - Single precision: `rough_transmission_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `float` | length unit you choose | Root-mean-square height of the rough surface. Use the same unit as the wavelength. | Finite, 0 or more. |

- **Result:** `Complex`: the amplitude transmission coefficient of the rough boundary.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.rough_transmission(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0, 550.0, 2.0
  )
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.800052 0.000000
  ```

- **Method:** It multiplies the smooth Fresnel coefficient by a roughness factor (Nevot-Croce).

### `rough_interface_reflectance`

- **In plain words:** Tells you what share of the light power a rough boundary reflects. You need it to see how roughness changes the reflection.
- **Call:** `rough_interface_reflectance(polarization: Polarization | int, incident: complex | Complex, transmitted: complex | Complex, tangential_index: float, wavelength: float, roughness: float) -> float`
  - Single precision: `rough_interface_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `incident` | `complex | Complex` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `transmitted` | `complex | Complex` | none | Refractive index of the medium that the light goes into. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `roughness` | `float` | length unit you choose | Root-mean-square height of the rough surface. Use the same unit as the wavelength. | Finite, 0 or more. |

- **Result:** `float` from 0 to 1: the share of power that the rough boundary reflects.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.rough_interface_reflectance(
      thinfilm.Polarization.S, complex(1.0, 0.0), complex(1.5, 0.0), 0.0, 550.0, 2.0
  )
  print(f"{result:.6f}")
  ```

  ```text
  0.039875
  ```

- **Method:** It takes the square of the size of the rough reflection coefficient.

#### Single film

### `film_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.
- **Call:** `film_reflection(polarization: Polarization | int, ambient: float, film: Layer | tuple[complex, float], substrate: complex | Complex, wavelength: float, angle: float) -> Complex`
  - Single precision: `film_reflection_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer | tuple[complex, float]` | none; length unit | The film: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the amplitude reflection coefficient.
  - `Layer`: One layer. Fields: `index` (`complex`, the refractive index n + ik) and `thickness` (`float`, in your length unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  film = (1.38, 99.6)
  result = thinfilm.film_reflection(s, 1.0, film, complex(1.5, 0.0), 550.0, 0.3)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  -0.128037 -0.003171
  ```

- **Method:** It adds the reflections inside the film with the Airy formula.

### `film_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.
- **Call:** `film_transmission(polarization: Polarization | int, ambient: float, film: Layer | tuple[complex, float], substrate: complex | Complex, wavelength: float, angle: float) -> Complex`
  - Single precision: `film_transmission_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer | tuple[complex, float]` | none; length unit | The film: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the amplitude transmission coefficient.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  film = (1.38, 99.6)
  result = thinfilm.film_transmission(s, 1.0, film, complex(1.5, 0.0), 550.0, 0.3)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.030027 0.798790
  ```

- **Method:** It adds the transmitted waves inside the film with the Airy formula.

### `film_reflectance`

- **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.
- **Call:** `film_reflectance(polarization: Polarization | int, ambient: float, film: Layer | tuple[complex, float], substrate: complex | Complex, wavelength: float, angle: float) -> float`
  - Single precision: `film_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer | tuple[complex, float]` | none; length unit | The film: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1: the share of power that is reflected.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  film = (1.38, 99.6)
  result = thinfilm.film_reflectance(s, 1.0, film, complex(1.5, 0.0), 550.0, 0.3)
  print(f"{result:.6f}")
  ```

  ```text
  0.016403
  ```

- **Method:** It takes the square of the size of the Airy reflection coefficient.

### `film_transmittance`

- **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.
- **Call:** `film_transmittance(polarization: Polarization | int, ambient: float, film: Layer | tuple[complex, float], substrate: complex | Complex, wavelength: float, angle: float) -> float`
  - Single precision: `film_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer | tuple[complex, float]` | none; length unit | The film: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1: the share of power that goes through.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  film = (1.38, 99.6)
  result = thinfilm.film_transmittance(s, 1.0, film, complex(1.5, 0.0), 550.0, 0.3)
  print(f"{result:.6f}")
  ```

  ```text
  0.983597
  ```

- **Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### `film_phase_thickness`

- **In plain words:** Tells you how far the light wave turns while it crosses the film. You need it to know where the fringes of the film are.
- **Call:** `film_phase_thickness(ambient: float, film: Layer | tuple[complex, float], wavelength: float, angle: float) -> Complex`
  - Single precision: `film_phase_thickness_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `Layer | tuple[complex, float]` | none; length unit | The film: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the phase change of the light across the film, in radians (the imaginary part comes from absorption).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  film = (1.38, 99.6)
  result = thinfilm.film_phase_thickness(1.0, film, 550.0, 0.3)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  1.533777 0.000000
  ```

- **Method:** It takes 2 pi times the normal index times the thickness, divided by the wavelength.

### `film_extremum_wavelength`

- **In plain words:** Tells you at which wavelength a film has a peak or a dip of reflection. You need it to place a filter at the wavelength that you want.
- **Call:** `film_extremum_wavelength(ambient: float, film_index: float, thickness: float, angle: float, order: float) -> float`
  - Single precision: `film_extremum_wavelength_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film_index` | `float` | none | Refractive index of the film. | Finite and above 0. |
  | `thickness` | `float` | length unit you choose | Thickness of the film. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `order` | `float` | none | Order of the fringe (a whole or half number). | Finite and above 0. |

- **Result:** `float`, in the length unit of `thickness`: the wavelength of the extremum of that order.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.film_extremum_wavelength(1.0, 1.38, 550.0, 0.0, 2.0)
  print(f"{result:.6f}")
  ```

  ```text
  1518.000000
  ```

- **Method:** It solves the interference condition of a film for the wavelength.

### `film_thickness_from_fringes`

- **In plain words:** Tells you the thickness of a film from two neighbouring interference fringes in a measured spectrum. You need it to measure a film without touching it.
- **Call:** `film_thickness_from_fringes(ambient: float, film_index: float, angle: float, wavelength_1: float, wavelength_2: float) -> float`
  - Single precision: `film_thickness_from_fringes_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film_index` | `float` | none | Refractive index of the film. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `wavelength_1` | `float` | length unit you choose | First wavelength. | Finite and above 0. |
  | `wavelength_2` | `float` | length unit you choose | Wavelength of the neighbouring fringe. | Finite and above 0. |

- **Result:** `float`, in the length unit of the wavelengths: the film thickness.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.film_thickness_from_fringes(1.0, 1.38, 0.0, 600.0, 550.0)
  print(f"{result:.6f}")
  ```

  ```text
  2391.304348
  ```

- **Method:** It solves the fringe condition for two neighbouring fringes.

#### Thick layers

### `internal_transmittance`

- **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.
- **Call:** `internal_transmittance(layer: Layer | tuple[complex, float], tangential_index: float, wavelength: float) -> float`
  - Single precision: `internal_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `layer` | `Layer | tuple[complex, float]` | none; length unit | One layer: a `Layer` or an `(index, thickness)` pair. | Index as a complex index (n above 0, k 0 or more); thickness finite, 0 or more. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.internal_transmittance((1.5 + 0.0001j, 1.0e6), 0.0, 550.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.101795
  ```

- **Method:** It takes the exponential of minus the absorption along the path in the layer.

### `cascade_reflectance`

- **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `cascade_reflectance(front_reflectance: float, front_transmittance: float, front_reflectance_back: float, front_transmittance_back: float, back_reflectance: float, internal: float) -> float`
  - Single precision: `cascade_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `front_reflectance` | `float` | none | Power reflectance of the front boundary, from the front. | 0 to 1. |
  | `front_transmittance` | `float` | none | Power transmittance of the front boundary, from the front. | 0 to 1. |
  | `front_reflectance_back` | `float` | none | Power reflectance of the front boundary, from the back. | 0 to 1. |
  | `front_transmittance_back` | `float` | none | Power transmittance of the front boundary, from the back. | 0 to 1. |
  | `back_reflectance` | `float` | none | Power reflectance of the back boundary. | 0 to 1. |
  | `internal` | `float` | none | Internal transmittance of the layer (one pass). | 0 to 1. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is not finite or is outside 0 to 1. The result is not finite." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)
  print(f"{result:.6f}")
  ```

  ```text
  0.069899
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `cascade_transmittance`

- **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.
- **Call:** `cascade_transmittance(front_transmittance: float, front_reflectance_back: float, back_reflectance: float, back_transmittance: float, internal: float) -> float`
  - Single precision: `cascade_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `front_transmittance` | `float` | none | Power transmittance of the front boundary, from the front. | 0 to 1. |
  | `front_reflectance_back` | `float` | none | Power reflectance of the front boundary, from the back. | 0 to 1. |
  | `back_reflectance` | `float` | none | Power reflectance of the back boundary. | 0 to 1. |
  | `back_transmittance` | `float` | none | Power transmittance of the back boundary. | 0 to 1. |
  | `internal` | `float` | none | Internal transmittance of the layer (one pass). | 0 to 1. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is not finite or is outside 0 to 1. The result is not finite." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9)
  print(f"{result:.6f}")
  ```

  ```text
  0.830516
  ```

- **Method:** It adds the power of all bounces between the two surfaces.

### `slab_reflectance`

- **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.
- **Call:** `slab_reflectance(polarization: Polarization | int, ambient: float, slab: tuple[complex, float], exit: float, wavelength: float, angle: float) -> float`
  - Single precision: `slab_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `slab` | `tuple[complex, float]` | none; length unit | The thick layer: a `Layer` or an `(index, thickness)` pair. | As for a film. |
  | `exit` | `float` | none | Refractive index of the medium behind the layers. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  result = thinfilm.slab_reflectance(s, 1.0, (1.5 + 0.0001j, 1.0e6), 1.0, 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.040382
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `slab_transmittance`

- **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.
- **Call:** `slab_transmittance(polarization: Polarization | int, ambient: float, slab: tuple[complex, float], exit: float, wavelength: float, angle: float) -> float`
  - Single precision: `slab_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `slab` | `tuple[complex, float]` | none; length unit | The thick layer: a `Layer` or an `(index, thickness)` pair. | As for a film. |
  | `exit` | `float` | none | Refractive index of the medium behind the layers. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  result = thinfilm.slab_transmittance(s, 1.0, (1.5 + 0.0001j, 1.0e6), 1.0, 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.093816
  ```

- **Method:** It adds the power of all bounces between the two faces of the plate.

### `incoherent_stack_reflectance`

- **In plain words:** Tells you what share of the light a stack of thick layers reflects, when you add power and not waves. You need it for glass plates and wafers in broad-band light.
- **Call:** `incoherent_stack_reflectance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], exit: float, wavelength: float, angle: float) -> float`
  - Single precision: `incoherent_stack_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `exit` | `float` | none | Refractive index of the medium behind the layers. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1: the share of power that is reflected.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  result = thinfilm.incoherent_stack_reflectance(
      s, 1.0, [(1.5, 1.0e6), (1.7, 1.0e6)], 1.0, 550.0, 0.0
  )
  print(f"{result:.6f}")
  ```

  ```text
  0.105263
  ```

- **Method:** It adds light power through the thick layers, not the waves.

### `incoherent_stack_transmittance`

- **In plain words:** Tells you what share of the light goes through a stack of thick layers, when you add power and not waves. You need it for glass plates and wafers in broad-band light.
- **Call:** `incoherent_stack_transmittance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], exit: float, wavelength: float, angle: float) -> float`
  - Single precision: `incoherent_stack_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `exit` | `float` | none | Refractive index of the medium behind the layers. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1: the share of power that goes through.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  result = thinfilm.incoherent_stack_transmittance(
      s, 1.0, [(1.5, 1.0e6), (1.7, 1.0e6)], 1.0, 550.0, 0.0
  )
  print(f"{result:.6f}")
  ```

  ```text
  0.894737
  ```

- **Method:** It adds light power through the thick layers, not the waves.

### `incoherent_stack_absorptance`

- **In plain words:** Tells you what share of the light a stack of thick layers absorbs. You need it to find how much light a plate takes in.
- **Call:** `incoherent_stack_absorptance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], exit: float, wavelength: float, angle: float) -> float`
  - Single precision: `incoherent_stack_absorptance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `exit` | `float` | none | Refractive index of the medium behind the layers. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1: the share of power that the stack absorbs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  result = thinfilm.incoherent_stack_absorptance(s, 1.0, [(1.5 + 0.0001j, 1.0e6)], 1.0, 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.865802
  ```

- **Method:** It subtracts the reflected and the transmitted power from 1.

#### Quarter-wave design

### `quarter_wave_thickness`

- **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.
- **Call:** `quarter_wave_thickness(index: float, wavelength: float, tangential_index: float) -> float`
  - Single precision: `quarter_wave_thickness_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `index` | `float` | none | Refractive index. | Finite and above 0. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `tangential_index` | `float` | none | The ambient index times the sine of the angle of incidence. | Finite, 0 or more. |

- **Result:** `float`, in the length unit of `wavelength`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.quarter_wave_thickness(1.38, 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  99.637681
  ```

- **Method:** It divides the wavelength by four times the normal index.

### `bragg_reflectance`

- **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.
- **Call:** `bragg_reflectance(high: float, low: float, pairs: int, ambient: float, substrate: float) -> float`
  - Single precision: `bragg_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `high` | `float` | none | Refractive index of the high-index layer. | Finite and above 0. |
  | `low` | `float` | none | Refractive index of the low-index layer. | Finite and above 0. |
  | `pairs` | `int` | none | Number of high and low layer pairs. | A whole number, 1 or more. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `substrate` | `float` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.bragg_reflectance(2.35, 1.46, 8, 1.0, 1.52)
  print(f"{result:.6f}")
  ```

  ```text
  0.998704
  ```

- **Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### `bragg_bandwidth`

- **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.
- **Call:** `bragg_bandwidth(high: float, low: float) -> float`
  - Single precision: `bragg_bandwidth_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `high` | `float` | none | Refractive index of the high-index layer. | Finite and above 0. |
  | `low` | `float` | none | Refractive index of the low-index layer. | Finite and above 0. |

- **Result:** `float`: the width of the high-reflection band.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.bragg_bandwidth(2.35, 1.46)
  print(f"{result:.6f}")
  ```

  ```text
  0.300197
  ```

- **Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### `ideal_ar_index`

- **In plain words:** Tells you the best refractive index for a one-layer anti-reflection coating. You need it to pick a coating material.
- **Call:** `ideal_ar_index(ambient: float, substrate: float) -> float`
  - Single precision: `ideal_ar_index_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `substrate` | `float` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |

- **Result:** `float`: the ideal refractive index of a single film.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.ideal_ar_index(1.0, 1.52)
  print(f"{result:.6f}")
  ```

  ```text
  1.232883
  ```

- **Method:** It takes the square root of the product of the two indices.

### `quarter_wave_ar_reflectance`

- **In plain words:** Tells you how much light a one-layer quarter-wave coating still reflects at its design wavelength. You need it to check an anti-reflection coating.
- **Call:** `quarter_wave_ar_reflectance(ambient: float, film: float, substrate: float) -> float`
  - Single precision: `quarter_wave_ar_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `film` | `float` | none | Refractive index of the film. | Finite and above 0. |
  | `substrate` | `float` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |

- **Result:** `float` from 0 to 1: the reflectance at the design wavelength.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.quarter_wave_ar_reflectance(1.0, 1.38, 1.52)
  print(f"{result:.6f}")
  ```

  ```text
  0.012601
  ```

- **Method:** It uses the closed form of a quarter-wave film at normal incidence.

### `v_coat_thicknesses`

- **In plain words:** Tells you the two layer thicknesses of a V-coat, an anti-reflection coating that reflects nothing at one wavelength. You need it to design that coating.
- **Call:** `v_coat_thicknesses(ambient: float, outer: float, inner: float, substrate: float, wavelength: float) -> tuple[float, float]`
  - Single precision: `v_coat_thicknesses_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `outer` | `float` | none | Refractive index of the outer layer. | Finite and above 0. |
  | `inner` | `float` | none | Refractive index of the inner layer. | Finite and above 0. |
  | `substrate` | `float` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |

- **Result:** A `tuple` of two `float`: the thickness of the outer layer and of the inner layer, in the length unit of `wavelength`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError`: the indices cannot give zero reflection. Change a layer material.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.v_coat_thicknesses(1.0, 2.2, 1.38, 4.0, 550.0)
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  38.355938 22.042934
  ```

- **Method:** It solves the zero-reflection condition of a two-layer coating at one wavelength.

#### Multilayer stacks

### `stack_reflection`

- **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.
- **Call:** `stack_reflection(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> Complex`
  - Single precision: `stack_reflection_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the amplitude reflection coefficient.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_reflection(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  -0.806418 -0.037264
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_transmission`

- **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.
- **Call:** `stack_transmission(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> Complex`
  - Single precision: `stack_transmission_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the amplitude transmission coefficient.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_transmission(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.029669 -0.477771
  ```

- **Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### `stack_reflectance`

- **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.
- **Call:** `stack_reflectance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> float`
  - Single precision: `stack_reflectance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_reflectance(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.651699
  ```

- **Method:** It takes the square of the size of the stack reflection coefficient.

### `stack_transmittance`

- **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.
- **Call:** `stack_transmittance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> float`
  - Single precision: `stack_transmittance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_transmittance(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.348301
  ```

- **Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### `stack_absorptance`

- **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.
- **Call:** `stack_absorptance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> float`
  - Single precision: `stack_absorptance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "An input is outside the limits above. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_absorptance(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.000000
  ```

- **Method:** It subtracts the reflected and the transmitted power from the incoming power.

### `stack_layer_absorptance`

- **In plain words:** Tells you what share of the light one chosen layer of a stack absorbs. You need it to see where the energy goes in a stack.
- **Call:** `stack_layer_absorptance(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float, layer: int) -> float`
  - Single precision: `stack_layer_absorptance_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `layer` | `int` | none | Position of the layer in `layers`, counted from 0. | Less than the number of layers. |

- **Result:** `float` from 0 to 1: the share of power that the chosen layer absorbs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35 + 0.01j, 60.0), (1.46, 95.0)]
  result = thinfilm.stack_layer_absorptance(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0, 0)
  print(f"{result:.6f}")
  ```

  ```text
  0.009872
  ```

- **Method:** It takes the difference of the power flux at the two sides of the layer.

### `stack_layer_absorptances`

- **In plain words:** Tells you what share of the light each layer of a stack absorbs. You need it to see the energy balance of the whole stack.
- **Call:** `stack_layer_absorptances(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> tuple[float, ...]`
  - Single precision: `stack_layer_absorptances_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** A `tuple` of `float`: one absorptance for each layer, in the order of `layers`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35 + 0.01j, 60.0), (1.46, 95.0)]
  result = thinfilm.stack_layer_absorptances(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0)
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  0.009872 0.000000
  ```

- **Method:** It finds the absorbed share of each layer from the power flux at its two sides.

### `stack_flux_at`

- **In plain words:** Tells you how much light power flows at one depth inside one layer of a stack. You need it to draw where the light is absorbed inside a layer.
- **Call:** `stack_flux_at(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float, layer: int, depth: float) -> float`
  - Single precision: `stack_flux_at_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `layer` | `int` | none | Position of the layer in `layers`, counted from 0. | Less than the number of layers. |
  | `depth` | `float` | length unit you choose | Depth inside the layer, from its ambient side. | Finite, 0 or more, at most the layer thickness. |

- **Result:** `float`: the power flux at that depth, as a share of the incident power.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35 + 0.01j, 60.0), (1.46, 95.0)]
  result = thinfilm.stack_flux_at(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0, 0, 30.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.645727
  ```

- **Method:** It finds the field in the layer from the transfer matrix and takes the energy flow.

### `stack_absorption_density`

- **In plain words:** Tells you how much light power flows at one depth inside one layer of a stack. It is another name for `stack_flux_at`.
- **Call:** `stack_absorption_density(polarization: Polarization | int, ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float, layer: int, depth: float) -> float`
  - Single precision: `stack_absorption_density_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `polarization` | `Polarization | int` | none | The way the light wave swings: `Polarization.S` or `Polarization.P` (or the integer 0 or 1). | S or P. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |
  | `layer` | `int` | none | Position of the layer in `layers`, counted from 0. | Less than the number of layers. |
  | `depth` | `float` | length unit you choose | Depth inside the layer, from its ambient side. | Finite, 0 or more, at most the layer thickness. |

- **Result:** `float`: the power flux at that depth, as a share of the incident power.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  s = thinfilm.Polarization.S
  layers = [(2.35 + 0.01j, 60.0), (1.46, 95.0)]
  result = thinfilm.stack_absorption_density(s, 1.0, layers, complex(1.52, 0.0), 550.0, 0.0, 0, 30.0)
  print(f"{result:.6f}")
  ```

  ```text
  0.000163
  ```

- **Method:** It is the same function as `stack_flux_at`.

#### Ellipsometry

### `ellipsometric_angles`

- **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.
- **Call:** `ellipsometric_angles(r_p: complex | Complex, r_s: complex | Complex) -> tuple[float, float]`
  - Single precision: `ellipsometric_angles_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_p` | `complex | Complex` | none | Complex reflection coefficient for P light. | Finite parts. |
  | `r_s` | `complex | Complex` | none | Complex reflection coefficient for S light. | Finite parts. |

- **Result:** A `tuple` `(psi, delta)` of two `float`, in radians. psi is from 0 to pi/2. delta is from -pi to pi.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.ellipsometric_angles(complex(0.1, 0.02), complex(-0.3, 0.05))
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  0.323528 -2.779048
  ```

- **Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### `pseudo_dielectric`

- **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.
- **Call:** `pseudo_dielectric(r_p: complex | Complex, r_s: complex | Complex, ambient: float, angle: float) -> Complex`
  - Single precision: `pseudo_dielectric_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_p` | `complex | Complex` | none | Complex reflection coefficient for P light. | Finite parts. |
  | `r_s` | `complex | Complex` | none | Complex reflection coefficient for S light. | Finite parts. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the pseudo dielectric function.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.pseudo_dielectric(complex(0.1, 0.02), complex(-0.3, 0.05), 1.0, 1.2)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  18.704551 10.298276
  ```

- **Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### `stack_ellipsometric_angles`

- **In plain words:** Tells you the ellipsometer angles psi and delta of a whole stack of layers. You need it to compare a stack model with a measurement.
- **Call:** `stack_ellipsometric_angles(ambient: float, layers: Sequence[Layer | tuple[complex, float]], substrate: complex | Complex, wavelength: float, angle: float) -> tuple[float, float]`
  - Single precision: `stack_ellipsometric_angles_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `layers` | `Sequence[Layer | tuple[complex, float]]` | none; length unit | The layers from the ambient side to the substrate side. Each is a `Layer` or an `(index, thickness)` pair. | At most 64 layers. An empty list means a bare surface. |
  | `substrate` | `complex | Complex` | none | Refractive index of the material under the layers. | Complex index n + ik: n finite and above 0, k finite and 0 or more. |
  | `wavelength` | `float` | length unit you choose | Wavelength of the light in vacuum. Use the same unit as the thicknesses. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** A `tuple` `(psi, delta)` of two `float`, in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  layers = [(2.35, 60.0), (1.46, 95.0), (2.35, 60.0)]
  result = thinfilm.stack_ellipsometric_angles(1.0, layers, complex(1.52, 0.0), 550.0, 1.2)
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  0.371385 2.485070
  ```

- **Method:** It finds the P and S reflection of the stack and takes psi and delta from their ratio.

### `rho_from_angles`

- **In plain words:** Tells you the complex ratio of the P and S reflection from the angles psi and delta. You need it to go from a measurement back to the reflection values.
- **Call:** `rho_from_angles(psi: float, delta: float) -> Complex`
  - Single precision: `rho_from_angles_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `psi` | `float` | radians | Ellipsometer angle psi. | Finite. |
  | `delta` | `float` | radians | Ellipsometer angle delta. | Finite. |

- **Result:** `Complex`: the ratio rho of the P and S reflection coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.rho_from_angles(0.5, 1.0)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.295168 0.459698
  ```

- **Method:** It builds rho as tan(psi) times e to the power i delta.

### `ellipsometric_nsc`

- **In plain words:** Tells you three numbers (N, S and C) that you can compute from psi and delta. You need them to look at an ellipsometer measurement in a form that has no phase jump.
- **Call:** `ellipsometric_nsc(psi: float, delta: float) -> tuple[float, float, float]`
  - Single precision: `ellipsometric_nsc_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `psi` | `float` | radians | Ellipsometer angle psi. | Finite. |
  | `delta` | `float` | radians | Ellipsometer angle delta. | Finite. |

- **Result:** A `tuple` of three `float`: the values N, S and C.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.ellipsometric_nsc(0.5, 1.0)
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  0.540302 0.454649 0.708073
  ```

- **Method:** It takes cos(2 psi), sin(2 psi) sin(delta) and sin(2 psi) cos(delta).

### `pseudo_dielectric_from_angles`

- **In plain words:** Tells you the pseudo dielectric function straight from the angles psi and delta. You need it for a quick check of a measurement.
- **Call:** `pseudo_dielectric_from_angles(psi: float, delta: float, ambient: float, angle: float) -> Complex`
  - Single precision: `pseudo_dielectric_from_angles_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `psi` | `float` | radians | Ellipsometer angle psi. | Finite. |
  | `delta` | `float` | radians | Ellipsometer angle delta. | Finite. |
  | `ambient` | `float` | none | Refractive index of the medium that the light comes from. | Finite and above 0. |
  | `angle` | `float` | radians | Angle of the light from the normal (the line at a right angle to the surface). | At least 0 and less than pi/2. |

- **Result:** `Complex`: the pseudo dielectric function.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.pseudo_dielectric_from_angles(0.5, 1.0, 1.0, 1.2)
  print(f"{result.re:.6f} {result.im:.6f}")
  ```

  ```text
  0.299834 -2.078214
  ```

- **Method:** It converts psi and delta to rho, and rho to the pseudo dielectric function.

#### Colour

### `tristimulus`

- **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.
- **Call:** `tristimulus(spectrum: Sequence[float], x_weights: Sequence[float], y_weights: Sequence[float], z_weights: Sequence[float]) -> XYZ`
  - Single precision: `tristimulus_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `spectrum` | `Sequence[float]` | none | Reflectance or transmittance at each sample wavelength. | Not empty; finite numbers. |
  | `x_weights` | `Sequence[float]` | none | Weights for X at the same wavelengths (colour-matching function times light source times step). You supply them. | Same length as `spectrum`; finite. |
  | `y_weights` | `Sequence[float]` | none | Weights for Y, as for `x_weights`. | Same length as `spectrum`; finite; the sum is not 0. |
  | `z_weights` | `Sequence[float]` | none | Weights for Z, as for `x_weights`. | Same length as `spectrum`; finite. |

- **Result:** `XYZ`: the colour values. A perfect reflector gives Y = 100.
  - `XYZ`: Tristimulus values. Fields: `x`, `y` and `z` (`float`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.tristimulus([0.2, 0.5, 0.8], [0.3, 0.2, 0.1], [0.1, 0.6, 0.1], [0.1, 0.1, 0.2])
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  30.000000 50.000000 28.750000
  ```

- **Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### `chromaticity`

- **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.
- **Call:** `chromaticity(xyz: Sequence[float]) -> Chromaticity`
  - Single precision: `chromaticity_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `xyz` | `Sequence[float]` | none | Three colour values `[X, Y, Z]`. | Three finite numbers. |

- **Result:** `Chromaticity`: the coordinates `x` and `y`.
  - `Chromaticity`: Colour coordinates. Fields: `x` and `y` (`float`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "A value is not finite. X + Y + Z is 0. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.chromaticity([40.0, 50.0, 60.0])
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  0.266667 0.333333
  ```

- **Method:** It divides X and Y by the sum X + Y + Z.

### `cielab`

- **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.
- **Call:** `cielab(xyz: Sequence[float], white: Sequence[float]) -> Lab`
  - Single precision: `cielab_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `xyz` | `Sequence[float]` | none | Three colour values `[X, Y, Z]`. | Three finite numbers. |
  | `white` | `Sequence[float]` | none | The white point `[Xn, Yn, Zn]` that you supply. | Three finite numbers above 0. |

- **Result:** `Lab`: the CIELAB values.
  - `Lab`: CIELAB colour. Fields: `lightness`, `a` and `b` (`float`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist. The library rules for this function say: "`xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number." Change the inputs so that a result exists.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.cielab([40.0, 50.0, 60.0], [95.0, 100.0, 108.0])
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  76.069261 -22.094086 -5.674033
  ```

- **Method:** It applies the CIE cube-root formula to each value divided by the white value.

### `xyz_from_cielab`

- **In plain words:** Tells you the X, Y and Z colour values that belong to a CIELAB colour. You need it to go back from CIELAB to XYZ.
- **Call:** `xyz_from_cielab(lab: Sequence[float], white: Sequence[float]) -> XYZ`
  - Single precision: `xyz_from_cielab_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lab` | `Sequence[float]` | none | Three CIELAB values `[L, a, b]`. | Three finite numbers. |
  | `white` | `Sequence[float]` | none | The white point `[Xn, Yn, Zn]` that you supply. | Three finite numbers above 0. |

- **Result:** `XYZ`: the colour values.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.xyz_from_cielab([50.0, 10.0, -5.0], [95.0, 100.0, 108.0])
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  19.408555 18.418652 22.631193
  ```

- **Method:** It applies the inverse of the CIELAB formula for the given white point.

### `cielch`

- **In plain words:** Tells you a CIELAB colour as lightness, colour strength (chroma) and hue angle. You need it to talk about a colour in the way that people see it.
- **Call:** `cielch(lab: Sequence[float]) -> LCh`
  - Single precision: `cielch_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lab` | `Sequence[float]` | none | Three CIELAB values `[L, a, b]`. | Three finite numbers. |

- **Result:** `LCh`: lightness, chroma and hue.
  - `LCh`: CIELAB in polar form. Fields: `lightness`, `chroma` and `hue` (`float`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.cielch([50.0, 10.0, -5.0])
  print(*(f"{v:.6f}" for v in result))
  ```

  ```text
  50.000000 11.180340 5.819538
  ```

- **Method:** It takes the length and the angle of the (a, b) pair.

### `delta_e76`

- **In plain words:** Tells you how far apart two colours are, with the simple 1976 formula. You need it to check if two coatings look the same.
- **Call:** `delta_e76(lab1: Sequence[float], lab2: Sequence[float]) -> float`
  - Single precision: `delta_e76_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lab1` | `Sequence[float]` | none | First colour as `[L, a, b]`. | Three finite numbers. |
  | `lab2` | `Sequence[float]` | none | Second colour as `[L, a, b]`. | Three finite numbers. |

- **Result:** `float`: the colour difference. 0 means the same colour.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.delta_e76([50.0, 10.0, -5.0], [52.0, 12.0, -3.0])
  print(f"{result:.6f}")
  ```

  ```text
  3.464102
  ```

- **Method:** It takes the straight distance between the two CIELAB points.

### `delta_e2000`

- **In plain words:** Tells you how far apart two colours are, with the CIEDE2000 formula that follows the eye more closely. You need it to check if two coatings look the same.
- **Call:** `delta_e2000(lab1: Sequence[float], lab2: Sequence[float]) -> float`
  - Single precision: `delta_e2000_f32` takes the same arguments and returns the same types.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lab1` | `Sequence[float]` | none | First colour as `[L, a, b]`. | Three finite numbers. |
  | `lab2` | `Sequence[float]` | none | Second colour as `[L, a, b]`. | Three finite numbers. |

- **Result:** `float`: the colour difference. 0 means the same colour.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside the limits in the table. Read `error.name` and `error.reason`, and correct that input.
- **Example:**

  ```python
  import pyrmaththinfilm as thinfilm

  result = thinfilm.delta_e2000([50.0, 10.0, -5.0], [52.0, 12.0, -3.0])
  print(f"{result:.6f}")
  ```

  ```text
  3.095763
  ```

- **Method:** It uses the CIEDE2000 formula.

## Errors

A failed call raises a subclass of `ThinfilmError`. Catch `ThinfilmError` to catch all of them.

- `InvalidInputError` (also a `ValueError`): an input is outside its limits.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result does not exist.
- `NullPointerError` (also a `ValueError`), `PanicError` and `UnknownError` (both also a `RuntimeError`): an internal failure. You should not see them.
- `LibraryNotFoundError` (also an `OSError`): the package cannot find its compiled part. Reinstall the package.

An error has these attributes:

- `status`: the status code (`int`).
- `kind` and `kind_name`: the kind of error, as a number and as a word such as `invalid_input`.
- `name`: the name of the input that caused the error. It can be empty.
- `reason`: a short sentence that tells what is wrong.
- `position`: the place of the argument in the call, counted from 0, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra numbers, or `None`.

```python
import pyrmaththinfilm as thinfilm

try:
    thinfilm.brewster_angle(1.0, -1.0)
except thinfilm.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(isinstance(error, ValueError))
```

```text
invalid_input
transmitted
must be greater than 0
True
```

## Number types

The same function name selects a number form from its real arguments. Python
`float` arguments keep the existing double-precision calculation and output bits.
Complex inputs accept Python `complex` or `Complex`. A layer is a `Layer` or an
`(index, thickness)` pair; stacks have at most 64 layers. Floating outputs keep
their existing scalar, tuple or result class layouts.

With only `int` and `fractions.Fraction` real arguments, the C ratio form is used.
An exact formula returns a reduced `Fraction`; other formulas return the usual
floating result. In the ratio form, integer inputs and Fraction numerators and
denominators must fit signed 64 bits. An exact result that does not fit this C
layout raises `NoValueError`. Rounded forms reject an integer that double precision cannot hold
exactly, including `2**53 + 1`. A Fraction cannot have a zero denominator.

If a Python float is mixed with integers or Fractions, the plain form is used.
Every integer is checked before conversion. `bool` is refused as a real input.
When all real inputs are `numpy.float32`, the existing `_f32` form is used.
NumPy is never imported by this package; it remains optional. Mixed float32 and
other floating inputs use double precision. Existing explicit `_f32` names remain
available, including for complex values and layers. Finite values outside the
float32 range raise an error in these forms instead of silently becoming infinity.

```python
from fractions import Fraction
import pyrmaththinfilm as tf

print(tf.ideal_ar_index(1.0, 4.0))
print(tf.ideal_ar_index(1, 4))
print(tf.quarter_wave_ar_reflectance(Fraction(1), Fraction(2), Fraction(4)))
```

```text
2.0
2.0
0
```

After the caller imports NumPy, `tf.ideal_ar_index(np.float32(1), np.float32(4))`
returns `2.0` through the float32 form (`import numpy as np`).

The following functions keep their floating aggregate inputs, including existing
explicit float32 forms. Their current C layout contains complex numbers, layers,
or arrays and cannot carry exact ratios without a new layout, so ratio and integer
forms are unavailable:

`tristimulus`, `pseudo_dielectric`, `stack_ellipsometric_angles`, `film_reflection`, `film_transmission`, `film_reflectance`, `film_transmittance`, `film_phase_thickness`, `normal_index`, `fresnel_reflection`, `fresnel_transmission`, `interface_reflectance`, `interface_transmittance`, `rough_reflection`, `debye_waller_reflection`, `rough_transmission`, `rough_interface_reflectance`, `stack_reflection`, `stack_transmission`, `stack_reflectance`, `stack_transmittance`, `stack_absorptance`, `stack_layer_absorptance`, `stack_flux_at`, `stack_absorption_density`.

A form marked `-` in the number-form registry is unavailable.

## Accuracy

- The test suite compares the results with the mpmath library, which computes with 60 digits.
- It also checks properties, for example that reflectance plus transmittance is 1 for layers that do not absorb.
- Each check has a tolerance that is a small multiple of machine epsilon: 2^-52 for `float` and 2^-23 for `_f32`.
- The validation report has 6958 compared cases. The largest error is 46.499 units of the tolerance scale. The bound is 256 units.
- See the [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json).

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Numbers with an uncertainty

The functions above are unchanged. If you want the uncertainty of a result, pass numbers that carry an uncertainty instead of plain `float` values. An uncertain number is any object that has the attributes `nominal` and `std_dev` and the arithmetic operators of a number. The package does not import an uncertainty package and does not need one. The call uses the same function name.

Plain call and uncertain call side by side:

```python
import pyrmaththinfilm as thinfilm


class Num:
    """A small uncertain number: nominal, std_dev and the operators the package uses."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Num(self.nominal - other, self.std_dev)

    def __rmul__(self, k):
        return Num(k * self.nominal, abs(k) * self.std_dev)

    def __radd__(self, c):
        return Num(c + self.nominal, self.std_dev)


plain = thinfilm.brewster_angle(1.0, 1.5)
uncertain = thinfilm.brewster_angle(1.0, Num(1.5, 0.01))
print(f"{plain:.6f}")
print(f"{uncertain.nominal:.6f} {uncertain.std_dev:.6f}")
```

```text
0.982794
0.982794 0.003077
```

- Plain calls do not change. A call with plain numbers returns the same type and the same bits as before, and the uncertainty code is not loaded.
- A call with an uncertain input returns an uncertain result of the same kind as your input. A function with two or more outputs returns its usual record, with an uncertain number in each field and a dictionary `unavailable` that names each field that has no value.
- If you use one uncertain input in two calls and subtract the results, the standard deviation is the one of the combined derivative, not the one of two independent values.
- A point where the C function gives an error raises the same error class as a plain call. The message names the input or output. Near a corner or an input limit (within 2 `std_dev`), you get the result and a `NearLimitWarning` that names the input.
- Array inputs and integer parameters do not take uncertain numbers.

For a worked example, warnings, unavailable outputs and correlated inputs, read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md) has every change.

### 0.1.2 (2026-12-14)

- Nothing yet.

### 0.1.1 (2026-12-10)

- First release of `pyrmaththinfilm` on PyPI.
- It has every function of the library, in `float` and in `_f32` form.
- Errors are Python exceptions: `InvalidInputError` is also a `ValueError`, and `NoValueError` is also an `ArithmeticError`.
- It has type hints and a `py.typed` marker.

### 0.1.0

- No Python package. This release is the Rust crate only.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-thinfilm/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
