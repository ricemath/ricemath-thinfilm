# Milestone THINFILM-MS-RELEASE-66b5e008: Release: the next version

- THINFILM-MUTANTS-5-ANGLES-COMPLEX | Thinfilm tests: kill the 2 mutants that the tests do not catch in src/angles.rs and src/complex.rs. | c8a061ea95e463e4ffe0f65b01e8243742d08036
- THINFILM-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/thinfilm: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | cb44820133e6b2fca3250f83515ea8640c5557cc
- THINFILM-PYTHON-PYO3-PYRMATHTHINFILM | Python pyrmaththinfilm by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - THINFILM-PYTHON-PYO3-PYRMATHTHINFILM-1 | pyrmaththinfilm pyo3 (a): Cargo package python/pyo3 and exception classes of _errors.py | dc21911abf9a583d80e58db788b76570db35043e
    - THINFILM-PYTHON-WHEEL-PYRMATHTHINFILM | Python wheel pyrmaththinfilm: the Rust C library inside a platform wheel, import package pyrmaththinfilm, gate step, wheel workflow | 71270b8bd6d960d4ca7b74d218e3ce77eba8f270
  - THINFILM-PYTHON-PYO3-PYRMATHTHINFILM-2 | pyrmaththinfilm pyo3 (b): every public function by source module, with signature parity test and .pyi stubs | 859fcbdebe5cd8ee56b3200f9881e27c659d29af
  - THINFILM-PYTHON-PYO3-PYRMATHTHINFILM-3 | pyrmaththinfilm pyo3 (c): replay through pyo3, maturin wheel switch, gate wheel step and docs | 934f26e247d3a5249f6dfbcd0d3ca38c282d374b
