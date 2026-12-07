# pyrmthinfilm

Thin-film optics for Python: Fresnel coefficients, Airy films, coherent and incoherent
multilayers, ellipsometry, CIELAB color and Bragg mirrors. The package calls the C library
of the Rust crate `ricemath-thinfilm` through ctypes; each platform wheel holds that library.

```sh
pip install pyrmthinfilm
```

```python
import pyrmthinfilm as thinfilm
```

Documentation: `docs/python.md` of https://github.com/ricemath/ricemath-thinfilm-rust.
Licence: MIT OR Apache-2.0.
