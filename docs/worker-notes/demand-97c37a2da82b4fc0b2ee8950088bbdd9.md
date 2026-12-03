Implement the JavaScript wrapper and handwritten types for the existing Wasm ABI.
Inspect repository rules, exported function metadata, result layouts and error details first.
Keep changes within the four task files plus this required work record.
Validate with focused Node checks and the declared project gate; no git writes.
Confirmed the 58-call ABI and C detail layout; the CodeGraph index contains no symbols, so source reads are necessary.
- 2026-12-03T10:40:49Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-97c37a2da82b4fc0b2ee8950088bbdd9.md.
Built the Wasm release module successfully. The initial wrapper import fails as expected because the wrapper does not exist yet.
Implemented all 58 named members, raw calls, error mapping, package metadata and handwritten declarations; running Node acceptance checks now.
