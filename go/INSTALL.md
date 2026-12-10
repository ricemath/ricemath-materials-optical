# Install

## Requirements

- Go 1.24 or newer (the `go` line of `go.mod`).
- No C compiler. The package is pure Go.

## Install the module

Run this command in your module:

```sh
go get ricemath.com/materials-optical@latest
```

To fix a version, use `@v<version>`:

```sh
go get ricemath.com/materials-optical@v0.1.1
```

Import the package:

```go
import "ricemath.com/materials-optical"
```

## Check program

```go
package main

import (
	"fmt"

	materialsoptical "ricemath.com/materials-optical"
)

func main() { fmt.Println(materialsoptical.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository, which Go reads from 1.25.

## Offline builds

Run `go mod vendor` while you have network access.
Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-materials-optical
cd ricemath-materials-optical/go
go test ./...
```

The repository-only tests run only in the clone.

## For maintainers

If the folder `go/cgo` exists, it holds the cgo package.
Build it with the build tag `ricemath_capi`.
