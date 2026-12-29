//! commands/serve/serve_residency.rs — `ServeResidency`, the operator's `MOOTX01_RESIDENCY` posture, with the parse helpers and refusal lines only it uses.

use persistence_kit::{ResidencyHint, ResidentIndexBudget, ResidentMemoryLedger};

/// The operator's `MOOTX01_RESIDENCY` posture for one `mootx01 serve` start: the
/// residency hint, the budget the process-wide resident index ledger is configured
/// with, and the refusal line when the operator's value was not accepted.
///
/// Swift twin: `MootEstateOpen/ServeResidency.swift`. Both ports accept and refuse
/// the same values with the same refusal text. Vectors: `tests/serve_residency/parse_*.rs`
/// and `Tests/MootInstallerCoreTests/ServeResidencyTests.swift`.
#[derive(Debug, Clone, PartialEq)]
pub struct ServeResidency {
    /// Whether indexes are held in heap between queries or loaded from the store on demand.
    pub hint: ResidencyHint,
    /// The ceiling the shared ledger is configured with.
    pub budget: ResidentIndexBudget,
    /// The operator-facing refusal line when the value was not accepted, `None` when it was.
    pub warning: Option<String>,
}

impl ServeResidency {
    /// Parse the operator's `MOOTX01_RESIDENCY` value. Pure: nothing is printed, the
    /// caller prints `warning`. Case-insensitive; the value is not trimmed.
    pub fn parse(raw: &str) -> ServeResidency {
        // `to_lowercase` and Swift's `lowercased()` agree on every value the grammar accepts.
        let lowered = raw.to_lowercase();

        // Disk-backed: exact match. The budget is irrelevant when no index is loaded into
        // RAM, but carry the default to keep the type consistent.
        if lowered == "disk" {
            return accepted(ResidencyHint::DiskBacked, default_budget());
        }
        // Plain "ram" or unset: ram-resident with the 25% default budget.
        if lowered.is_empty() || lowered == "ram" {
            return accepted(ResidencyHint::RamResident, default_budget());
        }
        // Every remaining valid value begins with the "ram:" prefix.
        let Some(suffix) = lowered.strip_prefix("ram:") else {
            return refused(not_recognised_line(raw));
        };
        // Explicit opt-out of the admission bound.
        if suffix == "unbounded" {
            return accepted(ResidencyHint::RamResident, ResidentIndexBudget::Unbounded);
        }
        // Percentage ceiling: ram:<N>%, N an integer from 1 to 100.
        if let Some(number) = suffix.strip_suffix('%') {
            return match number.parse::<i64>() {
                Ok(n) if (1..=100).contains(&n) => accepted(
                    ResidencyHint::RamResident,
                    ResidentIndexBudget::SystemFraction(n as f64 / 100.0),
                ),
                _ => refused(malformed_percentage_line(raw)),
            };
        }
        // Mebibyte ceiling: ram:<N>mb (1 MiB = 1,048,576 bytes).
        if let Some(number) = suffix.strip_suffix("mb") {
            return match positive_bytes(number, 1 << 20) {
                Some(bytes) => accepted(ResidencyHint::RamResident, ResidentIndexBudget::Bytes(bytes)),
                None => refused(malformed_mebibyte_line(raw)),
            };
        }
        // Gibibyte ceiling: ram:<N>gb (1 GiB = 1,073,741,824 bytes).
        if let Some(number) = suffix.strip_suffix("gb") {
            return match positive_bytes(number, 1 << 30) {
                Some(bytes) => accepted(ResidencyHint::RamResident, ResidentIndexBudget::Bytes(bytes)),
                None => refused(malformed_gibibyte_line(raw)),
            };
        }
        refused(not_recognised_line(raw))
    }

    /// Configure `ledger` with this posture's budget, resolved against
    /// `physical_memory_bytes` (`None` means undetectable). `serve` calls this once per
    /// start on `ResidentMemoryLedger::shared()`; tests call it on a private ledger.
    pub fn apply(&self, ledger: &ResidentMemoryLedger, physical_memory_bytes: Option<u64>) {
        ledger.configure(self.budget.clone(), physical_memory_bytes);
    }
}

/// The budget every refusal and every plain `ram` resolves to: a quarter of physical
/// memory, the same default the shared ledger starts with.
fn default_budget() -> ResidentIndexBudget {
    ResidentIndexBudget::SystemFraction(0.25)
}

/// A posture the operator's value produced without refusal.
fn accepted(hint: ResidencyHint, budget: ResidentIndexBudget) -> ServeResidency {
    ServeResidency { hint, budget, warning: None }
}

/// The default posture carrying the refusal line for a value that was not accepted.
fn refused(warning: String) -> ServeResidency {
    ServeResidency {
        hint: ResidencyHint::RamResident,
        budget: default_budget(),
        warning: Some(warning),
    }
}

/// `number` times `unit` bytes when `number` is a positive integer and the product is at
/// most `i64::MAX`. Swift's `Int` is 64-bit signed, and its `multipliedReportingOverflow`
/// refuses exactly the products above `Int.max`; `i64::checked_mul` refuses the same ones.
/// The bound is `i64`, not `u64`: a `u64` would hold 2^63 and accept a value Swift refuses.
fn positive_bytes(number: &str, unit: i64) -> Option<u64> {
    let n: i64 = number.parse().ok()?;
    if n <= 0 {
        return None;
    }
    n.checked_mul(unit).map(|bytes| bytes as u64)
}

// The refusal lines. Each is the Swift string in `ServeResidency.parse`, character for
// character, with the raw value as the operator typed it (not lowercased).

fn not_recognised_line(raw: &str) -> String {
    format!(
        "mootx01 serve: MOOTX01_RESIDENCY='{raw}' is not recognised; \
         expected one of: disk, ram, ram:<N>mb, ram:<N>gb, ram:<N>%, ram:unbounded. \
         Falling back to ram-resident with the default 25% budget."
    )
}

fn malformed_percentage_line(raw: &str) -> String {
    format!(
        "mootx01 serve: MOOTX01_RESIDENCY='{raw}' has a malformed percentage \
         (must be a positive integer from 1 to 100); \
         falling back to ram-resident with the default 25% budget."
    )
}

fn malformed_mebibyte_line(raw: &str) -> String {
    format!(
        "mootx01 serve: MOOTX01_RESIDENCY='{raw}' has a malformed mebibyte value \
         (must be a positive integer); \
         falling back to ram-resident with the default 25% budget."
    )
}

fn malformed_gibibyte_line(raw: &str) -> String {
    format!(
        "mootx01 serve: MOOTX01_RESIDENCY='{raw}' has a malformed gibibyte value \
         (must be a positive integer); \
         falling back to ram-resident with the default 25% budget."
    )
}
