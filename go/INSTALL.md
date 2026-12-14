# Install thinfilm

## Requirements

Use Go 1.24 or later. The pure Go package needs no C compiler.
It uses the standard library only. It needs no other module.

## Add the module

Run this command in your application's module:

```sh
go get ricemath.com/thinfilm@latest
```

For version 0.1.1, use a fixed version:

```sh
go get ricemath.com/thinfilm@v0.1.1
```

Release tags use `go/v<version>`. The module version uses `v<version>`.
The Go version number is the Rust crate version number.

Import the package with:

```go
import "ricemath.com/thinfilm"
```

## Check the installation

Save this 10-line program as `main.go`:

```go
package main
import (
    "fmt"
    "ricemath.com/thinfilm"
)
func main() {
    angle, err := thinfilm.BrewsterAngle(1.0, 1.5)
    if err != nil { panic(err) }
    fmt.Printf("Brewster angle: %.10g rad\n", angle)
}
```

Run `go run .`. The output is:

```text
Brewster angle: 0.9827937232 rad
```

See [README.md](README.md) for the API and error rules.

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later.
The `ricemath.com` go-import page names the repository's `go/` folder.
Go reads that folder field from version 1.25.

## Offline builds

While online, add the module to your application.
Run `go mod vendor` in your application.
Keep its `vendor/` directory with your application.
For an offline build, run `GOPROXY=off go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-thinfilm
cd ricemath-thinfilm/go
go test ./...
```

Tests that need repository files run only in a clone.
Module-only tests also run from the module cache.

## Maintainers: cgo

The optional `cgo/` package calls the Rust C library.
It is for tests in a clone. It does not work from the module cache.
It needs a C compiler and `CGO_ENABLED=1`.
From the repository root, build the static library:

```sh
cargo build --release -p ricemath-thinfilm-capi
```

Then run the tagged tests from `go/`:

```sh
CGO_ENABLED=1 go test -tags ricemath_capi ./cgo/...
```

The tag `ricemath_capi` enables the C bindings.
See [cgo/doc.go](cgo/doc.go) for the build requirements.
