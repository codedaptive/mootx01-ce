---
title: PersistenceKit testing
version: 1.1.3
status: current
date: 2026-11-28
description: Test-only SQLite initialisation forwarding, package-level proof and shipped-product inspection requirements, and keychain isolation.
---

# PersistenceKit testing

## Test-only initialisation forward

Consumers reach the real SQLite initialisation override through PersistenceKit,
not through a direct EstateEncryption test dependency (S-84 as amended, S-111,
S-114).

- **Swift:** `PersistenceKitSQLiteTestSupport` is a library product
  (`Package.swift:53`), backed by the target at `Package.swift:180-188`.
  Its dependent targets in this package are test targets: `PersistenceKitSQLiteTests`
  (declaration at line 216, dependency at line 236) and, when `GROUP=integration`,
  `PersistenceKitIntegrationTests` (lines 293 and 296).
  No production target depends on it, and no file under `Sources/` imports it.
  Its sources in `Tests/PersistenceKitSQLiteTestSupport/`, `SQLiteInitializeOverride.swift`
  (lines 1-32) and `withSQLiteInitializeOverride.swift` (lines 1-30), are each wholly
  inside `#if DEBUG`. Consumer dependencies on this product belong only in test targets.
- **Rust:** `test-support = ["pg-test-support", "estate-encryption/test-init-seam"]`
  (`rust/Cargo.toml:42`) is off by default. The normal `[dependencies]`
  `estate-encryption` entry (`rust/Cargo.toml:73`) enables no features.
  Consumers enable `persistence-kit/test-support` only in `[dev-dependencies]`.
  EstateEncryption refuses `test-init-seam` without debug assertions, regardless
  of the profile name. The manifest checker follows forwarding features
  recursively and refuses production or default enablement (S-133).

The forward reaches every routed open, including B-35's admission open. Scope
coverage includes the Swift `throwingInnerScopeRestoresTheOuterSeam` and Rust
`throwing_inner_scope_restores_the_outer_seam` twins: a throwing Swift inner
scope or panicking Rust inner scope restores the outer seam. Swift's
`asyncScopeRestoresTheOuterSeamWhenTheOperationThrows` covers restoration after
an async throwing inner scope; Rust's thread-local seam has no async twin.
Rust forward-test names use the snake_case equivalents of their Swift twins
(R-14); a Rust panic is the counterpart of a Swift throw.

## Proof in this package

The production-exclusion proof is split between the package's own checks and the
integration gate (S-279; R-294). In this package, run the manifest and release checker and the
feature-off run on the real forward:

```sh
make check-test-init-seam
make test-one-no-features DIR=packages/kits/PersistenceKit/rust CARGO_TEST_ARGS="--test main audit_chronology_repair_tests::"
```

The feature-off run compiles the whole `main` test program, the forward module
included, which is empty with features off, and runs the audit-repair tests
that need no seam. A filter that selects only the forward module runs no test,
and the target refuses a filter that runs no test. Only seam-dependent helpers, assertions and tests are gated
under `test-support`. Feature-independent coverage runs with features off;
nothing forces the feature on. The Swift package-graph and source evidence in
the preceding section completes the package-level proof.

These checks build no release artifact and claim no artifact result.

## Named shipped-product inspection at integration

On the merged tree, the integration gate runs:

```sh
make build-release DIR=packages/kits/PersistenceKit
```

This builds Release with default features, without test targets or
dev-dependencies. As `Makefile:425-427` states, Swift output is in
`DerivedData/moot-swift-release/Build/Products/Release` or the package's
`.build/release`; Rust output is in `$(CARGO_TARGET_DIR)/release`. Each port
prints `release-artifact: <port> <dir>`.

Inspect the named shipped products, never the contents of the shared Release
folders:

| Port | Named product | Symbols that must be absent |
|---|---|---|
| Swift | `PersistenceKitSQLite`, the shipped SQLite product | Any symbol from module `PersistenceKitSQLiteTestSupport`, including `SQLiteInitializeOverride` and `withSQLiteInitializeOverride` |
| Rust | `persistence_kit` (`libpersistence_kit.rlib`) | `persistence_kit::test_support` and its re-exports `SqliteInitializeOverride` and `with_sqlite_initialize_override` |

**Expected result: none present.** A failure at this gate is a PersistenceKit
defect.

The `PersistenceKitSQLiteTestSupport` library itself is built in Release but is
empty there; its presence in the shared folder is not a failure.
EstateEncryption's own internal Swift TaskLocal seam is unconditional source
and is not an absence requirement of PersistenceKit. The inspection concerns
PersistenceKit-owned forwarded symbols in the named shipped products only.

## Keychain isolation

No test reads or writes a Keychain. `KeychainKeyStore` tests run its production
logic over the in-memory item backend through `InMemoryDatabaseKeyStore`. A test
whose only point is a real Keychain call must be `.disabled("R-326: writes the Keychain")`.
