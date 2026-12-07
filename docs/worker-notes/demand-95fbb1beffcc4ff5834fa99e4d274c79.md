# Worker notes: THINFILM-MUTANTS-5-ANGLES-COMPLEX

Plan: read critical_angle (src/angles.rs) and Complex::sqrt (src/complex.rs), write tests in
tests/mutants_5_angles_complex.rs that kill the 2 missed mutants (or list them as equivalent in
docs/mutants/5-angles-complex.md), re-run cargo mutants on the two files, then tools/gate.sh.
Tests only; no change to src/ outside #[cfg(test)].

- start: reading the two functions.
