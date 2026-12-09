# pyrmaththinfilm wheels

The workflow `.github/workflows/wheels.yml` builds the wheels with maturin.
It builds one wheel for each platform in this table.

| Operating system | CPU | Wheel platform tag | Python tag |
|---|---|---|---|
| Linux | x86_64 | manylinux 2_28 (`manylinux_2_28_x86_64`) | abi3 |
| Linux | aarch64 | manylinux 2_28 (`manylinux_2_28_aarch64`) | abi3 |
| macOS | x86_64 | macosx (`macosx_*_x86_64`) | abi3 |
| macOS | arm64 | macosx (`macosx_*_arm64`) | abi3 |
| Windows | AMD64 | `win_amd64` | abi3 |

The workflow builds no musllinux wheel.
The abi3 tag starts at Python 3.11 (`cp311-abi3`). One wheel works with all later versions.
The workflow sets the manylinux level 2_28 for Linux. It sets no minimum macOS version.

## What is in a wheel

- The compiled pyo3 module `pyrmaththinfilm._native_pyo3`.
- The ctypes layer in `python/pyrmaththinfilm/`.
- The marker file `py.typed`.
- The type stubs (`.pyi` files).

The package uses the pyo3 module when it is present.
It uses the ctypes layer over the C library when the pyo3 module is missing.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow runs maturin with `--release --locked --out ../wheelhouse`.
It builds no source distribution. The publish job uploads the wheels only.

## How a release is made

1. Set `version` in `python/pyproject.toml`.
2. Push the tag `py-v<version>`, for example `py-v0.1.0`.
3. The workflow builds the wheels and installs each one in a fresh virtual environment.
4. The workflow runs the replay tests against each wheel.
5. The publish job checks that the version equals the tag.
6. The publish job uploads the wheels to PyPI with trusted publishing. It uses no token.

See [the release guide](python-release.md).
