# Install pyrmaththinfilm

Install the package from PyPI with pip.

```sh
pip install pyrmaththinfilm
```

## Python versions

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
A wheel has the tag abi3. One wheel works with Python 3.11 and with later versions.
The package has no runtime dependency.

## Virtual environment

Use a virtual environment. This keeps the package apart from the system Python.

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmaththinfilm
```

On Windows:

```sh
py -m venv .venv
.venv\Scripts\activate
pip install pyrmaththinfilm
```

## Check the install

Run this code. It imports the package and calls one function.

```python
import pyrmaththinfilm as thinfilm

print(f"{thinfilm.brewster_angle(1.0, 1.5):.6f}")
```

The output is `0.982794`. The angle is in radians.

## No wheel for your platform

Pip builds from source when no wheel matches the platform.
For this you need the Rust toolchain. The file `rust-toolchain.toml` sets the channel `stable`.
You also need maturin, the build tool of the package.

The gate of the project builds the wheel with this command:

```sh
cd python
maturin build --release --locked --quiet -o ../wheelhouse
```

Install the wheel that the command writes:

```sh
pip install --no-deps ../wheelhouse/pyrmaththinfilm-*.whl
```

## Your own C library

The package has a layer that uses ctypes over a C library.
Set the environment variable `RICEMATH_THINFILM_LIB` to the path of your own C library.
The package opens this file before the library of the wheel.
The library file name is `libricemath_thinfilm_capi.so` on Linux, `libricemath_thinfilm_capi.dylib` on macOS and `ricemath_thinfilm_capi.dll` on Windows.

If the pyo3 module is not present, and the package finds no library, the import raises `LibraryNotFoundError`.
The message starts with `C library not found:`.
It shows the value of the variable, the location in the wheel and the default location.
`LibraryNotFoundError` is a subclass of `OSError`.

## Uninstall

```sh
pip uninstall pyrmaththinfilm
```
