# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` in this repository.
A change starts there, then the Go code follows.

## Test

- Run `go test ./...` in `go/`.
- Run `tools/gate.sh` in the repository root for all checks.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`.
The lint rules are in `.golangci.yml` in this folder.
Do not add a `require` line to `go.mod`. The code uses the standard library only.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`.
The gate checks that they are equal. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-materials-optical/issues.
