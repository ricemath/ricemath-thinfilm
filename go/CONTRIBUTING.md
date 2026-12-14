# Contribute to thinfilm

## Behaviour

The Go code is a port of this repository's Rust crate.
The Rust crate and [spec/](https://github.com/ricemath/ricemath-thinfilm/tree/HEAD/spec) define the behaviour.
Start a behaviour change there. Then update the Go port and its tests.
Keep the Go module on the standard library only.

## Tests

Run `go test ./...` from `go/`.
Repository-only tests need a clone. Module-only tests also run from the module cache.
See [INSTALL.md](INSTALL.md) for optional cgo tests.
Run `tools/gate.sh` from the repository root for all project checks.
The gate disables network module lookup with `GOPROXY=off`.
A successful run ends with `GATE GREEN`.

## Format and lint

The gate uses `gofumpt -l go` and `goimports -l go` from the root.
Both checks must print no file names.
It runs `go vet`, `staticcheck`, and `golangci-lint` in `go/` with `./...`.
It also checks tagged cgo code, the race detector, and cross builds.
The lint rules are in [.golangci.yml](.golangci.yml).
Use a lint exception only as `//nolint:<linter> // reason`.

## Reference values

The files in `go/testdata/fixtures/` are copies of `tests/fixtures/`.
The gate checks that each copy matches its source.
Do not edit reference values by hand. The generators in `tools/oracle/` produce them.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-thinfilm/issues).
Include the Go version, input values, expected result, and actual result.
