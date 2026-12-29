// logging.rs — the logging subsystem.

/// The one subsystem every kit logs under.
pub const SUBSYSTEM: &str = "com.mootx01.kit";

mod category;

pub use category::category;
