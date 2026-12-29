// lib.rs — MootProductIdentity, Rust port.
//
// Every identity string the product uses, spelled once. Two roots:
//
// - `PRODUCT_ROOT` (`com.mootx01`): what the product names for itself. The
//   configuration folder, the logging subsystem, launchd and service labels,
//   its own Keychain items, preference keys, queue labels.
// - `VENDOR_ROOT` (`com.codedaptive.mootx01`): what Apple ties to the signing
//   identity. Bundle identifiers, the app group, the shared access group, the
//   Spotlight domain, background tasks, and the Keychain services existing
//   items are already keyed by.
//
// `Fixtures/product_identity.json` (in the package root) pins every value for
// both ports, and `tests/fixture_parity.rs` refuses any drift between the
// constants it lists and the fixture, in both directions.
// `tests/integration/fixture_parity_list.rs` checks that every `pub const` in the crate's
// sources is in that list and every listed name is declared. Change a value in
// the fixture and in both ports together.
//
// The platform-specific code is `storage::process_home` and
// `storage::configuration_directory_from`, which branch on Windows, and the
// `.exe` leaf in `installed_share::mootai_executable`. The Apple and Keychain
// namespaces are string constants for the surfaces that print or compare them;
// nothing in this crate calls a platform API.

#![deny(rust_2018_idioms)]
#![deny(unused_must_use)]

/// The readability rule for `config.json`, applied by the `settings` readers and
/// writers. See `config_json.rs` for the rule and its Swift twin.
pub(crate) mod config_json;

/// What the product names for itself.
pub const PRODUCT_ROOT: &str = "com.mootx01";
/// What Apple ties to the signing identity.
pub const VENDOR_ROOT: &str = "com.codedaptive.mootx01";

/// On-disk names: the configuration folder, the catalog file and the estate
/// layout names the daemon provider's census and the estate catalog share.
pub mod storage;

/// Logging identity.
pub mod logging;

/// Service and label names.
pub mod services;

/// Keychain service and access-group names, carried as strings only: nothing
/// in this crate calls the Keychain.
pub mod keychain;

/// Identifiers Apple ties to the signing identity.
pub mod apple;

/// Preference keys.
pub mod preferences;

/// Dispatch queue labels.
pub mod queues;

/// Product settings read from `config.json` at the root of the configuration
/// directory.
pub mod settings;

/// Path helpers — pure computation over a caller-supplied configuration directory.
///
/// These functions produce canonical filesystem paths without calling platform
/// APIs. Each layout is spelled once, here, so a caller that needs one calls
/// the function rather than joining the components itself.
pub mod paths;

/// The installed `share/` location and the model directories under it: the
/// one resolver the span and cross encoders and the NuExtract fact extractor
/// use from every surface (the CLI, the serve), the place the install routine
/// writes the required models, and the configured models directory
/// `mootx01 models install` writes. Packages located by their own settings
/// keys (the KGF finder, judge, lattice and recall-compression packages) do
/// not use it.
///
/// An install puts the executables in one directory (`~/.mootx01/bin` by
/// default, `MOOTX01_INSTALL_DIR` or a package manager's prefix otherwise) and
/// the shared data beside it, `<install dir>/../share/mootx01`. An executable
/// inside a macOS app bundle (`<install dir>/<X>.app/Contents/MacOS/<exe>`, the
/// daemon provider's layout) belongs to the directory holding the `.app`,
/// never to a directory inside the bundle: a bundle carries no `share/` of its
/// own, and a model found there would be one no install routine verified. The
/// rule applies to any path of that shape; this crate ships no bundle.
pub mod installed_share;
