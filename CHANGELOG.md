# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the type
  `Complex` (Smith's division, a stable square root, `cis`), `Polarization` and `Layer`.
- `interface`: the normal index, the Fresnel coefficients `r` and `t`, the reflectance and the
  transmittance of one interface for `s` and `p` polarization and absorbing media. Unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 25 functions; fixtures for all 30 functions with an mpmath
  oracle, an independent mpmath route and numpy values of the textbook forms; fixture, spec and lint
  checks in the gate.
