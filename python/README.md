# pyrmaththinfilm

Thin-film optics for Python: Fresnel coefficients, Airy films, coherent and incoherent
multilayers, ellipsometry, CIELAB color and Bragg mirrors. Each wheel holds the compiled pyo3
module `pyrmaththinfilm._native_pyo3` over the Rust crate `ricemath-thinfilm`, and a ctypes layer
over its C library that the package uses only when the compiled module is absent.

```sh
pip install pyrmaththinfilm
```

```python
import pyrmaththinfilm as thinfilm
```

Documentation: `docs/python.md` of https://github.com/ricemath/ricemath-thinfilm-rust.
Licence: MIT OR Apache-2.0.
