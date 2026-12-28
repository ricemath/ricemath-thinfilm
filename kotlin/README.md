# ricemath-thinfilm for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

Calculate how thin coatings reflect, transmit and absorb light. You can also
calculate ellipsometry angles, coating thicknesses and colour from your own
spectral weights. The package is a thin Kotlin layer over the Java package of this
library. It has named and default arguments, and results with field names. It does
no calculation of its own. Use it on a desktop or server JVM with Java 22 or later.
It does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`. You need Java 22
or later, the Kotlin compiler and a built native library. Run the commands in the
root folder of the source:

```sh
cargo build --release -p ricemath-thinfilm-capi
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/thinfilm/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java kotlin/src/main/kotlin -d target/kotlin/main
```

The native library is `target/release/libricemath_thinfilm_capi.so` on Linux. Its name
is different on other systems. The package is not on a package index: use the build
above. The Kotlin code is in `kotlin/src/main/kotlin/com/ricemath/thinfilm/kotlin/`.

## Run an example

Save the example below as `Example.kt`. Compile and run it on Linux. Replace
`KOTLIN_HOME` with the folder of your Kotlin compiler:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/main Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED -Dricemath.thinfilm.lib="$PWD/target/release/libricemath_thinfilm_capi.so" \
  -cp target/kotlin/java:target/kotlin/main:target/kotlin/example:KOTLIN_HOME/lib/kotlin-stdlib.jar ExampleKt
```

On Windows, use `;` between class-path entries. Change the native file name to match
your operating system. The Java loader looks for the native file in the system property
`ricemath.thinfilm.lib`, then in the environment variable `RICEMATH_THINFILM_LIB`.

## Example

```kotlin
import com.ricemath.thinfilm.kotlin.*
import java.util.Locale

fun main() {
    val reflected = interfaceReflectance(
        incident = Complex(1.0, 0.0), transmitted = Complex(1.5, 0.0), tangentialIndex = 0.0,
    )
    println("Reflectance: " + "%.6f".format(Locale.ROOT, reflected))
    try {
        brewsterAngle(-1.0, 1.5)
    } catch (error: ThinfilmException) {
        println("${error.kind()}: ${error.field()}")
    }
    val angle = brewsterAngle(Measured(1.0, 0.001), Measured(1.5, 0.001))
    println("Brewster angle: " + "%.6f +/- %.6f".format(Locale.ROOT, angle.value(), angle.stdDev()))
    println("Notes: " + angle.warnings().size)
}
```

Output:

```text
OUTPUT_PLACEHOLDER
```

## Inputs and errors

Import `com.ricemath.thinfilm.kotlin.*`. The functions are top-level functions. Angles are
radians from the normal. Thickness, depth, roughness and wavelength share one length
unit of your choice. Indices have no unit. The argument `polarization` is `S` or `P`
and has the default `S`. The argument `angle` has the default 0 (normal incidence) where
a call makes sense with it. Name an argument when you want to be clear:
`filmReflectance(polarization = P, ambient = 1.0, ...)`.

Each calculation has a `Double` form and a `Float` form. The `Float` form takes `ComplexF32`,
`LayerF32` and `FloatArray`. A result with named fields is a data class, for example
`EllipsometricAnglesResult(psi, delta)`. Other results are numbers, `Complex` or arrays.

A failed call throws `ThinfilmException`. Read `kind()` (for example `INVALID_INPUT`),
`field()` (the argument that failed) and `reason()` (the cause). The example above shows
how to catch one. A call never returns a status code.

## Results with a standard deviation

Give a `Measured(value, stdDev)` for each input to get a result with a standard deviation.
`MeasuredComplex` and `MeasuredLayer` do the same for a complex index and a layer. A
standard deviation is finite and not negative. The result is an `UncertainResult`: read
`value()`, `stdDev()` and `gradient()` (the derivative of the result by each input). Read
`warnings()` for the notes: a note names an input whose range of two standard deviations
leaves its limits or reaches a seam of the function. `isAvailable()` is false when the
output has no value, and `reason()` of the result says why; a read of `value()` then throws.
A call that gives two or more outputs, like `normalIndex`, returns an array with one
result for each output. A name that ends in `Propagate` takes arrays of values, deviations
and an optional correlation matrix (`null` means independent inputs).

## Functions

Each function has a `Double` form and a `Float` form. A function with the form `Measured`
takes `Measured` values and gives an `UncertainResult`. A function with the form `Propagate`
takes arrays and gives one `UncertainResult` for each output. Units: angles in radians,
lengths in one unit that you choose, indices and ratios without unit.

<!-- functions:begin -->
<!-- functions:end -->

## Release notes

### 0.1.2

Kotlin layer over the Java package, with named and default arguments, results with field
names, and a call for every Java method. The C functions that the Java package lacks are
in `kotlin/not-in-this-package.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
