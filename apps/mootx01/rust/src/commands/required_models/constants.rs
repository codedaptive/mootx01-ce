//! commands/required_models/constants.rs — the required-model step's fixed inputs: the platform row this
//! port installs, the fetch's byte cap and the upgrade's payload env var. One table
//! of one concern, kept whole.


/// The list row's platform this port installs: the candle assets, on every
/// platform the Rust port ships (Windows uses the linux assets as well).
pub const THIS_PLATFORM: &str = "linux";

/// The fetch's byte cap for one release asset. The list pins no asset size
/// (the sha256 is the authority for the bytes); the cap only bounds a runaway
/// transfer, so it sits well above any listed package.
pub const MAXIMUM_ARCHIVE_BYTES: u64 = 2 << 30;

/// The env var through which `mootx01 upgrade` hands the re-executed binary
/// the directory it extracted the release archive into, so the required-model
/// step copies the archive's packages instead of fetching them again. An
/// unknown variable to an older binary, so a downgrade's re-exec is
/// unaffected.
pub const PAYLOAD_DIR_ENV: &str = "MOOTX01_UPGRADE_PAYLOAD_DIR";
