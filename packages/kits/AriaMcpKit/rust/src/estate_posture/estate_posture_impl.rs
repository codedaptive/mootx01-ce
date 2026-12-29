//! `EstatePosture` constants, resolution and contract text.

use super::EstatePosture;

impl EstatePosture {
    /// Environment twin of `mootx01 serve --frozen`. The value `"1"` enables
    /// the frozen posture; any other value, or absence, leaves the estate
    /// live. Strict on purpose: a benchmark lane that exports a stray value
    /// must not silently freeze a seeding serve.
    pub const ENVIRONMENT_KEY: &'static str = "MOOTX01_FROZEN";

    /// The line a frozen serve logs at startup. Byte-identical in both ports.
    pub const FROZEN_LOG_LINE: &'static str =
        "FROZEN: no background workers, no recall traces, mutating tools refused";

    /// Resolve the posture from the `--frozen` flag and the environment
    /// value. The flag wins: `--frozen` freezes even when the variable is
    /// absent or holds another value. Without the flag, `MOOTX01_FROZEN=1`
    /// freezes.
    pub fn resolve(frozen_flag: bool, environment_value: Option<&str>) -> Self {
        if frozen_flag || environment_value == Some("1") {
            EstatePosture::Frozen
        } else {
            EstatePosture::Live
        }
    }

    /// Resolve from the process environment alone (no flag). Used by the
    /// dispatcher constructor, which runs inside the runtime after the CLI
    /// has translated `--frozen` into `MOOTX01_FROZEN=1`.
    pub fn from_process_environment() -> Self {
        Self::resolve(false, std::env::var(Self::ENVIRONMENT_KEY).ok().as_deref())
    }

    /// The `isError` text a frozen dispatcher returns for a mutating tool.
    /// Byte-identical in both ports.
    pub fn refusal_message(tool: &str) -> String {
        format!("estate is frozen (serve --frozen): {tool} is a mutating tool and was refused")
    }

    /// The `isError` text a frozen dispatcher returns for a command-classified
    /// tool (`tool_mutation_inventory::frozen_read_commands`) whose `command`
    /// argument is not a read. `None` (absent or not a string) renders as
    /// `(missing)`. Byte-identical in both ports.
    pub fn refusal_message_for_command(tool: &str, command: Option<&str>) -> String {
        format!(
            "estate is frozen (serve --frozen): {tool} command {} is not a read command and was refused",
            command.unwrap_or("(missing)")
        )
    }

    /// Value rendered on the `frozen:` line of `moot_estate_status`.
    pub fn status_value(self) -> &'static str {
        match self {
            EstatePosture::Frozen => "true",
            EstatePosture::Live => "false",
        }
    }

    /// True when the posture is frozen.
    pub fn is_frozen(self) -> bool {
        self == EstatePosture::Frozen
    }
}
