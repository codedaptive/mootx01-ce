# Encrypted-format fixtures

The cross-port file-format gate (ESTATEENCRYPTION_SPEC § 10.2). Each port
writes an encrypted estate and an encrypted export copy, and each port's
ordinary test suite opens, verifies and reads the pair the OTHER port wrote.
A difference in the file format, the key check or the content fails the
suite. Each port's ordinary suite runs the gate: `make test-one
DIR=packages/libs/EstateEncryption` for Swift and `make test-one
DIR=packages/libs/EstateEncryption/rust` for Rust. `conformance/cross-port.sh`
uses this directory's `key.hex`, `source.sql` and `rowid-gap.sql` as its default
inputs.

Both ports link the same SQLCipher build, 4.16.0 on SQLite 3.53.1, compiled from
the vendored amalgamation in `packages/libs/SQLCipher` (Rust through its
`sqlcipher` crate). The crypto provider differs: Swift uses Apple's
CommonCrypto and Rust uses OpenSSL. So this gate is what shows each port reads
the files the other writes.

## Files

| File | What it is |
|---|---|
| `key.hex` | The raw 32-byte key, 64 lowercase hex digits and a newline. A test key: it protects nothing. |
| `source.sql` | The plaintext estate, run as one batch. Every fixture is converted from it. |
| `rowid-gap.sql` | The R-76 rowid-gap tables. Run after `source.sql` as one batch, it is the second default source of `conformance/cross-port.sh`. It is not an estate on its own: the gated tables come from `source.sql`. |
| `content-queries.sql` | The content check: one query per line; empty lines and lines starting with `--` are skipped. Each query returns one TEXT column built with `quote()`. |
| `expected-content.txt` | What the content check renders for `source.sql` (below). Both ports render it the same way. |
| `swift/estate.sqlite` | Written by the Swift port: `source.sql` built, then `migrate`d in place. |
| `swift/export.sqlite` | Written by the Swift port: `exportEncryptedCopy` of the built `source.sql`. |
| `rust/estate.sqlite` | Written by the Rust port: as `swift/estate.sqlite`, through `migrate`. |
| `rust/export.sqlite` | Written by the Rust port: as `swift/export.sqlite`, through `export_encrypted_copy`. |

## The content rendering

For each query of `content-queries.sql`, in file order: the query line as it
is written, then one line per result row, the row's text with two spaces in
front. Lines are joined with `\n` and the file ends with one `\n`. The
rendering uses `quote()`, so the storage class shows, and replaces newlines
in stored `CREATE` text with a space, so every row is one line. The content
digest of `rust/examples/digest.rs` is Rust-only (SPEC § 10.1). The ordinary
suites do not use it; `conformance/cross-port.sh` does. This rendering is the
comparison both ports' suites compute.

`source.sql` holds no REAL whose shortest text could differ between SQLite
releases (no `-0.0`, no long fractions), because `quote()` formats a REAL as
text, and a change of linked SQLite release must not change the rendering.

## Regenerating

The `.sqlite` files are static binaries. SQLCipher writes a random salt on
page 1 and a random IV on every page, so a regenerated file never equals the
committed one byte for byte; only its content does. Regenerate a port's pair
only when `source.sql` changes or the file format is meant to change, and
commit both ports' pairs together.

```bash
ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption \
  SWIFT_TEST_ARGS="--filter EncryptedFormatFixtureGeneration"
ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption/rust \
  CARGO_TEST_ARGS="--test main encrypted_format_fixtures::write_fixtures"
```

Without `ESTATE_ENCRYPTION_WRITE_FIXTURES=1` the generator does not write and
says so. After a change to `source.sql` or `content-queries.sql`, update
`expected-content.txt` to what the rendering above gives for the new source;
both ports' suites check that the plaintext source renders to it.

## Reuse

`conformance/cross-port.sh` uses `key.hex`, `source.sql` and `rowid-gap.sql` as
its default inputs. With no arguments it builds two sources with sqlite3:
`source.sql`, and `source.sql` followed by `rowid-gap.sql`. It converts each with
the key in `key.hex` through each port's converter, and checks each output against
its source. The content queries and the expected content are read by the ordinary
suites only; the script compares `digest` output.

## Why `rowid-gap.sql` exists

`source.sql` has no gap in any rowid, so it cannot show what ESTATEENCRYPTION_SPEC
§ 10.1 records under ruling R-76. `sqlcipher_export()` copies each table with
`SELECT *`, which does not carry the rowid, so on its own it gives a rowid table
with no INTEGER PRIMARY KEY and no index the rowids 1, 2, 3, ... and closes a
gap. Both ports' exports follow it with the ROWID PASS, which writes those tables
back with the source rowids. `rowid-gap.sql` adds such tables with gaps, plus
controls that keep their rowids anyway. The gap source's content check (the
digest of each port's output equals the source's) is what proves the pass in
both ports; if an export renumbers, that check fails and the run exits 1.
