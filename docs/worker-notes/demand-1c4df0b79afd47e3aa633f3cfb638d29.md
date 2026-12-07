# Worker notes demand-1c4df0b7

Plan: add include list to Cargo.toml, target/ to .gitignore, gate step for cargo package list+size,
node tests in gate-prerequisites.mjs, new release.yml, checklist section. Then run package proof and gate.
Why: owner fix for crates.io packaging.
- added include list and target/ line; running cargo package proof to find extra paths
