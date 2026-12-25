# ricemath-thinfilm for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-thinfilm/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-thinfilm/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-thinfilm/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-thinfilm/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-thinfilm/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-thinfilm/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-thinfilm/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-thinfilm/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-thinfilm/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-thinfilm/blob/main/cobol/README.md)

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
