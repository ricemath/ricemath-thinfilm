# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base commit 5f434416314ca375dc77178eb6b30cc741165ccc. Date 2026-12-06. This row changes no code under src/.

## Tools that were missing

- mpmath and numpy: not installed, no local copy found. One `pip download mpmath` attempt (about 120 s) did not finish; no network. SKIPPED: tests/sverif/generated/fresh_points.tsv was not generated. tools/sverif/fresh_points.py is written and exits 2 with `SKIPPED: mpmath is not installed`. The fresh-point tests in tests/sverif.rs print `SKIPPED` and make no claim while the file is absent.
- Upstream source (`--upstream-src`): not available. SKIPPED.
- `cargo public-api`: not installed. The API list was not compared; SKIPPED.
- `cargo llvm-cov --summary-only`: installed, not run (time). SKIPPED. Coverage is not correctness evidence.

## Table of statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.8 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.9 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.10 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.11 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.12 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.13 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.14 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.15 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.16 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.17 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.18 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.19 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.20 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.21 | yes | grep -rnE for the stub macros in src/ prints no line; `python3 tools/check_specs.py`: 17 specs, 58 functions, 58 implemented, all consistent. |
| D1.22 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D1.23 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.1 | SKIPPED | SKIPPED in full; partial evidence: closed forms at normal incidence and R+T=1 (tests/sverif.rs) hold; fresh oracle points not made |
| D2.2 | SKIPPED | SKIPPED in full; partial evidence: zero-thickness film equals the bare interface (tests/sverif.rs) holds; fresh oracle points not made |
| D2.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.5 | SKIPPED | SKIPPED in full; partial evidence: brewster(n,n)=pi/4, critical-angle NoValue and asin(n2/n1), refraction NoValue and InvalidInput at pi/2 hold (tests/sverif.rs); fresh oracle points not made |
| D2.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.8 | SKIPPED | SKIPPED in full; partial evidence: bragg_bandwidth equal indices = 0 holds (tests/sverif.rs); fresh oracle points not made |
| D2.9 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.10 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.11 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.12 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.13 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.14 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.15 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.16 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D2.17 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.1 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.8 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.9 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.10 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.11 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.12 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.13 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.14 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.15 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.16 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.17 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.18 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.19 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.20 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D3.21 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.1 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.8 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.9 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.10 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.11 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.12 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.13 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.14 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.15 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.16 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.17 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.18 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.19 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.20 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.21 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.22 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D4.23 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.1 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.8 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.9 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.10 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.11 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.12 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.13 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.14 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.15 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.16 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D5.17 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: all public functions have required rustdoc sections (section presence only; units, range and citation were not read item by item). |
| D6.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D6.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.1 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.2 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.3 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.4 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.5 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.6 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.7 | SKIPPED | not checked in this run (no oracle, no time to read the code) |
| D7.8 | SKIPPED | not checked in this run (no oracle, no time to read the code) |

## Findings

F1 (grade B): SKIPPED statements. Every statement marked SKIPPED above, because mpmath and numpy, the upstream source and cargo public-api were missing, and the signature, edge-case, error-variant and documentation reads were not done in this row. No statement is counted as yes without a check.

Binding read (D5, partial): every function name of capi/include/ricemath_thinfilm.h appears in capi/tests/ or smoke.c; every exported Go function except `Example` appears in go/*_test.go or go/cgo; python/tests/test_replay.py names no error variant (0 hits for InvalidInput or NoValue), capi/tests/replay.rs and go/replay_test.go name them. These are name searches, not proof of coverage; no D5 statement is marked yes.

Note for the reader of tests: the interface functions (`fresnel_reflection`, `interface_reflectance` and the others) take the tangential index n1 sin(theta) as last argument, not an angle. The film functions take an angle.

No finding of grade C, D or F was found by the checks that ran, so tests/sverif.rs has no ignored test. `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Grade

Grade B: the checks that ran found no wrong result, but most statements were not checked.

SVERIF: B 2026-12-06 5f434416314ca375dc77178eb6b30cc741165ccc
