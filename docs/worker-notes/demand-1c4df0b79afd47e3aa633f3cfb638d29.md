# Worker notes demand-1c4df0b7

Plan: add include list to Cargo.toml, target/ to .gitignore, gate step for cargo package list+size,
node tests in gate-prerequisites.mjs, new release.yml, checklist section. Then run package proof and gate.
Why: owner fix for crates.io packaging.
- added include list and target/ line; running cargo package proof to find extra paths
- proof: base include list misses docs/validation-report.json, docs/release-checklist-0.1.md (src/lib.rs), docs/guide, spec, PLAN.md, docs/<lang>.md (doc_examples, sverif); added them
- fn_docs and lint_standard need tools/lint and tools/gate.sh; check_lints --self-test fails even then (checks whole repo). Conflicts with 'no tools' and the tools/gate.sh test example.
- wrote release.yml and its node test (passes). Stopping with NEEDS_OWNER.json; gate step and checklist section wait on the answer.
- 2026-12-07T18:32:29Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:33:29Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:34:30Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:35:30Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:36:31Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:37:31Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:38:31Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- 2026-12-07T18:39:32Z launcher: no commit for 60 s; 693 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-1c4df0b79afd47e3aa633f3cfb638d29.md.
- full gate run: GATE GREEN with include list, release.yml and its test. Run ends waiting on owner answer.
