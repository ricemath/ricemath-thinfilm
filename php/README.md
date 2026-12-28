# ricemath-thinfilm for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour from your own
spectral weights. Use PHP 8.2 or later with the `ffi` extension. No other PHP package is needed.
The package calls the C library `ricemath-thinfilm-capi`.

## Install

1. Copy the `php/` folder of this repository into your project.
2. Build the C library: `cargo build --release -p ricemath-thinfilm-capi`. Copy
   `target/release/libricemath_thinfilm_capi.so` (on macOS `.dylib`, on Windows `.dll`) to `php/lib/`.
3. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/thinfilm": "*@dev"}
}
```

Then run `composer update`. Without Composer, use `require 'php/src/autoload.php';`.

The package is not in a public package index. The loader tries these places in order:

1. The file in the environment variable `RICEMATH_THINFILM_LIB`.
2. The file `php/lib/libricemath_thinfilm_capi.so`.
3. The library search path of the operating system.

If no place works, the exception names each place that was tried.

### FFI settings

The `ffi` extension must be on. In the command line, `ffi.enable` is `true` by default.
On a web server (FPM or Apache) the default is `preload`: FFI works only in a file that
PHP preloads. Choose one way:

- Set `ffi.enable=1` in `php.ini`. Do this only when all code on the server is trusted.
- Keep `ffi.enable=preload` and set `opcache.preload` to a script that loads the package:
  `<?php require '/path/to/php/src/autoload.php'; RiceMath\Thinfilm\Native::ffi();`

## Example

Save the example as `example.php` and run it:
`RICEMATH_THINFILM_LIB=$PWD/target/release/libricemath_thinfilm_capi.so php -d ffi.enable=1 example.php`

```php
<?php
declare(strict_types=1);

require __DIR__ . '/src/autoload.php';

use RiceMath\Thinfilm\Complex;
use RiceMath\Thinfilm\Measured;
use RiceMath\Thinfilm\Thinfilm;
use RiceMath\Thinfilm\ThinfilmException;
use RiceMath\Thinfilm\Uncertain;

$reflected = Thinfilm::interfaceReflectance(0, new Complex(1.0, 0.0), new Complex(1.5, 0.0), 0.0);
printf("Reflectance: %.6f\n", $reflected);

$angle = Uncertain::brewsterAngleMeasured(new Measured(1.0, 0.001), new Measured(1.5, 0.001));
printf("Brewster angle: %.6f +- %.6f radians, note %d\n", $angle[0]->value, $angle[0]->stdDev, $angle[0]->note);

try {
    Thinfilm::brewsterAngle(-1.0, 1.5);
} catch (ThinfilmException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

Output:

```text
Reflectance: 0.040000
Brewster angle: 0.982794 +- 0.000555 radians, note 0
InvalidInput: incident
```

## Inputs and errors

All methods are static. The code is in the namespace `RiceMath\Thinfilm`. Each file uses strict types.
Use `0` for S polarization and `1` for P polarization. Use `new Complex($re, $im)` for a
complex index and `new Layer($index, $thickness)` for one layer. Indices have no unit.
Passive media have a positive real part and a nonnegative imaginary part. All angles are
radians from the normal. Thickness, depth, roughness and wavelength share one length unit of your choice.
Complex results are `Complex` objects. Result objects are read only.

Each method has a `float` form with the suffix `F32`, for example `normalIndexF32`.
It uses the single precision functions of the C library. PHP numbers are always
double, so the call converts them to `float`.

A failed call throws `ThinfilmException`. Read these fields of the exception:
`kind` (an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`,
`BadStdDev`, `BadCorrelation`, `Unavailable`, `LoadFailed` or `BadArgument`), `field` (the name of the
argument), `getMessage()` (the reason), `status` (the encoded C status code), `position()` (the zero-based
C argument position, or -1), `set` (a bit mask: 1 for `expected`, 2 for `found`, 4 for `index`,
8 for `expectedValue`, 16 for `foundValue`) and those five fields. Check input sizes
before the call: a fixed colour vector has exactly three numbers, and the spectrum and the
three weight lists have equal lengths. A stack has at most 64 layers, ambient side first.

## Numbers with a standard deviation

Two kinds of method give a result with a standard deviation. Both return a list of
`UncertainValue`. A list has one entry for each part of the result, in the order of the
function table (for example `[re, im]`).

- `...Measured` takes `Measured`, `MeasuredComplex` and `MeasuredLayer` objects (a value and its
  standard deviation) and takes the inputs as independent.
- `...Propagate` takes `$values`, `$stdDevs` and an optional `$correlation` (a list of n times n numbers, row by row).
  A polarization, a pair count or an order that has no uncertainty comes first.
  It also gives the `gradient` (the derivative of the result by each input).

Each `UncertainValue` has `value`, `stdDev`, `note` and `gradient`. A `note` of `0` means no note.
Other values mean the result is near a limit of the method, or is not available (then `value`
and `stdDev` are `NAN`). `noteText()` gives the text of the note.

<!-- generated: functions start -->
## Functions

| Function | Inputs | Result | Other forms |
|---|---|---|---|
| `normalIndex` | index (no unit), tangentialIndex (no unit) | no unit | `normalIndexF32`, `normalIndexPropagate`, `normalIndexPropagateF32`, `normalIndexMeasured`, `normalIndexMeasuredF32` |
| `fresnelReflection` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | no unit | `fresnelReflectionF32`, `fresnelReflectionPropagate`, `fresnelReflectionPropagateF32`, `fresnelReflectionMeasured`, `fresnelReflectionMeasuredF32` |
| `fresnelTransmission` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | no unit | `fresnelTransmissionF32`, `fresnelTransmissionPropagate`, `fresnelTransmissionPropagateF32`, `fresnelTransmissionMeasured`, `fresnelTransmissionMeasuredF32` |
| `interfaceReflectance` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | no unit | `interfaceReflectanceF32`, `interfaceReflectancePropagate`, `interfaceReflectancePropagateF32`, `interfaceReflectanceMeasured`, `interfaceReflectanceMeasuredF32` |
| `interfaceTransmittance` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit) | no unit | `interfaceTransmittanceF32`, `interfaceTransmittancePropagate`, `interfaceTransmittancePropagateF32`, `interfaceTransmittanceMeasured`, `interfaceTransmittanceMeasuredF32` |
| `brewsterAngle` | incident (no unit), transmitted (no unit) | radians | `brewsterAngleF32`, `brewsterAnglePropagate`, `brewsterAnglePropagateF32`, `brewsterAngleMeasured`, `brewsterAngleMeasuredF32` |
| `criticalAngle` | incident (no unit), transmitted (no unit) | radians | `criticalAngleF32`, `criticalAnglePropagate`, `criticalAnglePropagateF32`, `criticalAngleMeasured`, `criticalAngleMeasuredF32` |
| `refractionAngle` | incident (no unit), transmitted (no unit), angle (radians) | radians | `refractionAngleF32`, `refractionAnglePropagate`, `refractionAnglePropagateF32`, `refractionAngleMeasured`, `refractionAngleMeasuredF32` |
| `filmReflection` | polarization (0 or 1), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `filmReflectionF32`, `filmReflectionPropagate`, `filmReflectionPropagateF32`, `filmReflectionMeasured`, `filmReflectionMeasuredF32` |
| `filmTransmission` | polarization (0 or 1), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `filmTransmissionF32`, `filmTransmissionPropagate`, `filmTransmissionPropagateF32`, `filmTransmissionMeasured`, `filmTransmissionMeasuredF32` |
| `filmReflectance` | polarization (0 or 1), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `filmReflectanceF32`, `filmReflectancePropagate`, `filmReflectancePropagateF32`, `filmReflectanceMeasured`, `filmReflectanceMeasuredF32` |
| `filmTransmittance` | polarization (0 or 1), ambient (no unit), film (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `filmTransmittanceF32`, `filmTransmittancePropagate`, `filmTransmittancePropagateF32`, `filmTransmittanceMeasured`, `filmTransmittanceMeasuredF32` |
| `internalTransmittance` | layer (no unit), tangentialIndex (no unit), wavelength (length unit) | no unit | `internalTransmittanceF32`, `internalTransmittancePropagate`, `internalTransmittancePropagateF32`, `internalTransmittanceMeasured`, `internalTransmittanceMeasuredF32` |
| `cascadeReflectance` | frontReflectance (no unit), frontTransmittance (no unit), frontReflectanceBack (no unit), frontTransmittanceBack (no unit), backReflectance (no unit), internal (no unit) | no unit | `cascadeReflectanceF32`, `cascadeReflectancePropagate`, `cascadeReflectancePropagateF32`, `cascadeReflectanceMeasured`, `cascadeReflectanceMeasuredF32` |
| `cascadeTransmittance` | frontTransmittance (no unit), frontReflectanceBack (no unit), backReflectance (no unit), backTransmittance (no unit), internal (no unit) | no unit | `cascadeTransmittanceF32`, `cascadeTransmittancePropagate`, `cascadeTransmittancePropagateF32`, `cascadeTransmittanceMeasured`, `cascadeTransmittanceMeasuredF32` |
| `slabReflectance` | polarization (0 or 1), ambient (no unit), slab (no unit), exit (no unit), wavelength (length unit), angle (radians) | no unit | `slabReflectanceF32`, `slabReflectancePropagate`, `slabReflectancePropagateF32`, `slabReflectanceMeasured`, `slabReflectanceMeasuredF32` |
| `slabTransmittance` | polarization (0 or 1), ambient (no unit), slab (no unit), exit (no unit), wavelength (length unit), angle (radians) | no unit | `slabTransmittanceF32`, `slabTransmittancePropagate`, `slabTransmittancePropagateF32`, `slabTransmittanceMeasured`, `slabTransmittanceMeasuredF32` |
| `pseudoDielectric` | rP (no unit), rS (no unit), ambient (no unit), angle (radians) | no unit | `pseudoDielectricF32`, `pseudoDielectricPropagate`, `pseudoDielectricPropagateF32`, `pseudoDielectricMeasured`, `pseudoDielectricMeasuredF32` |
| `quarterWaveThickness` | index (no unit), wavelength (length unit), tangentialIndex (no unit) | length unit | `quarterWaveThicknessF32`, `quarterWaveThicknessPropagate`, `quarterWaveThicknessPropagateF32`, `quarterWaveThicknessMeasured`, `quarterWaveThicknessMeasuredF32` |
| `braggReflectance` | high (no unit), low (no unit), pairs (no unit), ambient (no unit), substrate (no unit) | no unit | `braggReflectanceF32`, `braggReflectancePropagate`, `braggReflectancePropagateF32`, `braggReflectanceMeasured`, `braggReflectanceMeasuredF32` |
| `braggBandwidth` | high (no unit), low (no unit) | no unit | `braggBandwidthF32`, `braggBandwidthPropagate`, `braggBandwidthPropagateF32`, `braggBandwidthMeasured`, `braggBandwidthMeasuredF32` |
| `ellipsometricAngles` | rP (no unit), rS (no unit) | radians | `ellipsometricAnglesF32`, `ellipsometricAnglesPropagate`, `ellipsometricAnglesPropagateF32`, `ellipsometricAnglesMeasured`, `ellipsometricAnglesMeasuredF32` |
| `chromaticity` | xyz (no unit) | no unit | `chromaticityF32` |
| `cielab` | xyz (no unit), white (no unit) | no unit | `cielabF32` |
| `stackReflection` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackReflectionF32` |
| `stackTransmission` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackTransmissionF32` |
| `stackReflectance` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackReflectanceF32` |
| `stackTransmittance` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackTransmittanceF32` |
| `stackAbsorptance` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackAbsorptanceF32` |
| `tristimulus` | spectrum (no unit), xWeights (no unit), yWeights (no unit), zWeights (no unit) | no unit | `tristimulusF32` |
| `idealArIndex` | ambient (no unit), substrate (no unit) | no unit | `idealArIndexF32`, `idealArIndexPropagate`, `idealArIndexPropagateF32`, `idealArIndexMeasured`, `idealArIndexMeasuredF32` |
| `quarterWaveArReflectance` | ambient (no unit), film (no unit), substrate (no unit) | no unit | `quarterWaveArReflectanceF32`, `quarterWaveArReflectancePropagate`, `quarterWaveArReflectancePropagateF32`, `quarterWaveArReflectanceMeasured`, `quarterWaveArReflectanceMeasuredF32` |
| `vCoatThicknesses` | ambient (no unit), outer (no unit), inner (no unit), substrate (no unit), wavelength (length unit) | length unit | `vCoatThicknessesF32`, `vCoatThicknessesPropagate`, `vCoatThicknessesPropagateF32`, `vCoatThicknessesMeasured`, `vCoatThicknessesMeasuredF32` |
| `rhoFromAngles` | psi (radians), delta (radians) | radians | `rhoFromAnglesF32`, `rhoFromAnglesPropagate`, `rhoFromAnglesPropagateF32`, `rhoFromAnglesMeasured`, `rhoFromAnglesMeasuredF32` |
| `ellipsometricNsc` | psi (radians), delta (radians) | no unit | `ellipsometricNscF32`, `ellipsometricNscPropagate`, `ellipsometricNscPropagateF32`, `ellipsometricNscMeasured`, `ellipsometricNscMeasuredF32` |
| `pseudoDielectricFromAngles` | psi (radians), delta (radians), ambient (no unit), angle (radians) | radians | `pseudoDielectricFromAnglesF32`, `pseudoDielectricFromAnglesPropagate`, `pseudoDielectricFromAnglesPropagateF32`, `pseudoDielectricFromAnglesMeasured`, `pseudoDielectricFromAnglesMeasuredF32` |
| `incoherentStackReflectance` | polarization (0 or 1), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | no unit | `incoherentStackReflectanceF32` |
| `incoherentStackTransmittance` | polarization (0 or 1), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | no unit | `incoherentStackTransmittanceF32` |
| `incoherentStackAbsorptance` | polarization (0 or 1), ambient (no unit), layers (no unit), exit (no unit), wavelength (length unit), angle (radians) | no unit | `incoherentStackAbsorptanceF32` |
| `stackLayerAbsorptance` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit) | no unit | `stackLayerAbsorptanceF32` |
| `stackFluxAt` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit), depth (length unit) | no unit | `stackFluxAtF32` |
| `stackAbsorptionDensity` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians), layer (no unit), depth (length unit) | no unit | `stackAbsorptionDensityF32` |
| `stackLayerAbsorptances` | polarization (0 or 1), ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | no unit | `stackLayerAbsorptancesF32` |
| `stackEllipsometricAngles` | ambient (no unit), layers (no unit), substrate (no unit), wavelength (length unit), angle (radians) | radians | `stackEllipsometricAnglesF32` |
| `tirPhaseShifts` | incident (no unit), transmitted (no unit), angle (radians) | radians | `tirPhaseShiftsF32`, `tirPhaseShiftsPropagate`, `tirPhaseShiftsPropagateF32`, `tirPhaseShiftsMeasured`, `tirPhaseShiftsMeasuredF32` |
| `tirPhaseDifference` | incident (no unit), transmitted (no unit), angle (radians) | radians | `tirPhaseDifferenceF32`, `tirPhaseDifferencePropagate`, `tirPhaseDifferencePropagateF32`, `tirPhaseDifferenceMeasured`, `tirPhaseDifferenceMeasuredF32` |
| `penetrationDepth` | incident (no unit), transmitted (no unit), angle (radians), wavelength (length unit) | length unit | `penetrationDepthF32`, `penetrationDepthPropagate`, `penetrationDepthPropagateF32`, `penetrationDepthMeasured`, `penetrationDepthMeasuredF32` |
| `xyzFromCielab` | lab (no unit), white (no unit) | no unit | `xyzFromCielabF32` |
| `cielch` | lab (no unit) | no unit | `cielchF32` |
| `deltaE76` | lab1 (no unit), lab2 (no unit) | no unit | `deltaE76F32` |
| `deltaE2000` | lab1 (no unit), lab2 (no unit) | no unit | `deltaE2000F32` |
| `roughReflection` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | no unit | `roughReflectionF32`, `roughReflectionPropagate`, `roughReflectionPropagateF32`, `roughReflectionMeasured`, `roughReflectionMeasuredF32` |
| `debyeWallerReflection` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | no unit | `debyeWallerReflectionF32`, `debyeWallerReflectionPropagate`, `debyeWallerReflectionPropagateF32`, `debyeWallerReflectionMeasured`, `debyeWallerReflectionMeasuredF32` |
| `roughTransmission` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | no unit | `roughTransmissionF32`, `roughTransmissionPropagate`, `roughTransmissionPropagateF32`, `roughTransmissionMeasured`, `roughTransmissionMeasuredF32` |
| `roughInterfaceReflectance` | polarization (0 or 1), incident (no unit), transmitted (no unit), tangentialIndex (no unit), wavelength (length unit), roughness (length unit) | no unit | `roughInterfaceReflectanceF32`, `roughInterfaceReflectancePropagate`, `roughInterfaceReflectancePropagateF32`, `roughInterfaceReflectanceMeasured`, `roughInterfaceReflectanceMeasuredF32` |
| `filmPhaseThickness` | ambient (no unit), film (no unit), wavelength (length unit), angle (radians) | radians | `filmPhaseThicknessF32`, `filmPhaseThicknessPropagate`, `filmPhaseThicknessPropagateF32`, `filmPhaseThicknessMeasured`, `filmPhaseThicknessMeasuredF32` |
| `filmExtremumWavelength` | ambient (no unit), filmIndex (no unit), thickness (length unit), angle (radians), order (no unit) | length unit | `filmExtremumWavelengthF32`, `filmExtremumWavelengthPropagate`, `filmExtremumWavelengthPropagateF32`, `filmExtremumWavelengthMeasured`, `filmExtremumWavelengthMeasuredF32` |
| `filmThicknessFromFringes` | ambient (no unit), filmIndex (no unit), angle (radians), wavelength1 (length unit), wavelength2 (length unit) | length unit | `filmThicknessFromFringesF32`, `filmThicknessFromFringesPropagate`, `filmThicknessFromFringesPropagateF32`, `filmThicknessFromFringesMeasured`, `filmThicknessFromFringesMeasuredF32` |
| `errorKind` | code | text or code |  |
| `errorKindName` | code | text or code |  |
| `version` | none | text or code |  |
| `uncertainNoteText` | note | text or code |  |

### brewsterAngle

`Thinfilm::brewsterAngle(float $incident, float $transmitted): float`

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

### criticalAngle

`Thinfilm::criticalAngle(float $incident, float $transmitted): float`

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

### refractionAngle

`Thinfilm::refractionAngle(float $incident, float $transmitted, float $angle): float`

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

### chromaticity

`Thinfilm::chromaticity(array $xyz): array`

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

### cielab

`Thinfilm::cielab(array $xyz, array $white): array`

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

### tristimulus

`Thinfilm::tristimulus(array $spectrum, array $xWeights, array $yWeights, array $zWeights): array`

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

### ellipsometricAngles

`Thinfilm::ellipsometricAngles(Complex $rP, Complex $rS): array`

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

### pseudoDielectric

`Thinfilm::pseudoDielectric(Complex $rP, Complex $rS, float $ambient, float $angle): Complex`

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

### filmReflectance

`Thinfilm::filmReflectance(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float`

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

### filmReflection

`Thinfilm::filmReflection(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex`

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

### filmTransmission

`Thinfilm::filmTransmission(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): Complex`

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

### filmTransmittance

`Thinfilm::filmTransmittance(int $polarization, float $ambient, Layer $film, Complex $substrate, float $wavelength, float $angle): float`

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

### cascadeReflectance

`Thinfilm::cascadeReflectance(float $frontReflectance, float $frontTransmittance, float $frontReflectanceBack, float $frontTransmittanceBack, float $backReflectance, float $internal): float`

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### cascadeTransmittance

`Thinfilm::cascadeTransmittance(float $frontTransmittance, float $frontReflectanceBack, float $backReflectance, float $backTransmittance, float $internal): float`

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

### internalTransmittance

`Thinfilm::internalTransmittance(Layer $layer, float $tangentialIndex, float $wavelength): float`

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

### slabReflectance

`Thinfilm::slabReflectance(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float`

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

### slabTransmittance

`Thinfilm::slabTransmittance(int $polarization, float $ambient, Layer $slab, float $exit, float $wavelength, float $angle): float`

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

### braggBandwidth

`Thinfilm::braggBandwidth(float $high, float $low): float`

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

### braggReflectance

`Thinfilm::braggReflectance(float $high, float $low, int $pairs, float $ambient, float $substrate): float`

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

### quarterWaveThickness

`Thinfilm::quarterWaveThickness(float $index, float $wavelength, float $tangentialIndex): float`

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

### stackAbsorptance

`Thinfilm::stackAbsorptance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float`

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

### stackReflectance

`Thinfilm::stackReflectance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float`

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

### stackReflection

`Thinfilm::stackReflection(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex`

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

### stackTransmission

`Thinfilm::stackTransmission(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): Complex`

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

### stackTransmittance

`Thinfilm::stackTransmittance(int $polarization, float $ambient, array $layers, Complex $substrate, float $wavelength, float $angle): float`

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

### fresnelReflection

`Thinfilm::fresnelReflection(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex`

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

### fresnelTransmission

`Thinfilm::fresnelTransmission(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): Complex`

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

### interfaceReflectance

`Thinfilm::interfaceReflectance(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float`

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

### interfaceTransmittance

`Thinfilm::interfaceTransmittance(int $polarization, Complex $incident, Complex $transmitted, float $tangentialIndex): float`

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

### normalIndex

`Thinfilm::normalIndex(Complex $index, float $tangentialIndex): Complex`

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

Not in this language: batch_kernel, chromaticity_batch, delta_e76_batch, ideal_ar_index_batch

<!-- generated: functions end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
