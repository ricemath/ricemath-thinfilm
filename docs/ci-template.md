# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` are the template for the other libraries.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Files | Value |
| --- | --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `release-ci.yml` | `ricemath-thinfilm` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | all three | `ricemath-thinfilm-capi` |
| `LIB_CAPI_FILE` | File stem of the C library | `release-ci.yml`, `c-release.yml` | `ricemath_thinfilm_capi` |
| `LIB_HEADER` | Name of the C header | `c-release.yml` | `ricemath_thinfilm.h` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `release-ci.yml`, `wheels.yml` | `ricemath-thinfilm-wasm` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `release-ci.yml`, `wheels.yml` | `pyrmaththinfilm` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `release-ci.yml`, `wheels.yml` | `fixture_results` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Test of the package

The jobs `native`, `musl` (Alpine) and `emulated` of `release-ci.yml` test the main crate from its unpacked package, as a user gets it:
`cargo package --locked --no-verify`, one `.crate` file, unpack in a temporary folder, then `cargo test --release` there (`cross test` in `emulated`, with `CROSS_CONFIG` set to `.github/cross.toml`).
The other crates keep `--workspace --exclude "$LIB_CRATE"`. While the shared number crate is not on crates.io, each of these steps passes `--config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'` and copies that folder into the unpacked package; the copy is only for this test. The copy goes into the one crate folder that the unpacked package holds: the script finds that folder first, checks that it holds `Cargo.toml`, and uses only that folder name after that.
The `include` list of `Cargo.toml` leaves out the tests that read a file outside the package or start another program.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-thinfilm`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
