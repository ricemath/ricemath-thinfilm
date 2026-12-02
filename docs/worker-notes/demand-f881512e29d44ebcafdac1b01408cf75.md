This attempt addresses the generator import diagnostic and function-count budget.
I will inspect existing implementation and reuse oracle helpers where appropriate.
I will preserve fixture outputs and public behavior, then run focused tests and the project gate.
The existing implementation and fixtures are present. The graph index has no symbols; direct inspection identified a redundant direct mpmath import and one-use helpers to fold into callers.
Reproduced the mpmath diagnostic, then removed the direct import using formulas.mp. Folded one-use test and generator helpers; focused Rust tests pass with all identity checks retained.
The generator reproduces both fixture files byte for byte. Ruff and Pyright pass; the full project gate is now running.
The first gate found test replay complexity at 21 versus 20. Replaced nested dispatch with explicit function cases, which also rejects unknown fixture function names.
Completed: both author findings addressed. New non-test function count is eight (five Rust implementation functions, one Rust replay helper, two Python oracle functions). The full gate passed with GATE GREEN, including default/no_std tests and microcontroller build; Pyright and Ruff pass and generated data is unchanged.
