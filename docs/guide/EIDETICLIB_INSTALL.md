# Installing EideticLib

EideticLib is not published to `crates.io` or a Swift package registry. It lives in the MOOTx01 repository at `packages/libs/EideticLib` and depends on LatticeLib at `packages/libs/LatticeLib`, which must sit beside it.

## Rust

The crate is `eidetic-lib` (library `eidetic_lib`), at `packages/libs/EideticLib/rust`. Depend on it by path:

```toml
[dependencies]
eidetic-lib = { path = "../EideticLib/rust" }
```

The crate itself depends on `lattice-lib` at `../../LatticeLib/rust`.

## Swift

The package is `EideticLib`, at `packages/libs/EideticLib`. Depend on it by path:

```swift
.package(path: "../EideticLib"),
```

then add `"EideticLib"` to your target's dependencies and `import EideticLib`. The package depends on `../LatticeLib`.

## Build and test

Use the repository's make targets from the repository root, not bare `swift` or `cargo`:

```bash
make test-one DIR=packages/libs/EideticLib        # Swift package
make test-one DIR=packages/libs/EideticLib/rust   # Rust crate
```
