# Install thinfilm

## Requirements

Use Go 1.24 or later. The pure Go package needs no C compiler.
It uses the standard library only.

## Add the module

Run this command in your application's module:

```sh
go get ricemath.com/thinfilm@latest
```

For a fixed version, use `go get ricemath.com/thinfilm@v0.1.2`.
Import it with `import "ricemath.com/thinfilm"`.
See [README.md](README.md) for the API and error rules.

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

Run `go run .`. It prints `Brewster angle: 0.9827937232 rad`.

## Direct access and offline builds

With `GOPROXY=direct`, use Go 1.25 or later.
The `ricemath.com` go-import page names the repository's `go/` folder.
Go reads that folder field from version 1.25.
For offline builds, first run `go mod vendor` in your application while online.
Keep its `vendor/` directory. Build with `GOPROXY=off go build -mod=vendor ./...`.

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
It needs a clone, a C compiler, and `CGO_ENABLED=1`.
Build with `cargo build --release -p ricemath-thinfilm-capi` from the repository root.
Then run `CGO_ENABLED=1 go test -tags ricemath_capi ./cgo/...` from `go/`.
The tag `ricemath_capi` enables the C bindings.
See [cgo/doc.go](cgo/doc.go) for the build requirements.
