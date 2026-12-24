# ricemaththinfilm (R)

ricemaththinfilm is the R package of this library. It gives you the thin-film functions of the Rust library in double precision and in single precision (names that end in `_f32`). The package has no R dependency (`Imports` is empty). The R package is under construction; for a released package, see the [Python page](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md).

## Quick start

The function names are the names of the Rust functions. Angles are in radians. Thickness and wavelength use one length unit that you choose.

```r
library(ricemaththinfilm)

brewster_angle(1.0, 1.5)
```

```text
[1] 0.9827937
```

A point where the function has no result raises an R error of the class of the binding. For example, `critical_angle(1.0, 1.5)` stops with the reason `no total internal reflection`.

## Numbers with an uncertainty

The functions above are unchanged. If you want the uncertainty of a result, pass objects of the S3 class `uncertain` instead of plain numbers. The package does not import an uncertainty package. It knows only the class name `uncertain`, the accessors `nominal()` and `std_dev()`, an optional `covariance()` and the operators of the class. The call uses the same function name.

Plain call and uncertain call side by side (`x` is an object of the class `uncertain` with the nominal value 1.5 and the standard deviation 0.01, made by the package that you use for uncertain numbers):

```r
brewster_angle(1.0, 1.5)   # plain call: a number
brewster_angle(1.0, x)     # uncertain call: value, std_dev and the correlations of x
```

- Plain calls do not change. A call with plain numbers returns the same type and the same bits as before, and the uncertainty code does not run.
- The result keeps correlations. If you use one uncertain input in two calls and subtract the results, the standard deviation is the one of the combined derivative, not the one of two independent values.
- A function with two or more outputs returns a list of uncertain numbers with an entry `unavailable` that names each output that has no value (the output is `NA`).
- A point where the C function gives an error raises the error of the binding. The message names the input or output. Near a corner or an input limit (within 2 `std_dev`), you get the result and a warning of the class `ricemath_thinfilm_near_limit` that names the input.
- Array inputs and integer parameters do not take uncertain numbers.

The tests are in `r/tests/testthat/test-uncertain.R` and in `tests/uncertain_r.rs`.
