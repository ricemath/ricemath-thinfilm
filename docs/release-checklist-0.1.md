# Release checklist: 0.1.0

The release is prepared for the owner. Nothing was published, tagged or pushed by this row.
`publish = false` remains in Cargo.toml. Commands in the owner section below are instructions
for a later owner session, not commands executed in this dry run.

## Owner steps

1. Check the licences and provenance:

   ```sh
   cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md
   cargo tree --offline --locked
   ```

   Expected: MIT and Apache-2.0 texts, the attribution/provenance statements, and a dependency
   tree rooted at `ricemath-thinfilm v0.1.0` with `libm` as its only direct dependency.
   Review the packaged libm licence files too. No upstream code was ported; no CIE table ships.

2. Review the package contents, including licences, specifications and fixtures:

   ```sh
   cargo package --list --allow-dirty --offline
   ```

   Expected: exit 0 and a path list including LICENSE-MIT, LICENSE-APACHE, NOTICE,
   tests/fixtures/MANIFEST, tests/fixtures/values.tsv and tests/fixtures/values_f32.tsv.
   Check that no private or unintended file is listed. Review changes since this dry run.

3. Remove the publication guard only after the owner approves the package:

   ```sh
   python3 -c 'from pathlib import Path; p = Path("Cargo.toml"); s = p.read_text(); assert s.count("publish = false") == 1; p.write_text(s.replace("publish = false", "# Publication enabled by the owner", 1))'
   git diff -- Cargo.toml
   ```

   Expected: the diff removes `publish = false`; version stays 0.1.0 and dependency/lint
   settings do not change. Review and commit this owner change before tagging.

4. Verify the candidate in the owner's publishing environment:

   ```sh
   cargo publish --dry-run --locked
   ```

   Expected: exit 0 after packaging and verification, with a dry-run message indicating that
   upload was aborted. This may need registry access. This row did not run any publish command.
   The owner controls the actual publish separately; a successful dry run publishes nothing.

5. After the owner accepts the release commit, create the release tag:

   ```sh
   git tag -a v0.1.0 -m "ricemath-thinfilm 0.1.0"
   git show --no-patch v0.1.0
   ```

   Expected: tag creation exits 0 without output; inspection shows v0.1.0 on the reviewed
   release commit. Do not replace an existing tag.

6. Push from the owner's session after review:

   ```sh
   git push origin HEAD
   git push origin v0.1.0
   ```

   Expected: the authorized release branch advances and the v0.1.0 tag is created remotely,
   or Git reports that the matching refs are already up to date. No force push.

## Open decisions retained from PLAN.md

- O1: route X uses numpy float64 textbook forms as a coarse check. The owner may choose
  to install the MIT package `tmm` in the oracle environment for stronger independent checks.
  It was not installed, run or read for this release work.
- O2: mixed coherent/incoherent stacks need a definition of reflectance and transmittance
  seen from inside an absorbing layer. Version 0.1 uses the interface flux definition for
  bare slabs; the owner chooses the mixed-stack definition for a later release.
- O3: no CIE table ships. Caller weights supply colour-matching functions and illuminants.
  A later bundled table needs an owner decision and a licence check first.

## Later work retained from PLAN.md

Mixed coherent/incoherent stacks; per-layer absorption and field profiles; anisotropic and
magneto-optic layers (4x4 matrices); rough interfaces; dispersion models and index data
(WAVE-6); sRGB; wavelength/angle sweeps; unit types; a Python package in its own repository;
calculator pages; a C ABI and other languages; the owner's platform matrix after 0.1.

The release does not add a published-table comparison, an MSRV 1.85 toolchain run, a CI
workflow or speed measurements. The gate checks the microcontroller target only if installed.

## Commands executed in this row

- `cargo package --list --allow-dirty --offline`: exit 0. Last stdout line:
  `tools/oracle/mirror.py`. All 3 fixture files are included; missing fixture files: 0.
  These are MANIFEST and both values.tsv and values_f32.tsv. No fixture was changed.
- `nice -n 10 tools/gate.sh`: exit 0. Last line: `GATE GREEN`. This run passed
  std/no_std tests, report comparison, lint, documentation and the installed microcontroller build.
- Focused Rust release check: `nice -n 10 cargo test --offline --locked -j 2 --lib version_is_set`.
  The initial test failed because VERSION was 0.0.0. The final check exited 0 at 0.1.0;
  last nonempty line: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s`.

## Acceptance checks

The existing Rust test `tests::version_is_set` in src/lib.rs checks these release criteria:

- Given the validation report, when the README function table is read, then all 30 functions
  have matching f64/f32 measured errors and bounds.
- Given the release metadata, when the package version and files are checked, then all versions
  are 0.1.0 and the publication guard remains set.
- Given this checklist, when its release instructions are read, then owner commands, O1 to O3,
  and the successful package-list fixture result are present.

## crates.io package

- Gate step `crates.io package: file list and size`, output line on this repository:
  `crates.io package: 92 files, archive 428387 bytes`.
- Extra paths of the `include` list (the gate tuple `EXTRA`), each with the code that reads it:
  - `docs/validation-report.json`: `include_str!` in `src/lib.rs`, test `tests::version_is_set`.
  - `docs/release-checklist-0.1.md`: `include_str!` in `src/lib.rs`, test `tests::version_is_set`.
  - `spec/`: `tests/sverif.rs`, test `finding_fresh_inventory_covers_specs` (reads each spec file).
- Left out of the package (`!` entries at the end of `include`; they test the repository, not the crate):
  - `tests/doc_examples.rs`: reads `docs/guide/` and the language pages of `docs/`.
  - `tests/fn_docs.rs`: runs the scripts of `tools/lint/`.
  - `tests/lint_standard.rs`: runs `tools/lint/` and reads `tools/gate.sh`.
- Trusted publishing, owner steps after the first publish by hand:
  1. crates.io: crate `ricemath-thinfilm`, Settings, Trusted Publishing, add a GitHub publisher:
     repository `ricemath/ricemath-thinfilm-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub: repository settings, Environments, add the environment `crates-io` with required reviewers.
  3. `.github/workflows/release.yml` then publishes a pushed tag `v<version>` with no stored token,
     and publishes nothing for a version that is on crates.io.
- Proof (run once, not a gate step):
  - `cargo package --allow-dirty --offline`: exit 0. Last line:
    ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.95s``.
  - `cargo test --offline` in a copy of `package/ricemath-thinfilm-0.1.0/` of the cargo target folder,
    in a temporary folder outside the repository (removed after the run): exit 0. Last line:
    `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s`.
