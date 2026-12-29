//! commands/models/constants.rs — the model install's shared constants: the moved-aside prefix, the
//! runtimes this port takes and the kinds in defaults order.

/// The name prefix of an earlier package moved aside during an install
/// (`<models>/.replaced-<id>-<token>`); `status_lines` shows one a failed
/// install kept.
pub const KEPT_PREFIX: &str = ".replaced-";

pub const PORT_RUNTIMES: [&str; 2] = ["onnx", "candle"];

/// The kinds a default may be, in `--defaults` order: a judge validates
/// against the installed finder package's library.
pub const KINDS: [&str; 5] = ["finder", "extractor", "judge", "base", "adapter"];
