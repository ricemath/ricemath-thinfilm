# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| Born and Wolf, Principles of Optics | as published | book (cite) | text | the Fresnel formulae and the optics of stratified media; not read for the seed (`read: none`) |
| Abeles (the matrix method); Azzam and Bashara, Ellipsometry and Polarized Light; Macleod, Thin-Film Optical Filters | as published | papers and books (cite) | text | the transfer matrix, the two-phase inversion, quarter-wave stacks; not read for the seed (`read: none`) |
| CIE colorimetry (CIE 15) | as published | standard (cite, no table copied) | text | the tristimulus sums and the CIELAB equations; not read for the seed (`read: none`); its tables are caller inputs |
| tmm (Python package, S. J. Byrnes) | not installed | MIT (plan file 20, licence check) | code may be read after the owner adds it here | prior art named by the plan row WAVE-3; not installed, not run, not read in the seed |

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
