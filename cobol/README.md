# ricemath-thinfilm for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-thinfilm/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-thinfilm/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-thinfilm/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-thinfilm/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

COBOL calls the C library `ricemath_thinfilm` with `CALL`. Arrays go by reference, numbers by value, and
the last argument is the error detail (`cobol/copy/RMTHIN-DETAIL.cpy`). The constants and structures are
in `cobol/copy/RMTHIN-CONSTANTS.cpy` and `cobol/copy/RMTHIN-STRUCTS.cpy`.

## A plain call

The Brewster angle of an interface from index 1.0 to index 1.5:

```cobol
       01 INCIDENT COMP-2 VALUE 1.0.
       01 TRANSMITTED COMP-2 VALUE 1.5.
       01 ANGLE COMP-2.
       01 RC BINARY-LONG.
           CALL 'rm_thinfilm_brewster_angle' USING
               BY VALUE INCIDENT TRANSMITTED
               BY REFERENCE ANGLE DETAIL
               RETURNING RC
```

`RC` is 0 on success. The angle is in radians. Compile with `cobc -x -fformat=variable
-fnot-reserved=DETAIL,SD -I cobol/copy` and link the C library.

## Numbers with uncertainty

Each function that has an uncertain form has an entry whose name ends in `-U` in the copybook
`RMTHIN-UNCERTAIN`. The entry names the C function with the ending `_propagate`. You give each input a
value and a standard deviation, in the order of the plain function, and `RMUCALL` makes the call.

Side by side:

```cobol
      * plain
           CALL 'rm_thinfilm_brewster_angle' USING
               BY VALUE INCIDENT TRANSMITTED
               BY REFERENCE ANGLE DETAIL RETURNING RC
      * with uncertainty
           MOVE BREWSTER-ANGLE-U TO RM-U-ENTRY
           MOVE 1.0 TO RM-U-VALUE(1)
           MOVE 1.5 TO RM-U-VALUE(2)
           MOVE 0.001 TO RM-U-STD-DEV(1) RM-U-STD-DEV(2)
           CALL 'RMUCALL' USING RM-U-CALL RM-U-STATUS DETAIL
```

`RM-U-OUT-VALUE(1)` has the same bits as `ANGLE`. `RM-U-OUT-STD-DEV(1)` is the standard deviation of the
result, in the unit of the result. A standard deviation of 0 means an exact input. A standard deviation
that is negative, infinite or not a number gives the status 6 (`bad_std_dev`), and `DETAIL-FIELD` names
`std_dev`. Set `RM-U-USE-CORR` to 1 and fill `RM-U-CORR` (row by row) to give a correlation matrix. A
complete program is `cobol/example/brewster_u.cob`.

### How to read the note field

After status 0, read `RM-U-OUT-NOTE(K)` for output K and call `RMNOTE`:

```cobol
           CALL 'RMNOTE' USING RM-U-OUT-NOTE(1) RM-U-NOTE
```

`RM-U-NOTE-KIND` is `none`, `near_limit` or `unavailable`. `RM-U-NOTE-INPUT` is the number of the input.
`near_limit` means that the nominal value plus or minus 2 standard deviations of that input leaves its
range, or comes near a corner of the formula. The result is complete and the status is 0. `unavailable`
means that this output has no safe standard deviation; its value and standard deviation are not numbers.
`RM-U-NOTE-TEXT` has the text. `RMUSTAT` gives the name of a status.

Plain calls do not change: the same signature, the same types, the same error messages and the same result
bits, and they need no new argument.

## Functions

Each function below is a C function of `ricemath_thinfilm`. Its COBOL name is `rm_thinfilm_` and the
name of the function. Use one length unit for each thickness and for the wavelength. Give angles in
radians. A call has the arguments of the C function, then `DETAIL`. A function that gives a table of
numbers (`tristimulus`, `chromaticity`, `ellipsometric_angles`, `cielch`) writes it to a table of `COMP-2`. The
program `cobol/example/functions.cob` has one call from each group. Its output is in
`cobol/tests/functions.out`.

### rm_thinfilm_brewster_angle

**In plain words:** Tells you at which angle the light of one polarization (P) does not reflect at all from a boundary. You need it to design a glass surface or a filter that passes one polarization.

**Call:**

```cobol
           CALL 'rm_thinfilm_brewster_angle' USING
               BY VALUE INCIDENT TRANSMITTED
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `INCIDENT`: `COMP-2`, by value.
- `TRANSMITTED`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_critical_angle

**In plain words:** Tells you at which angle the light stays fully inside a dense material and does not come out. You need it for prisms, fibres and light guides.

**Call:**

```cobol
           CALL 'rm_thinfilm_critical_angle' USING
               BY VALUE INCIDENT TRANSMITTED
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `INCIDENT`: `COMP-2`, by value.
- `TRANSMITTED`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0. It must be less than `incident`.

**Result:** The angle in radians, above 0 and below pi/2.

**It fails when:** An input is outside the limits above. `transmitted` is equal to or more than `incident` (there is no such angle). A result that is not a finite number.

### rm_thinfilm_refraction_angle

**In plain words:** Tells you in which direction the light goes after it crosses a boundary. You need it to follow a ray through glass or water.

**Call:**

```cobol
           CALL 'rm_thinfilm_refraction_angle' USING
               BY VALUE INCIDENT TRANSMITTED ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `INCIDENT`: `COMP-2`, by value.
- `TRANSMITTED`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `incident`: real refractive index of the first medium. No unit. A finite number above 0.
- `transmitted`: real refractive index of the second medium. No unit. A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** The angle of the bent ray in radians, from the normal.

**It fails when:** An input is outside the limits above. The light cannot enter (total internal reflection). A result that is not a finite number.

### rm_thinfilm_tristimulus

**In plain words:** Tells you the three colour values (X, Y and Z) of a film from its spectrum. You need it to know what colour a coating has to the eye.

**Call:**

```cobol
           CALL 'rm_thinfilm_tristimulus' USING
               BY REFERENCE SPECTRUM X-WEIGHTS Y-WEIGHTS Z-WEIGHTS
               BY VALUE LEN
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `SPECTRUM`: table of `COMP-2`, by reference.
- `X-WEIGHTS`: table of `COMP-2`, by reference.
- `Y-WEIGHTS`: table of `COMP-2`, by reference.
- `Z-WEIGHTS`: table of `COMP-2`, by reference.
- `LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `spectrum`: reflectance or transmittance at each sample wavelength. No unit. A list that is not empty, with finite numbers.
- `x_weights`: weights for X at the same wavelengths (colour-matching function times light source times step). A list of the same length, with finite numbers.
- `y_weights`: the same for Y.
- `z_weights`: the same for Z.

**Result:** Three numbers `[X, Y, Z]`. A perfect reflector gives Y = 100.

**It fails when:** A list is empty, a list has a different length or has a number that is not finite. The sum of the Y weights is 0. A result that is not a finite number.

### rm_thinfilm_chromaticity

**In plain words:** Tells you the colour of a light apart from its brightness. You need it to place a colour on a colour chart.

**Call:**

```cobol
           CALL 'rm_thinfilm_chromaticity' USING
               BY REFERENCE XYZ RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `XYZ`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: table of 2 `COMP-2`, `OCCURS 2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `xyz`: the three colour values `[X, Y, Z]`. Finite numbers.

**Result:** Two numbers `[x, y]`.

**It fails when:** A value is not finite. X + Y + Z is 0. A result that is not a finite number.

### rm_thinfilm_cielab

**In plain words:** Tells you a colour in the CIELAB system, where the distance between two colours is close to what the eye sees. You need it to say how much two coatings differ in colour.

**Call:**

```cobol
           CALL 'rm_thinfilm_cielab' USING
               BY REFERENCE XYZ WHITE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `XYZ`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `WHITE`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `xyz`: the colour values `[X, Y, Z]` of the sample. Finite numbers, 0 or more.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[L*, a*, b*]`: lightness, green-red and blue-yellow.

**It fails when:** `xyz` has a value below 0 or not finite. `white` has a value that is 0 or less. A result that is not a finite number.

### rm_thinfilm_ellipsometric_angles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, from the reflection of the two polarizations. You need it to compare a calculation with an ellipsometer measurement.

**Call:**

```cobol
           CALL 'rm_thinfilm_ellipsometric_angles' USING
               BY REFERENCE R-P R-S RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `R-P`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `R-S`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `RESULT`: table of 2 `COMP-2`, `OCCURS 2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts. It is not 0.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.

**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** A part is not finite. `r_p` or `r_s` is 0. A result that is not a finite number.

### rm_thinfilm_pseudo_dielectric

**In plain words:** Tells you the one material property that would give the measured reflection if the sample was one bare, flat material. You need it for a quick check of a measurement.

**Call:**

```cobol
           CALL 'rm_thinfilm_pseudo_dielectric' USING
               BY REFERENCE R-P R-S
               BY VALUE AMBIENT ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `R-P`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `R-S`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `AMBIENT`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `r_p`: complex reflection coefficient for P light. Finite parts.
- `r_s`: complex reflection coefficient for S light. Finite parts. It is not 0.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `angle`: angle of incidence in radians. Above 0 and less than pi/2.

**Result:** A complex number: the pseudo dielectric function.

**It fails when:** A part is not finite. `r_s` is 0 or `r_p / r_s` is -1. A result that is not a finite number.

### rm_thinfilm_film_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from one film on a substrate. You need it when you combine the phase with other results.

**Call:**

```cobol
           CALL 'rm_thinfilm_film_reflection' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE FILM SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `FILM`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_film_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through one film into the substrate. You need it when you combine the phase with other results.

**Call:**

```cobol
           CALL 'rm_thinfilm_film_transmission' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE FILM SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `FILM`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_film_reflectance

**In plain words:** Tells you how much of the light one film reflects. You need it to design a mirror or an anti-reflection coating.

**Call:**

```cobol
           CALL 'rm_thinfilm_film_reflectance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE FILM SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `FILM`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that is reflected.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_film_transmittance

**In plain words:** Tells you how much of the light goes through one film into the substrate. You need it to design a filter or a window coating.

**Call:**

```cobol
           CALL 'rm_thinfilm_film_transmittance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE FILM SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `FILM`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `film`: one layer, with a complex refractive index (n + i k) and a thickness. n is finite and above 0. k is finite and 0 or more. The thickness is finite and 0 or more, in the same length unit as the wavelength.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: the share of the light power that goes through.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

### rm_thinfilm_stack_reflection

**In plain words:** Tells you the size and phase of the reflected light wave from a stack of layers. You need it to combine the phase with other results.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_reflection' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_stack_transmission

**In plain words:** Tells you the size and phase of the light wave that goes through a stack of layers. You need it to combine the phase with other results.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_transmission' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A complex number: the amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_stack_reflectance

**In plain words:** Tells you how much of the light a stack of layers reflects. You need it to design mirrors, filters and anti-reflection coatings.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_reflectance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_stack_transmittance

**In plain words:** Tells you how much of the light goes through a stack of layers. You need it to design filters and windows.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_transmittance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The light power in the ambient is 0 or less. A result that is not a finite number.

### rm_thinfilm_stack_absorptance

**In plain words:** Tells you how much of the light the layers absorb. You need it to find the heat in a coating or the loss in a mirror.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_absorptance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength). An empty list means a bare surface.
- `substrate`: complex refractive index (n + i k) of the material under the layers. No unit. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1: one minus the reflectance minus the transmittance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_normal_index

**In plain words:** Tells you how fast a light wave moves toward a boundary in a material, at a given angle. You need it as a step to other boundary results.

**Call:**

```cobol
           CALL 'rm_thinfilm_normal_index' USING
               BY REFERENCE INDEX
               BY VALUE TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `INDEX`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `index`: complex refractive index (n + i k). n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the index of the wave along the normal.

**It fails when:** An input is outside the limits above. The result is not finite.

### rm_thinfilm_fresnel_reflection

**In plain words:** Tells you the size and phase of the reflected wave at one boundary. You need it when you build a stack by hand.

**Call:**

```cobol
           CALL 'rm_thinfilm_fresnel_reflection' USING
               BY VALUE POLARIZATION
               BY REFERENCE INCIDENT TRANSMITTED
               BY VALUE TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `INCIDENT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TRANSMITTED`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude reflection coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### rm_thinfilm_fresnel_transmission

**In plain words:** Tells you the size and phase of the wave that crosses one boundary. You need it when you build a stack by hand.

**Call:**

```cobol
           CALL 'rm_thinfilm_fresnel_transmission' USING
               BY VALUE POLARIZATION
               BY REFERENCE INCIDENT TRANSMITTED
               BY VALUE TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `INCIDENT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TRANSMITTED`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A complex number: the Fresnel amplitude transmission coefficient.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### rm_thinfilm_interface_reflectance

**In plain words:** Tells you how much of the light one boundary reflects. You need it to find the loss at a glass surface.

**Call:**

```cobol
           CALL 'rm_thinfilm_interface_reflectance' USING
               BY VALUE POLARIZATION
               BY REFERENCE INCIDENT TRANSMITTED
               BY VALUE TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `INCIDENT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TRANSMITTED`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0. A result that is not a finite number.

### rm_thinfilm_interface_transmittance

**In plain words:** Tells you how much of the light goes through one boundary. You need it to find how much light a surface lets in.

**Call:**

```cobol
           CALL 'rm_thinfilm_interface_transmittance' USING
               BY VALUE POLARIZATION
               BY REFERENCE INCIDENT TRANSMITTED
               BY VALUE TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `INCIDENT`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TRANSMITTED`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `incident`: complex refractive index (n + i k) of the medium that the light comes from. n is finite and above 0. k is finite and 0 or more.
- `transmitted`: complex refractive index (n + i k) of the medium that the light enters. n is finite and above 0. k is finite and 0 or more.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. The Fresnel denominator is 0, or the light power in the first medium is 0 or less. A result that is not a finite number.

### rm_thinfilm_internal_transmittance

**In plain words:** Tells you what share of the light power crosses a layer once, with no boundary loss. You need it to find how much a thick absorbing plate dims the light.

**Call:**

```cobol
           CALL 'rm_thinfilm_internal_transmittance' USING
               BY REFERENCE LAYER
               BY VALUE TANGENTIAL-INDEX WAVELENGTH
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `LAYER`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `layer`: a layer with a complex index and a thickness (limits as for a film).
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_cascade_reflectance

**In plain words:** Tells you the total reflection of a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:**

```cobol
           CALL 'rm_thinfilm_cascade_reflectance' USING
               BY VALUE FRONT-REFLECTANCE FRONT-TRANSMITTANCE FRONT-REFLECTANCE-BACK FRONT-TRANSMITTANCE-BACK BACK-REFLECTANCE INTERNAL
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `FRONT-REFLECTANCE`: `COMP-2`, by value.
- `FRONT-TRANSMITTANCE`: `COMP-2`, by value.
- `FRONT-REFLECTANCE-BACK`: `COMP-2`, by value.
- `FRONT-TRANSMITTANCE-BACK`: `COMP-2`, by value.
- `BACK-REFLECTANCE`: `COMP-2`, by value.
- `INTERNAL`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `front_reflectance`: reflectance of the front surface from outside. A finite number from 0 to 1.
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `front_transmittance_back`: transmittance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total reflectance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### rm_thinfilm_cascade_transmittance

**In plain words:** Tells you the total light that goes through a thick layer when you know the values of its two surfaces. You need it when you work with surface values that you measured.

**Call:**

```cobol
           CALL 'rm_thinfilm_cascade_transmittance' USING
               BY VALUE FRONT-TRANSMITTANCE FRONT-REFLECTANCE-BACK BACK-REFLECTANCE BACK-TRANSMITTANCE INTERNAL
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `FRONT-TRANSMITTANCE`: `COMP-2`, by value.
- `FRONT-REFLECTANCE-BACK`: `COMP-2`, by value.
- `BACK-REFLECTANCE`: `COMP-2`, by value.
- `BACK-TRANSMITTANCE`: `COMP-2`, by value.
- `INTERNAL`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `front_transmittance`: transmittance of the front surface from outside. A finite number from 0 to 1.
- `front_reflectance_back`: reflectance of the front surface from inside. A finite number from 0 to 1.
- `back_reflectance`: reflectance of the back surface from inside. A finite number from 0 to 1.
- `back_transmittance`: transmittance of the back surface from inside. A finite number from 0 to 1.
- `internal`: internal transmittance of the layer. A finite number from 0 to 1.

**Result:** A number: the total transmittance.

**It fails when:** An input is not finite or is outside 0 to 1. The result is not finite.

### rm_thinfilm_slab_reflectance

**In plain words:** Tells you how much light a thick plate reflects, with no fringes. You need it for a window, a lens or a wafer under broad-band light.

**Call:**

```cobol
           CALL 'rm_thinfilm_slab_reflectance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE SLAB
               BY VALUE EXIT WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `SLAB`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `EXIT`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_slab_transmittance

**In plain words:** Tells you how much light goes through a thick plate, with no fringes. You need it for a window, a filter glass or a wafer under broad-band light.

**Call:**

```cobol
           CALL 'rm_thinfilm_slab_transmittance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE SLAB
               BY VALUE EXIT WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `SLAB`: one entry `RM-LAYER(K)` of `RM-LAYER-TABLE`, by reference.
- `EXIT`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `slab`: the plate, with a complex index and a thickness (limits as for a film).
- `exit`: refractive index of the medium behind the plate. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `angle`: angle of the light from the normal (the line at a right angle to the surface). Radians. At least 0 and less than pi/2 (90 degrees).

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_quarter_wave_thickness

**In plain words:** Tells you how thick a layer must be for a quarter-wave coating at your wavelength. You need it when you start a coating design.

**Call:**

```cobol
           CALL 'rm_thinfilm_quarter_wave_thickness' USING
               BY VALUE INDEX WAVELENGTH TANGENTIAL-INDEX
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `INDEX`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `TANGENTIAL-INDEX`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `index`: refractive index of the layer. No unit. A finite number above 0.
- `wavelength`: wavelength of the light in vacuum. Same length unit as the thicknesses (for example nanometres). A finite number above 0.
- `tangential_index`: the ambient index times the sine of the angle of incidence. No unit. A finite number, 0 or more. Use 0 for light that goes straight in. It must be less than `index`.

**Result:** The thickness, in the same length unit as the wavelength.

**It fails when:** An input is outside the limits above. `tangential_index` is equal to or more than `index`. A result that is not a finite number.

### rm_thinfilm_bragg_reflectance

**In plain words:** Tells you how much light a quarter-wave mirror reflects at its design wavelength. You need it to decide how many layer pairs a mirror needs.

**Call:**

```cobol
           CALL 'rm_thinfilm_bragg_reflectance' USING
               BY VALUE HIGH LOW PAIRS AMBIENT SUBSTRATE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `HIGH`: `COMP-2`, by value.
- `LOW`: `COMP-2`, by value.
- `PAIRS`: `BINARY-LONG UNSIGNED`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `SUBSTRATE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `high`: index of the high-index layer, next to the ambient. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.
- `pairs`: number of high and low layer pairs. A whole number, 0 or more.
- `ambient`: refractive index of the medium that the light comes from. No unit. A finite number above 0.
- `substrate`: real refractive index of the substrate. A finite number above 0.

**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_bragg_bandwidth

**In plain words:** Tells you how wide the band of high reflection of a quarter-wave mirror is. You need it to choose the two materials for a mirror of a given width.

**Call:**

```cobol
           CALL 'rm_thinfilm_bragg_bandwidth' USING
               BY VALUE HIGH LOW
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `HIGH`: `COMP-2`, by value.
- `LOW`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `high`: index of the high-index layer. A finite number above 0.
- `low`: index of the low-index layer. A finite number above 0.

**Result:** The full width of the band, as a fraction of the design wavelength (in units of design wavelength divided by wavelength).

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_incoherent_stack_reflectance

**In plain words:** Tells you the share of the light that the stack sends back, when the layers are thick and the light waves of the layers do not add up (power adds, not amplitude). You need it for a thick plate or a substrate.

**Call:**

```cobol
           CALL 'rm_thinfilm_incoherent_stack_reflectance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN EXIT-INDEX WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `EXIT-INDEX`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `exit`: real refractive index of the medium that the light leaves into. Finite, above 0.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.


**Result:** A number from 0 to 1: the reflectance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_incoherent_stack_transmittance

**In plain words:** Tells you the share of the light that goes through the stack, when the layers are thick and the light waves of the layers do not add up (power adds, not amplitude). You need it for a thick plate or a substrate.

**Call:**

```cobol
           CALL 'rm_thinfilm_incoherent_stack_transmittance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN EXIT-INDEX WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `EXIT-INDEX`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `exit`: real refractive index of the medium that the light leaves into. Finite, above 0.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.


**Result:** A number from 0 to 1: the transmittance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_incoherent_stack_absorptance

**In plain words:** Tells you the share of the light that the stack absorbs, when the layers are thick and the light waves of the layers do not add up (power adds, not amplitude). You need it for a thick plate or a substrate.

**Call:**

```cobol
           CALL 'rm_thinfilm_incoherent_stack_absorptance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN EXIT-INDEX WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `EXIT-INDEX`: `COMP-2`, by value.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `exit`: real refractive index of the medium that the light leaves into. Finite, above 0.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.


**Result:** A number from 0 to 1: the absorptance.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_stack_layer_absorptance

**In plain words:** Tells you how much of the light one chosen layer absorbs. You need it to find which layer heats up.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_layer_absorptance' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY VALUE LAYER
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `LAYER`: `BINARY-DOUBLE UNSIGNED`, by value: the index of the layer, counted from 0.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `substrate`: complex refractive index (n + i k) of the material under the layers. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.
- `layer`: index of the layer, from 0. Less than the number of layers.


**Result:** A number from 0 to 1.

**It fails when:** An input is outside the limits above. `layer` is not less than the number of layers. A result that is not a finite number.

### rm_thinfilm_stack_layer_absorptances

**In plain words:** Tells you how much of the light each layer absorbs, in one call. You need it for the heat budget of a whole coating.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_layer_absorptances' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: table of `COMP-2`, `OCCURS` one for each layer, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `substrate`: complex refractive index (n + i k) of the material under the layers. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.


**Result:** One number for each layer, from the ambient side, each from 0 to 1.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_stack_flux_at

**In plain words:** Tells you the light power flow at a depth inside one layer. You need it to see how the light fades in a layer.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_flux_at' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY VALUE LAYER DEPTH
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `LAYER`: `BINARY-DOUBLE UNSIGNED`, by value: the index of the layer, counted from 0.
- `DEPTH`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `substrate`: complex refractive index (n + i k) of the material under the layers. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.
- `layer`: index of the layer, from 0.
- `depth`: distance from the top face of the layer, same length unit as the thicknesses. From 0 to the thickness of the layer.


**Result:** The power flow at the depth, as a share of the power of the incoming light.

**It fails when:** An input is outside the limits above. `layer` or `depth` is out of range. A result that is not a finite number.

### rm_thinfilm_stack_absorption_density

**In plain words:** Tells you how fast the layer takes power from the light at a depth inside it. You need it for heat sources in a model of a coating.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_absorption_density' USING
               BY VALUE POLARIZATION AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY VALUE LAYER DEPTH
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `POLARIZATION`: `BINARY-LONG`, by value.
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `LAYER`: `BINARY-DOUBLE UNSIGNED`, by value: the index of the layer, counted from 0.
- `DEPTH`: `COMP-2`, by value.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `polarization`: the way the light wave swings. `S` or `P`.
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `substrate`: complex refractive index (n + i k) of the material under the layers. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.
- `layer`: index of the layer, from 0.
- `depth`: distance from the top face of the layer, same length unit as the thicknesses. From 0 to the thickness of the layer.


**Result:** The absorbed power at the depth in a unit of depth, as a share of the power of the incoming light.

**It fails when:** An input is outside the limits above. `layer` or `depth` is out of range. A result that is not a finite number.

### rm_thinfilm_stack_ellipsometric_angles

**In plain words:** Tells you the two ellipsometer angles, psi and delta, of a whole stack. You need it to compare a stack with an ellipsometer measurement.

**Call:**

```cobol
           CALL 'rm_thinfilm_stack_ellipsometric_angles' USING
               BY VALUE AMBIENT
               BY REFERENCE LAYERS
               BY VALUE LAYERS-LEN
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `AMBIENT`: `COMP-2`, by value.
- `LAYERS`: table `RM-LAYER-TABLE`, passed at its first entry; the length is the next argument, by reference.
- `LAYERS-LEN`: `BINARY-DOUBLE UNSIGNED`, by value.
- `SUBSTRATE`: group `RM-COMPLEX` (`RE`, `IM`, both `COMP-2`), by reference.
- `WAVELENGTH`: `COMP-2`, by value.
- `ANGLE`: `COMP-2`, by value.
- `RESULT`: table of 2 `COMP-2`, `OCCURS 2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `ambient`: refractive index of the medium that the light comes from. A finite number above 0.
- `layers`: the list of layers, from the ambient side to the substrate side. Each layer has a complex index (n finite and above 0, k finite and 0 or more) and a thickness (finite, 0 or more, same length unit as the wavelength).
- `substrate`: complex refractive index (n + i k) of the material under the layers. n is finite and above 0. k is finite and 0 or more.
- `wavelength`: wavelength in vacuum, same length unit as the thicknesses. Finite, above 0.
- `angle`: angle from the normal, in radians. At least 0 and less than pi/2.


**Result:** Two numbers `[psi, delta]` in radians. psi is from 0 to pi/2. delta is from -pi to pi.

**It fails when:** An input is outside the limits above. A result that is not a finite number.

### rm_thinfilm_xyz_from_cielab

**In plain words:** Tells you the colour values X, Y and Z from a CIELAB colour. It is the way back from `rm_thinfilm_cielab`.

**Call:**

```cobol
           CALL 'rm_thinfilm_xyz_from_cielab' USING
               BY REFERENCE LAB WHITE RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `LAB`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `WHITE`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `lab`: `[L*, a*, b*]`. Finite numbers.
- `white`: the colour values of the white light. Finite numbers above 0.

**Result:** Three numbers `[X, Y, Z]`.

**It fails when:** `lab` or `white` has a value that is not finite. `white` has a value that is 0 or less. A result that is not a finite number.

### rm_thinfilm_cielch

**In plain words:** Tells you a CIELAB colour as lightness, chroma and hue angle. You need it to talk about colour as people do: how strong and which tint.

**Call:**

```cobol
           CALL 'rm_thinfilm_cielch' USING
               BY REFERENCE LAB RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `LAB`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `lab`: `[L*, a*, b*]`. Finite numbers.

**Result:** Three numbers `[L*, C*, h]`. The hue angle h is in degrees, from 0 up to 360.

**It fails when:** A value of `lab` is not finite. A result that is not a finite number.

### rm_thinfilm_delta_e76

**In plain words:** Tells you the distance of two colours in CIELAB (the plain distance of 1976). You need it to say if two coatings look the same.

**Call:**

```cobol
           CALL 'rm_thinfilm_delta_e76' USING
               BY REFERENCE LAB1 LAB2 RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `LAB1`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `LAB2`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `lab1`: `[L*, a*, b*]` of the first colour. Finite numbers.
- `lab2`: `[L*, a*, b*]` of the second colour. Finite numbers.

**Result:** One number, 0 or more. 0 means the same colour.

**It fails when:** A value is not finite. A result that is not a finite number.

### rm_thinfilm_delta_e2000

**In plain words:** Tells you the colour difference of two colours by the CIEDE2000 formula, which is closer to what the eye sees. You need it to say if two coatings look the same.

**Call:**

```cobol
           CALL 'rm_thinfilm_delta_e2000' USING
               BY REFERENCE LAB1 LAB2 RESULT DETAIL RETURNING RC
```

**Types of the arguments, in order:**
- `LAB1`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `LAB2`: table of 3 `COMP-2`, `OCCURS 3`, by reference.
- `RESULT`: `COMP-2`, by reference.
- `DETAIL`: the error detail group (208 bytes), by reference.

`RC` is 0 on success. The angle, thickness and wavelength units are those named in the inputs.

**Inputs:**
- `lab1`: `[L*, a*, b*]` of the first colour. Finite numbers.
- `lab2`: `[L*, a*, b*]` of the second colour. Finite numbers.

**Result:** One number, 0 or more. 0 means the same colour.

**It fails when:** A value is not finite. A result that is not a finite number.

### rm_thinfilm_version

**In plain words:** Tells you the version of the library. You need it to put the version in a log or a report.

**Call:**

```cobol
       01 VERSION-PTR USAGE POINTER.
           CALL 'rm_thinfilm_version' RETURNING VERSION-PTR
```

**Types of the arguments, in order:**
- None. The function returns a `POINTER` to a text that ends with a zero byte (a C string). `SET ADDRESS OF` a text item to it to read the text. The library owns the text: do not change it or free it.

**Inputs:**
- None.

**Result:** The version text, for example `0.1.0`.

**It fails when:** It does not fail.

### Example: Angles and one boundary

```cobol
      * Angles: the critical angle of glass to air.
           CALL 'rm_thinfilm_critical_angle' USING
               BY VALUE N-GLASS N-AIR
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'critical_angle ' SHOW ' status ' RC
      * One boundary: P reflectance, air to glass, at 30 degrees.
           MOVE 0.5 TO TANGENTIAL
           CALL 'rm_thinfilm_interface_reflectance' USING
               BY VALUE RM-POLARIZATION-P
               BY REFERENCE INCIDENT-INDEX SUBSTRATE
               BY VALUE TANGENTIAL
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'interface_reflectance ' SHOW ' status ' RC
```

Output:

```text
critical_angle  000.729727 status +0000000000
interface_reflectance  000.025249 status +0000000000
```

### Example: One film and many layers

```cobol
      * One film: a quarter-wave layer of index 1.38 on glass.
           MOVE 1.38 TO RM-LAYER-INDEX-RE(1)
           MOVE 0.0 TO RM-LAYER-INDEX-IM(1)
           MOVE 99.637 TO RM-LAYER-THICKNESS(1)
           CALL 'rm_thinfilm_film_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER(1) SUBSTRATE
               BY VALUE WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'film_reflectance ' SHOW ' status ' RC
      * Many layers: the same layer as a stack of one.
           CALL 'rm_thinfilm_stack_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER-TABLE
               BY VALUE LAYER-COUNT
               BY REFERENCE SUBSTRATE
               BY VALUE WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'stack_reflectance ' SHOW ' status ' RC
```

Output:

```text
film_reflectance  000.014110 status +0000000000
stack_reflectance  000.014110 status +0000000000
```

### Example: A thick plate

```cobol
      * A thick plate: the slab of the same layer.
           MOVE 1000000.0 TO RM-LAYER-THICKNESS(1)
           CALL 'rm_thinfilm_slab_reflectance' USING
               BY VALUE RM-POLARIZATION-S N-AIR
               BY REFERENCE RM-LAYER(1)
               BY VALUE N-AIR WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'slab_reflectance ' SHOW ' status ' RC
```

Output:

```text
slab_reflectance  000.049717 status +0000000000
```

### Example: Design

```cobol
      * Design: the quarter-wave thickness and a mirror of 5 pairs.
           CALL 'rm_thinfilm_quarter_wave_thickness' USING
               BY VALUE LOW WAVELENGTH ZERO-ANGLE
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'quarter_wave_thickness ' SHOW ' status ' RC
           CALL 'rm_thinfilm_bragg_reflectance' USING
               BY VALUE HIGH LOW PAIRS N-AIR N-GLASS
               BY REFERENCE RESULT DETAIL RETURNING RC
           MOVE RESULT TO SHOW
           DISPLAY 'bragg_reflectance ' SHOW ' status ' RC
```

Output:

```text
quarter_wave_thickness  099.637681 status +0000000000
bragg_reflectance  000.984004 status +0000000000
```

### Example: Colour

```cobol
      * Colour: X, Y and Z of one sample, then the chromaticity.
           CALL 'rm_thinfilm_tristimulus' USING
               BY REFERENCE SPECTRUM X-WEIGHT Y-WEIGHT Z-WEIGHT
               BY VALUE SAMPLE-COUNT
               BY REFERENCE XYZ DETAIL RETURNING RC
           MOVE XYZ-VALUE(1) TO SHOW
           MOVE XYZ-VALUE(2) TO SHOW-2
           MOVE XYZ-VALUE(3) TO SHOW-3
           DISPLAY 'tristimulus ' SHOW ' ' SHOW-2 ' ' SHOW-3
               ' status ' RC
           CALL 'rm_thinfilm_chromaticity' USING
               BY REFERENCE XYZ PAIR-OUT DETAIL RETURNING RC
           MOVE PAIR-VALUE(1) TO SHOW
           MOVE PAIR-VALUE(2) TO SHOW-2
           DISPLAY 'chromaticity ' SHOW ' ' SHOW-2 ' status ' RC
```

Output:

```text
tristimulus  050.000000  100.000000  025.000000 status +0000000000
chromaticity  000.285714  000.571428 status +0000000000
```

### Example: Ellipsometry

```cobol
      * Ellipsometry: the angles of two reflection waves.
           CALL 'rm_thinfilm_ellipsometric_angles' USING
               BY REFERENCE R-P R-S PAIR-OUT DETAIL RETURNING RC
           MOVE PAIR-VALUE(1) TO SHOW
           MOVE PAIR-VALUE(2) TO SHOW-2
           DISPLAY 'ellipsometric_angles ' SHOW ' ' SHOW-2
               ' status ' RC
```

Output:

```text
ellipsometric_angles  000.463647  000.000000 status +0000000000
```

## Not in this language

Not in this language: chromaticity_batch, delta_e76_batch, ideal_ar_index_batch, batch_kernel. The batch functions are in the Rust library only.

## Release notes

### Unreleased

The page has a section for each function of the C library that `docs/pages/functions.md` names, and
one example for each group of functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-thinfilm/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
