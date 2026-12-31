# Worker Notes: THINFILM-NUGET-WORKFLOW-FETCHES-BEFORE-IT-PACKS

Goal: Fix `.github/workflows/nuget.yml` so each job that runs `csharp/pack.sh` has the pinned Rust toolchain step and `cargo fetch --locked` before `csharp/pack.sh`. Also add a test/gate check verifying that any workflow job running `cargo --offline` (or a script that does) has a `cargo fetch` step before it.
Plan:
1. Inspect `.github/workflows/nuget.yml`, `tests/`, `tools/gate.d/`, and `CHANGELOG.d/`.
2. Update `.github/workflows/nuget.yml` and add the workflow check test/gate step.
3. Run focused tests and commit.
- Updated `.github/workflows/nuget.yml` (`package` job) to add `dtolnay/rust-toolchain` (`toolchain: 1.100.1`) and `cargo fetch --locked` before `csharp/pack.sh`.
- Updated `tests/workflow_programs.rs` to check that any job running `cargo --offline` or `csharp/pack.sh` has a preceding `cargo fetch` step, and added `checker_finds_offline_cargo_without_fetch`.
- Ran `cargo test --offline --test workflow_programs` (4 passed) and `python3 -I tools/check_action_pins.py` (passed).
