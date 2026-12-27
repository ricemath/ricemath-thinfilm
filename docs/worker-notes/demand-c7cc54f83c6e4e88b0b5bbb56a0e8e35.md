# Worker notes demand-c7cc54f83c6e4e88b0b5bbb56a0e8e35
- Plan: ci.yml gate job -> container image digest, checkout fetch-depth 0, safe.directory, drop tool installs.
- gate-setup.sh: keep only cargo fetch lines. gate-prerequisites.mjs: replace setup-marks/CI structure cases with new rules; keep missing-tool cases.
- Other gate jobs: grep tools/gate.sh in workflows. Run node --test only (no full gate).
- Done: ci.yml, gate-setup.sh, gate-prerequisites.mjs edited; node --test 80/80 pass. tools/gate.sh untouched, not run (time). No other workflow calls gate.sh.
