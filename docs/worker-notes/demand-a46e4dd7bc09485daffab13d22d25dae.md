Will read the repository plan and existing fixture replay format before writing the Python replay test.
Will compare every recorded result and error detail by exact bits and verify function coverage and row counts.
Will run focused Python checks and the declared project gate, recording failures and any authorized fixes.
- 2026-12-03T14:53:10Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-a46e4dd7bc09485daffab13d22d25dae.md.
Read the native producer and wrapper layouts; added a 58-function public-call table, strict stream decoding, exact comparison helpers, and coverage/missing-environment tests. Building the C library and native fixture producer before focused validation.
Focused replay ran in 1.49 s: coverage and missing-environment tests passed, but 162 exact status comparisons failed because C array-length arguments shift encoded argument positions relative to the native Rust stream. Ruff check and format passed; running the full gate to establish remaining blockers before requesting scope clarification.
Confirmed 10,644 replay rows and matching END count across all 58 functions and both precisions. Exact-code differences affect 12 stack functions; the native wrapper omits the C length argument when encoding positions. Preparing a scope question because changing existing wrapper behavior is outside the authorized test-only edit.
