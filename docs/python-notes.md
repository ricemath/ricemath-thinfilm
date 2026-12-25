# pyrmaththinfilm: notes for Python users

## Number types

Real inputs accept Python `int` and `float`. Real results are Python `float` values.
Complex inputs accept Python `complex` or `Complex`. Complex results are `Complex` values.
Each function has an `_f32` form with the suffix `_f32`, for example `brewster_angle_f32`.
The `_f32` form uses single precision in the calculation.

```python
import pyrmaththinfilm as thinfilm

print(f"{thinfilm.brewster_angle(1, 1.5):.6f}")
print(f"{thinfilm.brewster_angle_f32(1.0, 1.5):.4f}")
```

## Layers and sequences

A layer is a `Layer` or an `(index, thickness)` pair. A stack has at most 64 layers.
Arrays of reals, for example a spectrum, come in as a list, a tuple or another object of reals.
The pyo3 module also reads an object that has a buffer of the right type.
Results with more than one value are a tuple or a named result such as `Lab`.

```python
import pyrmaththinfilm as thinfilm

layers = [(complex(1.38, 0.0), 99.6)]
s = thinfilm.Polarization.S
print(f"{thinfilm.stack_reflectance(s, 1.0, layers, complex(1.5, 0.0), 550.0, 0.3):.6f}")
```

## NaN and infinity

When the input is valid but the result is nonfinite or undefined, the call raises `NoValueError`.
The error table of `docs/python.md` lists this case.

## Exceptions

Every failed call raises a subclass of `ThinfilmError`. The class follows the status code of the C library.

| Class | Status kind | Also a |
|---|---|---|
| `InvalidInputError` | 1 | `ValueError` |
| `NoValueError` | 2 | `ArithmeticError` |
| `NullPointerError` | 3 | `ValueError` |
| `PanicError` | 4 | `RuntimeError` |
| `UnknownError` | any other | `RuntimeError` |

An error has the attributes `status`, `kind`, `kind_name`, `name` and `reason`.

```python
import pyrmaththinfilm as thinfilm

try:
    thinfilm.critical_angle(1.0, 1.5)
except thinfilm.NoValueError as error:
    print(error.kind_name)
```

## Keyword arguments

Each parameter can be given by position or by name.
The names follow the C order, for example `incident` and `transmitted`.

```python
import pyrmaththinfilm as thinfilm

print(f"{thinfilm.brewster_angle(incident=1.0, transmitted=1.5):.6f}")
```

## Threads and the GIL

The pyo3 module releases the GIL while the Rust code runs (it uses `detach`).
The test `python/tests/test_threads.py` compares calls in threads with serial calls.

## Which layer is in use

The package uses the pyo3 module when it is present. Otherwise it uses the ctypes layer.
The string `pyrmaththinfilm._NATIVE` is `"pyo3"` or `"ctypes"`.

```python
import pyrmaththinfilm as thinfilm

print(thinfilm._NATIVE in ("pyo3", "ctypes"))
```

## Differences from the Rust API

- Angles are in radians. Thickness and wavelength use one length unit that you choose.
- A function that returns a pair or a triple returns a tuple or a named result.
- Rust errors become exception classes.
- The Python names are the same as the Rust function names.

## Source package and free-threaded Python

The source package holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built file. The pyo3 module links the C interface crate and keeps every exported C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads the C functions from the module file when no other C library is found.
The free-threaded wheel is built with `--no-default-features --features free-threaded`; the module then declares `gil_used = false`, and Python 3.14t keeps the interpreter lock off after the import.
Both are built by `.github/workflows/wheels.yml` (jobs `sdist` and `freethreaded`); their artifacts are named `extra-...`, so the job `publish` does not upload them.
