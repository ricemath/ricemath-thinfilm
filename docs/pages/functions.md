# ricemath-thinfilm

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

## In plain words

Many things have a very thin coating: camera lenses, eyeglasses, solar panels and mirrors. This library calculates how [light](https://en.wikipedia.org/wiki/Light) bounces inside such a coating, and so how much light the coating reflects, lets through and absorbs.

**What you can do with it:**
- Find how much light one coating reflects: [film_reflectance](#film_reflectance).
- Do the same for a stack of many layers, and find the part that goes through and the part that the layers absorb: [stack_reflectance](#stack_reflectance), [stack_transmittance](#stack_transmittance) and [stack_absorptance](#stack_absorptance).
- Find the loss at one glass surface, at any angle and for both polarizations: [interface_reflectance](#interface_reflectance).
- Find how a thick window or wafer reflects and passes light, with no fringes: [slab_reflectance](#slab_reflectance) and [slab_transmittance](#slab_transmittance).
- Start a coating design: the layer thickness from [quarter_wave_thickness](#quarter_wave_thickness), and the strength of a mirror from [bragg_reflectance](#bragg_reflectance).
- Find the special angles of a boundary: [brewster_angle](#brewster_angle), [critical_angle](#critical_angle) and [refraction_angle](#refraction_angle).
- Turn a reflection spectrum into a colour: [tristimulus](#tristimulus), then [cielab](#cielab).
- Compare a calculation with an ellipsometer measurement: [ellipsometric_angles](#ellipsometric_angles).

**Who uses it:**
- Optical engineers, who design anti-reflection coatings for lenses and eyeglasses so that less light is lost.
- Laser and instrument makers, who choose the layer pairs of a mirror that reflects one colour of light.
- Solar-cell designers, who cut the share of sunlight that bounces off the surface.
- Semiconductor and materials scientists, who read the thickness of a film on a wafer from an ellipsometer measurement.
- Colour scientists, who predict what colour a thin film has to the eye.

**Main topics:**
- [Thin-film optics](https://en.wikipedia.org/wiki/Thin-film_optics): how a layer a few hundred nanometres thick changes the light that hits it.
- [Thin-film interference](https://en.wikipedia.org/wiki/Thin-film_interference): the light that bounces from the top and from the bottom of a film adds up or cancels out.
- [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations): the reflection and the transmission at one flat boundary between two materials.
- [Anti-reflective coating](https://en.wikipedia.org/wiki/Anti-reflective_coating): a layer that makes a surface reflect less light.
- [Distributed Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector): a stack of layer pairs that works as a mirror for one colour.
- [Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)): the direction in which the light wave swings. The library handles S and P light.
- [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law), [Brewster's angle](https://en.wikipedia.org/wiki/Brewster%27s_angle) and [total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection): how light bends or stops at a boundary.
- [Ellipsometry](https://en.wikipedia.org/wiki/Ellipsometry): a measurement of a film from the change in polarization of reflected light.
- [CIE 1931 colour space](https://en.wikipedia.org/wiki/CIE_1931_color_space) and [CIELAB](https://en.wikipedia.org/wiki/CIELAB_color_space): standard ways to write a colour as numbers.

**A small example.** A lens is made of glass with <abbr title="the number that tells how much a material slows light; air is about 1">refractive index</abbr> 1.52. Bare glass reflects 0.0426 of the light at normal incidence (about 4 percent). You put on a film of index 1.38 and thickness 99.6 nm, and you shine green light of wavelength 550 nm on it:

```rust
use ricemath_thinfilm::{Complex, Error, Layer, Polarization, film_reflectance};

fn main() -> Result<(), Error> {
    let reflectance = film_reflectance(
        Polarization::S,
        1.0_f64,                                // light comes from air
        Layer::new(Complex::real(1.38), 99.6),  // film: index and thickness in nm
        Complex::real(1.52),                    // glass
        550.0,                                  // wavelength in nm
        0.0,                                    // straight in (angle in radians)
    )?;
    println!("Reflectance: {reflectance:.4}");
    Ok(())
}
```

```text
Reflectance: 0.0126
```

The film cuts the reflection from 0.0426 to 0.0126.

![A light ray hits a thin film on glass. One part reflects at the top of the film and one part reflects at the bottom. The two parts add up or cancel out.](../images/coating-interference.svg)

*Illustration, not to scale.* Wave 1 and wave 2 meet again above the film. The thickness of the film sets whether they add up or cancel out. That is why a film of the right thickness can cut the reflection.

## Words to know

- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** a number that tells how much a material slows light. Air is about 1. Glass is about 1.5.
- **[Complex index](https://en.wikipedia.org/wiki/Refractive_index#Complex_refractive_index) (n + i k):** the refractive index for a material that absorbs light. The part n slows the light. The part k says how much the material absorbs. The library uses the time factor `exp(-i omega t)` and k of 0 or more. Here i is the imaginary unit of a [complex number](https://en.wikipedia.org/wiki/Complex_number).
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance between two peaks of a light wave. It sets the colour. Visible light is about 400 to 700 nanometres.
- **[Angle of incidence](https://en.wikipedia.org/wiki/Angle_of_incidence_(optics)):** the angle between the light ray and the normal. The normal is the line at a right angle to the surface. This library uses [radians](https://en.wikipedia.org/wiki/Radian).
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit of angle. 180 degrees is pi radians (about 3.14159).
- **[Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)) (S and P):** the way the light wave swings. S light swings across the plane of the ray and the normal. P light swings in that plane.
- **[Reflectance](https://en.wikipedia.org/wiki/Reflectance):** the share of the light power that bounces back. It is a number from 0 to 1.
- **[Transmittance](https://en.wikipedia.org/wiki/Transmittance):** the share of the light power that goes through. It is a number from 0 to 1.
- **[Absorptance](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)):** the share of the light power that the material takes in. It is a number from 0 to 1.
- **Amplitude coefficient:** the size and phase of a light wave, as a [complex number](https://en.wikipedia.org/wiki/Complex_number). Its squared size is the power share.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(waves)):** the position in the wave cycle. It decides if two waves add up or cancel out.
- **[Interference](https://en.wikipedia.org/wiki/Wave_interference):** what happens when two waves meet. They add up or cancel out, depending on their phase.
- **[Substrate](https://en.wikipedia.org/wiki/Substrate_(materials_science)):** the thick material that holds the coating, for example a glass plate.
- **Ambient:** the medium in front of the coating, often air.
- **Tangential index:** the ambient index times the sine of the angle of incidence. It is the same in every layer of a stack (see [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law)). The library function inputs call it `tangential_index`.
- **Normal index:** the index of a layer times the cosine of the ray angle inside it. See [normal_index](#normal_index).
- **[Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations):** the formulas for the reflection and the transmission at one flat boundary.
- **[Airy formula](https://en.wikipedia.org/wiki/Thin-film_interference):** the formula that adds all the bounces of light inside one layer.
- **[Coherent and incoherent](https://en.wikipedia.org/wiki/Coherence_(physics)):** coherent light waves keep their phase, so they make fringes. For incoherent light, in a thick layer, you add the power and not the waves.
- **[Total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection):** all the light stays inside a dense material at a steep angle.
- **[Brewster angle](https://en.wikipedia.org/wiki/Brewster%27s_angle):** the angle where P light does not reflect.
- **[Quarter-wave layer](https://en.wikipedia.org/wiki/Optical_coating):** a layer that is one quarter of a wavelength thick. A stack of them is a [Bragg mirror](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector).
- **[Ellipsometry](https://en.wikipedia.org/wiki/Ellipsometry):** a measurement of a film from the change in polarization of reflected light. It gives the angles psi and delta.
- **[Dielectric function](https://en.wikipedia.org/wiki/Permittivity):** a material property that tells how the material answers to the electric field of light. It is a complex number for a material that absorbs.
- **[CIE colour values](https://en.wikipedia.org/wiki/CIE_1931_color_space) (XYZ):** three standard numbers for a colour, from the International Commission on Illumination.
- **[CIELAB](https://en.wikipedia.org/wiki/CIELAB_color_space):** a colour system in which the distance between two colours is close to what the eye sees.
- **<abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">Accuracy unit (eps-scale)</abbr>:** the unit of the error numbers in the More detail text. The tests compare each function with a high-precision reference. See the Accuracy section of the [README](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md).

Each function takes real numbers of type `f32` or `f64`. The result is `Ok(value)`, or an error when an input is out of range or the result has no value.

## How the parts fit together

- **Start with the layers.** A layer has a <abbr title="the refractive index, with a part k for absorption">complex index</abbr> and a thickness. Use one length unit for every thickness and for the wavelength. Give angles in radians.
- **One boundary:** [normal_index](#normal_index) gives the forward wave in each material. [fresnel_reflection](#fresnel_reflection) and [fresnel_transmission](#fresnel_transmission) give the waves at the boundary. [interface_reflectance](#interface_reflectance) and [interface_transmittance](#interface_transmittance) give the power shares.
- **One film:** [film_reflection](#film_reflection) and [film_transmission](#film_transmission) give the waves. [film_reflectance](#film_reflectance) and [film_transmittance](#film_transmittance) give the power shares. For more than one layer, use the stack functions, which give the same values for one layer.
- **Many layers:** [stack_reflection](#stack_reflection) and [stack_transmission](#stack_transmission) give the waves. [stack_reflectance](#stack_reflectance), [stack_transmittance](#stack_transmittance) and [stack_absorptance](#stack_absorptance) give the power shares. The three add up to 1.
- **A thick plate:** use [slab_reflectance](#slab_reflectance) and [slab_transmittance](#slab_transmittance) and not the film functions. They add power and show no fringes. [internal_transmittance](#internal_transmittance), [cascade_reflectance](#cascade_reflectance) and [cascade_transmittance](#cascade_transmittance) are the steps inside them.
- **Design:** [quarter_wave_thickness](#quarter_wave_thickness) gives a first thickness. [bragg_reflectance](#bragg_reflectance) and [bragg_bandwidth](#bragg_bandwidth) size a mirror. Then check the design with the stack functions.
- **Colour:** call a stack function at many wavelengths. Pass the spectrum to [tristimulus](#tristimulus). Then use [chromaticity](#chromaticity) or [cielab](#cielab). The batch functions ([chromaticity_batch](#chromaticity_batch), [delta_e76_batch](#delta_e76_batch), [ideal_ar_index_batch](#ideal_ar_index_batch)) do the same for lists.
- **Ellipsometry:** take two stack reflection waves (S and P), then call [ellipsometric_angles](#ellipsometric_angles) or [pseudo_dielectric](#pseudo_dielectric).
- **Angles:** [brewster_angle](#brewster_angle), [critical_angle](#critical_angle) and [refraction_angle](#refraction_angle) stand alone.

**Number types.** Each function `name` takes `f64`; for example, `brewster_angle(1.0_f64, 1.5)` gives about `0.9828` radians. `name_f32` takes `f32` and rounds one time; `quarter_wave_thickness(1.5_f32, 600.0, 0.0)` gives `100.0_f32` nm. `name_u` takes measured numbers (a value with its standard deviation); `brewster_angle_u(Measured::new(1.0_f64, 0.01), Measured::new(1.5, 0.01))?` returns an angle with its standard deviation. `name_ratio` takes integers and exact ratios; `quarter_wave_ar_reflectance_ratio(1, (3, 2), 4)` gives the exact ratio `0/1`. A ratio result is exact when the function has a formula using only `+`, `-`, `*`, `/` and whole powers; other ratio forms return the plain function's `f64` result after one rounding. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of which form each function has.

- `brewster_angle(1.0_f64, 2.0)` gives `Ok(1.1071487177940904)`.
- `brewster_angle(1.0_f32, 2.0)` gives `Ok(1.1071488)`.
- `brewster_angle_u` with measured `1.0 +/- 0.001` and `2.0 +/- 0.001` gives `1.107149 +/- 0.000447`.
- `brewster_angle_ratio(1_i32, 2_i32)` gives `Ok(1.1071487177940904)`.
- `quarter_wave_ar_reflectance_ratio(1_i32, 2_i64, 4_u64)` gives `Ok(Fraction { num: 0, den: 1 })`, which is exact.

![A map of the function groups: angles, one boundary, one film, many layers, thick plates, quarter-wave design, colour and ellipsometry, with arrows for the usual order of calls.](../images/call-map.svg)

The next drawing shows what the angle functions work out at one boundary.

![Left: a light ray bends toward the normal when it goes from air into glass. Right: inside glass, a ray at the critical angle runs along the surface, and a steeper ray is fully reflected.](../images/boundary-angles.svg)

## Angles

These functions find the angles of a light ray at one boundary between two clear materials.

### brewster_angle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the arctangent of the ratio of the two indices.

**More detail:** At the Brewster angle, P light has no reflection at a boundary between two clear materials. The angle is the arctangent of the index of the second material divided by the index of the first: `atan(transmitted / incident)`. For air (1.0) to glass (1.5) it is 0.9828 radians, about 56.3 degrees. The formula is for materials that do not absorb. For absorbing materials, use the complex Fresnel functions. Accuracy: the largest `f64` error in the tests is 0.361 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Brewster's angle](https://en.wikipedia.org/wiki/Brewster%27s_angle)).

**With uncertainty:** Rust has `brewster_angle_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here an input within 2 std_dev of the edge of its range. No output is unavailable.

**How it fits:** Use [critical_angle](#critical_angle) for the start of total internal reflection instead. Use [refraction_angle](#refraction_angle) to find where the transmitted ray goes at the same boundary.

**Sources:** method in `docs/methods/angles.md#brewster_angle`; Principles of Optics (not read; the entry names the work only).

### critical_angle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

**Method:** It takes the arcsine of the ratio of the two indices, in a form that stays exact near 90 degrees.

**More detail:** Light that goes from a dense material to a less dense material is reflected in full when its angle is larger than the critical angle. The angle is the arcsine of the index ratio: `asin(transmitted / incident)`. For glass (1.5) to air (1.0) it is 0.7297 radians, about 41.8 degrees. The code writes the formula with `atan2` so that it stays accurate when the angle is close to 90 degrees. Accuracy: the largest `f64` error in the tests is 0.169 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Total internal reflection](https://en.wikipedia.org/wiki/Total_internal_reflection)).

**With uncertainty:** Rust has `critical_angle_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here transmitted within 2 std_dev of incident (the slope grows without limit there). No output is unavailable. At transmitted equal to or above incident the call is an error, as in the plain call.

**How it fits:** Below this angle, [refraction_angle](#refraction_angle) gives the direction of the bent ray. Above it, [refraction_angle](#refraction_angle) fails because the ray is totally reflected. Use [brewster_angle](#brewster_angle) for the angle where P light does not reflect.

**Sources:** method in `docs/methods/angles.md#critical_angle`; Principles of Optics (not read; the entry names the work only).

### refraction_angle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

**Method:** It uses Snell's law, which links the two angles and the two indices.

**More detail:** A light ray bends when it crosses a boundary between two materials. Snell's law links the angles and the two indices: `n1 sin(angle1) = n2 sin(angle2)`. For air to glass (1.5) at 30 degrees (pi/6 radians), the bent ray is at 0.3398 radians, about 19.5 degrees, from the normal. When the light goes into a less dense material at a steep angle, no bent ray exists and the function reports it as an error. Accuracy: the largest `f64` error in the tests is 0.226 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Snell's law](https://en.wikipedia.org/wiki/Snell%27s_law)).

**With uncertainty:** Rust has `refraction_angle_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here incident times sin(angle) within 2 std_dev of transmitted (the angle of total reflection). No output is unavailable. Past that point the call is an error, as in the plain call.

**How it fits:** Call [critical_angle](#critical_angle) first if you want to know where the bending stops. In a stack, the tangential index `n sin(angle)` stays the same in every layer, and the stack functions use it for you.

**Sources:** method in `docs/methods/angles.md#refraction_angle`; Principles of Optics (not read; the entry names the work only).

## Colour

These functions turn a spectrum (how much light the film reflects at each wavelength) into colour values. The library holds no colour tables. You give the tables.

### tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `y_weights`: the same for Y.
- `z_weights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

**Method:** It sums the spectrum times each weight list and scales the sums so that a perfect reflector has Y = 100.

**More detail:** The eye has three kinds of colour sensors. The three numbers X, Y and Z say how strongly a spectrum excites them. The function multiplies the spectrum by each weight list, adds the products, and scales the sums so that a perfect reflector gives Y = 100. The library has no colour tables: each weight is the colour-matching value times the light source times the wavelength step, and you supply it. A test case uses one sample with the spectrum 1 and the weights 2, 4 and 1; it gives X = 50, Y = 100 and Z = 25. Accuracy: the largest `f64` error in the tests is 0.649 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [CIE 1931 color space](https://en.wikipedia.org/wiki/CIE_1931_color_space)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** Make the spectrum with [stack_reflectance](#stack_reflectance) or [film_reflectance](#film_reflectance) at many wavelengths. Then pass the result to [chromaticity](#chromaticity) for the colour apart from brightness, or to [cielab](#cielab) for a perceptual colour.

**Sources:** method in `docs/methods/color.md#tristimulus`; CIE Fundamentals for Color Measurements (read by the author of the specification).

### chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

**Method:** It divides X and Y by the sum X + Y + Z.

**More detail:** Chromaticity is the colour of a light apart from its brightness. The function divides X and Y by the sum X + Y + Z, so the result is `[x, y]` and Z is implied. For `[3, 1, 0]` the result is x = 0.75 and y = 0.25. Black (`[0, 0, 0]`) has no chromaticity, because the sum is 0. Accuracy: the largest `f64` error in the tests is 0.337 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Chromaticity](https://en.wikipedia.org/wiki/Chromaticity)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** Take the XYZ values from [tristimulus](#tristimulus). Use [cielab](#cielab) when you also need lightness and a reference white. Use [chromaticity_batch](#chromaticity_batch) for a long list of colours.

**Sources:** method in `docs/methods/color.md#chromaticity`; CIE Fundamentals for Color Measurements (read by the author of the specification).

### cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

**Method:** It applies the CIE cube-root formula to each value divided by the white value.

**More detail:** CIELAB describes a colour with three numbers: L* is the lightness from 0 to 100, a* runs from green to red and b* runs from blue to yellow. The function divides each of X, Y and Z by the white value, applies the CIE cube-root formula (with a straight-line part for very dark colours), and combines the results. The sample and the white must use the same scale: [tristimulus](#tristimulus) puts a perfect reflector at Y = 100. A sample equal to the white gives `[100, 0, 0]`. Accuracy: the largest `f64` error in the tests is 0.259 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [CIELAB color space](https://en.wikipedia.org/wiki/CIELAB_color_space)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** Take the XYZ values from [tristimulus](#tristimulus). To compare two colours, use `delta_e76` on two CIELAB results. Use [chromaticity](#chromaticity) when you do not need a reference white.

**Sources:** method in `docs/methods/color.md#cielab`; Digital Color Imaging (read by the author of the specification); CSS Color Module Level 4 (read by the author of the specification).

## Batch

These functions run one scalar function for many inputs in one call. Each result has the same bits as the scalar function. A wrong length gives a length error and nothing is written. These functions are in the Rust library only.

### chromaticity_batch

**In plain words:** Does `chromaticity` for a list of colours in one call. You need it to place many colours on a chart.

**Inputs:**
- `xyz`: a list of `[X, Y, Z]`. Finite numbers.
- `out`: a list of the same length for the results.

**Result:** One result for each colour. A bad colour gives its own error.

**It fails when:** The two lists have different lengths.

**Method:** It runs `chromaticity` on each colour, in chunks of at most 64.

**More detail:** A batch function gives the same bits as the scalar function for each element, so you may switch between them. A bad element gets its own error in the output list, and the other elements still get their results. The input is cut into chunks of at most 64 elements. Nothing is allocated, and the library uses no heap memory (read more: [Chromaticity](https://en.wikipedia.org/wiki/Chromaticity)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** This is the list form of [chromaticity](#chromaticity). Use it after [tristimulus](#tristimulus) has given many XYZ triples.

**Sources:** same method as `chromaticity`.

### delta_e76_batch

**In plain words:** Does `delta_e76` for lists of colour pairs in one call. You need it to compare many colours with a target.

**Inputs:**
- `lab1`: a list of `[L*, a*, b*]`. Finite numbers.
- `lab2`: a list of the same length.
- `out`: a list of the same length for the results.

**Result:** One distance for each pair. A bad pair gives its own error.

**It fails when:** The three lists have different lengths.

**Method:** It runs `delta_e76` on each pair, in chunks of at most 64.

**More detail:** Each result is the CIE 1976 colour difference `Delta E*ab`: the straight-line distance between two CIELAB colours. Two equal colours give 0. A bad pair gets its own error in the output list. The function works in chunks of at most 64 pairs and allocates nothing (read more: [Color difference](https://en.wikipedia.org/wiki/Color_difference)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** This is the list form of `delta_e76`. Make the CIELAB colours with [cielab](#cielab).

**Sources:** same method as `delta_e76`.

### ideal_ar_index_batch

**In plain words:** Does `ideal_ar_index` for lists of media in one call. You need it to size coatings for many glasses.

**Inputs:**
- `ambient`: a list of indices. Finite numbers greater than 0.
- `substrate`: a list of the same length.
- `out`: a list of the same length for the results.

**Result:** One index for each pair. A bad pair gives its own error.

**It fails when:** The three lists have different lengths.

**Method:** It runs `ideal_ar_index` on each pair, in chunks of at most 64.

**More detail:** For one pair, the ideal index of a single-layer anti-reflection film is the square root of the ambient index times the square root of the substrate index. For air (1.0) on a substrate of 4.0 this is 2.0. A film of this index and a quarter-wave thickness does not reflect at its design wavelength. A bad pair gets its own error in the output list (read more: [Anti-reflective coating](https://en.wikipedia.org/wiki/Anti-reflective_coating)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** This is the list form of `ideal_ar_index`. Use [quarter_wave_thickness](#quarter_wave_thickness) to find how thick the film must be.

**Sources:** same method as `ideal_ar_index`.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use. You need it to know if a faster kernel is on.

**Inputs:** None.

**Result:** The text `scalar`.

**It fails when:** It does not fail.

**Method:** It returns the name of the kernel.

**More detail:** The kernel is the inner loop that the batch functions run on each chunk. Its name tells you which version of the loop is on. In this build the name is `scalar`: the loop works on one element at a time. The function never fails (read more: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** It does not change any result, because every batch function gives the bits of its scalar function. Use it in a test or a log to record which loop ran. The batch functions are [chromaticity_batch](#chromaticity_batch), [delta_e76_batch](#delta_e76_batch) and [ideal_ar_index_batch](#ideal_ar_index_batch).

**Sources:** method in `docs/methods/batch_kernel.md#batch_kernel`.

## Ellipsometry

Ellipsometry measures a film by the change in polarization of the light that it reflects. These functions link the measured angles to the reflection values.

### ellipsometric_angles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

**Method:** It takes the size ratio and the phase difference of `r_p` and `r_s`.

**More detail:** An ellipsometer sends polarized light at a sample and measures how the reflection changes. The ratio `rho = r_p / r_s` equals `tan(psi) e^(i delta)`. So psi is the arctangent of the size ratio, and delta is the phase difference. The angle psi is from 0 to pi/2 and delta is from -pi to pi. The code uses `atan2` of the sizes, so a very small coefficient (for example 1e-160 in `f64`) does not lose psi. Accuracy: the largest `f64` error in the tests is 0.276 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Ellipsometry](https://en.wikipedia.org/wiki/Ellipsometry)).

**With uncertainty:** Rust has `ellipsometric_angles_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the phase of r_p times the conjugate of r_s within 2 std_dev of the negative real axis. Delta is unavailable there, because it jumps by 2 pi. Psi is normal. Use a circular mean for delta near that place.

**How it fits:** Make `r_p` and `r_s` with [stack_reflection](#stack_reflection) or [fresnel_reflection](#fresnel_reflection). Compare the result with the angles of a real measurement. Use [pseudo_dielectric](#pseudo_dielectric) to turn the same pair into one material property.

**Sources:** method in `docs/methods/ellipsometry.md#ellipsometric_angles`; Ellipsometry and Polarized Light (not read; the entry names the work only).

### pseudo_dielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

**Method:** It inverts the two-phase ellipsometry formula for one bare substrate.

**More detail:** The pseudo dielectric function is the permittivity that one bare, flat material would need to give the measured ratio `rho = r_p / r_s`. The formula is `ambient^2 sin^2(angle) (1 + tan^2(angle) ((1 - rho) / (1 + rho))^2)`. For a real bare surface it is the true value. For a film on a substrate it is only an effective value, which is a quick check and not a full fit. Accuracy: the largest `f64` error in the tests is 0.215 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Permittivity](https://en.wikipedia.org/wiki/Permittivity)).

**With uncertainty:** Rust has `pseudo_dielectric_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here r_s near 0, or r_p/r_s near -1. No output is unavailable at a corner. At these two points the call is an error, as in the plain call.

**How it fits:** Get `r_p` and `r_s` from a measurement, or from [stack_reflection](#stack_reflection) for a test. Use [ellipsometric_angles](#ellipsometric_angles) to see the same pair as psi and delta.

**Sources:** method in `docs/methods/ellipsometry.md#pseudo_dielectric`; Ellipsometry and Polarized Light (not read; the entry names the work only).

## Single film

These functions work on one layer on a substrate. They use the Airy formula, which adds all the light that bounces inside the layer.

### film_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the reflections inside the film with the Airy formula.

**More detail:** The wave that the film reflects is the sum of many parts: the part that bounces off the top, and the parts that go in and out of the film several times. The Airy formula sums them all: `r = (r01 + r12 e^(2 i beta)) / (1 + r01 r12 e^(2 i beta))`. Here `r01` and `r12` are the Fresnel coefficients of the two boundaries, and `beta = 2 pi d q / wavelength` is the phase that the wave gains in the film. The result keeps both size and phase, so you may combine it with other waves. Accuracy: the largest `f64` error in the tests is 1.005 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Thin-film interference](https://en.wikipedia.org/wiki/Thin-film_interference)).

**With uncertainty:** Rust has `film_reflection_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** The square of its size is [film_reflectance](#film_reflectance). For more than one layer, use [stack_reflection](#stack_reflection), which gives the same value for one layer. The two boundary coefficients come from [fresnel_reflection](#fresnel_reflection).

**Sources:** method in `docs/methods/film.md#film_reflection`; Principles of Optics (not read; the entry names the work only).

### film_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the transmitted waves inside the film with the Airy formula.

**More detail:** The wave that goes through the film is the sum of the part that goes straight through and the parts that bounce inside first. The Airy formula sums them: `t = t01 t12 e^(i beta) / (1 + r01 r12 e^(2 i beta))`. The result is the amplitude (size and phase) of the wave in the substrate. It is not a power share. Accuracy: the largest `f64` error in the tests is 1.250 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Thin-film interference](https://en.wikipedia.org/wiki/Thin-film_interference)).

**With uncertainty:** Rust has `film_transmission_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** The power share is [film_transmittance](#film_transmittance). For more than one layer, use [stack_transmission](#stack_transmission). The reflected wave of the same film is [film_reflection](#film_reflection).

**Sources:** method in `docs/methods/film.md#film_transmission`; Principles of Optics (not read; the entry names the work only).

### film_reflectance

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that is reflected.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the square of the size of the Airy reflection coefficient.

**More detail:** Reflectance is the share of the light power that comes back. The function takes the square of the size of the Airy reflection coefficient: `R = |r|^2`. A film whose index and thickness are right can make R almost 0, which is how an anti-reflection coating works. In the README example, a film of index 1.38 and thickness 99.6 nm on glass of index 1.52 gives 0.0126 at 550 nm. Bare glass of the same index gives 0.0426. Accuracy: the largest `f64` error in the tests is 2.000 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Anti-reflective coating](https://en.wikipedia.org/wiki/Anti-reflective_coating)).

**With uncertainty:** Rust has `film_reflectance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** This is [film_reflection](#film_reflection) squared in size. For a coating with more than one layer, use [stack_reflectance](#stack_reflectance). Use [quarter_wave_thickness](#quarter_wave_thickness) to find a good first thickness.

**Sources:** method in `docs/methods/film.md#film_reflectance`; Principles of Optics (not read; the entry names the work only).

### film_transmittance

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that goes through.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the Airy transmission coefficient, with the correction for the two media.

**More detail:** Transmittance is the share of the light power that goes through into the substrate. The function takes the square of the size of the Airy transmission coefficient and corrects it for the two media: `T = |t|^2 f_s / f_0`, where f is the energy flux factor of each medium. For a film and a substrate that do not absorb, R + T = 1. For an absorbing film, some power is lost as heat. Accuracy: the largest `f64` error in the tests is 46.499 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 256 (read more: [Transmittance](https://en.wikipedia.org/wiki/Transmittance)).

**With uncertainty:** Rust has `film_transmittance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** This is [film_transmission](#film_transmission) as a power share. For many layers, use [stack_transmittance](#stack_transmittance). Check the balance with [stack_absorptance](#stack_absorptance).

**Sources:** method in `docs/methods/film.md#film_transmittance`; Principles of Optics (not read; the entry names the work only).

## Multilayer stack

These functions work on any number of layers between the ambient and a substrate.

### stack_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

**More detail:** A stack is any number of layers between the ambient and a substrate. The first layer in the list is next to the ambient. The function starts at the substrate and adds one layer at a time, with the same Airy step that [film_reflection](#film_reflection) uses. This form stays stable for a thick absorbing layer, where the textbook matrix form can overflow. An empty list is a bare surface. Accuracy: the largest `f64` error in the tests is 1.673 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Transfer-matrix method (optics)](https://en.wikipedia.org/wiki/Transfer-matrix_method_(optics))).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** The square of its size is [stack_reflectance](#stack_reflectance). For one layer, [film_reflection](#film_reflection) gives the same result. Call [stack_transmission](#stack_transmission) for the wave that goes through.

**Sources:** method in `docs/methods/stack.md#stack_reflection`; Principles of Optics (not read; the entry names the work only).

### stack_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It works from the substrate up, one layer at a time (the Airy recursion).

**More detail:** The function works from the substrate up, one layer at a time, and tracks both the reflected and the transmitted wave. The result is the amplitude (size and phase) of the wave in the substrate. An empty list of layers gives the transmission of the bare boundary. Accuracy: the largest `f64` error in the tests is 2.866 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Transfer-matrix method (optics)](https://en.wikipedia.org/wiki/Transfer-matrix_method_(optics))).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** The power share is [stack_transmittance](#stack_transmittance). The reflected wave is [stack_reflection](#stack_reflection). For one layer, [film_transmission](#film_transmission) gives the same result.

**Sources:** method in `docs/methods/stack.md#stack_transmission`; Principles of Optics (not read; the entry names the work only).

### stack_reflectance

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the square of the size of the stack reflection coefficient.

**More detail:** This is the number that you use most to judge a coating. It is the share of the light power that the whole stack reflects, from 0 to 1. The function takes the square of the size of [stack_reflection](#stack_reflection). Change the layer thicknesses, the indices or the wavelength, and call it again, to see how the reflection moves. Accuracy: the largest `f64` error in the tests is 2.000 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Optical coating](https://en.wikipedia.org/wiki/Optical_coating)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** For one layer, [film_reflectance](#film_reflectance) gives the same value. The rest of the light is split between [stack_transmittance](#stack_transmittance) and [stack_absorptance](#stack_absorptance). For thick layers without fringes, use [slab_reflectance](#slab_reflectance).

**Sources:** method in `docs/methods/stack.md#stack_reflectance`; Principles of Optics (not read; the entry names the work only).

### stack_transmittance

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the stack transmission coefficient, with the correction for the two media.

**More detail:** This is the share of the light power that goes through the whole stack into the substrate. The function takes the square of the size of the transmission coefficient and corrects it for the two media. For a stack without absorption, reflectance plus transmittance is 1. It fails when the light power in the ambient is 0 or less, because the ratio then has no meaning. Accuracy: the largest `f64` error in the tests is 2.532 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Transmittance](https://en.wikipedia.org/wiki/Transmittance)).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** Use it together with [stack_reflectance](#stack_reflectance). For one layer, [film_transmittance](#film_transmittance) gives the same value. The missing part is [stack_absorptance](#stack_absorptance).

**Sources:** method in `docs/methods/stack.md#stack_transmittance`; Principles of Optics (not read; the entry names the work only).

### stack_absorptance

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: one minus the reflectance minus the transmittance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It subtracts the reflected and the transmitted power from the incoming power.

**More detail:** Absorptance is the share of the light power that the layers take in and turn into heat. The function computes `A = (1 - R) - T`. Light that enters an absorbing substrate counts in T, not in A. So A is the loss in the layers only. Accuracy: the largest `f64` error in the tests is 2.250 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Absorption (electromagnetic radiation)](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation))).

**With uncertainty:** none. This function takes plain numbers only.

**How it fits:** It needs the same power values as [stack_reflectance](#stack_reflectance) and [stack_transmittance](#stack_transmittance). Use it to find the heat in a coating or the loss in a mirror.

**Sources:** method in `docs/methods/stack.md#stack_absorptance`.

## Boundaries (Fresnel)

These functions work on one flat boundary between two materials. The materials can absorb light.

### normal_index

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

**Method:** It takes the square root of the index squared minus the tangential index squared, and picks the root of the wave that goes forward.

**More detail:** Inside a material, the light goes at an angle, and only the part of its wave along the normal matters for the boundary formulas. This part is the normal index `q = N cos(angle) = sqrt(N^2 - xi^2)`, where `xi = n0 sin(angle0)` is the tangential index. The square root has two roots. The function picks the root of the wave that moves forward, or decays away from the boundary (an evanescent wave). The code writes it as `sqrt((N - xi)(N + xi))` to avoid a loss of digits. Accuracy: the largest `f64` error in the tests is 0.478 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Refractive index](https://en.wikipedia.org/wiki/Refractive_index)).

**With uncertainty:** Rust has `normal_index_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-.

**How it fits:** It is the first step inside [fresnel_reflection](#fresnel_reflection) and [fresnel_transmission](#fresnel_transmission). The film and stack functions call it for each layer.

**Sources:** method in `docs/methods/interface.md#normal_index`; Principles of Optics (not read; the entry names the work only).

### fresnel_reflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

**More detail:** The Fresnel equations give the reflected wave at one flat boundary. For S light, `r_s = (q_i - q_t) / (q_i + q_t)`, where q is the normal index of each medium. P light has a similar formula that also uses the squares of the indices. The code uses the sign convention of Born and Wolf, so `r_p = -r_s` at normal incidence. It fails when the denominator is 0. Accuracy: the largest `f64` error in the tests is 5.066 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 32 (read more: [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations)).

**With uncertainty:** Rust has `fresnel_reflection_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** The power share is [interface_reflectance](#interface_reflectance). The transmitted wave is [fresnel_transmission](#fresnel_transmission). The film and stack functions use these coefficients for every boundary inside them.

**Sources:** method in `docs/methods/interface.md#fresnel_reflection`; Principles of Optics (not read; the entry names the work only).

### fresnel_transmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It uses the Fresnel formulas with the normal indices of the two media.

**More detail:** The Fresnel equations give the transmitted wave at one flat boundary. For S light, `t_s = 2 q_i / (q_i + q_t)`. P light has a similar formula that also uses the indices. The result is a field amplitude, so its size can be larger than 1, for example when the light goes into a less dense medium. It is not a power share. Accuracy: the largest `f64` error in the tests is 0.328 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Fresnel equations](https://en.wikipedia.org/wiki/Fresnel_equations)).

**With uncertainty:** Rust has `fresnel_transmission_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** The power share is [interface_transmittance](#interface_transmittance). The reflected wave is [fresnel_reflection](#fresnel_reflection).

**Sources:** method in `docs/methods/interface.md#fresnel_transmission`; Principles of Optics (not read; the entry names the work only).

### interface_reflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

**Method:** It takes the square of the size of the Fresnel reflection coefficient.

**More detail:** This is the share of the light power that one boundary reflects: `R = |r|^2`. At normal incidence from air (index 1) to glass (index 1.52), R is 0.0426, so a bare glass surface loses about 4 percent of the light. For S and P light, R changes with the angle. Accuracy: the largest `f64` error in the tests is 5.066 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 32 (read more: [Reflectance](https://en.wikipedia.org/wiki/Reflectance)).

**With uncertainty:** Rust has `interface_reflectance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** Use it for one boundary. A coating needs [film_reflectance](#film_reflectance) or [stack_reflectance](#stack_reflectance). The same boundary gives [interface_transmittance](#interface_transmittance) for the part that goes through.

**Sources:** method in `docs/methods/interface.md#interface_reflectance`; Principles of Optics (not read; the entry names the work only).

### interface_transmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

**Method:** It takes the square of the size of the Fresnel transmission coefficient, with the correction for the power in the two media.

**More detail:** This is the share of the light power that goes through one boundary. It is not just the square of the size of t. The code multiplies by the ratio of the energy flux in the two media. For media that do not absorb, `R + T = 1`. The function fails when the light power in the first medium is 0 or less. Accuracy: the largest `f64` error in the tests is 1.392 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Transmittance](https://en.wikipedia.org/wiki/Transmittance)).

**With uncertainty:** Rust has `interface_transmittance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call.

**How it fits:** Use it with [interface_reflectance](#interface_reflectance) for one boundary. For a stack, use [stack_transmittance](#stack_transmittance).

**Sources:** method in `docs/methods/interface.md#interface_transmittance`; Principles of Optics (not read; the entry names the work only).

## Thick layers (incoherent)

A thick layer, for example a glass plate or a wafer, gives no interference fringes in broad-band light. These functions add the light power, not the wave.

### internal_transmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes the exponential of minus the absorption along the path in the layer.

**More detail:** Light that crosses an absorbing layer once loses power. The function gives the share that remains: `exp(-4 pi d Im(q) / wavelength)`, where d is the thickness and q is the normal index. This is the Beer-Lambert law. The value is for the layer alone and ignores the loss at the two surfaces. Accuracy: the largest `f64` error in the tests is 0.199 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law)).

**With uncertainty:** Rust has `internal_transmittance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there). No output is unavailable: the step across this place is 0, so you get the result with the larger +/-.

**How it fits:** Use it as the `internal` input of [cascade_reflectance](#cascade_reflectance) and [cascade_transmittance](#cascade_transmittance). [slab_reflectance](#slab_reflectance) and [slab_transmittance](#slab_transmittance) call it for you.

**Sources:** method in `docs/methods/incoherent.md#internal_transmittance`; Principles of Optics (not read; the entry names the work only).

### cascade_reflectance

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_reflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `front_transmittance_back`: transmittance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total reflectance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

**Method:** It adds the power of all bounces between the two surfaces.

**More detail:** A thick layer has two surfaces, and light bounces between them. For broad-band light the waves have no fixed phase, so you add power, not waves. The function sums all the bounces: `R = Rf + Tf Tf' Rb a^2 / (1 - Rf' Rb a^2)`, where f is the front surface, b is the back surface, a prime means seen from inside, and `a` is the internal transmittance. You give the surface values that you measured or calculated. Accuracy: the largest `f64` error in the tests is 0.072 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Coherence (physics)](https://en.wikipedia.org/wiki/Coherence_(physics))).

**With uncertainty:** Rust has `cascade_reflectance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here an input within 2 std_dev of 0 or 1, or the denominator within 2 std_dev of 0. No output is unavailable. At the edge the call is an error, as in the plain call.

**How it fits:** Take the surface values from [interface_reflectance](#interface_reflectance) and [interface_transmittance](#interface_transmittance), and `internal` from [internal_transmittance](#internal_transmittance). [slab_reflectance](#slab_reflectance) does all these steps for a bare plate. The matching transmitted power is [cascade_transmittance](#cascade_transmittance).

**Sources:** method in `docs/methods/incoherent.md#cascade_reflectance`.

### cascade_transmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Inputs:**
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

**Method:** It adds the power of all bounces between the two surfaces.

**More detail:** The function adds the power of all the bounces between the two surfaces of a thick layer: `T = Tf Tb a / (1 - Rf' Rb a^2)`. Here f is the front surface, b is the back surface, a prime means seen from inside, and `a` is the internal transmittance. For broad-band light, you add power and the interference fringes do not appear. You give the surface values. Accuracy: the largest `f64` error in the tests is 0.135 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Coherence (physics)](https://en.wikipedia.org/wiki/Coherence_(physics))).

**With uncertainty:** Rust has `cascade_transmittance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here an input within 2 std_dev of 0 or 1, or the denominator within 2 std_dev of 0. No output is unavailable. At the edge the call is an error, as in the plain call.

**How it fits:** Take the surface values from [interface_reflectance](#interface_reflectance) and [interface_transmittance](#interface_transmittance), and `internal` from [internal_transmittance](#internal_transmittance). [slab_transmittance](#slab_transmittance) does all these steps for a bare plate. The matching reflected power is [cascade_reflectance](#cascade_reflectance).

**Sources:** method in `docs/methods/incoherent.md#cascade_transmittance`.

### slab_reflectance

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the power of all bounces between the two faces of the plate.

**More detail:** A slab is a thick plate with two bare surfaces, for example a window or a wafer. The function finds the surface values with the Fresnel formulas, finds the loss inside with the internal transmittance, and adds all the bounces as power. For a plate that does not absorb, light that goes in must come out, so R + T = 1. A plate in air at normal incidence reflects more than one surface: for index 1.52 the two surfaces together give 0.0817. Accuracy: the largest `f64` error in the tests is 1.018 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Reflectance](https://en.wikipedia.org/wiki/Reflectance)).

**With uncertainty:** Rust has `slab_reflectance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there); an input within 2 std_dev of 0 or 1, or the denominator within 2 std_dev of 0. No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call. No output is unavailable. At the edge the call is an error, as in the plain call.

**How it fits:** Use it instead of [stack_reflectance](#stack_reflectance) when the layer is so thick that fringes average out. The steps inside are [interface_reflectance](#interface_reflectance), [internal_transmittance](#internal_transmittance) and [cascade_reflectance](#cascade_reflectance).

**Sources:** method in `docs/methods/incoherent.md#slab_reflectance`.

### slab_transmittance

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It adds the power of all bounces between the two faces of the plate.

**More detail:** The function finds the two surface values with the Fresnel formulas, finds the loss inside with the internal transmittance, and adds the bounces as power. For a plate of index 1.52 in air at normal incidence that does not absorb, the result is 0.9183. This is a window that loses about 8 percent of the light to its two surfaces. Accuracy: the largest `f64` error in the tests is 2.823 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Transmittance](https://en.wikipedia.org/wiki/Transmittance)).

**With uncertainty:** Rust has `slab_transmittance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index of a lossless medium (the formula changes from a travelling to a fading wave there); an input within 2 std_dev of 0 or 1, or the denominator within 2 std_dev of 0. No output is unavailable: the step across this place is 0, so you get the result with the larger +/-. If the exact point has a zero denominator, the call is an error, as in the plain call. No output is unavailable. At the edge the call is an error, as in the plain call.

**How it fits:** Use it instead of [stack_transmittance](#stack_transmittance) for a layer that is too thick for fringes. The steps inside are [interface_transmittance](#interface_transmittance), [internal_transmittance](#internal_transmittance) and [cascade_transmittance](#cascade_transmittance).

**Sources:** method in `docs/methods/incoherent.md#slab_transmittance`.

## Quarter-wave design

A quarter-wave layer is a layer that is one quarter of a wavelength thick. Stacks of such layers make good mirrors.

### quarter_wave_thickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

**Method:** It divides the wavelength by four times the normal index.

**More detail:** A quarter-wave layer is one quarter of a wavelength thick, measured inside the layer. The light that bounces off its bottom surface then travels half a wavelength more than the light that bounces off its top, so the two reflected waves can cancel when the index is right (or add, for a mirror). The formula is `wavelength / (4 sqrt(n^2 - xi^2))`. For an index of 1.38 at 550 nm and normal incidence, the thickness is 99.638 nm. The function fails when `tangential_index` is not below `index`, because no wave travels in the layer then. Accuracy: the largest `f64` error in the tests is 0.222 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Optical coating](https://en.wikipedia.org/wiki/Optical_coating)).

**With uncertainty:** Rust has `quarter_wave_thickness_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the tangential index within 2 std_dev of the index where the root in the formula becomes 0, or two wavelengths within 2 std_dev of each other. No output is unavailable. On the other side of the edge the call is an error, as in the plain call.

**How it fits:** Use it first, to get a starting thickness. Then check the design with [film_reflectance](#film_reflectance) or [stack_reflectance](#stack_reflectance). For a mirror, continue with [bragg_reflectance](#bragg_reflectance).

**Sources:** method in `docs/methods/quarterwave.md#quarter_wave_thickness`.

### bragg_reflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It uses the closed form of the reflection of a quarter-wave stack, in a form that does not overflow for many pairs.

**More detail:** A Bragg mirror is a stack of layer pairs, each pair one high-index and one low-index quarter-wave layer. At the design wavelength the reflections of all the boundaries add up. The reflectance is `((ambient - Y) / (ambient + Y))^2` with `Y = (high / low)^(2 pairs) substrate`. For 4 pairs of index 2.35 and 1.38 on glass of index 1.52 in air, it is 0.9635. The code uses a form with `tanh` and logarithms so that a very large number of pairs does not overflow. Accuracy: the largest `f64` error in the tests is 0.363 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Distributed Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector)).

**With uncertainty:** Rust has `bragg_reflectance_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here the two outer indices within 2 std_dev of each other, or high within 2 std_dev of low. No output is unavailable: the step is 0, so you get the result with the larger +/-. The pair count stays exact.

**How it fits:** Use it to decide how many pairs a mirror needs. [bragg_bandwidth](#bragg_bandwidth) tells you how wide the band is. Check a full design, away from the design wavelength, with [stack_reflectance](#stack_reflectance).

**Sources:** method in `docs/methods/quarterwave.md#bragg_reflectance`.

### bragg_bandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**It fails when:** An input is outside the limits above. A result that is not a finite number.

**Method:** It takes four over pi times the arcsine of the index difference over the index sum.

**More detail:** A Bragg mirror reflects strongly in a band around its design wavelength. The full width of the band, as a fraction of the design wavelength, is `(4 / pi) asin(|high - low| / (high + low))`. A bigger index difference gives a wider band. For indices 2.35 and 1.38, it is 0.3350. The formula has no pair count: it uses only the two indices. Accuracy: the largest `f64` error in the tests is 0.500 <abbr title="Error unit of the tests: the machine epsilon (2^-52 for f64) times a scale that depends on the test case.">eps-scale units</abbr>, against a limit of 16 (read more: [Distributed Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector)).

**With uncertainty:** Rust has `bragg_bandwidth_u`, which takes a measured number (value, `std_dev`) for each input in the order above. The result has the same value as the plain call and adds `std_dev`. A warning `near_limit` that names the input comes with the full result when 2 `std_dev` of an input leave its range or reach a place where the formula changes: here high within 2 std_dev of low (a corner with different slopes on each side). No output is unavailable: the step is 0, so you get the result with the larger +/-.

**How it fits:** Use it with [bragg_reflectance](#bragg_reflectance) to choose the two materials and the number of pairs. To see the real shape of the band, call [stack_reflectance](#stack_reflectance) at many wavelengths.

**Sources:** method in `docs/methods/quarterwave.md#bragg_bandwidth`.

## Numbers with uncertainty (Rust)

The plain calls above remain the starting point. To include independent input standard
deviations, use `Measured::new(value, std_dev)` and the same call with `_u` added.
`Complex::new_u` groups two measured components. Results expose `value`, `std_dev` and
`warning`; displaying a result includes its warning. Complex components and s/p phases
are independently available fields. Indices are dimensionless; angles are radians;
wavelength, roughness and penetration depth use the caller's common length unit.

```rust
use ricemath_thinfilm::{angles, uncertain::Measured};
let plain = angles::brewster_angle(1.0_f64, 1.5)?;
let measured = angles::brewster_angle_u(Measured::exact(1.0), Measured::new(1.5, 0.01)?)?;
```

Each `_propagate` form takes arrays of nominal values and standard deviations in real
component order, an optional correlation matrix, and returns the full analytic gradient.
The matrix must be finite, symmetric, positive semidefinite and have unit diagonal.
Omitting it means independent inputs. All exact inputs give zero output standard deviation.
The nominal value keeps the bits of the plain call, including for f32. Propagation arithmetic
uses f64 before final conversion. These are first-order estimates, not bounds on nonlinear
outputs for arbitrary input distributions.

| Plain call | Measured call (and full-gradient form) | Limits and seams |
|---|---|---|
| `brewster_angle` | `brewster_angle_u`, `brewster_angle_propagate` | Positive index limits warn; the formula is smooth. |
| `critical_angle` | `critical_angle_u`, `critical_angle_propagate` | Positive indices and the transmitted = incident boundary warn; an invalid nominal point is an error. |
| `refraction_angle` | `refraction_angle_u`, `refraction_angle_propagate` | Index, angle and critical-condition limits warn; singular active slopes are unavailable. |
| `tir_phase_shifts` | `tir_phase_shifts_u`, `tir_phase_shifts_propagate` | Index, angle and critical-condition limits warn; singular active slopes are unavailable. |
| `tir_phase_difference` | `tir_phase_difference_u`, `tir_phase_difference_propagate` | Index, angle and critical-condition limits warn; singular active slopes are unavailable. |
| `penetration_depth` | `penetration_depth_u`, `penetration_depth_propagate` | Index, angle and critical-condition limits warn; singular active slopes are unavailable. Wavelength must be positive. |
| `normal_index` | `normal_index_u`, `normal_index_propagate` | Index components and tangential index limits warn. The lossless critical point has no finite slope. |
| `fresnel_reflection` | `fresnel_reflection_u`, `fresnel_reflection_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. |
| `fresnel_transmission` | `fresnel_transmission_u`, `fresnel_transmission_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. |
| `interface_reflectance` | `interface_reflectance_u`, `interface_reflectance_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. |
| `interface_transmittance` | `interface_transmittance_u`, `interface_transmittance_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. |
| `rough_reflection` | `rough_reflection_u`, `rough_reflection_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. Wavelength and roughness limits warn; zero roughness is a smooth join. |
| `debye_waller_reflection` | `debye_waller_reflection_u`, `debye_waller_reflection_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. Wavelength and roughness limits warn; zero roughness is a smooth join. |
| `slab_transmittance` | `slab_transmittance_u`, `slab_transmittance_propagate` | Index components, ambient, exit, thickness, wavelength and angle limits warn. Critical-root singular slopes are unavailable. |
| `film_reflection` | `film_reflection_u`, `film_reflection_propagate` | Index components, ambient, thickness, wavelength and angle limits warn, and so does a tangential index within 2 std_dev of the index of a lossless layer. The step across that place is 0, so you get the result with the larger +/-. Critical-root singular slopes are unavailable. |
| `film_transmission` | `film_transmission_u`, `film_transmission_propagate` | Index components, ambient, thickness, wavelength and angle limits warn, and so does a tangential index within 2 std_dev of the index of a lossless layer. The step across that place is 0, so you get the result with the larger +/-. Critical-root singular slopes are unavailable. |
| `film_reflectance` | `film_reflectance_u`, `film_reflectance_propagate` | Index components, ambient, thickness, wavelength and angle limits warn, and so does a tangential index within 2 std_dev of the index of a lossless layer. The step across that place is 0, so you get the result with the larger +/-. Critical-root singular slopes are unavailable. |
| `film_transmittance` | `film_transmittance_u`, `film_transmittance_propagate` | Index components, ambient, thickness, wavelength and angle limits warn, and so does a tangential index within 2 std_dev of the index of a lossless layer. The step across that place is 0, so you get the result with the larger +/-. Critical-root singular slopes are unavailable. |
| `film_phase_thickness` | `film_phase_thickness_u`, `film_phase_thickness_propagate` | Index, thickness, wavelength and tangential index limits warn, also near the lossless critical point (the slope there is infinite). |
| `film_extremum_wavelength` | `film_extremum_wavelength_u`, `film_extremum_wavelength_propagate` | Index, thickness and angle limits warn, also near the edge where the root in the formula becomes 0. Past the edge the call is an error. |
| `film_thickness_from_fringes` | `film_thickness_from_fringes_u`, `film_thickness_from_fringes_propagate` | Index and wavelength limits warn, also two wavelengths within 2 std_dev of each other (a pole). At the pole the call is an error. |
| `internal_transmittance` | `internal_transmittance_u`, `internal_transmittance_propagate` | Index, thickness, wavelength and tangential index limits warn. The step across the lossless critical point is 0, so you get the result with the larger +/-. |
| `cascade_reflectance` | `cascade_reflectance_u`, `cascade_reflectance_propagate` | Each power input within 2 std_dev of 0 or 1 warns, and so does a denominator within 2 std_dev of 0. At the edge the call is an error. |
| `cascade_transmittance` | `cascade_transmittance_u`, `cascade_transmittance_propagate` | Each power input within 2 std_dev of 0 or 1 warns, and so does a denominator within 2 std_dev of 0. At the edge the call is an error. |
| `slab_reflectance` | `slab_reflectance_u`, `slab_reflectance_propagate` | Index components, ambient, thickness, wavelength and angle limits warn, and so does a tangential index within 2 std_dev of the index of a lossless layer. The step across that place is 0, so you get the result with the larger +/-. Critical-root singular slopes are unavailable. |
| `rough_transmission` | `rough_transmission_u`, `rough_transmission_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. Wavelength and roughness limits warn; zero roughness is a smooth join. |
| `rough_interface_reflectance` | `rough_interface_reflectance_u`, `rough_interface_reflectance_propagate` | Index components and tangential index limits warn. Critical-root singular slopes are unavailable. Wavelength and roughness limits warn; zero roughness is a smooth join. |
| `quarter_wave_thickness` | `quarter_wave_thickness_u`, `quarter_wave_thickness_propagate` | Index, wavelength and tangential index limits warn, also near the edge where the tangential index reaches the index (the slope there is infinite). |
| `bragg_reflectance` | `bragg_reflectance_u`, `bragg_reflectance_propagate` | Positive index limits warn. The pair count stays an integer. The formula is smooth, also at equal indices. |
| `ideal_ar_index` | `ideal_ar_index_u`, `ideal_ar_index_propagate` | Positive index limits warn; the formula is smooth. |
| `quarter_wave_ar_reflectance` | `quarter_wave_ar_reflectance_u`, `quarter_wave_ar_reflectance_propagate` | Positive index limits warn; the formula is smooth. |
| `v_coat_thicknesses` | `v_coat_thicknesses_u`, `v_coat_thicknesses_propagate` | Positive limits and the edges of the solution region warn. The all-equal point has no single slope: near it, with an uncertain index, both outputs are unavailable and the call is an error. |
| `bragg_bandwidth` | `bragg_bandwidth_u`, `bragg_bandwidth_propagate` | Positive index limits warn. Equal indices are a corner: the call warns and gives the larger one-sided standard deviation. |
| `pseudo_dielectric` | `pseudo_dielectric_u`, `pseudo_dielectric_propagate` | Angle and ambient limits warn. Near the poles r_s = 0 and r_p + r_s = 0 the call warns. |
| `rho_from_angles` | `rho_from_angles_u`, `rho_from_angles_propagate` | Psi near 0 or pi/2 warns; the formula is smooth. |
| `ellipsometric_nsc` | `ellipsometric_nsc_u`, `ellipsometric_nsc_propagate` | Psi near 0 or pi/2 warns; the formula is smooth. |
| `ellipsometric_angles` | `ellipsometric_angles_u`, `ellipsometric_angles_propagate` | A coefficient magnitude near 0 warns; delta near the negative real axis of r_p conj(r_s) warns (it wraps there). |
| `pseudo_dielectric_from_angles` | `pseudo_dielectric_from_angles_u`, `pseudo_dielectric_from_angles_propagate` | Angle, ambient and psi limits warn. Near the pole rho = -1 the call warns. |

Every function not in this table takes plain numbers only. The [guide to numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) explains `std_dev`, warnings, unavailable outputs and correlated inputs; it has a worked example.

**Other languages.** JavaScript takes `{ value, stdDev }` records, Perl takes `{ value => ..., std_dev => ... }` hash records, and MATLAB and Octave take scalar structs with the fields `value` and `std_dev`, under the same function name. A plain number in the same call is exact. Each result has the value, the standard deviation and the gradient; inputs count as independent. Plain calls do not change in any language. The language pages show the plain call first and the uncertain call later.

There is no finite value jump in these functions. Reaching the multidimensional critical-root point within two standard deviations is
unavailable because its slope depends on direction. A singular active derivative makes its
component unavailable with a reason; a scalar result or a result with no available component
returns an error. `_u` ignores derivatives of exact inputs; `_propagate` requires a finite
full gradient even when all inputs are exact. Representation changes (Smith division,
rescaled critical-angle formulas and complex square-root formulas) have identical analytic
slopes and zero mathematical step.

## Numbers with uncertainty (Java)

Each in-scope Java method keeps its plain `double` and `float` overloads. A second overload with the
same name takes `Measured`, `MeasuredComplex` and `MeasuredLayer` inputs and returns an `UncertainResult`
(or an array of them) with `value()`, `stdDev()`, `gradient()` and `warnings()`. A call near a corner
or an input limit still gives the result, with a `near_limit` warning that names the input.
An error names the reason and the input or output. Plain calls do not change. See the
[Java page](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md#numbers-with-uncertainty).

## Fortran

The [Fortran page](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) shows each function as `thinfilm_<name>`, with the inputs, units and errors. Each function returns an integer status and puts its result in `out`. Example: `thinfilm_interface_reflectance(RM_POLARIZATION_S, (1.0d0, 0.0d0), (1.5d0, 0.0d0), 0.0d0, reflected)` gives `Reflectance: 0.040000`. A bad input gives status 257 (kind 1, `RM_INVALID_INPUT`) and the reason `must be greater than 0`. The batch functions are not in Fortran: they are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The `Measured` type of the `_u` functions is shared by the ricemath libraries (`ricemath_core::measured`). `Measured::new` returns the shared error type, which `?` changes into `uncertain::UncertainError` with the same text.
