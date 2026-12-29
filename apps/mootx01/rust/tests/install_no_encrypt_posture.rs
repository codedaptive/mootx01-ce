//! Binary gates for `mootx01 install --no-encrypt` and for the estate its
//! posture choice lands on. There are two groups.
//!
//! The first runs against an existing default estate whose database path cannot
//! be read. The classifier reports such a path as ciphertext, but it read nothing
//! to say so, so the line must say the estate cannot be checked, not that it is
//! ENCRYPTED. A file whose first 16 bytes read and are not the plaintext magic is
//! real ciphertext and keeps the ENCRYPTED line. The Swift port's twin is
//! apps/mootx01/Tests/Integration/Mootx01CLIIntegrationTests/InstallNoEncryptCiphertextTests.swift.
//!
//! The second is the posture-target gate. `--reuse-db` adopts the default estate
//! and makes it the active one, and the plaintext declaration must land on that
//! estate, not on the one that was active before the reuse. The posture block
//! reads the active record after the adoption, so the choice follows it.
//!
//! The estate under test is the catalog's default estate, the one `install`
//! reads as active. `db create` cannot make it: the catalog seeds `default`, and
//! `db create` refuses a name that is already registered. So the first install
//! creates the default estate's manifest (the product's own write), and each
//! test then changes the database path and installs again.
//!
//! `install` goes on past the posture line to the required-model step, which
//! may fetch over the network. Each run is therefore stopped once its line is on
//! stdout, and the estate manifest is compared before and after.
//!
//! The pieces live in `install_no_encrypt_posture/`; shared setup is in `support`.

#![cfg(unix)]

mod reuse_posture_target;
mod support;
mod unreadable_estate;
