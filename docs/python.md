# Python

## Status

The `pyrmaththinfilm` package in `python/` is packaged as abi3 wheels named
`pyrmaththinfilm` (tag `cp311-abi3-<platform>`, Python 3.11 or later). The wheel uses
the compiled pyo3 module `pyrmaththinfilm._native_pyo3`: `import pyrmaththinfilm` takes
the functions, result classes and error classes from that module. The wheel also
holds the ctypes layer (`_native.py`, `_functions.py`, `_errors.py`); the package
uses it only when `pyrmaththinfilm._native_pyo3` cannot be imported, for example in
the source tree with `PYTHONPATH=python`. Both layers have the same public names,
signatures, defaults, error classes, fields and messages. The package uses only
the Python standard library at runtime. Tests use pytest; the package itself does not.

## Install

```sh
pip install pyrmaththinfilm
```

```python
import pyrmaththinfilm
```

The package needs Python 3.11 or later. The wheels are built by
`.github/workflows/wheels.yml` (maturin-action) for Linux
x86_64 and aarch64 (manylinux 2.28), macOS x86_64 and arm64, and Windows AMD64.
To build from source, you need cargo and maturin:

```sh
(cd python && maturin build --release --locked -o ../target/wheels)
```

`python/pyproject.toml` uses the maturin backend with `bindings = "pyo3"`,
`module-name = "pyrmaththinfilm._native_pyo3"` and the manifest `python/pyo3/Cargo.toml`
(pyo3 `=0.30.1`, feature `abi3-py311`). The gate step "Python: wheel build (maturin,
pyo3), install and replay" builds the wheel from the head, installs it in a fresh
virtual environment, checks that `import pyrmaththinfilm` uses `pyrmaththinfilm._native_pyo3`
and runs the fixture replay (`python/tests/test_replay.py`) and
`python/tests/test_pyo3_wheel.py` through it.

The ctypes loader tries, in order: `RICEMATH_THINFILM_LIB`, the `_lib/` folder next
to `_native.py`, then `target/release/` of this checkout. The wheel holds no C
library, so the ctypes fallback of an installed wheel needs `RICEMATH_THINFILM_LIB`.

## ctypes and pyo3 call overhead

The pyo3 module calls the Rust core directly; the ctypes layer converts each
argument to a ctypes value and calls the C library. Measure one scalar call in the installed wheel with `timeit` on
`pyrmaththinfilm.brewster_angle` (pyo3) and `pyrmaththinfilm._functions.FUNCTIONS["brewster_angle"]`
(ctypes, needs `RICEMATH_THINFILM_LIB`). The pyo3 call has no ctypes argument
conversion, so it has less overhead per call.

## Why ctypes

`ctypes` calls the existing C library, so the source tree can run Python without a
Python extension compiler. The C library wraps the Rust core. The same
implementation supplies both precisions.

## Setup

From the repository root, build the C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-thinfilm-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the release
shared library under this checkout's `target/release/`: on Linux,
`libricemath_thinfilm_capi.so`; on macOS, `libricemath_thinfilm_capi.dylib`;
on Windows, `ricemath_thinfilm_capi.dll`. To use another build, set an absolute
path (the environment variable takes precedence over the default):

```sh
PYTHONPATH=python RICEMATH_THINFILM_LIB=/absolute/path/libricemath_thinfilm_capi.so python3 python/examples/example.py
```

A missing file raises `LibraryNotFoundError` during import and names the selected
path, the installed wheel path and the default path. `pyrmaththinfilm.__version__` comes from the loaded library.

## API

Import with `import pyrmaththinfilm as thinfilm`. Functions take positional or
keyword arguments in C input order, omitting pointers, lengths, output and detail
arguments. Use `help(thinfilm.film_reflectance)` for a signature. See the
[C guide](c-api.md) and [specifications](../spec/) for domains and conventions.
Every function has an unsuffixed f64 form and an `_f32` form. Python numbers are
converted to the selected C precision; both forms return Python floats for real
components. All indices are dimensionless; thickness and vacuum wavelength use
one caller length unit, and angles use radians. Colour weights are caller inputs.

Complex inputs accept Python `complex` or `Complex`; layers accept `Layer` or
`(index, thickness)` pairs. Layer sequences start at the ambient side and contain
at most 64 layers. Triples accept three-value iterables. `tristimulus` takes four
sequences; the caller must supply matching lengths. Shape, signature or ctypes
conversion failures can raise Python `ValueError`, `TypeError` or ctypes errors
before any C call. Frozen result records are iterable, as are returned tuples.

| Python name | C function or representation | Result or meaning |
|---|---|---|
| `XYZ` | x, y, z | Tristimulus values |
| `Chromaticity` | x, y | Chromaticity coordinates |
| `Complex` | re, im | Complex result; complex(value) converts to Python complex |
| `InvalidInputError` | kind 1; also ValueError | Input outside its domain |
| `LCh` | lightness, chroma, hue | CIELCh coordinates; hue in radians |
| `Lab` | lightness, a, b | CIELAB coordinates |
| `Layer` | index, thickness | One input layer |
| `LibraryNotFoundError` | OSError | Shared library file missing during import |
| `NearLimitWarning` | UserWarning | Input near a range limit; see the last section of this page |
| `NoValueError` | kind 2; also ArithmeticError | Valid input with undefined or nonfinite result |
| `NullPointerError` | kind 3; also ValueError | Required C pointer is null |
| `PanicError` | kind 4; also RuntimeError | Captured native panic |
| `PhaseShifts` | s, p | TIR phase shifts in radians |
| `Polarization` | int32_t | S = 0, P = 1 |
| `ThinfilmError` | Exception | Base class for native failures |
| `UnknownError` | other kinds; also RuntimeError | Unrecognized native failure |
| `brewster_angle` | `rm_thinfilm_brewster_angle` | float |
| `brewster_angle_f32` | `rm_thinfilm_brewster_angle_f32` | float |
| `critical_angle` | `rm_thinfilm_critical_angle` | float |
| `critical_angle_f32` | `rm_thinfilm_critical_angle_f32` | float |
| `refraction_angle` | `rm_thinfilm_refraction_angle` | float |
| `refraction_angle_f32` | `rm_thinfilm_refraction_angle_f32` | float |
| `tir_phase_shifts` | `rm_thinfilm_tir_phase_shifts` | PhaseShifts |
| `tir_phase_shifts_f32` | `rm_thinfilm_tir_phase_shifts_f32` | PhaseShifts |
| `tir_phase_difference` | `rm_thinfilm_tir_phase_difference` | float |
| `tir_phase_difference_f32` | `rm_thinfilm_tir_phase_difference_f32` | float |
| `penetration_depth` | `rm_thinfilm_penetration_depth` | float |
| `penetration_depth_f32` | `rm_thinfilm_penetration_depth_f32` | float |
| `tristimulus` | `rm_thinfilm_tristimulus` | XYZ |
| `tristimulus_f32` | `rm_thinfilm_tristimulus_f32` | XYZ |
| `chromaticity` | `rm_thinfilm_chromaticity` | Chromaticity |
| `chromaticity_f32` | `rm_thinfilm_chromaticity_f32` | Chromaticity |
| `cielab` | `rm_thinfilm_cielab` | Lab |
| `cielab_f32` | `rm_thinfilm_cielab_f32` | Lab |
| `xyz_from_cielab` | `rm_thinfilm_xyz_from_cielab` | XYZ |
| `xyz_from_cielab_f32` | `rm_thinfilm_xyz_from_cielab_f32` | XYZ |
| `cielch` | `rm_thinfilm_cielch` | LCh |
| `cielch_f32` | `rm_thinfilm_cielch_f32` | LCh |
| `delta_e76` | `rm_thinfilm_delta_e76` | float |
| `delta_e76_f32` | `rm_thinfilm_delta_e76_f32` | float |
| `delta_e2000` | `rm_thinfilm_delta_e2000` | float |
| `delta_e2000_f32` | `rm_thinfilm_delta_e2000_f32` | float |
| `normal_index` | `rm_thinfilm_normal_index` | Complex |
| `normal_index_f32` | `rm_thinfilm_normal_index_f32` | Complex |
| `fresnel_reflection` | `rm_thinfilm_fresnel_reflection` | Complex |
| `fresnel_reflection_f32` | `rm_thinfilm_fresnel_reflection_f32` | Complex |
| `fresnel_transmission` | `rm_thinfilm_fresnel_transmission` | Complex |
| `fresnel_transmission_f32` | `rm_thinfilm_fresnel_transmission_f32` | Complex |
| `interface_reflectance` | `rm_thinfilm_interface_reflectance` | float |
| `interface_reflectance_f32` | `rm_thinfilm_interface_reflectance_f32` | float |
| `interface_transmittance` | `rm_thinfilm_interface_transmittance` | float |
| `interface_transmittance_f32` | `rm_thinfilm_interface_transmittance_f32` | float |
| `rough_reflection` | `rm_thinfilm_rough_reflection` | Complex |
| `rough_reflection_f32` | `rm_thinfilm_rough_reflection_f32` | Complex |
| `debye_waller_reflection` | `rm_thinfilm_debye_waller_reflection` | Complex |
| `debye_waller_reflection_f32` | `rm_thinfilm_debye_waller_reflection_f32` | Complex |
| `rough_transmission` | `rm_thinfilm_rough_transmission` | Complex |
| `rough_transmission_f32` | `rm_thinfilm_rough_transmission_f32` | Complex |
| `rough_interface_reflectance` | `rm_thinfilm_rough_interface_reflectance` | float |
| `rough_interface_reflectance_f32` | `rm_thinfilm_rough_interface_reflectance_f32` | float |
| `film_reflection` | `rm_thinfilm_film_reflection` | Complex |
| `film_reflection_f32` | `rm_thinfilm_film_reflection_f32` | Complex |
| `film_transmission` | `rm_thinfilm_film_transmission` | Complex |
| `film_transmission_f32` | `rm_thinfilm_film_transmission_f32` | Complex |
| `film_reflectance` | `rm_thinfilm_film_reflectance` | float |
| `film_reflectance_f32` | `rm_thinfilm_film_reflectance_f32` | float |
| `film_transmittance` | `rm_thinfilm_film_transmittance` | float |
| `film_transmittance_f32` | `rm_thinfilm_film_transmittance_f32` | float |
| `film_phase_thickness` | `rm_thinfilm_film_phase_thickness` | Complex |
| `film_phase_thickness_f32` | `rm_thinfilm_film_phase_thickness_f32` | Complex |
| `film_extremum_wavelength` | `rm_thinfilm_film_extremum_wavelength` | float |
| `film_extremum_wavelength_f32` | `rm_thinfilm_film_extremum_wavelength_f32` | float |
| `film_thickness_from_fringes` | `rm_thinfilm_film_thickness_from_fringes` | float |
| `film_thickness_from_fringes_f32` | `rm_thinfilm_film_thickness_from_fringes_f32` | float |
| `internal_transmittance` | `rm_thinfilm_internal_transmittance` | float |
| `internal_transmittance_f32` | `rm_thinfilm_internal_transmittance_f32` | float |
| `cascade_reflectance` | `rm_thinfilm_cascade_reflectance` | float |
| `cascade_reflectance_f32` | `rm_thinfilm_cascade_reflectance_f32` | float |
| `cascade_transmittance` | `rm_thinfilm_cascade_transmittance` | float |
| `cascade_transmittance_f32` | `rm_thinfilm_cascade_transmittance_f32` | float |
| `slab_reflectance` | `rm_thinfilm_slab_reflectance` | float |
| `slab_reflectance_f32` | `rm_thinfilm_slab_reflectance_f32` | float |
| `slab_transmittance` | `rm_thinfilm_slab_transmittance` | float |
| `slab_transmittance_f32` | `rm_thinfilm_slab_transmittance_f32` | float |
| `incoherent_stack_reflectance` | `rm_thinfilm_incoherent_stack_reflectance` | float |
| `incoherent_stack_reflectance_f32` | `rm_thinfilm_incoherent_stack_reflectance_f32` | float |
| `incoherent_stack_transmittance` | `rm_thinfilm_incoherent_stack_transmittance` | float |
| `incoherent_stack_transmittance_f32` | `rm_thinfilm_incoherent_stack_transmittance_f32` | float |
| `incoherent_stack_absorptance` | `rm_thinfilm_incoherent_stack_absorptance` | float |
| `incoherent_stack_absorptance_f32` | `rm_thinfilm_incoherent_stack_absorptance_f32` | float |
| `quarter_wave_thickness` | `rm_thinfilm_quarter_wave_thickness` | float |
| `quarter_wave_thickness_f32` | `rm_thinfilm_quarter_wave_thickness_f32` | float |
| `bragg_reflectance` | `rm_thinfilm_bragg_reflectance` | float |
| `bragg_reflectance_f32` | `rm_thinfilm_bragg_reflectance_f32` | float |
| `ideal_ar_index` | `rm_thinfilm_ideal_ar_index` | float |
| `ideal_ar_index_f32` | `rm_thinfilm_ideal_ar_index_f32` | float |
| `quarter_wave_ar_reflectance` | `rm_thinfilm_quarter_wave_ar_reflectance` | float |
| `quarter_wave_ar_reflectance_f32` | `rm_thinfilm_quarter_wave_ar_reflectance_f32` | float |
| `v_coat_thicknesses` | `rm_thinfilm_v_coat_thicknesses` | tuple[float, float] |
| `v_coat_thicknesses_f32` | `rm_thinfilm_v_coat_thicknesses_f32` | tuple[float, float] |
| `bragg_bandwidth` | `rm_thinfilm_bragg_bandwidth` | float |
| `bragg_bandwidth_f32` | `rm_thinfilm_bragg_bandwidth_f32` | float |
| `stack_reflection` | `rm_thinfilm_stack_reflection` | Complex |
| `stack_reflection_f32` | `rm_thinfilm_stack_reflection_f32` | Complex |
| `stack_transmission` | `rm_thinfilm_stack_transmission` | Complex |
| `stack_transmission_f32` | `rm_thinfilm_stack_transmission_f32` | Complex |
| `stack_reflectance` | `rm_thinfilm_stack_reflectance` | float |
| `stack_reflectance_f32` | `rm_thinfilm_stack_reflectance_f32` | float |
| `stack_transmittance` | `rm_thinfilm_stack_transmittance` | float |
| `stack_transmittance_f32` | `rm_thinfilm_stack_transmittance_f32` | float |
| `stack_absorptance` | `rm_thinfilm_stack_absorptance` | float |
| `stack_absorptance_f32` | `rm_thinfilm_stack_absorptance_f32` | float |
| `stack_layer_absorptance` | `rm_thinfilm_stack_layer_absorptance` | float |
| `stack_layer_absorptance_f32` | `rm_thinfilm_stack_layer_absorptance_f32` | float |
| `stack_layer_absorptances` | `rm_thinfilm_stack_layer_absorptances` | tuple[float, ...] (one per layer) |
| `stack_layer_absorptances_f32` | `rm_thinfilm_stack_layer_absorptances_f32` | tuple[float, ...] (one per layer) |
| `stack_flux_at` | `rm_thinfilm_stack_flux_at` | float |
| `stack_flux_at_f32` | `rm_thinfilm_stack_flux_at_f32` | float |
| `stack_absorption_density` | `rm_thinfilm_stack_absorption_density` | float |
| `stack_absorption_density_f32` | `rm_thinfilm_stack_absorption_density_f32` | float |
| `ellipsometric_angles` | `rm_thinfilm_ellipsometric_angles` | tuple[float, float] |
| `ellipsometric_angles_f32` | `rm_thinfilm_ellipsometric_angles_f32` | tuple[float, float] |
| `pseudo_dielectric` | `rm_thinfilm_pseudo_dielectric` | Complex |
| `pseudo_dielectric_f32` | `rm_thinfilm_pseudo_dielectric_f32` | Complex |
| `stack_ellipsometric_angles` | `rm_thinfilm_stack_ellipsometric_angles` | tuple[float, float] |
| `stack_ellipsometric_angles_f32` | `rm_thinfilm_stack_ellipsometric_angles_f32` | tuple[float, float] |
| `rho_from_angles` | `rm_thinfilm_rho_from_angles` | Complex |
| `rho_from_angles_f32` | `rm_thinfilm_rho_from_angles_f32` | Complex |
| `ellipsometric_nsc` | `rm_thinfilm_ellipsometric_nsc` | tuple[float, float, float] |
| `ellipsometric_nsc_f32` | `rm_thinfilm_ellipsometric_nsc_f32` | tuple[float, float, float] |
| `pseudo_dielectric_from_angles` | `rm_thinfilm_pseudo_dielectric_from_angles` | Complex |
| `pseudo_dielectric_from_angles_f32` | `rm_thinfilm_pseudo_dielectric_from_angles_f32` | Complex |

`ThinfilmError` instances copy the native error details into these attributes:

| Attribute | Meaning |
|---|---|
| `status` | Full C status code; low byte is the error kind |
| `kind`, `kind_name` | Numeric kind and its C name, such as `no_value` |
| `name` | Core argument name from `detail.field`, or an empty string |
| `reason` | Native error explanation |
| `position` | Zero-based C argument position, or `None` when unpositioned |
| `expected`, `found`, `index` | Optional integer details; absent values are `None` |
| `expected_value`, `found_value` | Optional floating-point details; absent values are `None` |

Positions refer to C arguments, including inserted slice lengths. They are not
Python argument indices. Failure classes follow the C kind, and no numerical
result is returned after a native failure.

## Threads

The C library has no state. Each Python call creates its own output buffers and
error detail struct, then copies the result or error into Python values.
`ctypes.CDLL` releases the interpreter lock during the native call, so independent
calls may run concurrently. Keep input sequences unchanged while a call uses them.

`python/tests/test_threads.py` uses `ThreadPoolExecutor(max_workers=8)` to run
every fixture argument in both precisions four times. It checks each result's
bits and type, or each error's class, `status` and `name`, against a serial run,
with a 20-second limit. This checks concurrent correctness, not speedup.

## Equal bits

Python performs no optical arithmetic in the wrapper. Unsuffixed calls use the
Rust core's f64 path; `_f32` calls round inputs to f32 and widen real result
components to Python floats without losing f32 information. Serial fixture replay
in `python/tests/test_replay.py` compares all result components by binary encoding
and checks native error codes and field names against the Rust fixture stream.
The gate builds that stream and sets `RICEMATH_THINFILM_RESULTS` for pytest.
This is a comparison with the same Rust implementation, not an independent
mathematical validation; oracle and property checks are described in the
[README](../README.md#check-accuracy-and-validation).

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
command above. It uses nanometres and radians, and prints interface and film
reflectances, a complex stack amplitude, a Brewster angle, an f32 result and the
error for an undefined critical angle. `python/tests/test_example.py` runs it in
a subprocess, checks this nonempty block against its output and against the
[C example block](c-api.md#example), and checks that the API table covers `__all__`.

<!-- expected output of python/examples/example.py -->
```text
interface S: 0.040000000000000008
film S: 0.016403482020019646
film P: 0.012052778721359311
stack S: -0.63878454563835041 -6.2706503733146401e-05
Brewster: 0.98279372324732905
film S f32: 0.0164034776
critical: 2 2 0 no_value: no total internal reflection
```

## Numbers with an uncertainty

The functions of the API table are unchanged. If you want the uncertainty of a result, pass numbers that carry an uncertainty instead of plain `float` values. An uncertain number is any object that has the attributes `nominal` and `std_dev` and the arithmetic operators of a number. The package does not import an uncertainty package and does not need one. The call uses the same function name.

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

