# Contribute to thinfilm

## Behaviour

The Go code is a port of this repository's Rust crate.
The Rust crate and its specifications define the behaviour.
Start a behaviour change in the Rust crate and
[spec/](https://github.com/ricemath/ricemath-thinfilm/tree/HEAD/spec).
Then update the Go port and its tests.
Keep the Go module on the standard library only.

## Tests

Run the Go tests from `go/`:

```sh
go test ./...
```

The repository-only tests need a clone.
The module-only tests also run from the module cache.
See [INSTALL.md](INSTALL.md) for the optional cgo tests.

Run all project checks from the repository root:

```sh
tools/gate.sh
```

The gate disables network module lookup with `GOPROXY=off`.
A successful run ends with `GATE GREEN`.

## Format and lint

The gate requires `gofumpt`, `goimports`, `go vet`, `staticcheck`, and `golangci-lint`.
Run these checks from the repository root:

```sh
gofumpt -l go
goimports -l go
(cd go && go vet ./...)
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
```

The format checks must print no file names.
The lint rules are in [.golangci.yml](.golangci.yml).
The gate also checks the tagged cgo code, the race detector, and cross builds.
Use a lint exception only as `//nolint:<linter> // reason`.

## Reference values

The files in `go/testdata/fixtures/` are copies of `tests/fixtures/`.
The gate checks that each copy matches its source.
Do not edit reference values by hand.
The generators in `tools/oracle/` produce them.

## Report a problem

Use the [issue tracker](https://github.com/ricemath/ricemath-thinfilm/issues).
Include the Go version, input values, expected result, and actual result.
