use genius_locus_kit::brain::duty_queue::DutyKind;

use crate::server::redact_estate_secret;

pub(crate) fn duty_failure_line(kind: DutyKind, error: &str, secret: Option<&str>) -> String {
    format!("AriaResident duty {} failed: {}", kind.wire_name(), redact_estate_secret(error, secret))
}
