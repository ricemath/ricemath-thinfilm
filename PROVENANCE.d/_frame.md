# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| Born and Wolf, Principles of Optics | as published | book (cite) | text | the Fresnel formulae and the optics of stratified media; not read for the seed (`read: none`) |
| Abeles (the matrix method); Azzam and Bashara, Ellipsometry and Polarized Light; Macleod, Thin-Film Optical Filters | as published | papers and books (cite) | text | the transfer matrix, the two-phase inversion, quarter-wave stacks; not read for the seed (`read: none`) |
| Y. Ohno (NIST), CIE Fundamentals for Color Measurements | 2000 | public government publication (cite) | text | the tristimulus sums and chromaticity (Eqs. 1 to 4 and 6); https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=841491 ; read 2026-12-25 (owner) |
| G. Sharma and H. J. Trussell, Digital Color Imaging | IEEE Trans. Image Processing 6(7), 1997 | paper (cite) | text | the CIELAB equations (Eqs. 11, 14, 19 and 20); https://arxiv.org/pdf/cs/0109116 ; read 2026-12-25 (owner) |
| W3C, CSS Color Module Level 4 | web text | open standard text (cite) | text | the exact fractions 216/24389 and 24389/27 and the D65 white 95.0456, 100, 108.9058; https://www.w3.org/TR/css-color-4/ |
| G. Sharma, W. Wu, E. N. Dalal, The CIEDE2000 Color-Difference Formula | Color Research and Application 30(1), 2005 | paper (cite) | text | the CIEDE2000 formula; https://hajim.rochester.edu/ece/sites/gsharma/papers/CIEDE2000CRNAFeb05.pdf ; read 2026-12-25 (owner) |
| tmm (Python package, S. J. Byrnes) | not installed | MIT (plan file 20, licence check) | code may be read after the owner adds it here | prior art named by the plan row WAVE-3; not installed, not run, not read in the seed |
<!-- parts -->

The Rust code is written new from the mathematical relations. The stable forms of the methods (the
factored normal index `sqrt((N - xi)(N + xi))` with the forward-wave branch rule, the Airy recursion
from the substrate up instead of the transfer matrix, the `hypot` and unit-vector forms of the
ellipsometric angles, the `tanh` form of the quarter-wave mirror, the `atan2` forms of the angles and
of the band width, the linear-segment forms of CIELAB) were derived in the seed session and checked
against the oracle. The value routes are mpmath (two independent calculations at 60 digits) and numpy
float64 of the textbook forms: there is no independent thin-film package in the oracle environment, so
route X is a coarse check only (`PLAN.md`).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of `tmm` while writing this repository. Nothing was downloaded.

## Citations

The specifications in `spec/` record these citations. The Read column is the `read` value of each
citation. `none` means that no source text was read. Every locator is `missing`.

| Source | Used for | Specification | Read | Locator |
|---|---|---|---|---|
| M. Born and E. Wolf, *Principles of Optics* | Fresnel coefficients and stratified media | `spec/interface.yaml` | none | missing |
| F. Abeles, matrix method of stratified media; S. J. Byrnes, multilayer notes and `tmm` | the multilayer recursion (the package was not read, installed or run) | `spec/stack.yaml` | none | missing |
| R. M. A. Azzam and N. M. Bashara, *Ellipsometry and Polarized Light* | two-phase inversion | `spec/ellipsometry.yaml` | none | missing |
| H. A. Macleod, *Thin-Film Optical Filters* | quarter-wave stacks and band width | `spec/quarterwave.yaml` | none | missing |
| Y. Ohno (NIST), CIE Fundamentals for Color Measurements | tristimulus and chromaticity, Eqs. 1 to 4 and 6 | `spec/color.yaml` | direct | Eqs. 1 to 4 and 6 |
| G. Sharma and H. J. Trussell, Digital Color Imaging | CIELAB, Eqs. 11, 14, 19 and 20 | `spec/color.yaml` | direct | Eqs. 11, 14, 19 and 20 |
| G. Sharma, W. Wu, E. N. Dalal (2005), CIEDE2000 | colour difference | `spec/color2.yaml` | none | missing |
| mpmath 1.4.1 (BSD-3-Clause) | the oracle calculator, documentation only | the oracle routes | none | "routes O and S of the generator; documentation only" |

Licence of the crate: MIT OR Apache-2.0, as declared in `Cargo.toml`. See `NOTICE`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
