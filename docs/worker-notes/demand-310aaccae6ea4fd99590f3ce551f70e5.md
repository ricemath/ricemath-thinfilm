# demand-310aaccae6ea4fd99590f3ce551f70e5 (THINFILM-PYTHON-PYO3-PYRMTHINFILM-1)
Plan: new Cargo package python/pyo3 (cdylib, abi3-py311, pinned pyo3, root lint tables copied), excluded from the root workspace.
Exception classes mirroring python/pyrmthinfilm/_errors.py; Rust error -> class by the C error kind.
Gate step: cargo build + clippy + maturin develop for the package; plain pytest tests in python/tests.
Why: part (a) of the pyo3 route for pyrmthinfilm.
- first check: is pyo3 in the offline cargo registry, is maturin installed.
