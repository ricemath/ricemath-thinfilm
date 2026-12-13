# pyrmaththinfilm

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb)

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. Light that hits a coating bounces between its surfaces. The light waves then add up or cancel out. This library calculates that effect. You give it the materials, the thickness of each layer, the colour of the light and the angle. It tells you how much light the coating reflects, how much goes through and how much the coating absorbs. Engineers and scientists use it to design coatings and to read measurements. For example, you can find the layer thickness that makes a lens reflect almost no green light.

- **Refractive index:** a number that tells how much a material slows light. Air is about 1. Glass is about 1.5.
- **Complex index (n + i k):** the refractive index for a material that absorbs light. The part n slows the light. The part k says how much the material absorbs.
- **Wavelength:** the distance between two peaks of a light wave. It sets the colour. Visible light is about 400 to 700 nanometres.
- **Angle of incidence:** the angle between the light ray and the normal. The normal is the line at a right angle to the surface. This library uses radians.
- **Radian:** a unit of angle. 180 degrees is pi radians (about 3.14159).
- **Polarization (S and P):** the way the light wave swings. S light swings across the plane of the ray and the normal. P light swings in that plane.
- **Reflectance:** the share of the light power that bounces back. It is a number from 0 to 1.
- **Transmittance:** the share of the light power that goes through. It is a number from 0 to 1.
- **Absorptance:** the share of the light power that the material takes in. It is a number from 0 to 1.
- **Amplitude coefficient:** the size and phase of a light wave, as a complex number. Its squared size gives reflected power in the incident medium.
  Transmitted power also needs the energy-flow factor for the two media.
- **Phase:** the position in the wave cycle. It decides if two waves add up or cancel out.
- **Substrate:** the thick material that holds the coating, for example a glass plate.
- **Ambient:** the medium in front of the coating, often air.
- **Fresnel coefficients:** the formulas for the reflection and the transmission at one flat boundary.
- **Airy formula:** the formula that adds all the bounces of light inside one layer.
- **Coherent and incoherent:** coherent light waves keep their phase, so they make fringes. For incoherent light, in a thick layer, you add the power and not the waves.
- **Total internal reflection:** all the light stays inside a dense material at a steep angle.
- **Brewster angle:** the angle where P light does not reflect.
- **Quarter-wave layer:** a layer whose optical thickness (index times thickness at normal incidence) is one quarter of the vacuum wavelength. A stack of them is a Bragg mirror.
- **Ellipsometry:** a measurement of a film from the change in polarization of reflected light. It gives the angles psi and delta.
- **CIE colour values (XYZ, CIELAB):** standard numbers for colour, from the International Commission on Illumination.

## Install

```sh
pip install pyrmaththinfilm
```

The package needs Python 3.11 or later.
Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python-notes.md).

Import the package with `import pyrmaththinfilm as thinfilm`.

## Quick start

This complete program calculates reflection from one coating on glass.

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

This complete program handles a case with no critical angle.

```python
import pyrmaththinfilm as thinfilm

try:
    thinfilm.critical_angle(1.0, 1.5)
except thinfilm.NoValueError as error:
    print(error.kind_name)
```

```text
no_value
```

Thickness and vacuum wavelength use one length unit that you choose.
Angles are in radians.

## Functions

Each function also has an `_f32` form for single precision.
The examples use nanometres for length.

- Angles: [brewster_angle](#brewster_angle), [critical_angle](#critical_angle), [refraction_angle](#refraction_angle), [tir_phase_shifts](#tir_phase_shifts), [tir_phase_difference](#tir_phase_difference), [penetration_depth](#penetration_depth).
- One interface: [fresnel_reflection](#fresnel_reflection), [fresnel_transmission](#fresnel_transmission), [interface_reflectance](#interface_reflectance), [interface_transmittance](#interface_transmittance).
- Rough interfaces: [rough_reflection](#rough_reflection), [debye_waller_reflection](#debye_waller_reflection), [rough_transmission](#rough_transmission), [rough_interface_reflectance](#rough_interface_reflectance).
- Single films: [film_reflection](#film_reflection), [film_transmission](#film_transmission), [film_reflectance](#film_reflectance), [film_transmittance](#film_transmittance), [film_phase_thickness](#film_phase_thickness), [film_extremum_wavelength](#film_extremum_wavelength), [film_thickness_from_fringes](#film_thickness_from_fringes).
- Incoherent layers: [internal_transmittance](#internal_transmittance), [cascade_reflectance](#cascade_reflectance), [cascade_transmittance](#cascade_transmittance), [slab_reflectance](#slab_reflectance), [slab_transmittance](#slab_transmittance), [incoherent_stack_reflectance](#incoherent_stack_reflectance), [incoherent_stack_transmittance](#incoherent_stack_transmittance), [incoherent_stack_absorptance](#incoherent_stack_absorptance).
- Coatings and mirrors: [quarter_wave_thickness](#quarter_wave_thickness), [bragg_reflectance](#bragg_reflectance), [bragg_bandwidth](#bragg_bandwidth), [ideal_ar_index](#ideal_ar_index), [quarter_wave_ar_reflectance](#quarter_wave_ar_reflectance), [v_coat_thicknesses](#v_coat_thicknesses).
- Multilayer stacks: [stack_reflection](#stack_reflection), [stack_transmission](#stack_transmission), [stack_reflectance](#stack_reflectance), [stack_transmittance](#stack_transmittance), [stack_absorptance](#stack_absorptance), [stack_layer_absorptance](#stack_layer_absorptance), [stack_layer_absorptances](#stack_layer_absorptances), [stack_flux_at](#stack_flux_at), [stack_absorption_density](#stack_absorption_density).
- Ellipsometry: [ellipsometric_angles](#ellipsometric_angles), [stack_ellipsometric_angles](#stack_ellipsometric_angles), [pseudo_dielectric](#pseudo_dielectric), [rho_from_angles](#rho_from_angles), [ellipsometric_nsc](#ellipsometric_nsc), [pseudo_dielectric_from_angles](#pseudo_dielectric_from_angles).
- Colour: [tristimulus](#tristimulus), [chromaticity](#chromaticity), [cielab](#cielab), [xyz_from_cielab](#xyz_from_cielab), [cielch](#cielch), [delta_e76](#delta_e76), [delta_e2000](#delta_e2000). Colour weights are inputs that you supply.
- Other: [normal_index](#normal_index).

Types in the calls use these names from the type stubs:

- `_Z` = `complex | Complex`.
- `_L` = `Layer | tuple[complex, float]`.
- `_Pol` = `Polarization | int`.
- `_V` = `Sequence[float]`.
- `Sequence` means an ordered collection, such as a list or tuple.

`Layer.index` is the complex index. `Layer.thickness` is the thickness.
A complex index has finite n > 0 and k >= 0. Thickness is finite and >= 0.
The [Errors](#errors) section lists internal failures and Python type errors common to all calls.

### brewster_angle

**In plain words:** **In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Call:**

```text
def brewster_angle(incident: float, transmitted: float) -> float: ...
```

Also available as `brewster_angle_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. |

**Result:** float; The angle in radians, above 0 and below pi/2.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.brewster_angle(1.0, 1.5)
print(f"{result:.6f}")
```

```text
0.982794
```

**Method:** It takes the arctangent of the ratio of the two indices.

### critical_angle

**In plain words:** **In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Call:**

```text
def critical_angle(incident: float, transmitted: float) -> float: ...
```

Also available as `critical_angle_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. A critical angle exists only if transmitted < incident. |

**Result:** float; The angle in radians, above 0 and below pi/2.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): There is no critical angle if transmitted >= incident. Choose an incident index above the transmitted index. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.critical_angle(1.5, 1.0)
print(f"{result:.6f}")
```

```text
0.729728
```

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

### refraction_angle

**In plain words:** **In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Call:**

```text
def refraction_angle(incident: float, transmitted: float, angle: float) -> float: ...
```

Also available as `refraction_angle_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; The angle of the bent ray in radians, from the normal.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): Total internal reflection leaves no real transmitted angle. Reduce the angle below the critical angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.refraction_angle(1.0, 1.5, 0.3)
print(f"{result:.6f}")
```

```text
0.198311
```

**Method:** It uses Snell's law, which links the two angles and the two indices.

### tir_phase_shifts

**In plain words:** Tells you how far the reflected S and P waves shift in their cycle when all the light stays inside a material. You need it to design a prism that changes polarization.

**Call:**

```text
def tir_phase_shifts(incident: float, transmitted: float, angle: float) -> PhaseShifts: ...
```

Also available as `tir_phase_shifts_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. Must be < incident for total reflection. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. Must be above the critical angle. |

**Result:** PhaseShifts; fields `s` and `p` are the S and P phase shifts in radians. `s`: S phase shift; `p`: P phase shift. Both fields are floats in radians.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): Total internal reflection is absent. Use incident > transmitted and an angle above the critical angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.tir_phase_shifts(1.5, 1.0, 1.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-1.519839', '-2.266659')
```

**Method:** It takes the arguments of the Fresnel reflection coefficients under total internal reflection.

### tir_phase_difference

**In plain words:** Tells you the phase shift of P light minus that of S light under total internal reflection. You need it to find how a prism changes polarization.

**Call:**

```text
def tir_phase_difference(incident: float, transmitted: float, angle: float) -> float: ...
```

Also available as `tir_phase_difference_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. Must be < incident for total reflection. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. Must be above the critical angle. |

**Result:** float; P minus S phase shift in radians.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): Total internal reflection is absent. Use incident > transmitted and an angle above the critical angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.tir_phase_difference(1.5, 1.0, 1.0)
print(f"{result:.6f}")
```

```text
-0.746820
```

**Method:** It subtracts the S phase shift from the P phase shift.

### penetration_depth

**In plain words:** Tells you how far the light field extends past a surface under total internal reflection. You need it to estimate how close a sample must be to the surface.

**Call:**

```text
def penetration_depth(
    incident: float,
    transmitted: float,
    angle: float,
    wavelength: float,
) -> float: ...
```

Also available as `penetration_depth_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| incident | float | none | Index of the medium the light comes from. | Finite and > 0. |
| transmitted | float | none | Index of the medium the light enters. | Finite and > 0. Must be < incident for total reflection. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. Must be above the critical angle. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |

**Result:** float; distance where the field falls to 1/e (about 37%) of its surface size, in the wavelength unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): Total internal reflection is absent. Use incident > transmitted and an angle above the critical angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.penetration_depth(1.5, 1.0, 1.0, 550.0)
print(f"{result:.6f}")
```

```text
113.656687
```

**Method:** It divides the wavelength by 2 pi times the size of the imaginary normal index.

### tristimulus

**In plain words:** **In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Call:**

```text
def tristimulus(spectrum: _V, x_weights: _V, y_weights: _V, z_weights: _V) -> XYZ: ...
```

Also available as `tristimulus_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| spectrum | _V | none | Sampled reflected or transmitted power fractions. | Nonempty finite sequence; same length as spectrum. |
| x_weights | _V | common weight scale | X colour weights: colour response times light source times wavelength step. | Nonempty finite sequence; same length as spectrum. |
| y_weights | _V | common weight scale | Y colour weights: colour response times light source times wavelength step. | Nonempty finite sequence; same length as spectrum. |
| z_weights | _V | common weight scale | Z colour weights: colour response times light source times wavelength step. | Nonempty finite sequence; same length as spectrum. |

**Result:** XYZ; Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100. `x`: X; `y`: Y; `z`: Z. All fields are floats on the colour scale; tristimulus sets a perfect reflector to Y = 100.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero sum of Y weights prevents normalization. Supply weights with a nonzero Y sum. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.tristimulus([0.2, 0.5, 0.8], [0.3, 0.5, 0.2], [0.2, 0.6, 0.2], [0.6, 0.3, 0.1])
print(tuple(f"{value:.6f}" for value in result))
```

```text
('47.000000', '50.000000', '35.000000')
```

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

### chromaticity

**In plain words:** **In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Call:**

```text
def chromaticity(xyz: _V) -> Chromaticity: ...
```

Also available as `chromaticity_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| xyz | _V | colour scale | X, Y, Z colour values. | Exactly 3 finite values. |

**Result:** Chromaticity; Two numbers `[x, y]`. `x`: X / (X + Y + Z); `y`: Y / (X + Y + Z). Both fields are floats with no unit. The coordinates have no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): X + Y + Z = 0 makes the coordinates undefined. Supply a nonzero sum. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.chromaticity([20.0, 25.0, 30.0])
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.266667', '0.333333')
```

**Method:** It divides X and Y by the sum X + Y + Z.

### cielab

**In plain words:** **In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Call:**

```text
def cielab(xyz: _V, white: _V) -> Lab: ...
```

Also available as `cielab_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| xyz | _V | colour scale | X, Y, Z colour values. | Exactly 3 finite values. Each value >= 0. |
| white | _V | colour scale | X, Y, Z of the reference white. | Exactly 3 finite values. Each value > 0. |

**Result:** Lab; Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow. `lightness`: L*; `a`: green-red coordinate; `b`: blue-yellow coordinate. All fields are floats in CIELAB units.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.cielab([20.0, 25.0, 30.0], [100.0, 100.0, 100.0])
print(tuple(f"{value:.6f}" for value in result))
```

```text
('57.075421', '-22.578489', '-7.894485')
```

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

### xyz_from_cielab

**In plain words:** Tells you the X, Y and Z colour values from a CIELAB colour. You need it to reverse a colour conversion with the same white light.

**Call:**

```text
def xyz_from_cielab(lab: _V, white: _V) -> XYZ: ...
```

Also available as `xyz_from_cielab_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab | _V | colour scale | L*, a*, b* colour coordinates. | Exactly 3 finite values. |
| white | _V | colour scale | X, Y, Z of the reference white. | Exactly 3 finite values. Each value > 0. |

**Result:** XYZ; fields `x`, `y` and `z` are X, Y and Z on the scale of `white`.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.xyz_from_cielab([50.0, 10.0, -20.0], [100.0, 100.0, 100.0])
print(tuple(f"{value:.6f}" for value in result))
```

```text
('20.430058', '18.418652', '29.937201')
```

**Method:** It applies the inverse CIE piecewise cube-root formula with the reference white.

### cielch

**In plain words:** Tells you the lightness, strength and hue of a CIELAB colour. You need it to describe a colour with a hue angle.

**Call:**

```text
def cielch(lab: _V) -> LCh: ...
```

Also available as `cielch_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab | _V | colour scale | L*, a*, b* colour coordinates. | Exactly 3 finite values. |

**Result:** LCh; `lightness` is L*, `chroma` is the size of (a*, b*), and `hue` is in radians from 0 to 2 pi; hue is 0 for zero chroma. `lightness`: L*; `chroma`: C*; `hue`: hue angle. The first two fields use CIELAB units. Hue is a float in radians.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.cielch([50.0, 10.0, -20.0])
print(tuple(f"{value:.6f}" for value in result))
```

```text
('50.000000', '22.360680', '5.176037')
```

**Method:** It uses hypot(a, b) for chroma and atan2(b, a) for hue.

### delta_e76

**In plain words:** Tells you the distance between two CIELAB colours. You need it to compare two coatings under the same white light.

**Call:**

```text
def delta_e76(lab1: _V, lab2: _V) -> float: ...
```

Also available as `delta_e76_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab1 | _V | colour scale | First L*, a*, b* colour. Use the same reference white for both colours. | Exactly 3 finite values. |
| lab2 | _V | colour scale | Second L*, a*, b* colour. Use the same reference white for both colours. | Exactly 3 finite values. |

**Result:** float; colour difference in CIELAB units, with 0 for equal colours.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.delta_e76([50.0, 10.0, -20.0], [52.0, 12.0, -18.0])
print(f"{result:.6f}")
```

```text
3.464102
```

**Method:** It takes the Euclidean distance between the CIELAB triples.

### delta_e2000

**In plain words:** Tells you a weighted difference between two CIELAB colours. You need it for a colour comparison that accounts for how the eye sees colour.

**Call:**

```text
def delta_e2000(lab1: _V, lab2: _V) -> float: ...
```

Also available as `delta_e2000_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| lab1 | _V | colour scale | First L*, a*, b* colour. Use the same reference white for both colours. | Exactly 3 finite values. |
| lab2 | _V | colour scale | Second L*, a*, b* colour. Use the same reference white for both colours. | Exactly 3 finite values. |

**Result:** float; colour difference in CIEDE2000 units, with 0 for equal colours.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.delta_e2000([50.0, 10.0, -20.0], [52.0, 12.0, -18.0])
print(f"{result:.6f}")
```

```text
3.318253
```

**Method:** It applies the CIEDE2000 equations with kL = kC = kH = 1.

### normal_index

**In plain words:** **In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Call:**

```text
def normal_index(index: _Z, tangential_index: float) -> Complex: ...
```

Also available as `normal_index_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| index | _Z | none | Complex refractive index n + i k. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |

**Result:** Complex; A complex number: the index of the wave along the normal. `re`: real part; `im`: imaginary part. Both fields are Python floats with the result unit. Use `complex(result)` for a Python complex value. The normal index has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.normal_index(complex(1.5, 0.0), 0.2)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('1.486607', '0.000000')
```

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

### fresnel_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Call:**

```text
def fresnel_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
) -> Complex: ...
```

Also available as `fresnel_reflection_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |

**Result:** Complex; A complex number: the Fresnel amplitude reflection coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero Fresnel denominator makes the coefficient undefined. Choose nonsingular indices and angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.fresnel_reflection(tf.Polarization.S, 1.0, 1.5, 0.2)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.205486', '0.000000')
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### fresnel_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Call:**

```text
def fresnel_transmission(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
) -> Complex: ...
```

Also available as `fresnel_transmission_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |

**Result:** Complex; A complex number: the Fresnel amplitude transmission coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero Fresnel denominator makes the coefficient undefined. Choose nonsingular indices and angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.fresnel_transmission(tf.Polarization.S, 1.0, 1.5, 0.2)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.794514', '0.000000')
```

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

### interface_reflectance

**In plain words:** **In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Call:**

```text
def interface_reflectance(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
) -> float: ...
```

Also available as `interface_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero Fresnel denominator makes the coefficient undefined. Choose nonsingular indices and angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.interface_reflectance(tf.Polarization.S, 1.0, 1.5, 0.2)
print(f"{result:.6f}")
```

```text
0.042224
```

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

### interface_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Call:**

```text
def interface_transmittance(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
) -> float: ...
```

Also available as `interface_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero Fresnel denominator makes the coefficient undefined. Choose nonsingular indices and angle. Incident normal power must be positive. Choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.interface_transmittance(tf.Polarization.S, 1.0, 1.5, 0.2)
print(f"{result:.6f}")
```

```text
0.957776
```

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

### rough_reflection

**In plain words:** Tells you the size and phase of light reflected by a rough boundary. You need it to estimate the effect of small surface roughness.

**Call:**

```text
def rough_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
```

Also available as `rough_reflection_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| roughness | float | length | Root mean square surface height: a typical size of the surface height changes. | Finite and >= 0. |

**Result:** Complex; amplitude coefficient with no unit; `re` and `im` are the real and imaginary parts.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.rough_reflection(tf.Polarization.S, 1.0, 1.5, 0.2, 550.0, 2.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.205174', '0.000000')
```

**Method:** It uses r exp(-2 k1 k2 roughness^2), with kj = 2 pi qj / wavelength and qj the normal index.

### debye_waller_reflection

**In plain words:** Tells you the size and phase of light reflected by a rough boundary. You need it to estimate the effect of small surface roughness.

**Call:**

```text
def debye_waller_reflection(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
```

Also available as `debye_waller_reflection_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| roughness | float | length | Root mean square surface height: a typical size of the surface height changes. | Finite and >= 0. |

**Result:** Complex; amplitude coefficient with no unit; `re` and `im` are the real and imaginary parts.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.debye_waller_reflection(tf.Polarization.S, 1.0, 1.5, 0.2, 550.0, 2.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.205280', '0.000000')
```

**Method:** It uses r exp(-2 k1^2 roughness^2), with kj = 2 pi qj / wavelength and qj the normal index.

### rough_transmission

**In plain words:** Tells you the size and phase of light that crosses a rough boundary. You need it to estimate the effect of small surface roughness.

**Call:**

```text
def rough_transmission(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> Complex: ...
```

Also available as `rough_transmission_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| roughness | float | length | Root mean square surface height: a typical size of the surface height changes. | Finite and >= 0. |

**Result:** Complex; amplitude coefficient with no unit; `re` and `im` are the real and imaginary parts.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.rough_transmission(tf.Polarization.S, 1.0, 1.5, 0.2, 550.0, 2.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.794567', '0.000000')
```

**Method:** It uses t exp((k1 - k2)^2 roughness^2 / 2), with kj = 2 pi qj / wavelength and qj the normal index.

### rough_interface_reflectance

**In plain words:** Tells you how much light power a rough boundary reflects. You need it to estimate the effect of small surface roughness.

**Call:**

```text
def rough_interface_reflectance(
    polarization: _Pol,
    incident: _Z,
    transmitted: _Z,
    tangential_index: float,
    wavelength: float,
    roughness: float,
) -> float: ...
```

Also available as `rough_interface_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| incident | _Z | none | Complex index n + i k of the first medium. | Finite n > 0 and k >= 0. |
| transmitted | _Z | none | Complex index n + i k of the second medium. | Finite n > 0 and k >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| roughness | float | length | Root mean square surface height: a typical size of the surface height changes. | Finite and >= 0. |

**Result:** float; reflected power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.rough_interface_reflectance(tf.Polarization.S, 1.0, 1.5, 0.2, 550.0, 2.0)
print(f"{result:.6f}")
```

```text
0.042096
```

**Method:** It uses the squared size of rough_reflection, with kj = 2 pi qj / wavelength and qj the normal index.

### film_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Call:**

```text
def film_reflection(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
```

Also available as `film_reflection_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** Complex; A complex number: the amplitude reflection coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_reflection(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.38, 0.0), 99.6),
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.128037', '-0.003171')
```

**Method:** It adds the reflections inside the film with the Airy formula.

### film_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Call:**

```text
def film_transmission(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
```

Also available as `film_transmission_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** Complex; A complex number: the amplitude transmission coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_transmission(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.38, 0.0), 99.6),
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.030027', '0.798790')
```

**Method:** It adds the transmitted waves inside the film with the Airy formula.

### film_reflectance

**In plain words:** **In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Call:**

```text
def film_reflectance(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `film_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1: the share of the light power that is reflected. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_reflectance(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.38, 0.0), 99.6),
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.016403
```

**Method:** It takes the square of the size of the Airy reflection coefficient.

### film_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Call:**

```text
def film_transmittance(
    polarization: _Pol,
    ambient: float,
    film: _L,
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `film_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1: the share of the light power that goes through. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_transmittance(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.38, 0.0), 99.6),
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.983597
```

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

### film_phase_thickness

**In plain words:** Tells you how far a wave advances in its cycle as it crosses a film. You need it to find the interference order of a coating.

**Call:**

```text
def film_phase_thickness(
    ambient: float,
    film: _L,
    wavelength: float,
    angle: float,
) -> Complex: ...
```

Also available as `film_phase_thickness_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** Complex; phase thickness in radians; `re` is phase advance and `im` is field decay.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_phase_thickness(1.0, tf.Layer(complex(1.38, 0.0), 99.6), 550.0, 0.3)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('1.533777', '0.000000')
```

**Method:** It calculates beta = 2 pi times thickness times normal index divided by wavelength.

### film_extremum_wavelength

**In plain words:** Tells you a wavelength where a clear film has a reflection maximum or minimum. You need it to choose a coating thickness for a colour or a filter.

**Call:**

```text
def film_extremum_wavelength(
    ambient: float,
    film_index: float,
    thickness: float,
    angle: float,
    order: float,
) -> float: ...
```

Also available as `film_extremum_wavelength_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film_index | float | none | Real refractive index. | Finite and > 0. |
| thickness | float | length | Film thickness. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |
| order | float | none | Interference order: 2 beta = order pi. | Finite whole number >= 1. |

**Result:** float; vacuum wavelength in the thickness unit; odd and even orders alternate between maxima and minima, according to the index order.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): film_index <= ambient sin(angle) gives no propagating wave. Increase the film index or reduce the angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_extremum_wavelength(1.0, 2.0, 275.0, 0.0, 4.0)
print(f"{result:.6f}")
```

```text
550.000000
```

**Method:** It calculates wavelength = 4 times thickness times normal index divided by order.

### film_thickness_from_fringes

**In plain words:** Tells you the thickness of a clear film from two neighbouring reflection peaks or two neighbouring dips. You need it to measure a film from its spectrum.

**Call:**

```text
def film_thickness_from_fringes(
    ambient: float,
    film_index: float,
    angle: float,
    wavelength_1: float,
    wavelength_2: float,
) -> float: ...
```

Also available as `film_thickness_from_fringes_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film_index | float | none | Real refractive index. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |
| wavelength_1 | float | length | Vacuum wavelength. | Finite and > 0. |
| wavelength_2 | float | length | Vacuum wavelength. | Finite and > 0. Must differ from wavelength_1. |

**Result:** float; film thickness in the wavelength unit; use two adjacent extrema of the same kind and a film index that does not vary with wavelength.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): film_index <= ambient sin(angle) gives no propagating wave. Increase the film index or reduce the angle. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.film_thickness_from_fringes(1.0, 2.0, 0.0, 400.0, 600.0)
print(f"{result:.6f}")
```

```text
300.000000
```

**Method:** It calculates d = wavelength_1 times wavelength_2 divided by (2 q times their absolute difference).

### internal_transmittance

**In plain words:** **In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Call:**

```text
def internal_transmittance(layer: _L, tangential_index: float, wavelength: float) -> float: ...
```

Also available as `internal_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| layer | _L | index: none; thickness: length | Layer: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.internal_transmittance(tf.Layer(complex(1.5, 0.01), 1000.0), 0.2, 550.0)
print(f"{result:.6f}")
```

```text
0.794106
```

**Method:** It takes the exponential of minus the absorption along the path in the layer.

### cascade_reflectance

**In plain words:** **In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:**

```text
def cascade_reflectance(
    front_reflectance: float,
    front_transmittance: float,
    front_reflectance_back: float,
    front_transmittance_back: float,
    back_reflectance: float,
    internal: float,
) -> float: ...
```

Also available as `cascade_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| front_reflectance | float | none | Front surface reflectance from outside. | Finite; 0 <= value <= 1. |
| front_transmittance | float | none | Front surface transmittance from outside. | Finite; 0 <= value <= 1. |
| front_reflectance_back | float | none | Front surface reflectance from inside the layer. | Finite; 0 <= value <= 1. |
| front_transmittance_back | float | none | Front surface transmittance from inside the layer. | Finite; 0 <= value <= 1. |
| back_reflectance | float | none | Back surface reflectance from inside the layer. | Finite; 0 <= value <= 1. |
| internal | float | none | Power fraction that crosses the layer once, without surface losses. | Finite; 0 <= value <= 1. |

**Result:** float; A number: the total reflectance. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.cascade_reflectance(0.04, 0.96, 0.04, 0.96, 0.04, 0.9)
print(f"{result:.6f}")
```

```text
0.069899
```

**Method:** It adds the power of all bounces between the two surfaces.

### cascade_transmittance

**In plain words:** **In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:**

```text
def cascade_transmittance(
    front_transmittance: float,
    front_reflectance_back: float,
    back_reflectance: float,
    back_transmittance: float,
    internal: float,
) -> float: ...
```

Also available as `cascade_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| front_transmittance | float | none | Front surface transmittance from outside. | Finite; 0 <= value <= 1. |
| front_reflectance_back | float | none | Front surface reflectance from inside the layer. | Finite; 0 <= value <= 1. |
| back_reflectance | float | none | Back surface reflectance from inside the layer. | Finite; 0 <= value <= 1. |
| back_transmittance | float | none | Back surface transmittance from inside the layer. | Finite; 0 <= value <= 1. |
| internal | float | none | Power fraction that crosses the layer once, without surface losses. | Finite; 0 <= value <= 1. |

**Result:** float; A number: the total transmittance. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.cascade_transmittance(0.96, 0.04, 0.04, 0.96, 0.9)
print(f"{result:.6f}")
```

```text
0.830516
```

**Method:** It adds the power of all bounces between the two surfaces.

### slab_reflectance

**In plain words:** **In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Call:**

```text
def slab_reflectance(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `slab_reflectance_f32` with the same inputs and result type.
The `slab` argument also accepts `Layer`, as the other overload in the type stubs specifies.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| slab | Layer or tuple[complex, float] | index: none; thickness: length | Plate: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| exit | float | none | Index behind the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.slab_reflectance(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.5, 0.0001), 1000000.0),
    1.0,
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.045502
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### slab_transmittance

**In plain words:** **In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Call:**

```text
def slab_transmittance(
    polarization: _Pol,
    ambient: float,
    slab: tuple[complex, float],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `slab_transmittance_f32` with the same inputs and result type.
The `slab` argument also accepts `Layer`, as the other overload in the type stubs specifies.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| slab | Layer or tuple[complex, float] | index: none; thickness: length | Plate: index and thickness. | Finite index n > 0, k >= 0; finite thickness >= 0. |
| exit | float | none | Index behind the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.slab_transmittance(
    tf.Polarization.S,
    1.0,
    tf.Layer(complex(1.5, 0.0001), 1000000.0),
    1.0,
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.088675
```

**Method:** It adds the power of all bounces between the two faces of the plate.

### incoherent_stack_reflectance

**In plain words:** Tells you how much light a set of thick layers reflects, with no interference fringes. You need it for plates and windows under broad-band light.

**Call:**

```text
def incoherent_stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `incoherent_stack_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| exit | float | none | Index behind the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; share of incident power that the stack reflects, with no unit; rounding is not clamped to [0, 1].

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.incoherent_stack_reflectance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    1.0,
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.158874
```

**Method:** It cascades interface power coefficients and internal absorption through the layers.

### incoherent_stack_transmittance

**In plain words:** Tells you how much light a set of thick layers passes, with no interference fringes. You need it for plates and windows under broad-band light.

**Call:**

```text
def incoherent_stack_transmittance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `incoherent_stack_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| exit | float | none | Index behind the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; share of incident power that the stack passes, with no unit; rounding is not clamped to [0, 1].

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.incoherent_stack_transmittance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    1.0,
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.796173
```

**Method:** It cascades interface power coefficients and internal absorption through the layers.

### incoherent_stack_absorptance

**In plain words:** Tells you how much light a set of thick layers absorbs, with no interference fringes. You need it for plates and windows under broad-band light.

**Call:**

```text
def incoherent_stack_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    exit: float,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `incoherent_stack_absorptance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| exit | float | none | Index behind the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; share of incident power that the stack absorbs, with no unit; rounding is not clamped to [0, 1].

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The multiple-reflection series does not converge, or incident normal power is not positive. Reduce internal reflection or choose a propagating incident wave. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.incoherent_stack_absorptance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    1.0,
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.044953
```

**Method:** It cascades interface power coefficients and internal absorption through the layers.

### quarter_wave_thickness

**In plain words:** **In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Call:**

```text
def quarter_wave_thickness(
    index: float,
    wavelength: float,
    tangential_index: float,
) -> float: ...
```

Also available as `quarter_wave_thickness_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| index | float | none | Real refractive index. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| tangential_index | float | none | Ambient index times sin(angle). | Finite and >= 0. Must be < index for a propagating wave. |

**Result:** float; The thickness, in the same length unit as the wavelength.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A tangential index >= index gives no propagating quarter wave. Reduce the tangential index. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.quarter_wave_thickness(1.38, 550.0, 0.2)
print(f"{result:.6f}")
```

```text
100.700853
```

**Method:** It divides the wavelength by four times the normal index.

### bragg_reflectance

**In plain words:** **In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Call:**

```text
def bragg_reflectance(
    high: float,
    low: float,
    pairs: int,
    ambient: float,
    substrate: float,
) -> float: ...
```

Also available as `bragg_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| high | float | none | Index of the first layer in each mirror pair. | Finite and > 0. |
| low | float | none | Index of the second layer in each mirror pair. | Finite and > 0. |
| pairs | int | none | Number of high/low layer pairs. | Integer; 0 <= pairs <= 4294967295. |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| substrate | float | none | Index of the material under the layers. | Finite and > 0. |

**Result:** float; A number from 0 to 1.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.bragg_reflectance(2.1, 1.45, 6, 1.0, 1.5)
print(f"{result:.6f}")
```

```text
0.969170
```

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

### ideal_ar_index

**In plain words:** Tells you the film index that gives no reflection for a quarter-wave coating at normal incidence. You need it to choose a coating material.

**Call:**

```text
def ideal_ar_index(ambient: float, substrate: float) -> float: ...
```

Also available as `ideal_ar_index_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| substrate | float | none | Index of the material under the layers. | Finite and > 0. |

**Result:** float; ideal film refractive index, with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.ideal_ar_index(1.0, 1.5)
print(f"{result:.6f}")
```

```text
1.224745
```

**Method:** It takes the geometric mean of the ambient and substrate indices.

### quarter_wave_ar_reflectance

**In plain words:** Tells you how much light a quarter-wave coating reflects at normal incidence. You need it to check a coating material at its design wavelength.

**Call:**

```text
def quarter_wave_ar_reflectance(ambient: float, film: float, substrate: float) -> float: ...
```

Also available as `quarter_wave_ar_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| film | float | none | Film refractive index. | Finite and > 0. |
| substrate | float | none | Index of the material under the layers. | Finite and > 0. |

**Result:** float; reflected power fraction at the design wavelength, with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.quarter_wave_ar_reflectance(1.0, 1.38, 1.5)
print(f"{result:.6f}")
```

```text
0.014110
```

**Method:** It squares (ambient times substrate minus film squared) divided by (ambient times substrate plus film squared).

### v_coat_thicknesses

**In plain words:** Tells you the thicknesses of two clear layers that give no reflection at one wavelength. You need it to design a two-layer coating at normal incidence.

**Call:**

```text
def v_coat_thicknesses(
    ambient: float,
    outer: float,
    inner: float,
    substrate: float,
    wavelength: float,
) -> tuple[float, float]: ...
```

Also available as `v_coat_thicknesses_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| outer | float | none | Index next to the ambient. | Finite and > 0. |
| inner | float | none | Index next to the substrate. | Finite and > 0. |
| substrate | float | none | Index of the material under the layers. | Finite and > 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |

**Result:** tuple[float, float]; outer and inner thicknesses, in that order, in the wavelength unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): There is no solution with both phases in (0, pi/2]. Choose another pair of layer indices. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.v_coat_thicknesses(1.0, 2.2, 1.38, 4.0, 550.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('38.355938', '22.042934')
```

**Method:** It solves the two-layer zero-reflection equations with both phase thicknesses in (0, pi/2].

### bragg_bandwidth

**In plain words:** **In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Call:**

```text
def bragg_bandwidth(high: float, low: float) -> float: ...
```

Also available as `bragg_bandwidth_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| high | float | none | Index of the first layer in each mirror pair. | Finite and > 0. |
| low | float | none | Index of the second layer in each mirror pair. | Finite and > 0. |

**Result:** float; The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength). This fraction has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.bragg_bandwidth(2.1, 1.45)
print(f"{result:.6f}")
```

```text
0.234451
```

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

### stack_reflection

**In plain words:** **In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Call:**

```text
def stack_reflection(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
```

Also available as `stack_reflection_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** Complex; A complex number: the amplitude reflection coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_reflection(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.347284', '-0.070719')
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stack_transmission

**In plain words:** **In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Call:**

```text
def stack_transmission(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> Complex: ...
```

Also available as `stack_transmission_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** Complex; A complex number: the amplitude transmission coefficient. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_transmission(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('-0.309216', '0.668782')
```

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

### stack_reflectance

**In plain words:** **In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Call:**

```text
def stack_reflectance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `stack_reflectance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_reflectance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.125607
```

**Method:** It takes the square of the size of the stack reflection coefficient.

### stack_transmittance

**In plain words:** **In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Call:**

```text
def stack_transmittance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `stack_transmittance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_transmittance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.835691
```

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

### stack_absorptance

**In plain words:** **In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Call:**

```text
def stack_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> float: ...
```

Also available as `stack_absorptance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** float; A number from 0 to 1: one minus the reflectance minus the transmittance. This is a power fraction with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_absorptance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(f"{result:.6f}")
```

```text
0.038701
```

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

### stack_layer_absorptance

**In plain words:** Tells you what share of the incoming light one layer absorbs. You need it to find which layer heats up in a coating.

**Call:**

```text
def stack_layer_absorptance(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
) -> float: ...
```

Also available as `stack_layer_absorptance_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |
| layer | int | none | Position of the layer, starting at 0. | Integer; 0 <= layer < len(layers). |

**Result:** float; share of incident power absorbed in the selected layer, with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_layer_absorptance(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
    0,
)
print(f"{result:.6f}")
```

```text
0.038701
```

**Method:** It subtracts the normal energy flux at the bottom of the layer from the flux at its top.

### stack_layer_absorptances

**In plain words:** Tells you what share of the incoming light each layer absorbs. You need it to compare heating in all the layers of a coating.

**Call:**

```text
def stack_layer_absorptances(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> tuple[float, ...]: ...
```

Also available as `stack_layer_absorptances_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** tuple[float, ...]; one absorbed power fraction per layer, in input order; an empty stack gives an empty tuple.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_layer_absorptances(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.038701',)
```

**Method:** It calculates the difference of top and bottom energy flux for each layer.

### stack_flux_at

**In plain words:** Tells you how much light power flows forward at a point inside a layer. You need it to follow energy through a coating.

**Call:**

```text
def stack_flux_at(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
```

Also available as `stack_flux_at_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |
| layer | int | none | Position of the layer, starting at 0. | Integer; 0 <= layer < len(layers). |
| depth | float | length | Distance from the top of the selected layer. | Finite; 0 <= depth <= selected thickness. |

**Result:** float; net forward power fraction at the selected depth, with no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_flux_at(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
    0,
    50.0,
)
print(f"{result:.6f}")
```

```text
0.857084
```

**Method:** It calculates the net normal Poynting flux of the forward and backward waves divided by incident flux.

### stack_absorption_density

**In plain words:** Tells you how much light power a small part of a layer absorbs per unit depth. You need it to find where a coating heats up.

**Call:**

```text
def stack_absorption_density(
    polarization: _Pol,
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
    layer: int,
    depth: float,
) -> float: ...
```

Also available as `stack_absorption_density_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| polarization | _Pol | none | Direction of the light wave swing. | Polarization.S (0) or Polarization.P (1). |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |
| layer | int | none | Position of the layer, starting at 0. | Integer; 0 <= layer < len(layers). |
| depth | float | length | Distance from the top of the selected layer. | Finite; 0 <= depth <= selected thickness. |

**Result:** float; absorbed power fraction per length unit, for example per nanometre when thickness is in nanometres.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_absorption_density(
    tf.Polarization.S,
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
    0,
    50.0,
)
print(f"{result:.6f}")
```

```text
0.000367
```

**Method:** It takes minus the depth derivative of the net normal energy flux divided by incident flux.

### ellipsometric_angles

**In plain words:** **In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Call:**

```text
def ellipsometric_angles(r_p: _Z, r_s: _Z) -> tuple[float, float]: ...
```

Also available as `ellipsometric_angles_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| r_p | _Z | none | P amplitude reflection coefficient. | Finite real and imaginary parts. Must not be zero. |
| r_s | _Z | none | S amplitude reflection coefficient. | Finite real and imaginary parts. Must not be zero. |

**Result:** tuple[float, float]; Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi. Tuple order is (psi, delta).

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): A zero reflection coefficient has no phase. Supply two nonzero amplitudes. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.ellipsometric_angles(complex(0.2, 0.1), complex(-0.4, 0.05))
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.506445', '-2.553590')
```

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

### pseudo_dielectric

**In plain words:** **In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Call:**

```text
def pseudo_dielectric(r_p: _Z, r_s: _Z, ambient: float, angle: float) -> Complex: ...
```

Also available as `pseudo_dielectric_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| r_p | _Z | none | P amplitude reflection coefficient. | Finite real and imaginary parts. |
| r_s | _Z | none | S amplitude reflection coefficient. | Finite real and imaginary parts. Must not be zero. |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 < angle < pi/2. |

**Result:** Complex; A complex number: the pseudo dielectric function. The result has no unit.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): r_s = 0 or r_p / r_s = -1 makes the formula undefined. Supply a nonsingular measured pair. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.pseudo_dielectric(complex(0.2, 0.1), complex(-0.4, 0.05), 1.0, 0.3)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.093015', '0.048135')
```

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

### stack_ellipsometric_angles

**In plain words:** Tells you the ellipsometer angles of a stack of films. You need it to compare a layer model with a measurement.

**Call:**

```text
def stack_ellipsometric_angles(
    ambient: float,
    layers: Sequence[_L],
    substrate: _Z,
    wavelength: float,
    angle: float,
) -> tuple[float, float]: ...
```

Also available as `stack_ellipsometric_angles_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| layers | Sequence[_L] | index: none; thickness: length | Layers in order, starting at the ambient. | 0 to 64 layers; each index n > 0, k >= 0; thickness >= 0; all finite. |
| substrate | _Z | none | Complex index n + i k of the material under the layers. | Finite n > 0 and k >= 0. |
| wavelength | float | length | Vacuum wavelength. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 <= angle < pi/2. |

**Result:** tuple[float, float]; psi in [0, pi/2] and delta in [-pi, pi], in radians.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): The wave formula is singular or the incident normal power is not positive. Choose a nonsingular, propagating geometry. A zero P or S reflection amplitude has no phase. Choose a geometry with both amplitudes nonzero. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.stack_ellipsometric_angles(
    1.0,
    [tf.Layer(complex(1.8, 0.02), 100.0)],
    complex(1.5, 0.0),
    550.0,
    0.3,
)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.738527', '-3.130836')
```

**Method:** It calculates the P and S stack reflection amplitudes, then their size ratio and phase difference.

### rho_from_angles

**In plain words:** Tells you the complex ratio of P reflection to S reflection from ellipsometer angles. You need it to convert a measurement to wave values.

**Call:**

```text
def rho_from_angles(psi: float, delta: float) -> Complex: ...
```

Also available as `rho_from_angles_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | float | rad | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| delta | float | rad | P minus S phase angle. | Finite. |

**Result:** Complex; P/S amplitude ratio with no unit; `re` and `im` are its real and imaginary parts.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`):  A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.rho_from_angles(0.5, 1.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.295168', '0.459698')
```

**Method:** It calculates rho = tan(psi) times exp(i delta).

### ellipsometric_nsc

**In plain words:** Tells you three normalized values from ellipsometer angles. You need it to compare a model with an instrument that reports N, C and S.

**Call:**

```text
def ellipsometric_nsc(psi: float, delta: float) -> tuple[float, float, float]: ...
```

Also available as `ellipsometric_nsc_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | float | rad | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| delta | float | rad | P minus S phase angle. | Finite. |

**Result:** tuple[float, float, float]; N, C and S in that order, with no unit; some instruments use the opposite sign for S.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. No other mathematical error is reported.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.ellipsometric_nsc(0.5, 1.0)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.540302', '0.454649', '0.708073')
```

**Method:** It calculates (cos(2 psi), sin(2 psi) cos(delta), sin(2 psi) sin(delta)).

### pseudo_dielectric_from_angles

**In plain words:** Tells you the material property that a bare surface would have for measured ellipsometer angles. You need it for a quick check of a sample.

**Call:**

```text
def pseudo_dielectric_from_angles(
    psi: float,
    delta: float,
    ambient: float,
    angle: float,
) -> Complex: ...
```

Also available as `pseudo_dielectric_from_angles_f32` with the same inputs and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| psi | float | rad | Ellipsometer size-ratio angle. | Finite; 0 <= psi < pi/2. |
| delta | float | rad | P minus S phase angle. | Finite. |
| ambient | float | none | Index in front of the layers. | Finite and > 0. |
| angle | float | rad | Incidence angle from the surface normal. | Finite; 0 < angle < pi/2. |

**Result:** Complex; pseudo dielectric function with no unit; `re` and `im` are its real and imaginary parts.

**Errors:** `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input. `NoValueError` (`ArithmeticError`): rho = -1 makes the formula undefined. Supply angles with a nonsingular ratio. A result may also exceed the chosen number range. Use less extreme inputs or the default double precision.

**Example:**

```python
import pyrmaththinfilm as tf

result = tf.pseudo_dielectric_from_angles(0.5, 1.0, 1.0, 0.3)
print(tuple(f"{value:.6f}" for value in result))
```

```text
('0.086505', '-0.003022')
```

**Method:** It converts the angles to rho, then inverts the two-phase ellipsometry formula.

## Errors

A failed calculation raises a subclass of `ThinfilmError` (`Exception`).

| Exception | Built-in base | Cause and correction |
|---|---|---|
| `InvalidInputError` | `ValueError` | An input is outside its limits. Correct the named input. |
| `NoValueError` | `ArithmeticError` | Valid inputs give no defined finite result. Change the geometry or number range. |
| `NullPointerError` | `ValueError` | An internal call is invalid. Report the call through Help. |
| `PanicError` | `RuntimeError` | An internal calculation failed. Report the call through Help. |
| `UnknownError` | `RuntimeError` | An internal failure is not recognized. Report the call through Help. |
| `LibraryNotFoundError` | `OSError` | A required package component is missing at import. Reinstall a wheel for your platform. |
| `TypeError` | `Exception` | An argument has the wrong type, or an argument is missing. Correct the call. |
| `ValueError` | `Exception` | A sequence has the wrong shape. Use three values for a colour triple. |
| `OverflowError` | `ArithmeticError` | A Python integer cannot fit the required integer type. Use the limits in the input table. |

Catch the specific error that you can correct. This program shows input error details.

```python
import pyrmaththinfilm as thinfilm

try:
    thinfilm.quarter_wave_thickness(-1.0, 550.0, 0.0)
except thinfilm.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(error.position)
```

```text
invalid_input
index
must be greater than 0
0
```

`status` is the numeric error code. `kind` is its numeric category.
`kind_name` is the category name. `name` identifies the input.
`reason` explains the failure. `position` is the argument position, starting at 0, or `None`.
`expected` and `found` give counts when available.
`index` identifies a bad element when available.
`expected_value` and `found_value` give numeric limits or values when available.
An optional detail is `None` when the error does not supply it.

## Number types

Real inputs accept Python `int` and `float`.
Complex inputs accept Python `complex` or `Complex`.
A layer is a `Layer` or an `(index, thickness)` pair.
A stack has at most 64 layers, starting at the ambient side.
Real results and record fields are Python `float` values.
Complex results are `Complex` records. Use `complex(result)` to convert one.
Result records and tuples can be unpacked in field order.
Colour triples accept sequences with exactly three values.

The default functions use double precision (64 bits).
The `_f32` forms round inputs and calculations to single precision (32 bits).
Both forms return Python floats. Single precision has less range and fewer significant digits.
Use consistent length units for every thickness, depth, roughness and wavelength in a call.
Indices and power fractions have no unit. All angles use radians.
The time convention is exp(-i omega t). A passive index is n + i k, with k >= 0.
At normal incidence, the P reflection coefficient is minus the S coefficient.

## Accuracy

The test suite compares results with the mpmath library at 60 digits.
It also compares with independent NumPy double-precision formulas.
It checks properties, for example R + T = 1 for lossless layers.
The [validation report](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/validation-report.json)
covers the original 30 functions in both precisions.
Its largest measured error is 46.499 for double precision and 28.494 for single precision.
These numbers count machine rounding units multiplied by an input-sensitivity scale.
That scale includes the result size and how much each input can change it.
They are not percentages or absolute errors.
The largest values occur in film transmittance; their allowed limits are 256 and 128.
A rounding unit is 2^-52 for double precision and 2^-23 for single precision.
Each comparison has its own limit. These measurements do not give one error bound for every input.

## Release notes

### 0.1.1 — 2026-12-10

- First PyPI release of `pyrmaththinfilm`.
- Functions have double-precision and `_f32` single-precision forms.

See the [full release notes](https://github.com/ricemath/ricemath-thinfilm/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the
[issues page](https://github.com/ricemath/ricemath-thinfilm/issues).
See the [Python technical guide](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/python.md)
for setup details and advanced use.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
